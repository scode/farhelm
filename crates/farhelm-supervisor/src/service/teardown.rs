//! Whole-session teardown: everything `DeleteSession` does to make a
//! session stop existing, with nothing about how the request is answered.
//!
//! Delete is the slowest and least reversible thing this supervisor does,
//! and its steps are ordered against each other for reasons that are not
//! recoverable from reading any one of them: refusal-prone read-only
//! preflights happen before uploads are cancelled; cancellation still comes
//! before the multi-second process sweep so nothing goes on writing into a
//! directory that is about to vanish; tab and past-launch scope units are
//! enumerated from the manager because a tab terminal that ended first
//! leaves no tab id to read while a scrubbed daemon keeps running inside
//! its cgroup; the session's terminal hosts are found from its
//! launch records and their children rooted with the other preflights, and
//! ended right after the
//! sweep, outside the attachment lock, because a host outlives its program
//! and a wedged one can take seconds to end (`session_hosts`); a sweep that
//! left only processes of other users running (`sweep::OutOfReach`) is
//! decided after the hosts, since their end normally takes such a process
//! with it, while any other sweep failure stops the Delete before them; the
//! removable artifacts go before the DB row because
//! a leftover launch spec holds credentials and this is the last moment
//! anything comes back for it; and the row goes last because a crash that
//! leaves a listed-but-dead session is recoverable while an unlisted-but-
//! running agent is not (lore/2026-07-27-m2-process-tree-stop.md). Keeping
//! the preflight and teardown together here lets readers check that
//! ordering without following the reply plumbing.
//!
//! What this module deliberately does NOT own is the REQUEST: no reply
//! channel reaches it, and no reply message is built here. Failures come
//! back as [`TeardownError`] variants that the handler maps one-for-one
//! onto the error replies it has always sent, which is what lets the
//! fail-closed sequencing above be read (and, in time, reused) without a
//! socket in the picture.
//!
//! Detach notices are the deliberate exception, and the reason is
//! ordering rather than layering. Every notice this teardown makes
//! necessary is INITIATED while the attachment-map guard is still held —
//! that guard-held enqueue IS the atomicity boundary. A concurrent
//! `Attach` for this session is parked on the very same mutex, so
//! enqueueing first is what puts the old client's `Detached` into its
//! queue ahead of anything the racing attach can enqueue; hand the notices
//! back to the handler to send after the guard drops and that attach slips
//! in between, telling a client it is attached to a session another client
//! has not yet been told is gone. `notify_detached` is synchronous and
//! non-blocking, so holding the guard across it costs nothing.
//!
//! "Initiated", precisely, and not "delivered": `notify_detached` is a
//! `try_send` that falls back to a SPAWNED send when that attachment's
//! queue is full. So the enqueue ORDER this establishes is a real
//! guarantee only for queues with room; a saturated one defers its notice
//! to a task that may land after the delete has already been reported.
//! That is the pre-existing behavior of every detach notice in this
//! supervisor, not something the teardown boundary introduces — but it
//! does mean the ordering argument above is about what this module hands
//! to the writer, never about what a client observes under backpressure.
//!
//! This does not weaken the no-reply-channel rule: a notice rides the
//! per-ATTACHMENT `notify` sender that this module already holds by having
//! torn the attachment out of the map, never the request's own reply
//! channel. The handler still owns every byte that answers the
//! `DeleteSession` itself.
//!
use super::connection::notify_detached;
use super::core::{DeleteMode, SessionEntry, Supervisor};
use super::launch_artifacts::remove_launch_artifacts_for_session;
use super::session_hosts::{HostSweepRoots, SessionHosts, UnreadTabs};
use super::sweep::{OutOfReach, Reaped, ScopeUnits, SweepTarget, take_reaped};
use super::terminals::{ActiveAttach, AttachmentKey, join_forwarder};
use super::uploads::abort_session_uploads;
use crate::scope::NoManager;

use std::path::PathBuf;
use tracing::{debug, error, warn};

/// Every way deletion can fail before the session is gone.
///
/// Each variant is fail-closed: the durable row remains available for a
/// later retry whenever teardown cannot prove the process tree and terminal
/// are gone.
pub(crate) enum TeardownError {
    /// A retry can no longer discover containers whose monitors the first
    /// attempt killed. Keep the full warning alongside the refusal.
    WithPodmanWarning(Box<TeardownError>, String),
    /// The session's scopes could not be asked for, because there was no
    /// usable user manager and that alone is a reason to refuse
    /// ([`Supervisor::prepare_teardown`] says when). Nothing was touched.
    NoScopeManager(crate::scope::NoManager),
    /// A user manager believed usable failed to answer about the session's
    /// scopes. Nothing was touched.
    TabScopeEnumeration(anyhow::Error),
    /// The session's processes could not be confirmed gone. When only
    /// processes of other users were left, its hosts were ended first and
    /// such a process or a scope it blocked could not be confirmed gone.
    Sweep(anyhow::Error),
    /// The session's recorded hosts could not be settled, or one's program
    /// could not be rooted: a recorded first stage that could not be
    /// fenced, a socket serving another terminal's host, a host that
    /// does not answer and whose
    /// process is not known, or one that stopped answering before its child
    /// was pinned; for a direct agent's record, also a refused or unreadable
    /// socket directory, an agent host that does not answer usefully, or one
    /// whose tag is not this session's. Nothing was killed yet (beyond
    /// fencing recorded first stages), and the session's runtime is still
    /// open.
    HostDiscovery(anyhow::Error),
    /// A terminal host of the session could not be confirmed ended after
    /// the sweep, or not within the budget for ending them: it may still
    /// run, so the session is kept.
    HostShutdown(String),
    /// A direct agent's process may still run. Keep this separate from a
    /// failed tab shutdown, which can happen in the same kind of session.
    AgentShutdown(String),
    FailClosed(String),
}

impl TeardownError {
    /// Only a failed read before teardown can promise that Delete made
    /// no changes. Later failures can follow a revoked container or a kill.
    fn unreadable_child(reason: String) -> Self {
        Self::Sweep(anyhow::anyhow!("Farhelm {reason}, so nothing was deleted"))
    }
}

/// What a Delete does with a checkout whose last reference it removes. A
/// checkout another session still uses stays where it is whatever this says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CheckoutDisposition {
    /// Move it into its root's trash, where the user can get it back
    /// (R-08S7B): every ordinary Delete.
    Archive,
    /// Remove it without offering it back: a Delete of one session in a
    /// disposable environment that keeps the environment (R-NZZMZ). Moved
    /// into the trash by the same checked rename an archive uses, so every
    /// safety check still decides whether the folder moves, with its removal
    /// journaled in the same transaction that removes the session, so no
    /// committed state (and no trash listing, and no crash) ever offers it
    /// back as an ordinary archive; the rename and queueing on the trash
    /// remover follow under the same admission.
    Discard,
    /// Leave it unarchived and say nothing: the last session of an
    /// environment that is about to be destroyed with everything in it.
    Abandon,
}

impl CheckoutDisposition {
    /// No move was attempted for a missing folder. Even a disposable
    /// environment must not imply the reappearing item was deleted.
    fn late_release_notice(self, path: &str) -> String {
        debug_assert_ne!(
            self,
            Self::Abandon,
            "abandoned folders are released up front"
        );
        format!(
            "The checkout at {path} was missing when Farhelm deleted the session, but Farhelm couldn't confirm that it was still gone. Farhelm left whatever is at that path now and no longer manages it. Check what it contains before deleting it. Reason: the path changed or couldn't be checked while the session was being deleted."
        )
    }
}

/// Keep the guard with the hosts it checked. If the main terminal goes
/// silent before teardown takes its sweep root, only a guard that
/// allowed stopping the agent can still let Delete proceed, and for a tab
/// only one whose warning covered the tabs, provided the host process
/// is known ([`UnreadTabs::under`], R-9BG71, R-JTD92). This holds for a
/// matched failed run as well.
pub(crate) struct GuardedDelete {
    pub(super) guard: farhelm_proto::DeleteGuard,
    pub(super) mode: DeleteMode,
    pub(super) hosts: SessionHosts,
}

/// A startup placeholder only knows how adoption failed. Delete
/// checks its socket afresh under every guard (R-DMQQK). Otherwise
/// only a no-tabs guard and a pinned process let us skip the main
/// probe, since that consent already covers the agent (R-NNGTQ).
pub(super) fn can_defer_main_probe(
    guard: farhelm_proto::DeleteGuard,
    host: &crate::hosts::HostTerminal,
) -> bool {
    host.is_startup_placeholder()
        || (guard == farhelm_proto::DeleteGuard::NoTabs && host.adopted_process().is_some())
}

/// The read-only findings of [`Supervisor::prepare_teardown`], carried to
/// [`Supervisor::finish_teardown`] under the same lifecycle claim and
/// directory admission. Opaque outside this module.
pub(crate) struct PreparedTeardown<'a> {
    /// Absent for the read-only check before an agent's Replace.
    /// Only a Delete can take these findings into finish_teardown.
    deleting: Option<super::core::DeleteInProgress<'a>>,
    root_identity: Option<(u32, u64)>,
    hosts: SessionHosts,
    host_roots: HostSweepRoots,
    units: ScopeUnits,
    container_runtime: Option<crate::container::ContainerRuntime>,
    /// Whether this teardown carries unconditional permission, the one
    /// consent that lets the agent-host phase signal the process found
    /// serving a runtime's socket, when the runtime knows no adopted process
    /// and the host stops answering (R-JTD92, R-FYA95).
    unguarded: bool,
}

#[cfg(test)]
impl PreparedTeardown<'_> {
    /// The tab shells this teardown would sweep from, for tests that check a
    /// shell is still reached once its tab stopped answering, with a
    /// stand-in host no real teardown could end.
    pub(crate) fn tab_roots(&self) -> &[crate::hosts::terminal::ProcessRoot] {
        &self.host_roots.tabs
    }
}

/// A matching inode alone does not make it safe to suggest deleting a
/// folder. The move can discover a replacement or a missing creation time
/// after the first identity check.
#[derive(Debug, PartialEq, Eq)]
enum FolderEvidence {
    Confirmed,
    Unverified,
    Overlap,
    MissingRoot,
    MissingPath,
}

/// Ownership and location are independent. Even a refusal before today's
/// move cannot rule out an earlier rename recorded in the journal.
struct ArchiveSkipped {
    evidence: FolderEvidence,
    reason: String,
    /// Some(None) means the move is possible but its destination is unknown.
    may_have_moved: Option<Option<String>>,
}

/// Keep registry diagnostics in the log. The notice explains the refusal
/// without disclosing identifiers or losing the filesystem's own cause.
fn checkout_reason(error: &crate::working_copies::WorkingCopyError) -> String {
    use crate::working_copies::WorkingCopyError::*;
    match error {
        Conflict { .. } => "another item already uses that name".into(),
        IncompleteScan { .. } => "there were too many items to check every name".into(),
        IdentityMismatch { path } => format!("the folder at {} is not the one Farhelm recorded", path.display()),
        DeviceChangedUnconfirmed { .. } => "the device number changed, possibly after a remount, and there is no creation time to confirm it is the same folder".into(),
        CreationTimeUnconfirmed { .. } => "its filesystem records no creation time, so Farhelm can't confirm it is the folder it created".into(),
        OverlappingRecord { .. } => "another session's checkout overlaps that path".into(),
        SourceIsArchiveRoot { .. } => "the checkout overlaps its checkout folder's trash folder".into(),
        ArchiveRootIsCheckout { .. } => "the trash folder overlaps another checkout".into(),
        ArchiveRootSymlink { .. } => "the trash folder is a symbolic link".into(),
        ArchiveRootNotDirectory { .. } => "the trash folder path leads to something other than a folder".into(),
        ArchiveRootForeignDevice { .. } => "the trash folder is on another filesystem".into(),
        DestinationExhausted { .. } => "Farhelm could not find an unused name in the trash folder".into(),
        RenameRefused { cause, .. } => format!("the filesystem refused to move it: {cause}"),
        WrongState(_) | RowMissing(_) | UnknownState(_) => "Farhelm could not confirm which folder it manages".into(),
        AmbiguousOrigin(_) => "more than one checkout belongs to the same original session".into(),
        Io(cause) => format!("the filesystem reported an error: {cause}"),
        Db(_) => "Farhelm could not read or update its checkout information".into(),
        Other(cause) => format!("Farhelm could not finish the operation: {}", cause.root_cause()),
    }
}

impl ArchiveSkipped {
    /// A definite refusal rules out a new rename. Only a confirmed folder
    /// can receive instructions to delete it by hand.
    fn untouched(evidence: FolderEvidence, reason: impl Into<String>) -> Self {
        Self {
            evidence,
            reason: reason.into(),
            may_have_moved: None,
        }
    }

    /// Recovery can fail before it has checked either location. Only an
    /// outright rename refusal proves both identity and an unmoved source.
    fn move_error(
        error: &anyhow::Error,
        recovering: bool,
        may_have_moved: Option<Option<String>>,
    ) -> Self {
        use crate::working_copies::WorkingCopyError as E;
        use FolderEvidence::*;
        let Some(cause) = error.downcast_ref::<E>() else {
            return Self {
                evidence: Unverified,
                reason: "Farhelm could not verify the result of the move".into(),
                may_have_moved,
            };
        };
        let reason = checkout_reason(cause);
        let evidence = match cause {
            E::RenameRefused { .. } => return Self::untouched(Confirmed, reason),
            E::OverlappingRecord { .. } => Overlap,
            // A checkout occupying the trash path can veto the move before
            // the source's creation time has been checked.
            E::ArchiveRootIsCheckout { .. } => Unverified,
            E::ArchiveRootSymlink { .. }
            | E::ArchiveRootNotDirectory { .. }
            | E::ArchiveRootForeignDevice { .. }
            | E::DestinationExhausted { .. }
                if !recovering =>
            {
                Confirmed
            }
            // An I/O failure without a journal can come from the second
            // identity check itself. A fresh journal follows that check.
            E::Io(_) | E::Db(_) | E::Other(_)
                if !recovering && matches!(may_have_moved, Some(Some(_))) =>
            {
                Confirmed
            }
            _ => Unverified,
        };
        Self {
            evidence,
            reason,
            may_have_moved,
        }
    }

    /// Name every possible location. An interrupted rename can leave the
    /// only copy in the trash even if the session has since been deleted.
    fn notice(&self, path: &str, root: &str, disposition: CheckoutDisposition) -> String {
        use FolderEvidence::*;
        let discard = disposition == CheckoutDisposition::Discard;
        let action = if discard { "deleting" } else { "moving" };
        let target = if discard { "" } else { " to the trash" };
        let nothing = if discard {
            "nothing was deleted"
        } else {
            "nothing was moved"
        };
        let reason = &self.reason;
        let location = match &self.may_have_moved {
            Some(Some(destination)) => format!("may be there or at {destination}"),
            Some(None) => "may be there or in its checkout folder's trash folder".into(),
            None => "stays where it is".into(),
        };
        let interrupted = format!(
            "Farhelm could not finish {action} the checkout at {path}{target}. It {location}."
        );
        match self.evidence {
            MissingRoot => {
                let outcome = if self.may_have_moved.is_some() {
                    format!(
                        "Farhelm could not finish {action} the checkout at {path}{target}. It {location}"
                    )
                } else {
                    format!("{nothing} from {path}")
                };
                format!(
                    "The checkout folder {root} is not there now, so {outcome}. If the checkout folder is on a disconnected disk, the checkout may still be on that disk. Farhelm no longer manages it."
                )
            }
            MissingPath => format!(
                "The checkout at {path} is not there now, so {nothing}. If it is on a disk that is not connected, it may still be on that disk. Farhelm no longer manages it."
            ),
            Overlap => {
                let earlier = if self.may_have_moved.is_some() {
                    format!(" An earlier move was interrupted, so the folder {location}.")
                } else {
                    String::new()
                };
                format!(
                    "Farhelm left the folder at {path} alone because another session's checkout overlaps that path.{earlier} Farhelm no longer manages this one. Check what the folder contains, and which sessions still use it, before deleting anything."
                )
            }
            Unverified if self.may_have_moved.is_some() => format!(
                "{interrupted} Farhelm no longer manages it. Check what is at either place, and that no other session uses it, before deleting anything. Reason: {reason}"
            ),
            Unverified => format!(
                "Farhelm left the folder at {path} alone because {reason}. Farhelm no longer manages it. Check what it contains, and that no other session uses it, before deleting it."
            ),
            Confirmed => {
                let outcome = if self.may_have_moved.is_some() {
                    interrupted
                } else if discard {
                    format!("The checkout at {path} could not be deleted and {location}.")
                } else {
                    format!(
                        "The checkout at {path} could not be moved to the trash and {location}."
                    )
                };
                let advice = if discard {
                    "Farhelm will not try again. Delete it yourself, or it will be deleted when the sandbox or container is deleted."
                } else {
                    "Farhelm will not remove it, so delete it yourself when you no longer need it."
                };
                format!("{outcome} {advice} Reason: {reason}")
            }
        }
    }
}

/// The full path of a journaled archive destination, which the registry
/// stores as a bare name inside the root's archive folder.
fn journaled_destination_path(row: &crate::working_copies::WorkingCopyRow, name: &str) -> String {
    PathBuf::from(&row.canonical_root)
        .join(crate::working_copies::ARCHIVE_DIR_NAME)
        .join(name)
        .display()
        .to_string()
}

impl Supervisor {
    /// Tests drive the two phases together. The request handlers can
    /// refuse between them.
    #[cfg(test)]
    pub(crate) async fn teardown_session(
        &self,
        entry: &SessionEntry,
        session_id: &str,
        directory_admission: tokio::sync::OwnedMutexGuard<()>,
    ) -> Result<farhelm_proto::SessionDeleteOutcome, TeardownError> {
        let prepared = self.prepare_teardown(entry, session_id, None).await?;
        self.finish_teardown(
            entry,
            session_id,
            directory_admission,
            prepared,
            CheckoutDisposition::Archive,
        )
        .await
    }

    /// Finish the Delete under the same claims as [`Self::prepare_teardown`].
    /// Cancel the session's transfers, kill everything it launched, end
    /// its terminals, settle its checkouts by `disposition`, and remove
    /// its files and row.
    ///
    /// An `Err` from here on is a Delete that failed closed: the row and the
    /// map entry stay for a retry, even though some processes or files may
    /// already be gone. A directly integrated agent's runtime, which the
    /// teardown closes so it can end the agent's host, is then started
    /// again on the same host, so the kept session can still be watched,
    /// stopped and deleted again rather than read as a closed runtime until
    /// the next supervisor start.
    ///
    /// Called under the session's lifecycle claim (the caller's, held
    /// across this whole call) — which is what keeps a concurrent restart
    /// from respawning into a session this is mid-way through
    /// destroying, and what keeps a new transfer from staging into the
    /// directory this is about to take away.
    ///
    /// ALSO called under the supervisor's directory admission
    /// (`working_copy_operations`), passed in as `directory_admission`
    /// rather than acquired here. The lock order (the table on
    /// `Supervisor`) is directory admission BEFORE the lifecycle claim
    /// (R1.1), so this function must NEVER
    /// acquire the mutex itself — it would order lifecycle → directory
    /// against every create's intent → directory → lifecycle sequence and
    /// form a cycle with a create waiting on this very delete.
    /// The guard is held across the WHOLE teardown, not just the archival
    /// step: the last-reference decision must be made against the same
    /// world the final transaction commits into, and a create admitted in
    /// between could bind a membership after the member count said zero.
    /// This is the one place a slow process sweep runs under directory
    /// admission; the cost is that concurrent fresh creates wait, and the
    /// alternative is archiving a directory a create just attached to.
    ///
    /// The archival contract (Design E, [`CheckoutDisposition::Archive`])
    /// applies to an ordinary Delete. For each working-copy membership
    /// of the deleted session, if OTHER retained member rows remain, the
    /// delete proceeds normally and only the membership is removed. If
    /// this session is the LAST reference, the checkout is archived —
    /// identity verified (missing source = visible cleanup diagnostic and
    /// metadata deletion; a foreign object at the source FAILS CLOSED),
    /// then `archive_move`'s journal/durable/rename sequence — and in the
    /// final SQLite transaction the session row, its reservations, its
    /// memberships, and the zero-member records whose archive outcome
    /// settled all commit together. An `archive_pending` row is
    /// reconciled first (crash recovery), and an unresolved `planned` row
    /// is retired without moving the unknown directory. A failed move
    /// releases the checkout with a notice and lets Delete proceed
    /// (R-0H21T). A failure to commit the deletion itself still retains
    /// the session. Only this session's memberships are considered.
    ///
    /// The attachment-map guard's ENTIRE lifetime is inside this function,
    /// by design: it is taken once the slow phase is over and released
    /// only after the row is gone, so a concurrent `Attach` cannot install
    /// itself mid-teardown. Every detach notice this teardown makes
    /// necessary is therefore INITIATED BEFORE the matching drop of that
    /// guard, on both the success and the fail-closed path. That ordering
    /// is load-bearing, not incidental — see the module docs, including
    /// why this is initiation rather than a delivery promise — and it is
    /// why the notices are sent from here rather than handed back to the
    /// caller: a caller can only ever start them after the guard is
    /// already gone.
    ///
    /// The returned archive fact comes only from a confirmed move, not from
    /// managed membership or the absence of an error. Preserved or missing
    /// checkouts do not earn the initiating client's trash cue.
    ///
    /// `session_id` is the id the request named; `entry` is the map value
    /// it resolved to. Both are passed rather than one derived from the
    /// other because the caller has already done that lookup and its
    /// failure (no such session) is a different reply than anything here.
    pub(crate) async fn finish_teardown(
        &self,
        entry: &SessionEntry,
        session_id: &str,
        directory_admission: tokio::sync::OwnedMutexGuard<()>,
        prepared: PreparedTeardown<'_>,
        disposition: CheckoutDisposition,
    ) -> Result<farhelm_proto::SessionDeleteOutcome, TeardownError> {
        // Keep the report across every remaining failure, including a
        // store failure long after the sweep. Notify only once the steps
        // have dropped their locks (in particular, attachments).
        let mut podman_report = None;
        let finished = self
            .finish_teardown_steps(
                entry,
                session_id,
                directory_admission,
                prepared,
                disposition,
                &mut podman_report,
            )
            .await;
        if let Err(error) = finished {
            self.reopen_closed_direct_runtime(entry).await;
            if let Some(warning) = podman_report.as_ref().and_then(Reaped::podman_notice) {
                if disposition != CheckoutDisposition::Abandon {
                    self.notify_podman_cleanup(entry, podman_report.as_ref())
                        .await;
                }
                return Err(TeardownError::WithPodmanWarning(Box::new(error), warning));
            }
            return Err(error);
        }
        finished
    }

    /// Gather the sweep roots, terminal hosts and scopes for a Delete
    /// before committing to it. An `Err` here means nothing was touched and the
    /// session is intact. Called under the same lifecycle claim and directory
    /// admission as the second half. If the caller goes ahead, it must
    /// keep both held or these findings could already be stale.
    /// `found` carries the guard and the hosts it already settled under
    /// those holds so each record is settled once. Otherwise settle them here.
    ///
    /// Split from [`Self::finish_teardown`] so that a caller can decide
    /// something between the two that has to come after every refusal and
    /// before anything destructive. Bulk Replace checks for a late
    /// conversation report here. An agent's Replace only checks for
    /// refusals and drops the findings before create. The environment Delete
    /// (`DeleteSessionOrSeal`) records its seal there: a seal written before a
    /// preflight refused would close the environment over a session that then
    /// stays, and one written after the sweep began could be lost to a
    /// failure that left the session half-deleted and the environment open.
    pub(crate) async fn prepare_teardown<'a>(
        &'a self,
        entry: &SessionEntry,
        session_id: &str,
        found: Option<GuardedDelete>,
    ) -> Result<PreparedTeardown<'a>, TeardownError> {
        // Held until the session's viewers are detached, or to this
        // function's end on every failure path: a viewer whose stream ends
        // because this teardown ended its terminal hears this teardown's
        // notice (deleted, or why the Delete failed), and its stream's own
        // end only when the Delete failed before detaching it
        // (`Supervisor::deletes_in_progress`).
        let checking_replace = found
            .as_ref()
            .is_some_and(|checked| checked.mode == DeleteMode::AgentReplace);
        let deleting = (!checking_replace).then(|| self.mark_delete_in_progress(session_id));
        // The process-tree sweep runs BEFORE any lock is held: it can
        // take seconds (a grace period plus several /proc walks), and
        // holding `attachments` for that long would stall every OTHER
        // session's attach/input behind one slow delete — the map-
        // wide mutex's already-documented coarseness (see the
        // `Supervisor` struct's lock-discipline docs) made worse if a
        // multi-second sweep sat inside it. A concurrent Attach can
        // therefore install a fresh attachment WHILE this runs; the
        // lock-held phase below tears down WHATEVER attachment exists
        // by the time it runs, new or old, and gives it the deleted
        // notice — that is the one acceptable consequence of not
        // holding the lock here, not an oversight.
        //
        // A dead terminal does not prove its detached jobs ended. The reap
        // trusts confirmed containment only; an incomplete tab inventory
        // below keeps the portable sweep even without a live root.
        //
        // Every guard now brings checked hosts. Only the guard itself
        // says whether we may signal a never-adopted host (R-FYA95).
        // Tests that bypass the handler exercise unconditional teardown.
        let guard = found
            .as_ref()
            .map_or(farhelm_proto::DeleteGuard::Unconditional, |checked| {
                checked.guard
            });
        let force = found
            .as_ref()
            .is_some_and(|checked| checked.mode == DeleteMode::Force);
        let unguarded = guard == farhelm_proto::DeleteGuard::Unconditional;
        // The program of every recorded terminal host of the session that
        // no runtime here holds is a root too: an agent host of a session
        // with no terminal right now, or of an earlier generation, found by
        // the session's launch records, never by a scan (`session_hosts`
        // says what each record's socket may hold and what is done with
        // it), and of every tab runtime the session holds, which
        // `session_hosts` keeps with them. Nothing has been killed yet, so a
        // failure here is a refusal.
        //
        // A direct agent's readable launch records are settled here too.
        // Even under force, a refused socket directory or a host that is
        // not this session's refuses while the session is whole. The runtime
        // stays open through all of it: its own host is left to it until
        // the sweep is over (`session_hosts`).
        let mut hosts = match found {
            Some(checked) => checked.hosts,
            None => self
                .session_hosts(
                    session_id,
                    entry.terminal.as_ref(),
                    entry.direct.as_ref(),
                    super::core::host_tabs_of(&entry.session.host_tabs),
                    self.timeouts.delete_host_end,
                    DeleteMode::Ordinary,
                )
                .await
                .map_err(TeardownError::HostDiscovery)?,
        };
        if !force && let Some(path) = hosts.damaged.first() {
            return Err(TeardownError::FailClosed(
                super::session_hosts::damaged_record_message(path, false),
            ));
        }
        // A runtime can go quiet after the guard was checked. Even then
        // we must check the manager before offering another warning.
        let roots = self.delete_roots(entry, &mut hosts, guard).await;
        let (mut units, container_runtime) = self.delete_units(entry, session_id, &hosts).await?;
        let (root_identity, host_roots) = roots?;
        if force {
            // Even a complete set of known scopes cannot account for
            // something behind an unreadable record (R-M9NRD).
            units.require_sweep();
            for path in &hosts.damaged {
                warn!(record = %path.display(), "force-delete skipping unreadable launch record");
            }
        }
        Ok(PreparedTeardown {
            deleting,
            root_identity,
            hosts,
            host_roots,
            units,
            container_runtime,
            unguarded,
        })
    }

    /// Check every pinned process, including before offering to end
    /// unverified hosts. A warning cannot recover a lost child identity.
    pub(super) async fn delete_roots(
        &self,
        entry: &SessionEntry,
        hosts: &mut SessionHosts,
        guard: farhelm_proto::DeleteGuard,
    ) -> Result<(Option<(u32, u64)>, HostSweepRoots), TeardownError> {
        let unguarded = guard == farhelm_proto::DeleteGuard::Unconditional;
        let unread_tabs = if unguarded {
            UnreadTabs::End
        } else {
            UnreadTabs::under(guard)
        };
        let mut unverified = None;
        let root_identity = match entry.terminal.as_ref() {
            // A host terminal's root is its child as the runtime pinned it at
            // adoption, so the sweep reaches the agent's whole tree even
            // where a reparented descendant carries no marker. The child
            // can survive its host, so check the pinned process even if
            // the host is gone.
            Some(host) => {
                let status = host.status();
                if let crate::hosts::Liveness::Unavailable { reason, peer } = &status.liveness {
                    if !host.is_startup_placeholder()
                        && host.adopted_process().is_none()
                        && peer.is_none()
                        && !hosts.checked_by_tag(host)
                    {
                        return Err(TeardownError::FailClosed(
                            "The main terminal can't be read and its process is not known.".into(),
                        ));
                    }
                    if !unguarded && !can_defer_main_probe(guard, host) {
                        unverified = Some(format!(
                            "The session's main terminal is unavailable ({reason}), so nothing was deleted"
                        ));
                    }
                }
                status
                    .pinned_child_root()
                    .map_err(|why| {
                        TeardownError::unreadable_child(format!(
                            "couldn't check the program running in the terminal ({why})"
                        ))
                    })?
                    .map(|root| (root.pid, root.start))
            }
            None => None,
        };
        let mut host_roots = hosts
            .sweep_roots(unread_tabs)
            .await
            .map_err(TeardownError::HostDiscovery)?;
        // A directly integrated agent's root is its agent host's child as
        // the runtime pinned it at adoption, rechecked against the process
        // table (`DirectAgentHandle::pinned_child_root`, R-KQHJK): the
        // runtime's own host is never contacted before teardown (R-K6QFQ),
        // and ending it later only hangs up the child's process group, so
        // without this root an unmarked tree, or an agent that ignored the
        // hangup, would outlive a Delete of a launch with no confirmed scope
        // (R-VWAAM, R-SB991). The recorded hosts no runtime holds were
        // pinned over their checked connections in `sweep_roots` above.
        if let Some(direct) = &entry.direct {
            let root = direct.pinned_child_root().map_err(|why| {
                TeardownError::unreadable_child(format!(
                    "couldn't check whether the agent is still running before deletion ({why})"
                ))
            })?;
            host_roots.agents.extend(root);
        }
        // A session a failed create kept has no terminal and no runtime, only
        // the agent process that create could not confirm gone
        // (`RunCells::leftover_child`). Without it, a Delete on a launch with
        // no scope could find nothing by marker, report success and drop the
        // session while the agent runs on.
        let leftover = entry
            .run
            .leftover_child_root()
            .map_err(TeardownError::unreadable_child)?;
        host_roots.agents.extend(leftover);

        if let Some(why) = unverified {
            return Err(TeardownError::HostDiscovery(
                super::core::RequestError::new(
                    farhelm_proto::ErrorKind::DeleteNeedsUnconditional,
                    why,
                )
                .into(),
            ));
        }
        Ok((root_identity, host_roots))
    }

    /// Check the manager before offering an override as well as before
    /// teardown. A fresh warning cannot fix a failed listing (R-QTPAC).
    pub(super) async fn delete_units(
        &self,
        entry: &SessionEntry,
        session_id: &str,
        hosts: &SessionHosts,
    ) -> Result<(ScopeUnits, Option<crate::container::ContainerRuntime>), TeardownError> {
        // Delete takes the agent and all tabs in one whole-session sweep.
        // Stop reaps the agent first and closes the tabs individually.
        // This sweep includes all the tab processes. It
        // roots its walk at every tab host's child as well as the
        // agent's (`SessionHosts::sweep_roots`): the marker scan
        // reaches a tab's processes only by expanding from a marked
        // shell, macOS can hide its platform binaries' markers, and a
        // tab without a scope (on macOS, or opened by an earlier
        // release) has nothing else that holds them.
        //
        // Every tab's SCOPE, however, does have to be named: a
        // cgroup kill can only reach what its own `systemd-run`
        // placed there, so the agent's unit alone would leave a
        // tab's environment-scrubbing double-fork behind — the one
        // shape the marker sweep provably cannot find.
        //
        // Named from TWO independent sources, and the second is
        // the load-bearing one. The session's tab runtimes cover
        // the ordinary case, but the case that matters here is a
        // tab whose host is already gone: there is no tab
        // left to read an id from, while a scrubbed tab daemon is
        // still running inside a cgroup that outlived it. So the
        // manager is also asked directly for every unit matching
        // this session's tab and launch globs. The launch glob reaches
        // prior generations whose failed kill left a scrubbed daemon
        // after the old portable sweep reported clean. A failure to
        // ENUMERATE fails the delete outright, row retained:
        // publishing "deleted" over an unenumerated cgroup is exactly the unreapable,
        // invisible agent lore/2026-07-27-m2-process-tree-stop.md
        // ends on.
        let mut units = self.delete_scope_selection(entry, session_id);
        // Include each host tab's false or unavailable scope selection
        // too: an agent's scope must
        // not conceal an unscoped tab's detached jobs from cleanup.
        hosts.add_tab_scopes(session_id, &mut units);
        // Ask for the manager BEFORE listing, and again even when an earlier
        // check failed: the listing is the only way to find an older
        // generation's scope, or that of a tab whose host is gone, and
        // Delete drops the last thing that could name them later.
        //
        // Without a manager, two cases go ahead on the process sweep alone:
        // a platform that has no scopes, and a definite "no" for a session
        // that nothing says ran in one (an accepted gap in R-TMNM3). A
        // manager that was merely slow may still know such a scope, so that
        // refuses for every session until the minute is over (R-EJ80N).
        //
        // A session whose ID cannot name a scope (one no Farhelm ever wrote)
        // has none to look for, so nothing is asked and nothing can refuse.
        let globs = [
            crate::scope::tab_unit_glob(session_id),
            crate::scope::launch_unit_glob(session_id),
        ];
        let manager = if globs.iter().any(Option::is_some) {
            self.seams.scopes.reprobe().await
        } else {
            Err(NoManager::NoScopes)
        };
        match manager {
            Ok(()) => {
                for glob in globs.into_iter().flatten() {
                    let found = self
                        .seams
                        .scopes
                        .units_matching(&glob)
                        .await
                        .map_err(TeardownError::TabScopeEnumeration)?;
                    units.extend_derived(found);
                }
            }
            Err(NoManager::NoScopes) => {}
            Err(NoManager::Unusable) if !units.has_recorded() => debug!(
                session = %session_id,
                "no usable systemd user manager to list this session's scopes, and none is \
                 recorded; the process-tree sweep is the whole mechanism"
            ),
            Err(why) => return Err(TeardownError::NoScopeManager(why)),
        }
        let container_runtime = crate::container::ContainerRuntime::for_session(
            &self.state_dir,
            session_id,
            &entry.info.launch,
        )
        .map_err(TeardownError::Sweep)?;
        if container_runtime.is_some() {
            let unit = crate::container::unit_name(session_id).map_err(TeardownError::Sweep)?;
            if self.seams.scopes.available().await {
                self.seams
                    .scopes
                    .exists(&unit)
                    .await
                    .map_err(TeardownError::TabScopeEnumeration)?;
            }
            units.extend_derived([unit]);
        }
        units.normalize();
        Ok((units, container_runtime))
    }

    /// [`Self::finish_teardown`]'s steps, in order.
    async fn finish_teardown_steps(
        &self,
        entry: &SessionEntry,
        session_id: &str,
        directory_admission: tokio::sync::OwnedMutexGuard<()>,
        prepared: PreparedTeardown<'_>,
        disposition: CheckoutDisposition,
        podman_report: &mut Option<Reaped>,
    ) -> Result<farhelm_proto::SessionDeleteOutcome, TeardownError> {
        let PreparedTeardown {
            deleting,
            root_identity,
            hosts,
            host_roots,
            units,
            container_runtime,
            unguarded,
        } = prepared;
        let deleting = deleting.expect("a replacement preflight cannot authorize teardown");

        // All refusal-prone, read-only preflights have passed: the sweep's
        // roots, the session's terminal hosts, and scope enumeration. Now
        // cancel in-flight uploads, still before the process sweep and every
        // destructive step below. A refused preflight therefore leaves the
        // transfer and its staged bytes available to the session, while a
        // successful Delete still stops new chunks before teardown can remove
        // the attachment directory. The lifecycle claim keeps new transfers
        // from staging between this cancellation and teardown (see
        // `stage_upload`).
        //
        // `abort_session_uploads` waits for the async tasks, not abandoned
        // blocking operations. A late publication can still race the
        // directory teardown below; cancellation itself is not rollback.
        //
        // The reason goes to the client at once, while every step below can
        // still fail and keep the session, so it must not say that the
        // session was deleted (R-A24HN, R-1N89H).
        abort_session_uploads(self, session_id, "the session is being deleted").await;

        // An already-running old creator may still own or await its original
        // lock. Hold that permanent inode through revocation and confirmed
        // removal, so it cannot recreate the container after Delete returns.
        let container_guard = match container_runtime.as_ref() {
            Some(runtime) => Some(runtime.acquire().await.map_err(TeardownError::Sweep)?),
            None => None,
        };
        if let Some(container) = &container_guard {
            container.revoke().map_err(TeardownError::Sweep)?;
            container.remove().await.map_err(TeardownError::Sweep)?;
        }
        let target = SweepTarget::WholeSession(host_roots.tabs.iter().copied().collect());
        let roots = host_roots
            .agents
            .into_iter()
            .chain(host_roots.tabs)
            .map(|root| (root.pid, root.start));
        let reaped = super::sweep::reap_process_tree_on_start(
            &self.seams.scopes,
            units.with_main_launch(&entry.info.launch),
            root_identity.into_iter().chain(roots),
            session_id,
            &target,
            None,
            || {
                if let Some(direct) = &entry.direct {
                    direct.mark_user_ended();
                }
            },
        )
        .await;
        let (report, reaped) = take_reaped(reaped);
        *podman_report = report;
        let reaped = match self.seams.faults.delete_sweep_survivors() {
            Some(survivors) => reaped.and_then(|report| match OutOfReach::new(survivors()) {
                Some(survivors) => Err(survivors.into()),
                None => Ok(report),
            }),
            None => reaped,
        };
        // A process of another user that the sweep could not end, such as an
        // agent started through `sudo`, does not stop the Delete here: the
        // end of its terminal below normally ends it, and refusing first
        // would keep the session undeletable for as long as its agent runs.
        // It is looked at again after the hosts. Any other failure refuses
        // now, with the hosts still there for a retry to root its sweep at.
        let out_of_reach = match reaped {
            Ok(_) => None,
            Err(error) => {
                let survivors = error
                    .downcast::<OutOfReach>()
                    .map_err(TeardownError::Sweep)?;
                warn!(session = %session_id, %survivors,
                    "the Delete's sweep left another user's processes; ending the session's hosts \
                     before deciding");
                Some(survivors)
            }
        };

        // Now end the hosts themselves, which no sweep does: a host carries
        // no session marker and sits outside the launch's scope, and keeps
        // running (showing the final screen) after its program ends. After
        // the sweep, so that a program's tree is killed by the sweep rather
        // than left to whatever its hangup does; before the attachment
        // lock, since a wedged host can take seconds to end and nothing
        // that serializes every session's terminal I/O may wait on it. All
        // of them together get one budget (`delete_host_end`), counted from
        // here, since this still holds the lifecycle claim and the
        // supervisor-wide directory admission; settling their records
        // before the sweep had a budget of the same length of its own. One
        // that cannot be confirmed ended, by then or at all, keeps the row
        // for a retry, like a sweep that could not confirm its kill; its
        // launch record goes only with the row, below, so a retry still
        // finds it.
        let agent_host = entry.terminal.clone();
        let mut hosts = hosts;
        let agent_hosts = hosts.take_agent_hosts();
        hosts
            .end(self, agent_host)
            .await
            .map_err(TeardownError::HostShutdown)?;
        // A direct agent's runtime lets go of its host first (ending it
        // takes the host over through a new connection), then every agent
        // host the session's launch records name is ended: the runtime's
        // over that new connection, every other over the connection the
        // preflight checked it on, so none is a replacement bound at its
        // socket since. They get a budget of their own, as long as the
        // terminal hosts' (`delete_host_end`): a session has one or the
        // other kind of agent host, so in practice only one of the two
        // budgets is ever spent. A failure from here on starts the runtime
        // again (`finish_teardown`).
        if let Some(direct) = &entry.direct {
            direct.close();
        }
        agent_hosts
            .end(self, self.timeouts.delete_host_end, unguarded)
            .await
            .map_err(TeardownError::AgentShutdown)?;
        // Even if another user's process ended with the terminal, a
        // scope it blocked may hold processes the sweep couldn't see.
        // Keep the row and its launch records until both are settled.
        if let Some(survivors) = out_of_reach {
            survivors
                .confirm_gone(&self.seams.scopes)
                .await
                .map_err(TeardownError::Sweep)?;
        }

        // Everything from here to the row's removal is fast (joining the
        // session's output tasks, a few fail-closed removals, one sqlite
        // write) and runs under `attachments`; the slow removal of the deleted
        // session's files waits until after the guard is released. The
        // guarded part mirrors the Attach
        // handler's takeover for the same reason: a concurrent Attach
        // must not be able to install itself mid-teardown. This is
        // also the one path that acquires BOTH locks at once — `map
        // removal` below briefly takes `sessions` too, while still
        // holding `attachments` — which is the ordering rule this
        // establishes and the only one that needs to exist as long as
        // nothing else ever needs both: `attachments` first,
        // `sessions` second.
        let mut attachments = self.attachments.lock().await;
        // EVERY terminal of the session, not just the agent's: a
        // delete takes the whole session down, so every channel it
        // has attached is about to be streaming something that no
        // longer exists (PLAN_M4.md item 3's session-scoped
        // ownership, on the teardown side). Restart is the
        // deliberate contrast — see `detach_for_restart`.
        //
        // Stop the output tasks now, before they can race their own
        // natural "session terminal ended" Detached against whatever
        // truthful notice this function sends once the real outcome
        // below is known — but do not send that notice yet.
        //
        // ALL of them are signalled before ANY join is started, exactly as
        // the attach takeover does it. Starting joins in the same loop would
        // let a quick task finish while a later one was still streaming and
        // able to emit its own detach.
        let doomed: Vec<(AttachmentKey, ActiveAttach)> = attachments
            .extract_if(|key, _| key.session == session_id)
            .collect();
        for (_, old) in &doomed {
            old.request_forwarder_shutdown();
        }
        let mut notify_detach = Vec::with_capacity(doomed.len());
        for (key, old) in doomed {
            let ActiveAttach {
                channel,
                notify,
                forwarder,
                ..
            } = old;
            join_forwarder(&key, forwarder).await;
            notify_detach.push((channel, notify));
        }

        // Fail-closed and sequenced deliberately: artifacts before the
        // DB row (this is the last opportunity to remove a launch's
        // leftover files — see `remove_launch_artifacts_for_session`),
        // and the row only after the terminal and process tree are positively
        // gone (a crash here leaves a listed-but-dead session,
        // recoverable by the next delete or a manual cleanup, rather
        // than an unlisted-but-running agent, invisible and
        // unreapable — see lore/2026-07-27-m2-process-tree-stop.md's
        // final paragraph). One `Result`-returning block with `?`
        // rather than a hand-threaded `teardown_error` variable, now
        // that none of these steps need to happen outside the lock.
        // Where this session's attachments were parked, if it had
        // any: filled in by the block below and discarded only
        // once the row removal has committed (see the
        // quarantining step's own comment).
        let mut quarantined: Option<PathBuf> = None;
        // Podman's advisory failure rides the Delete reply because the
        // session's notification history goes with its row. The archive
        // decisions below add their own notices and checkout releases.
        let mut notices: Vec<String> = podman_report
            .as_ref()
            .and_then(Reaped::podman_notice)
            .into_iter()
            .collect();
        // Record the exact paths for copying in the order the notice names
        // them. An uncertain move can leave two possible locations. Podman
        // warnings and queued removals have no unmanaged folder to report.
        let mut notice_paths = Vec::new();
        let mut record_path = |path: String| {
            if !notice_paths.contains(&path) {
                notice_paths.push(path);
            }
        };
        let mut archived = false;
        let mut released: Vec<String> = Vec::new();
        // Archives a `Discard` Delete moved into the trash: the final
        // transaction journals their removal, and the rename and queueing
        // finish right after it, still under directory admission.
        let mut discard: Vec<String> = Vec::new();
        // Hold this from before the transaction that journals a discard
        // until the remover has the ID or its failure. Otherwise a listing
        // could mistake the handoff for a failed removal (R-M2PHD).
        let mut retirement = None;
        // Only a confirmed archive/missing decision authorizes trust cleanup;
        // releasing an unarchived checkout must retain its vendor entry.
        let mut trust_cleanup = std::collections::HashMap::new();
        let teardown: Result<crate::store::DeleteSettlement, String> = async {
            // EVERY generation's launch files, not just the current
            // one: they are named per launch now
            // (`launch::spec_path_for_launch`), and a session that
            // was restarted can have one set per launch it ever had.
            // Delete is the last moment anything comes back for
            // them, and a spec holds the agent's full command line
            // — credentials included. Keep the row when the owner cannot
            // confirm cleanup (`remove_launch_artifacts_for_session`),
            // including the failure to LIST them: an unreadable directory is not evidence
            // there was nothing in it.
            remove_launch_artifacts_for_session(&self.state_dir, session_id).await?;
            // R-A24HN: "attachment files are removed when their
            // session is deleted". DETACHED here (an atomic
            // rename into the reserved quarantine directory) and
            // actually removed after the row is gone, which is
            // what makes the crash window safe in the right
            // direction: this step still fails the delete closed
            // — with the row retained for a retry — while a crash
            // between it and the commit leaves a parked directory
            // the next startup moves back to the surviving session.
            //
            // Nothing recreates the directory afterwards: every
            // in-flight transfer was cancelled and joined above,
            // and a new one cannot start while the caller holds
            // the session's lifecycle claim.
            quarantined =
                crate::attachments::quarantine_session_dir(&self.state_dir, session_id).await?;
            // Design E's archival decision, made HERE — after the process
            // sweep and terminal removal have PROVEN complete, before the
            // final transaction — and under the directory admission the
            // caller passed in (see this method's doc for why the guard is
            // a parameter and never acquired here). Each membership of the
            // dying session is decided per row; the final transaction in
            // `delete_session_archiving_memberships` commits the outcomes
            // atomically with the row deletion.
            for row in self
                .store
                .member_working_copies_all(session_id)
                .await
                .map_err(|e| format!("enumerating the deleted session's checkout memberships: {e:#}"))?
            {
                match row.allocation_state {
                    crate::working_copies::AllocationState::Planned => {
                        // The ambiguous unresolved plan (Design C's crash
                        // window): an explicit Delete retires the record
                        // without moving the unknown directory — no
                        // rename, no adoption. The user is told, not just
                        // the log (R-74JV4: Delete
                        // names the preserved path), and a path that could
                        // not be checked is reported as such rather than
                        // read as absent.
                        let path = PathBuf::from(&row.canonical_root).join(&row.original_basename);
                        let notice = match tokio::fs::symlink_metadata(&path).await {
                            Ok(_) => Some(format!(
                                "The managed checkout at {} was never fully set up, so Farhelm cannot \
                                 tell whether the folder there is its own; it was left untouched \
                                 for you to inspect.",
                                path.display()
                            )),
                            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                            Err(e) => Some(format!(
                                "The managed checkout at {} was never fully set up, and that path could \
                                 not be checked ({e}); if a folder is there, Farhelm left it \
                                 untouched for you to inspect.",
                                path.display()
                            )),
                        };
                        if let Some(notice) = notice {
                            warn!(
                                session = %session_id, path = %path.display(),
                                "delete retired an unresolved checkout plan; the directory at \
                                 the recorded path has no established ownership and is left untouched"
                            );
                            notices.push(notice);
                            record_path(path.display().to_string());
                        }
                    }
                    crate::working_copies::AllocationState::Allocated
                    | crate::working_copies::AllocationState::ArchivePending => {
                        if self
                            .store
                            .working_copy_member_count(&row.id)
                            .await
                            .map_err(|e| format!("counting the checkout's members: {e:#}"))?
                            > 1
                        {
                            // Other retained member rows remain: the
                            // checkout stays exactly where it is.
                            continue;
                        }
                        // Last reference: this delete's row removal would
                        // orphan the checkout, so the archive decision
                        // below governs. Reading the registry is a store
                        // failure and still fails the delete; everything
                        // the archive attempt itself can hit does not.
                        let registry = self.store.working_copy_rows().await.map_err(|e| {
                            format!("reading the registry for the reference check: {e:#}")
                        })?;
                        // Archiving never blocks Delete (R-0H21T, confirmed
                        // 2026-09-28). When the checkout cannot be archived safely, for any reason,
                        // the session is still deleted: the checkout is released from Farhelm's
                        // management, its folder stays where it is, and the reply carries a notice
                        // naming it. Before this, each of these failures kept the session, and
                        // several could never clear (a removed or remounted root, a filesystem
                        // without no-replace rename, a path too long to archive).
                        if disposition == CheckoutDisposition::Abandon {
                            // The environment holding this checkout is about
                            // to be destroyed with everything in it, so a
                            // move into its trash would be wasted work and
                            // one more way for the sealed Delete to fail.
                            // Released quietly: there is no folder left for a
                            // notice to send the user to.
                            released.push(row.id.clone());
                            continue;
                        }
                        match self.archive_last_reference(&row, &registry, session_id).await {
                            Ok(moved) => {
                                if disposition == CheckoutDisposition::Discard {
                                    // Into the trash only to be removed from
                                    // it at once (the caller asks the trash
                                    // remover), never offered back to the user.
                                    if moved {
                                        discard.push(row.id.clone());
                                    }
                                } else {
                                    archived |= moved;
                                }
                                trust_cleanup.insert(row.id.clone(), row.canonical_path.clone());
                            }
                            Err(skipped) => {
                                let path = row.canonical_path.clone().unwrap_or_else(|| {
                                    PathBuf::from(&row.canonical_root)
                                        .join(&row.original_basename)
                                        .display()
                                        .to_string()
                                });
                                warn!(session = %session_id, path = %path, reason = %skipped.reason,
                                    destination = ?skipped.may_have_moved,
                                    "the deleted session's checkout could not be archived and is no longer managed");
                                notices.push(skipped.notice(&path, &row.canonical_root, disposition));
                                record_path(path);
                                if let Some(Some(destination)) = skipped.may_have_moved {
                                    record_path(destination);
                                }
                                released.push(row.id.clone());
                            }
                        }
                    }
                    crate::working_copies::AllocationState::Retired => {}
                }
            }
            // Removes this session's create reservations in the same
            // transaction as its row, so that a retry with one of those
            // intent keys creates a fresh session instead of answering
            // with a dead id (R-GYT7W).
            if !discard.is_empty() {
                retirement = Some(self.trash_remover.retiring());
            }
            self.store
                .delete_session_archiving_memberships(session_id, &released, &discard)
                .await
                .map_err(|e| format!("{e:#}"))
        }
        .await;

        let retired_checkouts = match teardown {
            Ok(crate::store::DeleteSettlement {
                retired,
                late_released,
            }) => {
                for late in late_released {
                    // A directory that reappeared before retirement was
                    // released, not archived. Preserve its trust as well.
                    trust_cleanup.retain(|_, path| path.as_deref() != Some(late.path.as_str()));
                    warn!(
                        session = %session_id, path = %late.path, reason = %late.reason,
                        "the deleted session's missing checkout could not be re-proved missing; \
                         it is no longer managed"
                    );
                    notices.push(disposition.late_release_notice(&late.path));
                    record_path(late.path);
                }
                if !discard.is_empty() {
                    // The session is gone. The journal keeps the work for
                    // startup, but only this attempt knows why it failed.
                    // Keep the IDs so we can publish the reason even if the
                    // worker fails before it returns individual outcomes.
                    let ids = discard.clone();
                    if let Some(gate) = self.seams.faults.delete_discard_gate() {
                        gate().await;
                    }
                    let db = self.store.conn.clone();
                    let resumed = tokio::task::spawn_blocking(move || {
                        let live = crate::store::session_directory_entries(&db.lock())?;
                        anyhow::Ok(crate::checkout_trash::resume_journaled(&db, &ids, &live))
                    })
                    .await
                    .map_err(anyhow::Error::from)
                    .and_then(|result| result);
                    let record_failure = |id: &str, error: &anyhow::Error| {
                        self.trash_remover.failed(id, error);
                        warn!(session = %session_id, working_copy = %id, error = %format!("{error:#}"),
                            "could not move discarded checkout aside for background removal");
                    };
                    match resumed {
                        Ok((queued, failed)) => {
                            // An ended remover reports its own failure through
                            // annotate. Only the failed moves need a reason here.
                            if let Err(error) = self.trash_remover.enqueue(queued) {
                                notices.push(format!(
                                    "The session's checkout is marked for removal. Farhelm will try \
                                     again when this host's Farhelm supervisor next starts. Reason: {error:#}"
                                ));
                            }
                            for (id, error) in failed {
                                record_failure(&id, &error);
                                let reason = super::trash_remover::Remover::failure_reason(&error);
                                notices.push(format!(
                                    "The session's checkout is marked for removal but could not be \
                                     moved out of the way yet. Farhelm will try again when this \
                                     host's Farhelm supervisor next starts. Reason: {reason}"
                                ));
                            }
                        }
                        Err(error) => {
                            for id in &discard {
                                record_failure(id, &error);
                            }
                            let reason = super::trash_remover::Remover::failure_reason(&error);
                            notices.push(format!(
                                "The session's checkout is marked for removal. Farhelm will try \
                                 again when this host's Farhelm supervisor next starts. Reason: {reason}"
                            ));
                        }
                    }
                }
                // Before directory admission can go to the cleanup worker
                // below: admission is what makes this the marker's one owner.
                drop(retirement);
                retired
            }
            Err(err_msg) => {
                // A returned failure is different from a process crash in
                // the quarantine window: the session row is still live, so
                // its attachments must be put back where readers can reach
                // them. The lifecycle claim and completed upload joins make
                // this rename safe. Keep the original fail-closed error;
                // restoration is best effort and a failure must be loud
                // without hiding the operation that refused the delete.
                if let Some(parked) = quarantined.take()
                    && let Err(restore_error) = crate::attachments::restore_quarantined(
                        &self.state_dir,
                        session_id,
                        &parked,
                    )
                    .await
                {
                    error!(
                        session = %session_id,
                        parked = %parked.display(),
                        error = %restore_error,
                        "failed to restore a retained session's quarantined attachments"
                    );
                }
                for (channel, notify) in &notify_detach {
                    notify_detached(
                        notify,
                        *channel,
                        format!("detached during a failed delete: {err_msg}"),
                        farhelm_proto::DetachCode::Other,
                    );
                }
                drop(attachments);
                return Err(TeardownError::FailClosed(err_msg));
            }
        };
        self.sessions.lock().await.remove(session_id);
        // The one removal point every delete reaches, on the task that owns
        // the delete; the handler's waiter can be abandoned before this.
        self.hint_sessions_changed();
        for (channel, notify) in &notify_detach {
            notify_detached(
                notify,
                *channel,
                "session deleted".to_string(),
                farhelm_proto::DetachCode::Other,
            );
        }
        drop(attachments);
        // Every viewer has its notice and the row is gone: a waiting natural
        // verdict can only find its attachment gone, so it need not wait out
        // the unbounded file removal below.
        drop(deleting);

        // Everything below removes on-disk state that now belongs to nothing,
        // and runs AFTER `attachments` is released. It is unbounded (a
        // session's uploaded files can be large and many), and that guard
        // serializes attach, input, resize and output flow control for every
        // session on the host, which must never wait on a Delete (R-R9RPJ).
        // Nothing here can race an
        // `Attach`: the row and the map entry are already gone.
        if let Some(gate) = self.seams.faults.deleted_session_cleanup_gate() {
            gate().await;
        }
        // Every former member's process teardown has now completed, and the
        // final membership is durably gone. Unlinking a preparation lock any
        // earlier could split a live shim's flock across two different inodes.
        // Vendor lock contention must not delay this Delete's reply. Retain
        // directory admission in the worker until cleanup settles: allocation
        // must not reuse a freed path while its old remover can still erase a
        // new checkout's trust key. Other lifecycle work may wait; terminal I/O
        // and listings use neither this guard nor the worker's vendor lock.
        let mut deferred = Vec::new();
        for checkout_id in retired_checkouts {
            if trust_cleanup.contains_key(&checkout_id) {
                let path = crate::launch::preparation_state_path(&self.state_dir, &checkout_id);
                match crate::launch::read_preparation_state(&path, &checkout_id) {
                    Ok(Some(record)) if record.has_trust_to_remove() => {
                        deferred.push(checkout_id);
                        continue;
                    }
                    Err(error) => {
                        warn!(working_copy = %checkout_id, error = %error,
                            "retired checkout preparation is unreadable; cleanup evidence retained");
                        continue;
                    }
                    _ => {}
                }
            }
            // Legacy and opt-out checkouts keep their ordinary synchronous
            // metadata cleanup; only a real vendor edit needs a worker.
            cleanup_retired_preparation(&self.state_dir, &checkout_id).await;
        }
        if !deferred.is_empty() {
            let state_dir = self.state_dir.clone();
            let ownership = self.ownership.clone();
            tokio::task::spawn_blocking(move || {
                let _admission = directory_admission;
                // These guards belong to the actual filesystem worker, not
                // an async waiter that cancellation can drop before it ends.
                let _ownership = ownership;
                for checkout_id in deferred {
                    if let Err(error) = crate::launch::remove_preparation_trust_sync(
                        &state_dir,
                        &checkout_id,
                        std::time::Duration::from_secs(12),
                    ) {
                        warn!(working_copy = %checkout_id, error = %error,
                            "checkout retired but agent trust cleanup failed; preparation evidence retained");
                    } else {
                        cleanup_retired_preparation_sync(&state_dir, &checkout_id);
                    }
                }
            });
        }
        // The row is gone, so the quarantined attachments now
        // belong to nothing and can be removed for real. Failure
        // here is logged rather than reported: there is no row
        // left to retain for a retry, the caller's delete
        // genuinely succeeded, and the next startup reconciles
        // whatever is left.
        if let Some(parked) = quarantined {
            crate::attachments::discard_quarantined(&parked).await;
        }
        // The session's hook trace goes the same way, and in the same
        // best-effort spirit: it is a per-session diagnostic file
        // (`hook_log_path`), it names a session that no longer exists, and
        // nothing about a delete should fail over it. Deliberately NOT
        // fail-closed like the launch specs above — those can hold the
        // user's secrets, whereas this file
        // holds timestamps, conversation ids, and error kinds this
        // supervisor already logs itself. Most sessions have no such file
        // at all (nothing writes one unless the launch was hooked), so a
        // missing path is the ordinary case rather than a surprise.
        let hook_log = crate::service::core::hook_log_path(&self.state_dir, session_id);
        if let Err(e) = tokio::fs::remove_file(&hook_log).await
            && e.kind() != std::io::ErrorKind::NotFound
        {
            warn!(
                session = %session_id, path = %hook_log.display(), error = %e,
                "could not remove a deleted session's conversation-hook trace"
            );
        }
        // Reports its hooks dropped and no pass applied yet go too, in the
        // same best-effort spirit: they describe a session that no longer
        // exists. A hook racing this delete can recreate the directory; the
        // next reconciliation pass removes it once it finds no session row.
        if let Some(reports) = crate::hook_report::session_dir(&self.state_dir, session_id)
            && let Err(e) = tokio::fs::remove_dir_all(&reports).await
            && e.kind() != std::io::ErrorKind::NotFound
        {
            warn!(
                session = %session_id, path = %reports.display(), error = %e,
                "could not remove a deleted session's waiting conversation reports"
            );
        }

        Ok(farhelm_proto::SessionDeleteOutcome {
            notice: (!notices.is_empty()).then(|| notices.join(" ")),
            notice_paths,
            archived,
            notice_id: None,
            environment_remaining: None,
        })
    }

    /// Archive the checkout whose last reference this Delete removes, or say
    /// why it could not be archived safely.
    ///
    /// `Err` carries what the user is told, not a failure of the Delete: the
    /// caller releases the checkout and completes the Delete with a notice
    /// (R-0H21T: archiving never blocks deleting its
    /// session). Every safety check that used to fail the Delete still
    /// decides whether the folder is MOVED: the move happens only when the
    /// root and the checkout still match what was recorded and no other
    /// registry row overlaps it; anything else leaves the folder alone.
    async fn archive_last_reference(
        &self,
        row: &crate::working_copies::WorkingCopyRow,
        registry: &[crate::working_copies::WorkingCopyRow],
        session_id: &str,
    ) -> Result<bool, ArchiveSkipped> {
        // The corrupt-evidence check (Design E): overlapping managed paths
        // can only exist against the admission rule, and moving either
        // would act on inconsistent ownership evidence.
        let overlapping = registry
            .iter()
            .filter(|other| {
                other.id != row.id
                    && other.allocation_state != crate::working_copies::AllocationState::Retired
                    && other.canonical_path.as_deref().is_some_and(|other_path| {
                        crate::working_copies::path_overlaps(&row.canonical_path, other_path)
                    })
            })
            .count();
        use crate::working_copies::{IdentityStatus, WorkingCopyError};
        use FolderEvidence::*;
        if overlapping > 0 {
            let mut skipped =
                ArchiveSkipped::untouched(Overlap, "another session's checkout overlaps that path");
            if row.allocation_state == crate::working_copies::AllocationState::ArchivePending {
                skipped.may_have_moved = Some(self.current_archive_destination(row).await);
            }
            return Err(skipped);
        }
        // A pending row first completes its crash recovery; a live row is
        // archived.
        if row.allocation_state == crate::working_copies::AllocationState::ArchivePending {
            let reconciled = self
                .store
                .reconcile_working_copy_archive(
                    &row.id,
                    self.seams.faults.archive_parent_sync().cloned(),
                )
                .await;
            let reconciled = match reconciled {
                Ok(outcome) => outcome,
                Err(e) => {
                    warn!(error = %format!("{e:#}"), "checkout recovery failed");
                    let mut skipped = ArchiveSkipped::move_error(
                        &e,
                        true,
                        Some(self.current_archive_destination(row).await),
                    );
                    // A missing destination alone says nothing about the disk.
                    if skipped.evidence == Unverified
                        && matches!(crate::working_copies::verified_root(row), Err(WorkingCopyError::Io(ref cause)) if cause.kind() == std::io::ErrorKind::NotFound)
                    {
                        skipped.evidence = MissingRoot;
                    }
                    return Err(skipped);
                }
            };
            let moved = !matches!(
                reconciled,
                crate::working_copies::ReconcileOutcome::SourceMissing
            );
            match reconciled {
                crate::working_copies::ReconcileOutcome::Moved { destination } => {
                    warn!(session = %session_id, destination = %destination,
                        "the interrupted archive of a deleted session's checkout completed on retry");
                }
                crate::working_copies::ReconcileOutcome::MetadataComplete => {}
                crate::working_copies::ReconcileOutcome::SourceMissing => {
                    warn!(session = %session_id,
                        "a pending archive's source was already gone; deleting the record only");
                }
            }
            return Ok(moved);
        }
        // Missing-source cleanup needs the same root proof as a rename: a
        // replacement empty root can otherwise hide a still-owned checkout
        // elsewhere.
        crate::working_copies::verified_root(row).map_err(|e| {
            let missing = std::io::ErrorKind::NotFound;
            let evidence = if matches!(&e, WorkingCopyError::Io(cause) if cause.kind() == missing) {
                MissingRoot
            } else if row.canonical_path.as_ref().is_some_and(|path| {
                std::fs::symlink_metadata(path).is_err_and(|cause| cause.kind() == missing)
            }) {
                MissingPath
            } else {
                Unverified
            };
            ArchiveSkipped::untouched(evidence, checkout_reason(&e))
        })?;
        match crate::working_copies::verify_identity(row) {
            Ok(crate::working_copies::IdentityStatus::Missing) => {
                // Missing source: a visible cleanup diagnostic, and metadata
                // deletion is permitted without moving anything.
                warn!(session = %session_id,
                    path = %row.canonical_path.as_deref().unwrap_or(""),
                    "the managed checkout's recorded directory is gone; deleting its ownership \
                     record without any move");
                Ok(false)
            }
            Ok(crate::working_copies::IdentityStatus::Matches) => {
                match self
                    .store
                    .archive_move_working_copy(
                        &row.id,
                        self.seams.faults.archive_parent_sync().cloned(),
                    )
                    .await
                {
                    Ok(crate::working_copies::ArchiveOutcome::Archived { destination }) => {
                        warn!(session = %session_id, destination = %destination,
                            "the last reference to this checkout is being deleted; the directory \
                             moved to the archive");
                        Ok(true)
                    }
                    Ok(crate::working_copies::ArchiveOutcome::SourceMissing) => {
                        warn!(session = %session_id,
                            "the checkout vanished between the identity check and the archive \
                             move; deleting only the record");
                        Ok(false)
                    }
                    Err(e) => {
                        warn!(error = %format!("{e:#}"), "checkout move failed");
                        // A durability failure can follow a successful rename.
                        // An unreadable journal leaves both locations possible.
                        let journal = match self.current_checkout_row(&row.id).await {
                            Some(current)
                                if current.allocation_state
                                    != crate::working_copies::AllocationState::ArchivePending =>
                            {
                                None
                            }
                            current => Some(
                                current
                                    .and_then(|current| current.archive_destination)
                                    .map(|name| journaled_destination_path(row, &name)),
                            ),
                        };
                        Err(ArchiveSkipped::move_error(&e, false, journal))
                    }
                }
            }
            Ok(IdentityStatus::DifferentObject) => Err(ArchiveSkipped::untouched(
                Unverified,
                "the folder there is not the one Farhelm recorded",
            )),
            Ok(IdentityStatus::DeviceChangedUnconfirmed) => Err(ArchiveSkipped::untouched(
                Unverified,
                "the device number changed, possibly after a remount, and there is no creation time to confirm it is the same folder",
            )),
            Ok(IdentityStatus::NoCapturedIdentity) => Err(ArchiveSkipped::untouched(
                Unverified,
                "Farhelm has no information to confirm it is the folder it created",
            )),
            Err(e) => Err(ArchiveSkipped::untouched(Unverified, checkout_reason(&e))),
        }
    }

    /// The archive destination currently journaled for `row`, as a full
    /// path, read fresh from the registry.
    ///
    /// Fresh because a move or a crash recovery journals its destination
    /// before renaming, and may re-journal a new name (a collision, or a
    /// foreign directory at the old name) before it fails, so the snapshot
    /// the caller holds can name a folder that is not ours. `None` when
    /// nothing is journaled or the read fails; the notice then says the
    /// destination is unknown rather than guessing.
    async fn current_archive_destination(
        &self,
        row: &crate::working_copies::WorkingCopyRow,
    ) -> Option<String> {
        let name = self
            .current_checkout_row(&row.id)
            .await?
            .archive_destination?;
        Some(journaled_destination_path(row, &name))
    }

    /// The registry's row for checkout `id` as it stands now, or `None` when
    /// it cannot be read or is not there. An archive attempt changes the row
    /// under the caller's snapshot, so what it left is only told from here.
    async fn current_checkout_row(
        &self,
        id: &str,
    ) -> Option<crate::working_copies::WorkingCopyRow> {
        let rows = self.store.working_copy_rows().await.ok()?;
        rows.into_iter().find(|current| current.id == id)
    }

    /// End every attachment this supervisor holds, because the process is
    /// about to exit; give up after `budget`.
    ///
    /// First a stop boundary is established while holding `attachments`:
    /// from then on no attachment installs ([`Supervisor::is_stopping`]), so
    /// an attach racing the stop is refused rather than left streaming.
    /// Connection tasks keep running; they simply cannot attach any more.
    /// Then every attachment is drained under that same lock hold, every
    /// output task is signalled before any is joined (so none can race the
    /// others), and each is joined. No detach notices are sent: the peers are
    /// about to lose the connection anyway.
    ///
    /// ONE budget covers all of it, including waiting for `attachments`
    /// itself, which an in-flight attach holds across its setup. Returns
    /// whether everything settled inside it.
    pub(crate) async fn shutdown_output_clients(&self, budget: std::time::Duration) -> bool {
        tokio::time::timeout(budget, async {
            let doomed: Vec<(AttachmentKey, ActiveAttach)> = {
                let mut attachments = self.attachments.lock().await;
                self.attachments_closed
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                attachments.drain().collect()
            };
            for (_, old) in &doomed {
                old.request_forwarder_shutdown();
            }
            for (key, old) in doomed {
                join_forwarder(&key, old.forwarder).await;
            }
        })
        .await
        .is_ok()
    }
}

/// Remove private preparation evidence only after final retirement and process
/// teardown. Cleanup failure cannot undo committed Delete or authorize another
/// checkout move: leave the failed artifact and report its path for inspection.
async fn cleanup_retired_preparation(state_dir: &std::path::Path, checkout_id: &str) {
    let state_dir = state_dir.to_owned();
    let checkout_id = checkout_id.to_owned();
    if let Err(error) = tokio::task::spawn_blocking(move || {
        cleanup_retired_preparation_sync(&state_dir, &checkout_id)
    })
    .await
    {
        warn!(error = %error, "checkout preparation cleanup worker panicked");
    }
}

/// The blocking retirement worker uses the same metadata cleanup as the
/// ordinary async path, while keeping its admission guard in one closure.
fn cleanup_retired_preparation_sync(state_dir: &std::path::Path, checkout_id: &str) {
    // Registry IDs originate as UUIDs. Corrupt persisted text must not turn
    // this metadata cleanup into an unlink outside the preparation directory.
    if uuid::Uuid::parse_str(checkout_id).is_err() {
        warn!(working_copy = %checkout_id, "invalid retired checkout id; preparation files left untouched");
        return;
    }
    let state_path = crate::launch::preparation_state_path(state_dir, checkout_id);
    // Keep the state evidence if removing its lock fails. No surviving member
    // can prepare this checkout, so successful unlink needs no replacement lock.
    for path in [
        crate::launch::preparation_lock_path(&state_path),
        state_path,
    ] {
        if let Err(error) = std::fs::remove_file(&path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            warn!(working_copy = %checkout_id, path = %path.display(), error = %error,
                "checkout retirement committed but preparation cleanup failed; remaining files retained");
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use tokio::sync::oneshot;

    use super::super::core::tests::{StateDir, dummy_exe, entry_with, host_seams, test_admission};
    use super::super::core::{CreateInputs, SupervisorSeams, SupervisorTimeouts};
    use super::*;
    use crate::direct_agent::runtime::tests::{
        agent_host_answers, agent_host_ended, tagged_agent_host,
    };
    use crate::store::{LastOutcome, StoredSession};
    use farhelm_proto::SessionLaunch;

    /// Seed a terminal-less, scoped session so teardown tests can isolate the
    /// cgroup verdict from terminal discovery.
    async fn scoped_session(
        scopes: crate::scope::ScopeManager,
        id: &str,
    ) -> (StateDir, Arc<Supervisor>, Arc<SessionEntry>) {
        scoped_session_with(
            SupervisorSeams {
                scopes: Arc::new(scopes),
                ..SupervisorSeams::default()
            },
            id,
        )
        .await
    }

    /// [`scoped_session`] with every seam chosen by the caller, for tests
    /// that also install a fault hook. `seams.scopes` must be set: the
    /// seeded entry names a launch scope.
    async fn scoped_session_with(
        seams: SupervisorSeams,
        id: &str,
    ) -> (StateDir, Arc<Supervisor>, Arc<SessionEntry>) {
        scoped_session_with_timeouts(seams, SupervisorTimeouts::default(), id).await
    }

    /// [`scoped_session_with`] with the supervisor's timeouts chosen too, for
    /// a test that has to reach a budget's expiry.
    async fn scoped_session_with_timeouts(
        seams: SupervisorSeams,
        timeouts: SupervisorTimeouts,
        id: &str,
    ) -> (StateDir, Arc<Supervisor>, Arc<SessionEntry>) {
        session_recording_scope(seams, timeouts, id, true).await
    }

    /// [`scoped_session`] for a session whose launch recorded no scope: one an
    /// earlier release started while the user manager was unreachable.
    async fn unscoped_session(
        scopes: crate::scope::ScopeManager,
        id: &str,
    ) -> (StateDir, Arc<Supervisor>, Arc<SessionEntry>) {
        let seams = SupervisorSeams {
            scopes: Arc::new(scopes),
            ..SupervisorSeams::default()
        };
        session_recording_scope(seams, SupervisorTimeouts::default(), id, false).await
    }

    /// The row and entry behind the fixtures above. `scoped` says whether the
    /// launch recorded a scope.
    async fn session_recording_scope(
        seams: SupervisorSeams,
        timeouts: SupervisorTimeouts,
        id: &str,
        scoped: bool,
    ) -> (StateDir, Arc<Supervisor>, Arc<SessionEntry>) {
        let state = StateDir::new();
        let unit = scoped
            .then(|| crate::scope::unit_name(id, 0).expect("a UUID id must name a scope unit"));
        let sup = Supervisor::new_with_seams(state.path(), dummy_exe(), timeouts, seams)
            .await
            .expect("supervisor");
        sup.store
            .insert_session(
                StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.to_string(),
                    title: id.to_string(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    generation: 0,
                    launch_scoped: scoped,
                },
                None,
            )
            .await
            .expect("seed the session row");
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = id.to_string();
        entry.scope = unit;
        let entry = Arc::new(entry);
        sup.sessions
            .lock()
            .await
            .insert(id.to_string(), Arc::clone(&entry));
        (state, sup, entry)
    }

    /// Damage can hide an unscoped tab even when every known program
    /// has a scope. Force keeps the portable sweep in that case, and
    /// neither offers nor accepts an override for a failed manager check.
    #[farhelm_testtrace::test]
    async fn force_delete_requires_the_marker_sweep_and_a_working_manager() {
        use super::super::handlers::prepare_session_delete;
        use crate::scope::{FakeProbe, ScopeManager};
        use farhelm_proto::{DeleteGuard, ErrorKind};

        for (mode, broken) in [
            (DeleteMode::Ordinary, true),
            (DeleteMode::Force, true),
            (DeleteMode::Force, false),
        ] {
            let id = uuid::Uuid::new_v4().to_string();
            let scopes = if broken {
                ScopeManager::fake_probing(vec![FakeProbe::Absent], recorded_ops().1)
            } else {
                working_scopes()
            };
            let (state, sup, original) = scoped_session(scopes, &id).await;
            // An absent terminal would already require a marker sweep.
            // This handle stands in for an adopted runtime. Only inspect
            // preflight, never pass this process to the actual teardown.
            let host = crate::hosts::HostTerminal::gone_for_test(
                crate::hosts::HostProcess::current(std::process::id()).expect("this process"),
            );
            let mut entry = entry_with(Some(host), LastOutcome::Running);
            entry.info.id = id.clone();
            entry.scope = original.scope.clone();
            let entry = Arc::new(entry);
            sup.sessions
                .lock()
                .await
                .insert(id.clone(), Arc::clone(&entry));
            assert!(!sup.delete_scope_selection(&entry, &id).needs_sweep());

            let launch = state.path().join("launch");
            std::fs::create_dir_all(&launch).unwrap();
            let path = launch.join(format!("{id}.tab-{}.host", uuid::Uuid::new_v4()));
            std::fs::write(&path, "broken").unwrap();
            assert_eq!(sup.delete_records(&id).await.unwrap().damaged, [path]);
            let _admission = test_admission(&sup).await;
            let _claim = sup.lifecycle_locks.claim(&id).await;
            let result =
                prepare_session_delete(&sup, &entry, &id, DeleteGuard::Unconditional, mode).await;
            if broken {
                let error = result.err().expect("an unusable manager must still refuse");
                assert_eq!(error.kind, ErrorKind::Conflict);
                assert!(error.message.contains("systemctl --user status"), "{error}");
                assert_session_kept(&sup, &id).await;
            } else {
                let prepared = result.expect("force can skip the damaged tab record");
                assert!(prepared.units.needs_sweep());
                assert!(prepared.unguarded);

                // Give the sweep no process roots. Only the session
                // marker can find this child outside the known scope.
                let child = MarkedChild::spawn(&id, &[]);
                crate::service::sweep::reap_process_tree(
                    &sup.seams.scopes,
                    prepared.units.with_main_launch(&entry.info.launch),
                    [],
                    &id,
                    &SweepTarget::WholeSession(Default::default()),
                )
                .await
                .expect("sweep the session");
                assert!(
                    child.ended(),
                    "the marker sweep missed a job outside the known scope"
                );
            }
        }
    }

    /// The successful retry manager retires its recorded unit once SIGTERM
    /// has been sent, the way a collected scope of an agent that exits
    /// politely does.
    fn working_scopes() -> crate::scope::ScopeManager {
        crate::scope::ScopeManager::fake_vanishing_after_signal("SIGTERM", Arc::new(|_| {}))
    }

    /// A running child that carries a session's markers and belongs to no
    /// scope, so only the process sweep can end it. Killed on drop, so a
    /// failed test leaves nothing behind. Its environment is readable on
    /// modern macOS, unlike `/bin/sleep`'s.
    struct MarkedChild(std::process::Child);

    impl MarkedChild {
        /// Start it with the session's marker and `more` variables, and check
        /// that the marker can be read, without which no sweep could find it.
        fn spawn(session_id: &str, more: &[(&str, &str)]) -> MarkedChild {
            let mut markers = vec![(crate::launch::SESSION_ID_ENV_VAR, session_id)];
            markers.extend_from_slice(more);
            let child = MarkedChild(crate::procs::sleeper::spawn(&markers));
            assert!(
                !child.ended(),
                "fixture premise: the marked child is running"
            );
            let environment =
                crate::procs::read_environ(child.0.id()).expect("fixture markers readable");
            assert!(environment.split(|byte| *byte == 0).any(|field| {
                field == format!("{}={session_id}", crate::launch::SESSION_ID_ENV_VAR).as_bytes()
            }));
            child
        }

        /// Whether the process has exited, reaped or not.
        fn ended(&self) -> bool {
            matches!(
                crate::procs::read_process(self.0.id()),
                Ok(None | Some((_, _, crate::procs::ProcessState::Zombie)))
            )
        }
    }

    impl Drop for MarkedChild {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// Model the lost inventory independently of containment: the recorded
    /// agent scope confirms successfully, while a live tab-marked child has
    /// never belonged to it. Only Delete's portable marker fallback can end
    /// this child.
    async fn assert_incomplete_discovery_reaps_unscoped_tab() {
        let id = uuid::Uuid::new_v4().to_string();
        let (_state, sup, original) = scoped_session(working_scopes(), &id).await;
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = id.clone();
        entry.scope = original.scope.clone();
        let entry = Arc::new(entry);
        sup.sessions
            .lock()
            .await
            .insert(id.clone(), Arc::clone(&entry));
        assert!(
            entry.terminal.is_none() && sup.session_tabs_including_dead(&entry).is_empty(),
            "fixture has no historical tab inventory"
        );
        let tab_id = uuid::Uuid::new_v4().to_string();
        let child = MarkedChild::spawn(&id, &[(crate::launch::TAB_ID_ENV_VAR, &tab_id)]);
        assert!(
            sup.teardown_session(&entry, &id, test_admission(&sup).await)
                .await
                .is_ok(),
            "incomplete discovery keeps marker cleanup"
        );
        assert!(
            child.ended(),
            "successful Delete must reap the job even though the confirmed agent scope never contained it"
        );
    }

    /// A missing agent terminal cannot prove former tabs were scoped, even
    /// when its durable launch scope is known and confirms collected.
    #[farhelm_testtrace::test]
    async fn delete_without_a_terminal_sweeps_former_unscoped_tab_jobs() {
        assert_incomplete_discovery_reaps_unscoped_tab().await;
    }

    /// Delete removes the deleted session's files (uploaded attachments,
    /// preparation state, hook trace, reports its hooks dropped) only after
    /// releasing the supervisor-wide `attachments` guard.
    ///
    /// Why it matters: that guard serializes attach, input, resize and output
    /// flow control for every session on the host, and the file removal is
    /// unbounded, so doing it under the guard froze every other session's
    /// terminal for as long as a large deletion took (R-R9RPJ). Specified:
    /// when Delete reaches its file cleanup the guard is already free, and
    /// the Delete then completes.
    #[farhelm_testtrace::test]
    async fn delete_releases_the_attachments_guard_before_removing_files() {
        let id = uuid::Uuid::new_v4().to_string();
        let (reached_tx, reached_rx) = oneshot::channel::<()>();
        let (release_tx, release_rx) = oneshot::channel::<()>();
        let reached = Arc::new(std::sync::Mutex::new(Some(reached_tx)));
        let release = Arc::new(tokio::sync::Mutex::new(Some(release_rx)));
        let gate: super::super::core::DeletedSessionCleanupGate = Arc::new(move || {
            let reached = Arc::clone(&reached);
            let release = Arc::clone(&release);
            Box::pin(async move {
                if let Some(tx) = reached.lock().expect("gate mutex").take() {
                    let _ = tx.send(());
                }
                if let Some(rx) = release.lock().await.take() {
                    let _ = rx.await;
                }
            })
        });
        let mut seams = SupervisorSeams {
            scopes: Arc::new(working_scopes()),
            ..SupervisorSeams::default()
        };
        seams.faults.deleted_session_cleanup_gate = Some(gate);
        let (state, sup, entry) = scoped_session_with(seams, &id).await;
        // Files the cleanup must remove, so the test can tell cleanup that
        // ran before the guard's release from cleanup that runs after it.
        let upload = crate::attachments::session_dir(state.path(), &id).join("upload.bin");
        std::fs::create_dir_all(upload.parent().expect("upload has a parent"))
            .expect("create the session's attachment directory");
        std::fs::write(&upload, b"uploaded").expect("seed an uploaded file");
        let hook_log = crate::service::core::hook_log_path(state.path(), &id);
        std::fs::create_dir_all(hook_log.parent().expect("hook log has a parent"))
            .expect("create the hook-log directory");
        std::fs::write(&hook_log, b"hook").expect("seed a hook trace");
        let reports =
            crate::hook_report::session_dir(state.path(), &id).expect("a UUID names a dir");
        std::fs::create_dir_all(&reports).expect("create the drop directory");
        std::fs::write(reports.join("latest.json"), b"{}").expect("seed a waiting report");
        let quarantine = crate::attachments::attachments_root(state.path()).join(".quarantine");
        let quarantined_uploads = || -> Vec<std::path::PathBuf> {
            std::fs::read_dir(&quarantine)
                .map(|entries| {
                    entries
                        .filter_map(Result::ok)
                        .filter(|entry| entry.file_name().to_string_lossy().starts_with(&id))
                        .map(|entry| entry.path().join("upload.bin"))
                        .filter(|path| path.exists())
                        .collect()
                })
                .unwrap_or_default()
        };

        let delete = tokio::spawn({
            let sup = Arc::clone(&sup);
            let id = id.clone();
            async move {
                let admission = test_admission(&sup).await;
                sup.teardown_session(&entry, &id, admission).await
            }
        });
        tokio::time::timeout(std::time::Duration::from_secs(30), reached_rx)
            .await
            .expect("delete must reach its post-commit file cleanup")
            .expect("the cleanup gate reports arrival");
        assert!(
            sup.attachments.try_lock().is_ok(),
            "delete must not hold the supervisor-wide attachments guard while removing files"
        );
        assert!(
            sup.store.session(&id).await.expect("read row").is_none(),
            "test premise: the row is already gone when file cleanup starts"
        );
        assert_eq!(
            quarantined_uploads().len(),
            1,
            "the uploaded file is still waiting in quarantine when the guard is already free"
        );
        assert!(
            hook_log.exists(),
            "the hook trace is still present when the guard is already free"
        );

        release_tx.send(()).expect("release the cleanup gate");
        assert!(
            delete.await.expect("delete task").is_ok(),
            "the delete completes once its file cleanup runs"
        );
        assert!(
            quarantined_uploads().is_empty(),
            "the cleanup removes the quarantined upload"
        );
        assert!(!hook_log.exists(), "the cleanup removes the hook trace");
        assert!(!reports.exists(), "the cleanup removes the waiting reports");
    }

    /// Stop fails when the session's recorded scope cannot even be checked
    /// because the systemd user manager is not usable now.
    ///
    /// Why it matters: the launch ran in a scope that may still hold a
    /// daemon the process sweep cannot see; a manager that stopped answering
    /// (both the first probe and the one Stop asks for failed) is no evidence
    /// the scope is gone, so reporting a clean stop would hide survivors
    /// (R-TMNM3). Specified: with both probes negative
    /// and a recorded scope, `stop_live_agent` returns a sweep failure.
    #[farhelm_testtrace::test]
    async fn stop_refuses_when_a_recorded_scope_cannot_be_checked() {
        let id = uuid::Uuid::new_v4().to_string();
        let (_state, sup, entry) = scoped_session(
            crate::scope::ScopeManager::fake_reprobing(false, false, Arc::new(|_| {})),
            &id,
        )
        .await;

        let result =
            super::super::sweep::stop_live_agent(&sup, &id, &entry, std::iter::empty()).await;

        assert!(
            matches!(result, Err(super::super::sweep::StopFailure::Sweep(_))),
            "an uncheckable recorded scope must fail the stop"
        );
    }

    /// Stop reports a failure when it cannot confirm that the agent's cgroup
    /// scope is gone.
    ///
    /// Why it matters: a still-loaded scope may hold a daemon the process sweep
    /// cannot see, so reporting a clean stop would hide survivors; R-A2RY0
    /// (confirmed 2026-09-28) makes such an operation fail
    /// visibly, as Delete already did. Specified: with a scope manager whose
    /// kills never confirm, `stop_live_agent` returns a sweep failure.
    #[farhelm_testtrace::test]
    async fn stop_refuses_when_the_scope_cannot_be_confirmed() {
        let id = uuid::Uuid::new_v4().to_string();
        let (_state, sup, entry) = scoped_session(
            crate::scope::ScopeManager::fake_failing_kills(Arc::new(|_| {})),
            &id,
        )
        .await;

        let result =
            super::super::sweep::stop_live_agent(&sup, &id, &entry, std::iter::empty()).await;

        assert!(
            matches!(result, Err(super::super::sweep::StopFailure::Sweep(_))),
            "an unconfirmed scope must fail the stop"
        );
    }

    /// An upload that a Delete stops before it starts is not told that the
    /// session was deleted, because that Delete can still fail.
    ///
    /// Why it matters: Delete ends its session's uploads before the steps
    /// that can refuse. The client used to hear that the session "was
    /// deleted", and the session was still there when the Delete then failed.
    /// Specified: an upload waiting for the session's lifecycle claim, which
    /// the Delete holds, is refused as `NotFound` with a message that says
    /// the session is being deleted; the Delete fails over a scope it cannot
    /// confirm, and the session's row stays.
    #[farhelm_testtrace::test]
    async fn a_failed_delete_never_tells_a_waiting_upload_the_session_was_deleted() {
        use super::super::uploads::{
            UPLOAD_COMMIT_QUEUE, UPLOAD_SIGNAL_QUEUE, UploadHandle, UploadIntake, UploadOutcome,
            UploadRequest, run_upload,
        };
        use farhelm_proto::{ControlMsg, ErrorKind};
        use tokio::sync::mpsc;

        let id = uuid::Uuid::new_v4().to_string();
        let (_state, sup, entry) = scoped_session(
            crate::scope::ScopeManager::fake_failing_kills(Arc::new(|_| {})),
            &id,
        )
        .await;
        // What `handle_delete_session` holds around a teardown, and what
        // keeps the upload from starting.
        let _claim = sup.lifecycle_locks.claim(&id).await;
        let (priority, mut replies) = mpsc::channel(4);
        let (_commits_tx, commits) = mpsc::channel(UPLOAD_COMMIT_QUEUE);
        let (signals_tx, signals) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
        let (finished_tx, finished) = oneshot::channel();
        sup.uploads.lock().await.insert(
            1,
            UploadHandle {
                session: id.clone(),
                signals: signals_tx,
                finished,
            },
        );
        let transfer = tokio::spawn(run_upload(
            Arc::clone(&sup),
            priority,
            UploadRequest {
                req_id: 7,
                session_id: id.clone(),
                channel: 5,
                name: "file.txt".to_string(),
                size: 4,
                transfer: 1,
            },
            UploadIntake {
                inbox: Arc::default(),
                commits,
                signals,
            },
            finished_tx,
            UploadOutcome::live(),
        ));

        let result = sup
            .teardown_session(&entry, &id, test_admission(&sup).await)
            .await;

        assert!(result.is_err(), "test premise: this Delete fails");
        assert!(
            sup.store
                .session(&id)
                .await
                .expect("read the row")
                .is_some(),
            "test premise: the session is still there"
        );
        transfer.await.expect("the transfer task");
        let reply: ControlMsg =
            serde_json::from_slice(&replies.try_recv().expect("the upload is answered").body)
                .expect("a control message");
        let ControlMsg::Error {
            req_id: 7,
            kind: ErrorKind::NotFound,
            message,
            ..
        } = reply
        else {
            panic!("the upload is refused as a deletion: {reply:?}");
        };
        assert!(
            message.contains("is being deleted") && !message.contains("was deleted"),
            "{message}"
        );
    }

    /// A row-removal refusal occurs after attachment quarantine, so the
    /// retained session must regain its published files before the supervisor
    /// can report the failure. Reopening the supervisor exercises startup
    /// reconciliation too: known-session attachments must survive that sweep,
    /// while a later successful retry still removes them with the row.
    #[farhelm_testtrace::test]
    async fn failed_row_delete_restores_attachments_before_startup_reconciliation() {
        let id = uuid::Uuid::new_v4().to_string();
        let (state, sup, entry) = scoped_session(working_scopes(), &id).await;
        crate::attachments::ensure_session_dirs(state.path(), &id)
            .await
            .expect("attachment fixture");
        let attachment = crate::attachments::session_dir(state.path(), &id).join("kept.txt");
        tokio::fs::write(&attachment, b"retained bytes")
            .await
            .expect("attachment fixture bytes");
        {
            let conn = rusqlite::Connection::open(state.path().join("supervisor.db"))
                .expect("open raw store connection");
            conn.execute_batch(
                "CREATE TRIGGER refuse_delete_after_quarantine BEFORE DELETE ON sessions \
                 BEGIN SELECT RAISE(ABORT, 'refused after quarantine'); END;",
            )
            .expect("plant the post-quarantine refusal");
        }

        let first = sup
            .teardown_session(&entry, &id, test_admission(&sup).await)
            .await;
        assert!(
            matches!(first, Err(TeardownError::FailClosed(message)) if message.contains("refused after quarantine")),
            "the deliberate row refusal must remain visible"
        );
        assert!(
            sup.store
                .session(&id)
                .await
                .expect("read retained row")
                .is_some(),
            "a failed delete must retain the session row"
        );
        assert_eq!(
            tokio::fs::read(&attachment)
                .await
                .expect("restored attachment"),
            b"retained bytes",
            "a failed delete must restore the quarantined attachment"
        );

        drop(sup);
        {
            let conn = rusqlite::Connection::open(state.path().join("supervisor.db"))
                .expect("reopen raw store connection");
            conn.execute_batch("DROP TRIGGER refuse_delete_after_quarantine")
                .expect("remove the injected refusal before retry");
        }
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                scopes: Arc::new(working_scopes()),
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("reopen retained session");
        assert_eq!(
            tokio::fs::read(&attachment)
                .await
                .expect("startup must preserve retained attachment"),
            b"retained bytes",
            "startup reconciliation must not remove a known session's files"
        );
        let entry = sup
            .sessions
            .lock()
            .await
            .get(&id)
            .cloned()
            .expect("retained row reloads for retry");
        assert!(
            sup.teardown_session(&entry, &id, test_admission(&sup).await)
                .await
                .is_ok(),
            "successful retry"
        );
        assert!(
            sup.store
                .session(&id)
                .await
                .expect("read deleted row")
                .is_none(),
            "successful retry must remove the retained row"
        );
        assert!(
            !crate::attachments::session_dir(state.path(), &id).exists(),
            "successful retry must remove the attachment directory"
        );
    }

    /// Delete re-probes a stale "no manager" verdict before enumerating the
    /// session's scopes, so the units only the manager can list are killed.
    ///
    /// Why it matters: an older generation's scope or a closed tab's scope
    /// is found only by asking the manager, and it may hold a daemon that
    /// left the process tree and scrubbed its environment. Enumerating under
    /// the stale verdict skipped that listing; the sweep's later re-probe
    /// then killed only the recorded unit and Delete removed the row, leaving
    /// the daemon running with nothing left to find it. Spec: Delete probes
    /// again before enumeration, and a manager found usable then puts the
    /// units it lists in the kill set.
    #[farhelm_testtrace::test]
    async fn delete_reprobes_a_stale_negative_verdict_before_listing_scopes() {
        let id = uuid::Uuid::new_v4().to_string();
        let older_generation =
            crate::scope::unit_name(&id, 7).expect("a UUID id must name a scope unit");
        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &crate::scope::ScopeOp| {
                observed.lock().unwrap().push(op.clone());
            }) as crate::scope::ScopeOpSink
        };
        let (_state, sup, entry) = scoped_session(
            crate::scope::ScopeManager::fake_reprobing_with_matching_units_vanishing(
                false,
                true,
                vec![older_generation.clone()],
                3,
                sink,
            ),
            &id,
        )
        .await;
        assert!(
            !sup.seams.scopes.available().await,
            "fixture premise: the cached verdict is a stale negative"
        );

        assert!(
            sup.teardown_session(&entry, &id, test_admission(&sup).await)
                .await
                .is_ok(),
            "a re-probed manager that confirms its units gone allows Delete"
        );

        let observed = observed.lock().expect("op sink mutex poisoned");
        // The fake lists units whatever its verdict, so the kill alone would
        // also pass with the re-probe left to the sweep. The ordering is the
        // distinguishing observable: Delete's own check (the second probe)
        // must come before the first listing.
        let reprobe_at = observed
            .iter()
            .enumerate()
            .filter(|(_, op)| matches!(op, crate::scope::ScopeOp::Probe))
            .nth(1)
            .map(|(at, _)| at)
            .expect("Delete must probe again after a cached \"no\"");
        let first_list_at = observed
            .iter()
            .position(|op| matches!(op, crate::scope::ScopeOp::List(_)))
            .expect("Delete must ask the manager for the session's units");
        assert!(
            reprobe_at < first_list_at,
            "the stale verdict must be re-probed before listing: {observed:?}"
        );
        assert!(
            observed.iter().any(|op| matches!(
                op,
                crate::scope::ScopeOp::Kill { unit, .. } if *unit == older_generation
            )),
            "the manager-listed older generation must be killed: {observed:?}"
        );
    }

    /// A sink that keeps what a fake manager was asked, and the log it fills.
    fn recorded_ops() -> (
        Arc<std::sync::Mutex<Vec<crate::scope::ScopeOp>>>,
        crate::scope::ScopeOpSink,
    ) {
        let ops = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let ops = Arc::clone(&ops);
            Arc::new(move |op: &crate::scope::ScopeOp| ops.lock().unwrap().push(op.clone()))
                as crate::scope::ScopeOpSink
        };
        (ops, sink)
    }

    /// Assert that a refused Delete left the session as it was, in memory and
    /// in the database, so that it can be tried again.
    async fn assert_session_kept(sup: &Supervisor, id: &str) {
        assert!(
            sup.store.session(id).await.expect("read row").is_some(),
            "a refused Delete must keep the row"
        );
        assert!(
            sup.sessions.lock().await.contains_key(id),
            "a refused Delete must keep the session listed"
        );
    }

    /// Delete ends the scope of a tab that nothing names any more, for an
    /// agent launched without a scope and after a first check that found no
    /// manager.
    ///
    /// Why: this is the exact way a process escaped. systemd is briefly
    /// unreachable, so the agent starts without a scope; a tab opened later
    /// has one; the supervisor restarts and its first check fails. Delete
    /// used to trust that check, because the session itself recorded no
    /// scope, and reported success over an `ssh-agent` in the tab's scope
    /// that the process sweep cannot see. Specified: Delete checks again,
    /// lists the tab's scope from the manager and kills it.
    #[farhelm_testtrace::test]
    async fn delete_finds_a_forgotten_tab_scope_of_an_unscoped_session() {
        let id = uuid::Uuid::new_v4().to_string();
        let tab_unit = crate::scope::tab_unit_name(&id, &uuid::Uuid::new_v4().to_string())
            .expect("UUIDs name a tab scope");
        let (ops, sink) = recorded_ops();
        let (_state, sup, entry) = unscoped_session(
            crate::scope::ScopeManager::fake_reprobing_with_matching_units_vanishing(
                false,
                true,
                vec![tab_unit.clone()],
                3,
                sink,
            ),
            &id,
        )
        .await;
        assert!(
            !sup.seams.scopes.available().await,
            "fixture premise: the first check found no manager"
        );
        assert!(
            !sup.delete_scope_selection(&entry, &id).has_recorded(),
            "fixture premise: nothing records a scope for this session"
        );

        assert!(
            sup.teardown_session(&entry, &id, test_admission(&sup).await)
                .await
                .is_ok(),
            "the tab's scope is confirmed gone, so the Delete succeeds"
        );
        assert!(
            ops.lock().unwrap().iter().any(|op| matches!(
                op,
                crate::scope::ScopeOp::Kill { unit, .. } if *unit == tab_unit
            )),
            "the tab's scope must be killed: {:?}",
            ops.lock().unwrap()
        );
    }

    /// Delete refuses while the manager does not answer, whether or not a
    /// scope is recorded, and after a definite "no" when one is. The session
    /// stays, and the message says which of the two happened.
    ///
    /// Why: in each of these cases a scope may hold a process nothing else
    /// can find, so success would be a guess (R-TMNM3, R-EJ80N). The message
    /// matters because the ways out differ: waiting helps with a slow
    /// manager and does nothing for a broken one, so a time-out must never
    /// claim that there is no manager.
    ///
    /// Each case also runs after an earlier definite "no". That is how a
    /// supervisor started while systemd was unreachable gets here, and the
    /// old answer must not stand in for the check that just timed out.
    #[farhelm_testtrace::test]
    async fn delete_refuses_over_a_manager_it_could_not_ask() {
        use crate::scope::{FakeProbe, NoManager, ScopeManager};
        for (scoped, stale_no, answer, why) in [
            (false, false, FakeProbe::TimedOut, NoManager::TimedOut),
            (false, true, FakeProbe::TimedOut, NoManager::TimedOut),
            (true, false, FakeProbe::TimedOut, NoManager::TimedOut),
            (true, true, FakeProbe::TimedOut, NoManager::TimedOut),
            (true, false, FakeProbe::Absent, NoManager::Unusable),
            (true, true, FakeProbe::Absent, NoManager::Unusable),
        ] {
            let case = format!("scoped={scoped}, stale_no={stale_no}, answer={answer:?}");
            let id = uuid::Uuid::new_v4().to_string();
            let (ops, sink) = recorded_ops();
            let mut answers = vec![answer];
            if stale_no {
                answers.insert(0, FakeProbe::Absent);
            }
            let scopes = ScopeManager::fake_probing(answers, sink);
            let (_state, sup, entry) = if scoped {
                scoped_session(scopes, &id).await
            } else {
                unscoped_session(scopes, &id).await
            };
            if stale_no {
                assert!(
                    !sup.seams.scopes.available().await,
                    "{case}: fixture premise: an earlier check found no manager"
                );
            }

            let error = sup
                .teardown_session(&entry, &id, test_admission(&sup).await)
                .await
                .expect_err("a manager that could not be asked must refuse the Delete");

            assert!(
                matches!(error, TeardownError::NoScopeManager(found) if found == why),
                "{case}"
            );
            let message = super::super::handlers::teardown_failure_message(error);
            assert!(message.contains("The session was kept."), "{message}");
            let (says, never) = match why {
                NoManager::TimedOut => ("didn't answer in time", "isn't working"),
                _ => ("isn't working", "in time"),
            };
            assert!(
                message.contains(says) && !message.contains(never),
                "{case}: {message}"
            );
            assert_eq!(
                *ops.lock().unwrap(),
                vec![crate::scope::ScopeOp::Probe; 1 + usize::from(stale_no)],
                "{case}: one check of its own, then nothing: a refusal lists and kills no scope"
            );
            assert_session_kept(&sup, &id).await;
        }
    }

    /// With no manager on two checks in a row and no scope on record, Delete
    /// goes ahead on the process sweep alone.
    ///
    /// Why: this is the gap R-TMNM3 accepts for sessions an earlier release
    /// started without a scope. Refusing here would leave such a session
    /// undeletable for as long as the host's manager is broken. Specified:
    /// Delete's own check is a new one, no scope is asked about, and a
    /// process carrying the session's marker is still ended.
    #[farhelm_testtrace::test]
    async fn delete_without_a_manager_or_a_recorded_scope_relies_on_the_sweep() {
        let id = uuid::Uuid::new_v4().to_string();
        let (ops, sink) = recorded_ops();
        let (_state, sup, entry) = unscoped_session(
            crate::scope::ScopeManager::fake_reprobing(false, false, sink),
            &id,
        )
        .await;
        assert!(
            !sup.seams.scopes.available().await,
            "fixture premise: the first check found no manager"
        );
        let marked = MarkedChild::spawn(&id, &[]);

        assert!(
            sup.teardown_session(&entry, &id, test_admission(&sup).await)
                .await
                .is_ok(),
            "a definite \"no\" with nothing recorded leaves the sweep as the whole mechanism"
        );
        assert!(marked.ended(), "the sweep must still have run");
        assert_eq!(
            *ops.lock().unwrap(),
            [crate::scope::ScopeOp::Probe, crate::scope::ScopeOp::Probe]
        );
    }

    /// Delete refuses when a manager found usable earlier fails to list the
    /// session's scopes, also for a session that records none.
    ///
    /// Why: a usable answer is never checked again, so this is what a manager
    /// that died later looks like. It is not the definite "no" that lets an
    /// unscoped session go: until the failure, launches and tabs could get
    /// scopes, and one may still be running.
    #[farhelm_testtrace::test]
    async fn delete_refuses_when_a_usable_manager_fails_its_listing() {
        let id = uuid::Uuid::new_v4().to_string();
        let (_state, sup, entry) = unscoped_session(
            crate::scope::ScopeManager::fake_dead_after_probe(Arc::new(|_| {})),
            &id,
        )
        .await;
        assert!(
            sup.seams.scopes.available().await,
            "fixture premise: the manager was found usable"
        );

        let result = sup
            .teardown_session(&entry, &id, test_admission(&sup).await)
            .await;
        assert!(matches!(result, Err(TeardownError::TabScopeEnumeration(_))));
        assert_session_kept(&sup, &id).await;
    }

    /// Delete asks nothing about scopes for a session whose ID cannot name
    /// one, so a silent manager does not refuse it.
    ///
    /// Why: such an ID (only a hand-edited or foreign database has one) never
    /// had a scope, so refusing would protect nothing and leave the session
    /// undeletable while the manager hangs.
    #[farhelm_testtrace::test]
    async fn delete_of_a_session_that_cannot_have_a_scope_ignores_a_silent_manager() {
        let (ops, sink) = recorded_ops();
        let (_state, sup, entry) = unscoped_session(
            crate::scope::ScopeManager::fake_probing(vec![crate::scope::FakeProbe::TimedOut], sink),
            "damaged",
        )
        .await;
        assert!(
            sup.teardown_session(&entry, "damaged", test_admission(&sup).await)
                .await
                .is_ok()
        );
        assert!(
            ops.lock()
                .unwrap()
                .iter()
                .all(|op| matches!(op, crate::scope::ScopeOp::Probe)),
            "no scope is listed or killed: {:?}",
            ops.lock().unwrap()
        );
    }

    /// On a platform without scopes Delete goes ahead with the sweep and
    /// never refuses for want of a user manager.
    ///
    /// Why: macOS has no systemd at all, so the refusals above must not reach
    /// it. That such a manager never probes is structural: it has nothing to
    /// probe with (`ScopeManager::reprobe` answers `NoScopes`).
    #[farhelm_testtrace::test]
    async fn delete_on_a_platform_without_scopes_never_wants_a_manager() {
        let id = uuid::Uuid::new_v4().to_string();
        let (_state, sup, entry) =
            unscoped_session(crate::scope::ScopeManager::disabled(), &id).await;
        assert!(
            sup.teardown_session(&entry, &id, test_admission(&sup).await)
                .await
                .is_ok()
        );
    }

    /// Spec: a delete hints connected helms from the teardown itself, with no
    /// request handler involved.
    ///
    /// Why: the delete's reply waiter is connection-owned and can be aborted
    /// (a connection's shutdown timeout does exactly that) while the
    /// supervisor-owned teardown still finishes. A hint sent by the waiter
    /// would be lost with it, leaving the removal to the helm's backstop poll.
    #[farhelm_testtrace::test]
    async fn a_teardown_hints_without_its_request_waiter() {
        let id = uuid::Uuid::new_v4().to_string();
        let (_state, sup, entry) = scoped_session(working_scopes(), &id).await;
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
        assert!(
            sup.teardown_session(&entry, &id, test_admission(&sup).await)
                .await
                .is_ok(),
            "fixture premise: the teardown succeeds"
        );
        hints.expect_hint("the removed session").await;
    }

    /// Failed creates may retain a shell. An unreadable child blocks
    /// Delete before any changes, while container removal can fail after
    /// revocation. Only the first failure may claim nothing was deleted.
    #[farhelm_testtrace::test]
    fn delete_distinguishes_an_unreadable_child_from_failed_container_removal() {
        use crate::service::{core::failed_program_check, handlers::teardown_failure_message};
        let before =
            TeardownError::unreadable_child(failed_program_check("permission denied".into()));
        let message = teardown_failure_message(before);
        assert!(
            message.contains("failed session's program") && message.contains("permission denied"),
            "{message}"
        );
        assert!(
            message.contains("nothing was deleted")
                && !message.contains("stopped")
                && !message.contains("agent"),
            "{message}"
        );
        let after = TeardownError::Sweep(anyhow::anyhow!("container removal failed"));
        let message = teardown_failure_message(after);
        assert!(
            message.contains("container removal failed") && message.contains("session was kept"),
            "{message}"
        );
        assert!(!message.contains("nothing was deleted"), "{message}");
    }

    /// A failed scope kill must block delete without discarding the only row
    /// that can name the scope on a later retry.
    #[farhelm_testtrace::test]
    async fn delete_keeps_a_session_when_scope_kill_fails_and_retries() {
        let id = uuid::Uuid::new_v4().to_string();
        let (state, sup, entry) = scoped_session(
            crate::scope::ScopeManager::fake_failing_kills(Arc::new(|_| {})),
            &id,
        )
        .await;
        assert!(
            sup.store
                .session(&id)
                .await
                .expect("read seeded row")
                .is_some()
        );

        let result = sup
            .teardown_session(&entry, &id, test_admission(&sup).await)
            .await;
        assert!(matches!(result, Err(TeardownError::Sweep(_))));
        assert!(
            sup.store
                .session(&id)
                .await
                .expect("read retained row")
                .is_some(),
            "delete refusal must retain the durable row"
        );
        assert!(
            sup.sessions.lock().await.contains_key(&id),
            "delete refusal must retain the in-memory entry"
        );
        drop(sup);

        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                scopes: Arc::new(working_scopes()),
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("working retry supervisor");
        let entry = sup
            .sessions
            .lock()
            .await
            .get(&id)
            .cloned()
            .expect("retained row reloads into memory");
        assert!(
            sup.teardown_session(&entry, &id, test_admission(&sup).await)
                .await
                .is_ok(),
            "a working scope manager must allow the retry"
        );
        assert!(
            sup.store
                .session(&id)
                .await
                .expect("read deleted row")
                .is_none(),
            "the successful retry must remove the row"
        );
    }

    /// Delete must enumerate launch scopes from the manager, not only from
    /// the current row generation. A failed old-generation kill can leave a
    /// scrubbed daemon after the sweep reported clean, and deleting later is
    /// the last durable chance to name that cgroup.
    #[farhelm_testtrace::test]
    async fn deleting_enumerates_and_kills_a_previous_launch_generation_scope() {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let previous = crate::scope::unit_name(&id, 3).expect("a UUID names a launch scope");
        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &crate::scope::ScopeOp| {
                observed.lock().unwrap().push(op.clone());
            }) as crate::scope::ScopeOpSink
        };
        let seams = SupervisorSeams {
            scopes: Arc::new(
                crate::scope::ScopeManager::fake_with_matching_units_vanishing(
                    true,
                    vec![previous.clone()],
                    2,
                    sink,
                ),
            ),
            ..SupervisorSeams::default()
        };
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            seams,
        )
        .await
        .expect("supervisor");
        sup.store
            .insert_session(
                StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.clone(),
                    title: "previous scope".to_string(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    generation: 4,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("seed the session being deleted");
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = id.clone();

        let Ok(_) = sup
            .teardown_session(&entry, &id, test_admission(&sup).await)
            .await
        else {
            panic!("a terminal-less session with a confirmed old scope deletes");
        };

        let observed = observed.lock().expect("scope operation sink poisoned");
        assert!(
            observed.iter().any(|op| matches!(
                op,
                crate::scope::ScopeOp::List(pattern)
                    if pattern == &crate::scope::launch_unit_glob(&id).unwrap()
            )),
            "delete must enumerate every launch generation: {observed:?}"
        );
        assert!(
            observed.iter().any(|op| matches!(
                op,
                crate::scope::ScopeOp::Kill { unit, .. } if unit == &previous
            )),
            "the previous launch scope returned by the glob must be killed: {observed:?}"
        );
    }

    /// Why: a failed direct Restart of a session that still exists records
    /// no pending scope cleanup (R-SQ6T4); it leaves its launch record, and
    /// the session's Delete is one of the two things that settle that
    /// launch. If Delete reached only the current generation's host and
    /// scope, an agent host the failed Restart could not end, and the agent
    /// in its scope, would outlive the session with nothing left to find
    /// them.
    ///
    /// Specified: a session on generation 1 with a launch record for a
    /// failed generation 2, whose agent host answers with that generation's
    /// tag and whose scope the manager lists, deletes; the generation 2
    /// host no longer answers, its scope was signalled, and its record is
    /// gone.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn deleting_ends_a_failed_direct_restarts_host_and_sweeps_its_scope() {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let failed_unit = crate::scope::unit_name(&id, 2).expect("a UUID names a launch scope");
        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = {
            let observed = Arc::clone(&observed);
            Arc::new(move |op: &crate::scope::ScopeOp| {
                observed.lock().unwrap().push(op.clone());
            }) as crate::scope::ScopeOpSink
        };
        let seams = SupervisorSeams {
            scopes: Arc::new(
                crate::scope::ScopeManager::fake_with_matching_units_vanishing(
                    true,
                    vec![failed_unit.clone()],
                    2,
                    sink,
                ),
            ),
            ..SupervisorSeams::default()
        };
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            seams,
        )
        .await
        .expect("supervisor");
        sup.store
            .insert_session(
                StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.clone(),
                    title: "failed restart".to_string(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    generation: 1,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("seed the session being deleted");
        let (failed, record) = recorded_agent_host(state.path(), &id, 2).await;
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = id.clone();

        let Ok(_) = sup
            .teardown_session(&entry, &id, test_admission(&sup).await)
            .await
        else {
            panic!("a session whose failed restart's host answers for it deletes");
        };

        assert!(
            agent_host_ended(&failed).await,
            "Delete ended the failed restart's agent host"
        );
        assert!(
            !record.exists(),
            "Delete removed the failed launch's record"
        );
        let observed = observed.lock().expect("scope operation sink poisoned");
        assert!(
            observed.iter().any(|op| matches!(
                op,
                crate::scope::ScopeOp::Kill { unit, .. } if unit == &failed_unit
            )),
            "Delete signalled the failed launch's scope: {observed:?}"
        );
    }

    /// Start an agent host of session `id` that only a launch record names:
    /// its socket and that record. It answers when this returns.
    async fn recorded_agent_host(
        state_dir: &std::path::Path,
        id: &str,
        generation: i64,
    ) -> (PathBuf, PathBuf) {
        let socket = tagged_agent_host(state_dir, id, generation).await;
        let record = crate::launch::LaunchArtifacts::for_launch(state_dir, id, generation)
            .host()
            .to_path_buf();
        std::fs::create_dir_all(record.parent().unwrap()).unwrap();
        let name = socket.file_name().and_then(|name| name.to_str()).unwrap();
        std::fs::write(
            &record,
            crate::service::core::AgentLaunchRecord {
                socket: crate::hosts::HostName::parse(name).unwrap(),
                // This process's pid with a start time it never had: a first
                // stage the fence reads as ended.
                starter: crate::hosts::HostProcess {
                    pid: std::process::id(),
                    start: 0,
                },
            }
            .encode(),
        )
        .unwrap();
        assert!(
            agent_host_answers(&socket).await,
            "premise: the recorded host answers"
        );
        (socket, record)
    }

    /// A second Delete can't recover container IDs after the first sweep
    /// ends conmon. Every failure from that sweep through the final store
    /// transaction must give the user the full warning. Only destruction of
    /// the environment skips saving it against the kept session.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn failed_delete_preserves_the_podman_warning() {
        use super::super::core::{FaultHooks, tests::user_manager::tab_monitor};
        use crate::scope::ScopeManager;

        #[derive(Clone, Copy)]
        enum Failure {
            Survivor,
            Scope,
            Host,
            Quarantine,
            Abandon,
        }
        for failure in [
            Failure::Survivor,
            Failure::Scope,
            Failure::Host,
            Failure::Quarantine,
            Failure::Abandon,
        ] {
            let id = uuid::Uuid::new_v4().to_string();
            // The stand-in lives outside the session, so it can also
            // stand in for a survivor that outlives the session's hosts.
            let monitor = tab_monitor();
            let pid = monitor.0.id();
            let (_, start, _) = crate::procs::read_process(pid)
                .unwrap()
                .expect("monitor alive");
            let mut faults = FaultHooks::default();
            let mut scopes = working_scopes();
            let mut disposition = CheckoutDisposition::Archive;
            let reason = match failure {
                Failure::Survivor => {
                    faults.delete_sweep_survivors = Some(Arc::new(move || vec![(pid, start)]));
                    "runs as another user"
                }
                Failure::Scope => {
                    scopes = ScopeManager::fake_failing_kills(Arc::new(|_| {}));
                    "still reports a group of processes"
                }
                Failure::Host => {
                    faults.agent_host_shutdown_fault =
                        Some(Arc::new(|| Err("still running".into())));
                    "still running"
                }
                Failure::Quarantine | Failure::Abandon => {
                    if matches!(failure, Failure::Abandon) {
                        disposition = CheckoutDisposition::Abandon;
                    }
                    "preparing the attachment quarantine"
                }
            };
            let (state, sup, entry) = scoped_session_with(
                SupervisorSeams {
                    scopes: Arc::new(scopes.with_monitor(pid, dummy_exe())),
                    faults,
                    ..Default::default()
                },
                &id,
            )
            .await;
            if matches!(failure, Failure::Host) {
                recorded_agent_host(state.path(), &id, 0).await;
            }
            if matches!(failure, Failure::Quarantine | Failure::Abandon) {
                crate::attachments::ensure_session_dirs(state.path(), &id)
                    .await
                    .unwrap();
                std::fs::write(
                    crate::attachments::attachments_root(state.path()).join(".quarantine"),
                    b"blocked",
                )
                .unwrap();
            }
            let admission = test_admission(&sup).await;
            let prepared = sup
                .prepare_teardown(&entry, &id, None)
                .await
                .unwrap_or_else(|_| panic!("preflight"));
            let Err(error) = sup
                .finish_teardown(&entry, &id, admission, prepared, disposition)
                .await
            else {
                panic!("Delete should fail during {reason}");
            };
            let message = crate::service::handlers::teardown_failure_message(error);
            assert!(message.contains(reason), "{message}");
            assert!(!message.contains('\n'), "{message}");
            for detail in [
                "tab-container",
                &"a".repeat(64),
                "podman ps -a",
                "podman rm -f",
            ] {
                assert!(message.contains(detail), "{message}");
            }
            assert!(sup.store.session(&id).await.unwrap().is_some());
            let saved = sup
                .store
                .has_session_notification(&id, 0, "podman_stop_failed")
                .await
                .unwrap();
            assert_eq!(saved, disposition != CheckoutDisposition::Abandon);
            let notifications = entry.session.notifications.lock().unwrap();
            let warning = notifications
                .iter()
                .find(|n| n.notification.text.contains("tab-container"));
            assert_eq!(warning.is_some(), saved);
            if let Some(warning) = warning {
                assert!(message.ends_with(&warning.notification.text), "{message}");
            }
        }
    }

    /// A failed live Stop and the same stop inside Restart both report
    /// the Podman count before the process error. Tab close deliberately
    /// hides the scope name. All three must still save the full warning.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn failed_live_cleanup_keeps_the_podman_warning() {
        use super::super::core::tests::{
            create_resumable_session,
            user_manager::{supervisor_on, tab_monitor},
        };
        use crate::scope::ScopeManager;
        let prefix = "Podman cleanup was incomplete for 1 container(s).";
        enum Action {
            Stop,
            Restart,
            Close,
        }
        for action in [Action::Stop, Action::Restart, Action::Close] {
            let state = StateDir::new();
            let monitor = tab_monitor();
            let scopes = ScopeManager::fake_failing_kills(Arc::new(|_| {}))
                .with_monitor(monitor.0.id(), dummy_exe());
            let sup = supervisor_on(&state, scopes).await;
            let id = create_resumable_session(&sup, "/tmp", "sleep 300").await.id;
            let entry = sup.sessions.lock().await[&id].clone();
            let terminal = entry.terminal.as_ref().unwrap();
            let pid = terminal.probe().unwrap().live_pid().expect("live agent");
            match action {
                Action::Stop => {
                    let roots = terminal.sweep_root(pid).unwrap();
                    let error = super::super::sweep::stop_live_agent(&sup, &id, &entry, roots)
                        .await
                        .expect_err("failed stop");
                    let message = error.message(super::super::sweep::CleanupAction::Stop);
                    assert!(message.starts_with(prefix), "{message}");
                }
                Action::Restart => {
                    let error = sup
                        .restart_session(&id, true, None, None)
                        .await
                        .unwrap_err();
                    assert!(
                        format!("{error:#}").contains(&format!("{prefix} Nothing was restarted.")),
                        "{error:#}"
                    );
                }
                Action::Close => {
                    let tab = sup.open_tab(&id).await.unwrap();
                    let error = sup.close_tab(&id, &tab.id).await.unwrap_err();
                    assert!(
                        error
                            .message
                            .starts_with("Farhelm couldn't clean up the shell's processes.")
                    );
                    assert!(error.message.ends_with("Farhelm will keep trying."));
                    assert!(!error.message.contains(&tab.id));
                }
            }
            assert!(
                sup.store
                    .has_session_notification(&id, 0, "podman_stop_failed")
                    .await
                    .unwrap()
            );
        }
    }

    /// Each case starts with a recorded host. The fake manager can
    /// distinguish an unknown scope from one that retires with that host.
    #[cfg(target_os = "linux")]
    #[derive(Debug, Clone, Copy)]
    enum BlockedScope {
        Retires,
        Survivor,
        StaysLoaded,
        LostAfterEnd,
        Unusable,
        Unanswered,
        Mixed,
        UnreadableProcess,
    }

    /// Use the host itself as the process that ends on hangup and a
    /// separate monitor for the one that doesn't. The fake scope answers
    /// from the host's pinned identity, so success proves a fresh check
    /// was made after shutdown. No real cross-user signals are needed.
    #[cfg(target_os = "linux")]
    async fn delete_with_blocked_scope(case: BlockedScope) {
        use super::super::core::tests::user_manager::tab_monitor;
        use crate::scope::{FakeProbe, ScopeManager};
        use BlockedScope::*;
        let id = uuid::Uuid::new_v4().to_string();
        let main = crate::scope::unit_name(&id, 0).unwrap();
        let other = crate::scope::unit_name(&id, 1).unwrap();
        let monitor = tab_monitor();
        let pid = monitor.0.id();
        let (_, start, _) = crate::procs::read_process(pid)
            .unwrap()
            .expect("monitor alive");
        let host = Arc::new(std::sync::OnceLock::<crate::hosts::HostProcess>::new());
        let scopes = ScopeManager::fake_failing_kills(Arc::new(|_| {}))
            .with_monitor(pid, dummy_exe())
            .with_scope_answer(Box::new({
                let host = Arc::clone(&host);
                let other = other.clone();
                move |unit| {
                    if matches!(case, Unanswered) || (matches!(case, Mixed) && unit == other) {
                        anyhow::bail!("manager unavailable for {unit}");
                    }
                    if host.get().expect("host started").is_running().unwrap() {
                        return Ok(true);
                    }
                    if matches!(case, LostAfterEnd) {
                        anyhow::bail!("manager lost after shutdown");
                    }
                    Ok(matches!(case, StaysLoaded | Survivor))
                }
            }));
        let (state, sup, entry) = scoped_session(scopes, &id).await;
        let (socket, _) = recorded_agent_host(state.path(), &id, 0).await;
        let process = crate::hosts::process::socket_process(&socket)
            .unwrap()
            .expect("live host");
        host.set(process).unwrap();
        let admission = test_admission(&sup).await;
        let mut prepared = sup
            .prepare_teardown(&entry, &id, None)
            .await
            .unwrap_or_else(|_| panic!("preflight"));
        if matches!(case, Mixed) {
            prepared.units.extend_derived([other.clone()]);
        }
        if matches!(case, Unusable) {
            // A negative before preflight would exercise only listing.
            sup.seams.scopes.start_over(vec![FakeProbe::Absent]);
        }
        let survivor = if matches!(case, Survivor) {
            (pid, start)
        } else {
            (process.pid, process.start)
        };
        prepared.units.sweep_error = Some(if matches!(case, UnreadableProcess) {
            anyhow::anyhow!("could not inspect a process")
        } else {
            OutOfReach::new([survivor]).unwrap().into()
        });
        // Preflight already holds the connection Delete must use.
        // A second client could displace it.
        assert_eq!(process.is_running(), Ok(true));
        let outcome = sup
            .finish_teardown(
                &entry,
                &id,
                admission,
                prepared,
                CheckoutDisposition::Archive,
            )
            .await;
        if matches!(case, Retires | Survivor | StaysLoaded | LostAfterEnd) {
            assert!(agent_host_ended(&socket).await, "{case:?}");
        } else {
            assert!(agent_host_answers(&socket).await, "{case:?}");
        }
        let kept = sup.store.session(&id).await.unwrap().is_some();
        let message = match outcome {
            Ok(_) => {
                assert!(matches!(case, Retires) && !kept, "{case:?}");
                return;
            }
            Err(error) => crate::service::handlers::teardown_failure_message(error),
        };
        assert!(kept, "{message}");
        match case {
            Retires => panic!("{message}"),
            Survivor => {
                assert!(
                    message.contains(&format!("process {pid} runs as another user"))
                        && message.contains("End it in a terminal"),
                    "{message}"
                );
                assert!(
                    message.contains("tab-container") && message.contains("podman ps -a"),
                    "{message}"
                );
                assert!(
                    sup.store
                        .has_session_notification(&id, 0, "podman_stop_failed")
                        .await
                        .unwrap()
                );
            }
            StaysLoaded => assert!(
                message.contains(&format!("scope {main} is still loaded")),
                "{message}"
            ),
            LostAfterEnd => assert!(
                message.contains(&main) && message.contains("manager lost after shutdown"),
                "{message}"
            ),
            Unusable => assert!(
                message.contains(&main) && message.contains("systemctl --user status"),
                "{message}"
            ),
            Unanswered => assert!(
                message.contains(&main)
                    && message.contains("couldn't report whether processes remain"),
                "{message}"
            ),
            Mixed => assert!(
                message.contains(&main)
                    && message.contains(&other)
                    && message.contains("couldn't report whether processes remain")
                    && message.contains("still reports a group of processes"),
                "{message}"
            ),
            UnreadableProcess => assert!(
                message.contains(&main) && message.contains("could not inspect a process"),
                "{message}"
            ),
        }
    }

    /// A failed signal needn't strand the session. The terminal hangup
    /// can end the last process and retire the scope (R-6NT3B).
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn delete_rechecks_a_loaded_scope_after_ending_the_host() {
        delete_with_blocked_scope(BlockedScope::Retires).await;
    }

    /// The user needs both recovery instructions if a foreign process
    /// outlives its terminal and a container might still be running.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn delete_reports_the_surviving_process_and_container() {
        delete_with_blocked_scope(BlockedScope::Survivor).await;
    }

    /// An empty sweep proves nothing about scrubbed descendants. Keep the
    /// session unless the manager positively confirms retirement too.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn delete_requires_the_blocked_scope_to_retire() {
        delete_with_blocked_scope(BlockedScope::StaysLoaded).await;
        delete_with_blocked_scope(BlockedScope::LostAfterEnd).await;
    }

    /// The terminal is a sweep root for a retry. A manager or inspection
    /// fault must preserve it even beside a confirmed loaded scope.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn delete_preserves_the_host_on_a_manager_or_inspection_fault() {
        use BlockedScope::*;
        for case in [Unusable, Unanswered, Mixed, UnreadableProcess] {
            delete_with_blocked_scope(case).await;
        }
    }

    /// A supervisor whose Deletes find `survivors` left running by their
    /// sweep, as another user's processes that the sweep may not signal.
    /// They are filled in later, since the process to name may need the
    /// state directory first.
    async fn deleting_with_survivors(
        id: &str,
        survivors: Arc<std::sync::Mutex<Vec<(u32, u64)>>>,
    ) -> (StateDir, Arc<Supervisor>, Arc<SessionEntry>) {
        let seams = SupervisorSeams {
            scopes: Arc::new(crate::scope::ScopeManager::disabled()),
            faults: super::super::core::FaultHooks {
                delete_sweep_survivors: Some(Arc::new(move || survivors.lock().unwrap().clone())),
                ..Default::default()
            },
            ..SupervisorSeams::default()
        };
        session_recording_scope(seams, SupervisorTimeouts::default(), id, false).await
    }

    /// Delete goes on past another user's process its sweep could not end,
    /// and succeeds when the end of the session's hosts took it along.
    ///
    /// Why: that is an agent started through `sudo`. Refusing at the sweep
    /// would leave its session undeletable for as long as the agent runs,
    /// although the end of its terminal ends it. Specified: with a survivor
    /// that ends exactly when the host does (the host's own process), Delete
    /// ends the host, looks again, and removes the session.
    #[farhelm_testtrace::test]
    async fn delete_succeeds_when_ending_the_hosts_ends_a_foreign_survivor() {
        let id = uuid::Uuid::new_v4().to_string();
        let survivors = Arc::default();
        let (state, sup, entry) = deleting_with_survivors(&id, Arc::clone(&survivors)).await;
        let (socket, _) = recorded_agent_host(state.path(), &id, 0).await;
        let host = crate::hosts::process::socket_process(&socket)
            .expect("the process table is readable")
            .expect("premise: the host's process is running");
        survivors.lock().unwrap().push((host.pid, host.start));

        if let Err(error) = sup
            .teardown_session(&entry, &id, test_admission(&sup).await)
            .await
        {
            panic!(
                "the survivor ended with its host: {}",
                crate::service::handlers::teardown_failure_message(error)
            );
        }
        assert!(agent_host_ended(&socket).await);
        assert!(sup.store.session(&id).await.expect("read").is_none());
    }

    /// Delete fails, and keeps the session, when another user's process
    /// outlives even the session's hosts.
    ///
    /// Why: the program still runs, so "deleted" would be false and would
    /// drop the last thing that points to it (R-A2RY0). Specified: the hosts
    /// are ended all the same, the answer carries the sweep's words for the
    /// survivor, and the row stays.
    #[farhelm_testtrace::test]
    async fn delete_keeps_the_session_when_a_foreign_survivor_outlives_its_hosts() {
        let id = uuid::Uuid::new_v4().to_string();
        let survivors = Arc::default();
        let (state, sup, entry) = deleting_with_survivors(&id, Arc::clone(&survivors)).await;
        let (socket, _) = recorded_agent_host(state.path(), &id, 0).await;
        // Marked for a session nobody deletes, so that no sweep ends it.
        let outsider = MarkedChild::spawn(&uuid::Uuid::new_v4().to_string(), &[]);
        let pid = outsider.0.id();
        let (_, start, _) = crate::procs::read_process(pid)
            .expect("readable")
            .expect("running");
        survivors.lock().unwrap().push((pid, start));

        let Err(error) = sup
            .teardown_session(&entry, &id, test_admission(&sup).await)
            .await
        else {
            panic!("a Delete cannot succeed while the process runs");
        };
        assert!(matches!(error, TeardownError::Sweep(_)));
        let message = crate::service::handlers::teardown_failure_message(error);
        assert!(
            message.contains(&format!("process {pid} runs as another user")),
            "{message}"
        );
        assert!(!outsider.ended(), "premise: the survivor still runs");
        assert!(
            agent_host_ended(&socket).await,
            "the hosts are ended before Delete decides"
        );
        assert!(sup.store.session(&id).await.expect("read").is_some());
    }

    /// Any other sweep failure still stops Delete before the session's hosts.
    ///
    /// Why: a kept session whose host was ended for nothing has lost its
    /// terminal, and a retry has lost the root that host gives its sweep. So
    /// going on is for another user's survivors alone. Specified: with a scope
    /// that cannot be confirmed gone, the recorded host still answers.
    #[farhelm_testtrace::test]
    async fn delete_leaves_the_hosts_alone_when_its_sweep_fails_otherwise() {
        let id = uuid::Uuid::new_v4().to_string();
        let scopes = crate::scope::ScopeManager::fake_failing_kills(Arc::new(|_| {}));
        let (state, sup, entry) = scoped_session(scopes, &id).await;
        let (socket, record) = recorded_agent_host(state.path(), &id, 0).await;

        let result = sup
            .teardown_session(&entry, &id, test_admission(&sup).await)
            .await;
        // The unit's name shows that the sweep ran: the checks before it refuse
        // with the same kind of error, and say nothing about a unit.
        let unit = crate::scope::unit_name(&id, 0).expect("a UUID names a unit");
        let Err(TeardownError::Sweep(error)) = result else {
            panic!("expected the sweep to fail");
        };
        assert!(format!("{error:#}").contains(&unit), "{error:#}");
        assert!(
            agent_host_answers(&socket).await,
            "the failed sweep must leave the host running"
        );
        assert!(record.exists());
    }

    /// A seeded terminal-less session row + in-memory entry with the given
    /// id and cwd — the E1 fixture's per-session scaffolding.
    async fn seeded_session(sup: &Arc<Supervisor>, id: &str, cwd: &str) -> Arc<SessionEntry> {
        sup.store
            .insert_session(
                StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.to_string(),
                    title: id.to_string(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: cwd.to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: Some(cwd.to_string()),
                    captured_conversation: None,
                    generation: 0,
                    launch_scoped: true,
                },
                None,
            )
            .await
            .expect("seed the session row");
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = id.to_string();
        entry.info.cwd = cwd.to_string();
        let entry = Arc::new(entry);
        sup.sessions
            .lock()
            .await
            .insert(id.to_string(), Arc::clone(&entry));
        entry
    }

    /// Durable Ready evidence and its flock inode let lifecycle tests observe
    /// exactly when final retirement grants cleanup authority. These fixtures
    /// have no running shim; the ordinary teardown still proves process absence.
    fn preparation_files(state_dir: &std::path::Path, checkout_id: &str) -> (PathBuf, PathBuf) {
        let path = state_dir
            .join("checkout-preparation")
            .join(format!("{checkout_id}.json"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        crate::launch::write_preparation_state(
            &path,
            checkout_id,
            &crate::launch::PreparationState::Ready,
            &crate::files::RealFs,
        )
        .unwrap();
        let lock = crate::launch::preparation_lock_path(&path);
        std::fs::File::create(&lock).unwrap();
        assert!(path.is_file() && lock.is_file());
        (path, lock)
    }

    /// Plant a real managed allocation with a recorded vendor trust edit. No
    /// shim or Claude process runs; the deletion path still proves retirement
    /// through the ordinary store and archive primitives.
    /// Distinct origins give startup fixtures several paths in one vendor file
    /// without overwriting another allocation's trust evidence.
    async fn trusted_checkout(
        sup: &Arc<Supervisor>,
        origin: &str,
    ) -> (
        Arc<SessionEntry>,
        String,
        PathBuf,
        crate::launch::ClaudeTrustRecord,
    ) {
        let root = sup.state_dir.join("workroot");
        std::fs::create_dir_all(&root).unwrap();
        let checkout_id = uuid::Uuid::new_v4().to_string();
        let allocation = {
            let conn = sup.store.conn.lock();
            crate::working_copies::record_planned(
                &conn,
                &crate::working_copies::PlannedWorkingCopy {
                    id: checkout_id.clone(),
                    canonical_root: root.to_str().unwrap().into(),
                    repo_owner: "example".into(),
                    repo_name: "project".into(),
                    original_basename: origin.into(),
                    origin_session_id: origin.into(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .unwrap();
            crate::working_copies::allocate(&conn, &checkout_id, None).unwrap()
        };
        let entry = seeded_session(sup, origin, allocation.canonical_path.to_str().unwrap()).await;
        let (preparation, _) = preparation_files(&sup.state_dir, &checkout_id);
        let config = sup.state_dir.join(".claude.json");
        if !config.exists() {
            std::fs::write(&config, "{\"unrelated\":42}").unwrap();
        }
        let environment = crate::agent_kind::claude::trust::Environment {
            home: sup.state_dir.clone(),
            config_dir: None,
            custom_oauth: false,
        };
        let trust =
            crate::agent_kind::claude::trust::resolve(&environment, &allocation.canonical_path)
                .unwrap()
                .unwrap();
        let mut record = crate::launch::read_preparation_state(&preparation, &checkout_id)
            .unwrap()
            .unwrap();
        record.claude_trust = Some(trust.clone());
        crate::files::write_durable_sync(
            &preparation,
            &serde_json::to_vec(&record).unwrap(),
            &crate::files::RealFs,
        )
        .unwrap();
        crate::agent_kind::claude::trust::edit(Some(&trust), true).unwrap();
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config).unwrap()).unwrap();
        assert_eq!(
            value["projects"][&trust.project_path]["hasTrustDialogAccepted"],
            true
        );
        (entry, checkout_id, preparation, trust)
    }

    /// A busy vendor lock cannot delay Delete's reply, but path allocation
    /// stays fenced until removal ends so the old worker cannot erase a newer
    /// checkout's trust. Missing-source retirement has the same cleanup duty.
    #[farhelm_testtrace::test]
    async fn claude_trust_cleanup_is_off_reply_path_and_fences_reuse() {
        for missing in [false, true] {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            let (entry, checkout_id, preparation, trust) =
                trusted_checkout(&sup, "trust-origin").await;
            if missing {
                std::fs::remove_dir(&trust.project_path).unwrap();
            }
            std::fs::create_dir(&trust.lock_path).unwrap();
            assert!(
                trust.lock_path.is_dir(),
                "fixture owns the contended vendor lock"
            );
            let outcome = tokio::time::timeout(
                std::time::Duration::from_secs(2),
                sup.teardown_session(&entry, "trust-origin", test_admission(&sup).await),
            )
            .await
            .expect("Delete must not wait for the twelve-second vendor lock budget")
            .unwrap_or_else(|_| panic!("archive outcome must not block Delete"));
            assert_eq!(outcome.archived, !missing);
            assert!(sup.store.session("trust-origin").await.unwrap().is_none());
            assert!(preparation.exists(), "worker still owns the removal record");
            assert!(
                sup.working_copy_operations.try_lock().is_err(),
                "reuse remains fenced while the old edit is pending"
            );
            std::fs::remove_dir(&trust.lock_path).unwrap();
            let _settled = tokio::time::timeout(
                std::time::Duration::from_secs(3),
                sup.working_copy_operations.lock(),
            )
            .await
            .expect("cleanup releases directory admission");
            let value: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&trust.config_path).unwrap()).unwrap();
            assert!(
                value["projects"][&trust.project_path]
                    .get("hasTrustDialogAccepted")
                    .is_none()
            );
            assert_eq!(value["unrelated"], 42);
            assert!(!preparation.exists());
            assert_eq!(
                sup.store
                    .working_copy_member_count(&checkout_id)
                    .await
                    .unwrap(),
                0
            );
        }
    }

    /// Specified: deleting the session that made a checkout removes the trust Grok saved for it, and not before the reply
    /// while Grok holds its lock. The path stays reserved until then.
    ///
    /// Why: Grok trusts by path. A different repository cloned to the freed path would otherwise run its hooks unasked.
    #[farhelm_testtrace::test]
    async fn deleting_a_checkout_removes_the_trust_grok_saved() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let (entry, checkout_id, preparation, claude) =
            trusted_checkout(&sup, "trust-origin").await;
        let trust = crate::launch::GrokTrustRecord {
            trust_path: sup.state_dir.join("trusted_folders.toml"),
            folder: claude.project_path.clone(),
        };
        let kept = "[folders.\"/other\"]\ntrusted = true\ndecided_at = 1\n";
        std::fs::write(
            &trust.trust_path,
            format!(
                "{kept}\n[folders.\"{}\"]\ntrusted = true\ndecided_at = 2\n",
                trust.folder
            ),
        )
        .unwrap();
        let mut record = crate::launch::read_preparation_state(&preparation, &checkout_id)
            .unwrap()
            .unwrap();
        record.claude_trust = None;
        record.grok_trust = Some(trust.clone());
        std::fs::write(&preparation, serde_json::to_vec(&record).unwrap()).unwrap();
        let held = std::fs::File::create(sup.state_dir.join("trusted_folders.toml.lock")).unwrap();
        held.lock().unwrap();
        let outcome = tokio::time::timeout(
            std::time::Duration::from_secs(2),
            sup.teardown_session(&entry, "trust-origin", test_admission(&sup).await),
        )
        .await
        .expect("Delete must not wait for Grok's lock")
        .unwrap_or_else(|_| panic!("trust removal must not block Delete"));
        assert!(outcome.archived);
        assert!(
            sup.working_copy_operations.try_lock().is_err(),
            "the path stays reserved while the old entry is there"
        );
        drop(held);
        let _settled = tokio::time::timeout(
            std::time::Duration::from_secs(3),
            sup.working_copy_operations.lock(),
        )
        .await
        .expect("cleanup releases directory admission");
        assert_eq!(
            std::fs::read_to_string(&trust.trust_path)
                .unwrap()
                .trim_end(),
            kept.trim_end()
        );
        assert!(!preparation.exists());
    }

    /// A refused archive leaves the checkout in place and releases management.
    /// It must not remove the trust key merely because its session was deleted.
    ///
    /// Trust is removed after the reply, by a worker that holds directory
    /// admission until it is done. So the config is read only once the test
    /// holds that lock itself: read right after the reply, it could still
    /// show the trust that a mistaken worker was about to remove.
    #[farhelm_testtrace::test]
    async fn claude_trust_survives_a_refused_archive() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let (entry, _, _, trust) = trusted_checkout(&sup, "trust-origin").await;
        let root = sup.state_dir.join("workroot");
        std::fs::rename(&root, sup.state_dir.join("original-root")).unwrap();
        std::fs::create_dir(&root).unwrap();
        let outcome = sup
            .teardown_session(&entry, "trust-origin", test_admission(&sup).await)
            .await
            .unwrap_or_else(|_| panic!("archive refusal still deletes the session"));
        assert!(!outcome.archived);
        assert!(outcome.notice.is_some());
        let _settled = tokio::time::timeout(
            std::time::Duration::from_secs(3),
            sup.working_copy_operations.lock(),
        )
        .await
        .expect("any cleanup releases directory admission");
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&trust.config_path).unwrap()).unwrap();
        assert_eq!(
            value["projects"][&trust.project_path]["hasTrustDialogAccepted"],
            true
        );
    }

    /// Leftover removals must not consume the desktop's readiness budget.
    /// Hold one vendor lock across several retired records and both startup
    /// passes, then prove a later start removes the preserved evidence. The
    /// timeout is below one ordinary contention budget, not a latency promise.
    #[farhelm_testtrace::test]
    async fn claude_trust_startup_skips_busy_lock_and_recovers_later() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let mut records = Vec::new();
        for origin in ["trust-first", "trust-second", "trust-third"] {
            let (entry, checkout_id, preparation, trust) = trusted_checkout(&sup, origin).await;
            let archived = sup
                .store
                .archive_move_working_copy(&checkout_id, None)
                .await
                .unwrap();
            assert!(matches!(
                archived,
                crate::working_copies::ArchiveOutcome::Archived { .. }
            ));
            sup.store
                .delete_session_archiving_memberships(origin, &[], &[])
                .await
                .unwrap();
            assert!(sup.store.session(origin).await.unwrap().is_none());
            assert!(!std::path::Path::new(&trust.project_path).exists());
            let rows = sup.store.working_copy_rows().await.unwrap();
            assert_eq!(
                rows.iter()
                    .find(|row| row.id == checkout_id)
                    .unwrap()
                    .allocation_state,
                crate::working_copies::AllocationState::Retired
            );
            drop(entry);
            records.push((checkout_id, preparation, trust));
        }
        let lock = &records[0].2.lock_path;
        assert!(records.iter().all(|(_, _, trust)| &trust.lock_path == lock));
        std::fs::create_dir(lock).unwrap();
        let config = &records[0].2.config_path;
        let before = std::fs::read(config).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&before).unwrap();
        for (_, _, trust) in &records {
            assert_eq!(
                value["projects"][&trust.project_path]["hasTrustDialogAccepted"],
                true
            );
        }
        drop(sup);

        let reopened = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            Supervisor::new_with_exe(state.path(), dummy_exe()),
        )
        .await
        .expect("constructor must skip the held Claude lock")
        .unwrap();
        let serving = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            super::super::core::tests::serve_until_answering(&reopened),
        )
        .await
        .expect("the second reload must also skip the held Claude lock");
        assert!(
            lock.is_dir(),
            "startup must not steal the fixture's vendor lock"
        );
        assert_eq!(std::fs::read(config).unwrap(), before);
        for (id, path, trust) in &records {
            assert_eq!(
                crate::launch::read_preparation_state(path, id)
                    .unwrap()
                    .unwrap()
                    .claude_trust
                    .as_ref(),
                Some(trust)
            );
        }
        serving.abort();
        assert!(serving.await.unwrap_err().is_cancelled());
        drop(reopened);

        std::fs::remove_dir(lock).unwrap();
        let _recovered = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(config).unwrap()).unwrap();
        assert_eq!(value["unrelated"], 42);
        for (id, path, trust) in &records {
            assert!(
                value["projects"][&trust.project_path]
                    .get("hasTrustDialogAccepted")
                    .is_none()
            );
            assert!(
                crate::launch::read_preparation_state(path, id)
                    .unwrap()
                    .unwrap()
                    .claude_trust
                    .is_none()
            );
        }
    }

    /// Retirement can commit just before a supervisor crash loses its worker.
    /// The persisted record recovers that edit before a free path can be
    /// allocated again, without re-running clone or preparation.
    #[farhelm_testtrace::test]
    async fn claude_trust_retired_record_recovers_at_startup() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let (entry, checkout_id, preparation, trust) = trusted_checkout(&sup, "trust-origin").await;
        let archived = sup
            .store
            .archive_move_working_copy(&checkout_id, None)
            .await
            .unwrap();
        assert!(matches!(
            archived,
            crate::working_copies::ArchiveOutcome::Archived { .. }
        ));
        sup.store
            .delete_session_archiving_memberships("trust-origin", &[], &[])
            .await
            .unwrap();
        assert!(!std::path::Path::new(&trust.project_path).exists());
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&trust.config_path).unwrap()).unwrap();
        assert_eq!(
            value["projects"][&trust.project_path]["hasTrustDialogAccepted"], true,
            "fixture simulates loss of the worker, not completed cleanup"
        );
        drop(entry);
        drop(sup);
        let _reopened = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&trust.config_path).unwrap()).unwrap();
        assert!(
            value["projects"][&trust.project_path]
                .get("hasTrustDialogAccepted")
                .is_none()
        );
        assert!(
            crate::launch::read_preparation_state(&preparation, &checkout_id)
                .unwrap()
                .unwrap()
                .claude_trust
                .is_none()
        );
    }

    /// A checkout the teardown saw as missing, whose absence no longer holds
    /// when Delete commits, is released with a notice instead of rolling the
    /// Delete back.
    ///
    /// Why it matters: the final transaction re-proves a missing source before dropping its record,
    /// and the filesystem can change in between (the folder reappears, the root is unmounted).
    /// Failing there would make an archive outcome block Delete after all, which R-0H21T rules out.
    /// Specified: settling the last reference to an allocated checkout whose
    /// folder is present (the state a reappeared folder leaves) deletes the session and the record,
    /// leaves the folder untouched, and reports the path as released late.
    #[farhelm_testtrace::test]
    async fn a_missing_checkout_that_reappears_before_commit_is_released_not_fatal() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let root = state.path().join("workroot");
        std::fs::create_dir_all(&root).expect("the checkout root");
        let checkout_id;
        {
            let conn = sup.store.conn.lock();
            let planned = crate::working_copies::record_planned(
                &conn,
                &crate::working_copies::PlannedWorkingCopy {
                    id: uuid::Uuid::new_v4().to_string(),
                    canonical_root: root.to_string_lossy().into_owned(),
                    repo_owner: "octo".to_string(),
                    repo_name: "back".to_string(),
                    original_basename: "back".to_string(),
                    origin_session_id: "s-back".to_string(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .expect("record the checkout plan");
            crate::working_copies::allocate(&conn, &planned.id, None)
                .expect("allocate the checkout");
            checkout_id = planned.id;
        }
        let path = root.join("back");
        std::fs::write(path.join("file.txt"), "contents").expect("seed the folder");
        seeded_session(&sup, "s-back", &path.to_string_lossy()).await;

        let settlement = sup
            .store
            .delete_session_archiving_memberships("s-back", &[], &[])
            .await
            .expect("the present folder is released, not a failed Delete");
        assert_eq!(settlement.late_released.len(), 1);
        let late = &settlement.late_released[0];
        for disposition in [CheckoutDisposition::Archive, CheckoutDisposition::Discard] {
            let notice = disposition.late_release_notice(&late.path);
            assert!(
                notice.contains(&late.path) && notice.contains("was missing"),
                "{notice}"
            );
            assert!(
                notice.contains("Check what it contains before deleting it"),
                "{notice}"
            );
            assert!(!notice.contains(&late.reason), "{notice}");
        }
        assert_eq!(
            settlement.late_released[0].path,
            path.to_string_lossy(),
            "the late release names the folder's recorded path"
        );
        assert!(sup.store.session("s-back").await.unwrap().is_none());
        assert!(
            !sup.store
                .working_copy_rows()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == checkout_id),
            "the checkout is released from Farhelm's management"
        );
        assert_eq!(
            std::fs::read_to_string(path.join("file.txt")).unwrap(),
            "contents",
            "the folder is untouched"
        );
    }

    /// A missing birth time can veto a move even after device and inode
    /// matched. Exercise the typed refusal without relying on the test
    /// machine's filesystem to omit creation times.
    #[farhelm_testtrace::test]
    fn a_move_refusal_only_suggests_deleting_a_verified_folder() {
        use crate::working_copies::WorkingCopyError as E;
        let path = PathBuf::from("/work/repo");
        for disposition in [CheckoutDisposition::Archive, CheckoutDisposition::Discard] {
            let cause = anyhow::Error::new(E::CreationTimeUnconfirmed { path: path.clone() })
                .context("archiving the checkout directory");
            let refusal = ArchiveSkipped::move_error(&cause, false, None).notice(
                "/work/repo",
                "/work",
                disposition,
            );
            assert!(refusal.contains("no creation time"), "{refusal}");
            assert!(
                !refusal.to_lowercase().contains("delete it yourself"),
                "{refusal}"
            );
            assert!(!refusal.contains("archive"), "{refusal}");

            // An old checkout can occupy the trash path. This refusal
            // doesn't vouch for the source, even on the first attempt.
            let overlap = anyhow::Error::new(E::ArchiveRootIsCheckout {
                path: PathBuf::from("/work/.farhelm-trash"),
                other_id: "other".into(),
            });
            let notice = ArchiveSkipped::move_error(&overlap, false, None).notice(
                "/work/repo",
                "/work",
                disposition,
            );
            assert!(
                notice.contains("trash folder overlaps another checkout"),
                "{notice}"
            );
            assert!(notice.contains("Check what it contains"), "{notice}");
            assert!(
                !notice.to_lowercase().contains("delete it yourself"),
                "{notice}"
            );

            let denied = anyhow::Error::new(E::RenameRefused {
                path: path.clone(),
                cause: std::io::Error::other("read-only disk"),
            });
            let notice = ArchiveSkipped::move_error(&denied, true, Some(Some("old-name".into())))
                .notice("/work/repo", "/work", disposition);
            assert!(
                notice.contains("read-only disk") && !notice.contains("old-name"),
                "{notice}"
            );
            assert!(!notice.contains("archive"), "{notice}");
            let disposable = disposition == CheckoutDisposition::Discard;
            assert_eq!(
                notice.contains("when the sandbox or container is deleted"),
                disposable
            );
            assert_eq!(notice.contains("Farhelm will not remove it"), !disposable);
            assert_eq!(notice.contains("moved to the trash"), !disposable);
        }
    }

    /// An interrupted move can already have succeeded. Replacing the
    /// checkout folder before recovery must preserve both possible paths
    /// in the notice without directing anyone to delete a stranger's files.
    /// A disconnected disk can hold the checkout at either location.
    #[farhelm_testtrace::test]
    async fn interrupted_move_with_a_replaced_or_missing_root_keeps_the_destination() {
        for replace in [false, true] {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            let root = state.path().join("workroot");
            std::fs::create_dir(&root).unwrap();
            let id = planted_checkout(&sup, &root, "repo", &["s-a"]);
            let entry = seeded_session(&sup, "s-a", root.join("repo").to_str().unwrap()).await;
            let changed = sup.store.conn.lock().execute(
                "UPDATE working_copies SET allocation_state = ?2, archive_destination = ?3 WHERE id = ?1",
                rusqlite::params![id, crate::working_copies::AllocationState::ArchivePending.as_str(), "repo-old"],
            ).unwrap();
            assert_eq!(
                changed, 1,
                "the interrupted move needs a journaled destination"
            );
            let parked = state.path().join("parked");
            std::fs::rename(&root, &parked).unwrap();
            if replace {
                std::fs::create_dir(&root).unwrap();
            }
            let deleted = sup
                .teardown_session(&entry, "s-a", test_admission(&sup).await)
                .await
                .unwrap_or_else(|_| panic!("the interrupted move must not block Delete"));
            let notice = deleted.notice.unwrap();
            let destination = root
                .join(crate::working_copies::ARCHIVE_DIR_NAME)
                .join("repo-old");
            assert!(
                notice.contains(&destination.display().to_string()),
                "{notice}"
            );
            assert!(
                notice.contains(&root.join("repo").display().to_string()),
                "{notice}"
            );
            assert!(
                !notice.to_lowercase().contains("delete it yourself"),
                "{notice}"
            );
            assert_eq!(notice.contains("is not there now"), !replace, "{notice}");
            if !replace {
                assert!(
                    notice.contains("the checkout may still be on that disk"),
                    "{notice}"
                );
            }
            assert!(parked.join("repo/file.txt").is_file());
        }
    }

    /// Plant one allocated managed checkout under `root`, named `name`,
    /// with `members` as its member sessions (the first is its origin), the
    /// way the archive tests below do, and return its registry id.
    fn planted_checkout(
        sup: &Supervisor,
        root: &std::path::Path,
        name: &str,
        members: &[&str],
    ) -> String {
        let conn = sup.store.conn.lock();
        let planned = crate::working_copies::record_planned(
            &conn,
            &crate::working_copies::PlannedWorkingCopy {
                id: uuid::Uuid::new_v4().to_string(),
                canonical_root: root.to_string_lossy().into_owned(),
                repo_owner: "octo".to_string(),
                repo_name: name.to_string(),
                original_basename: name.to_string(),
                origin_session_id: members[0].to_string(),
                root_identity: None,
                preparation_snapshot: None,
            },
        )
        .expect("record the checkout plan");
        let dir = crate::working_copies::allocate(&conn, &planned.id, None).expect("allocate it");
        std::fs::write(dir.canonical_path.join("file.txt"), "contents").expect("seed its contents");
        for member in &members[1..] {
            crate::working_copies::add_member(&conn, member, &planned.id).expect("attach a member");
        }
        planned.id
    }

    /// Why: the environment Delete removes a session's checkout without
    /// offering it back when other sessions keep the environment (the
    /// maintainer's 2026-11-12 decision), and skips the archive move when
    /// the environment is about to be destroyed; neither may take a checkout
    /// another session still uses. Spec: under `Discard`, a checkout with
    /// another member stays where it is and is not handed back for removal;
    /// the last reference is moved out of the way, not reported archived,
    /// and handed back so the trash remover can take it; under `Abandon`
    /// the last reference is not moved at all and the Delete says nothing
    /// about it.
    #[farhelm_testtrace::test]
    async fn environment_deletes_discard_or_abandon_only_a_checkouts_last_reference() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let root = state.path().join("workroot");
        std::fs::create_dir_all(&root).expect("the checkout root");
        let shared = planted_checkout(&sup, &root, "shared", &["s-a", "s-b"]);
        planted_checkout(&sup, &root, "alone", &["s-c"]);
        let shared_path = root.join("shared");
        let alone_path = root.join("alone");
        let entry_a = seeded_session(&sup, "s-a", &shared_path.to_string_lossy()).await;
        let entry_b = seeded_session(&sup, "s-b", &shared_path.to_string_lossy()).await;
        let entry_c = seeded_session(&sup, "s-c", &alone_path.to_string_lossy()).await;

        async fn delete(
            sup: &Arc<Supervisor>,
            entry: &SessionEntry,
            id: &str,
            disposition: CheckoutDisposition,
        ) -> farhelm_proto::SessionDeleteOutcome {
            let admission = test_admission(sup).await;
            let prepared = sup
                .prepare_teardown(entry, id, None)
                .await
                .unwrap_or_else(|_| panic!("prepare the delete of {id}"));
            sup.finish_teardown(entry, id, admission, prepared, disposition)
                .await
                .unwrap_or_else(|_| panic!("finish the delete of {id}"))
        }

        let first = delete(&sup, &entry_a, "s-a", CheckoutDisposition::Discard).await;
        assert_eq!(first.notice, None, "{:?}", first.notice);
        assert!(
            shared_path.join("file.txt").exists(),
            "the shared checkout stays put"
        );
        assert!(
            !sup.trash_remover.removing(),
            "nothing is queued for a shared checkout"
        );

        let last = delete(&sup, &entry_b, "s-b", CheckoutDisposition::Discard).await;
        assert!(
            !last.archived,
            "a discarded checkout is not reported archived"
        );
        assert_eq!(last.notice, None, "{:?}", last.notice);
        assert!(
            !shared_path.exists(),
            "the last reference is moved out of its place"
        );
        // Journaled and queued before the Delete returned: the remover
        // (which only `serve` runs) has it, and the trash lists it as being
        // removed rather than as an archive to restore.
        assert!(
            sup.trash_remover.removing(),
            "the discard is queued on the trash remover"
        );
        let listing = sup
            .list_checkout_trash(false)
            .await
            .expect("list the trash");
        assert!(
            listing
                .checkouts
                .iter()
                .all(|archive| archive.id != shared || archive.removing),
            "a discarded checkout is never listed as an ordinary archive: {listing:?}"
        );

        let sealed = delete(&sup, &entry_c, "s-c", CheckoutDisposition::Abandon).await;
        assert!(!sealed.archived);
        assert_eq!(
            sealed.notice, None,
            "nothing to tell about a doomed checkout"
        );
        assert!(
            alone_path.join("file.txt").exists(),
            "an abandoned checkout is not moved"
        );
    }

    /// Why: the Delete that discards a checkout journals the removal in the
    /// transaction that removes the session, and queues it a moment later. A
    /// trash listing in between found a removal that nothing was doing, saved
    /// that as a failure and left the user a notice about a checkout that was
    /// then removed as usual. Spec: with the Delete held in that window, the
    /// listing shows the checkout as being removed and reports nothing stuck;
    /// the released Delete completes without a notice, and a listing after it
    /// still reports nothing stuck.
    #[farhelm_testtrace::test]
    async fn a_listing_while_a_discard_is_being_queued_reports_no_failed_removal() {
        let (reached_tx, reached_rx) = oneshot::channel::<()>();
        let (release_tx, release_rx) = oneshot::channel::<()>();
        let reached = Arc::new(std::sync::Mutex::new(Some(reached_tx)));
        let release = Arc::new(tokio::sync::Mutex::new(Some(release_rx)));
        let gate: super::super::core::BoundaryGate = Arc::new(move || {
            let reached = Arc::clone(&reached);
            let release = Arc::clone(&release);
            Box::pin(async move {
                if let Some(tx) = reached.lock().expect("gate mutex").take() {
                    let _ = tx.send(());
                }
                if let Some(rx) = release.lock().await.take() {
                    let _ = rx.await;
                }
            })
        });
        let state = StateDir::new();
        let mut seams = host_seams();
        seams.faults.delete_discard_gate = Some(gate);
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            seams,
        )
        .await
        .expect("supervisor");
        let root = state.path().join("workroot");
        std::fs::create_dir_all(&root).expect("the checkout root");
        let checkout = planted_checkout(&sup, &root, "doomed", &["s-a"]);
        let entry = seeded_session(&sup, "s-a", &root.join("doomed").to_string_lossy()).await;
        let listed = async || {
            let listing = sup
                .list_checkout_trash(false)
                .await
                .expect("list the trash");
            let archive = listing
                .checkouts
                .iter()
                .find(|archive| archive.id == checkout)
                .cloned();
            (listing, archive)
        };

        let delete = tokio::spawn({
            let sup = Arc::clone(&sup);
            async move {
                let admission = test_admission(&sup).await;
                let prepared = sup
                    .prepare_teardown(&entry, "s-a", None)
                    .await
                    .unwrap_or_else(|_| panic!("prepare the delete"));
                sup.finish_teardown(
                    &entry,
                    "s-a",
                    admission,
                    prepared,
                    CheckoutDisposition::Discard,
                )
                .await
                .unwrap_or_else(|_| panic!("finish the delete"))
            }
        });
        tokio::time::timeout(std::time::Duration::from_secs(30), reached_rx)
            .await
            .expect("the delete must reach the window before queueing")
            .expect("the gate reports arrival");
        assert!(
            !sup.trash_remover.removing(),
            "test premise: the removal is journaled but not queued yet"
        );
        let (listing, archive) = listed().await;
        let archive = archive.expect("test premise: the journaled checkout is listed");
        assert!(
            archive.removing && archive.stuck.is_none() && listing.issues.is_empty(),
            "a removal about to be queued is not a failed one: {listing:?}"
        );

        release_tx.send(()).expect("the delete waits at the gate");
        let deleted = delete.await.expect("the delete task");
        assert_eq!(deleted.notice, None, "{:?}", deleted.notice);
        let (listing, archive) = listed().await;
        assert!(
            archive.is_none_or(|archive| archive.stuck.is_none()),
            "nothing recorded a failed removal: {listing:?}"
        );
    }

    /// Fail the move only after Delete has journaled it. An earlier
    /// refusal could leave an ordinary archive or even a live session,
    /// neither of which exercises the handoff to the remover. Even if
    /// that handoff fails, the folder is still scheduled for removal
    /// and must not be offered as a checkout left for the user.
    async fn discard_with_fault(
        state: &StateDir,
        root: &std::path::Path,
        fault: impl Fn() + Send + Sync + 'static,
    ) -> (Arc<Supervisor>, String, String) {
        std::fs::create_dir(root).unwrap();
        let mut seams = host_seams();
        seams.faults.delete_discard_gate = Some(Arc::new(move || {
            fault();
            Box::pin(async {})
        }));
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            seams,
        )
        .await
        .unwrap();
        let checkout = planted_checkout(&sup, root, "repo", &["s-a"]);
        let entry = seeded_session(&sup, "s-a", root.join("repo").to_str().unwrap()).await;
        let admission = test_admission(&sup).await;
        let prepared = sup
            .prepare_teardown(&entry, "s-a", None)
            .await
            .unwrap_or_else(|_| panic!("prepare the delete"));
        let deleted = sup
            .finish_teardown(
                &entry,
                "s-a",
                admission,
                prepared,
                CheckoutDisposition::Discard,
            )
            .await
            .unwrap_or_else(|_| panic!("finish the delete"));
        assert!(
            deleted.notice_paths.is_empty(),
            "Trash still owns this checkout"
        );
        (
            sup,
            checkout,
            deleted.notice.expect("discard failure notice"),
        )
    }

    /// A failed read of the retained sessions prevents the whole batch
    /// from starting. Even without an individual move result, Trash must
    /// give the same reason as Delete on the very first listing.
    #[farhelm_testtrace::test]
    async fn a_failed_session_path_read_is_listed_on_the_discarded_checkout() {
        let state = StateDir::new();
        let db = state.path().join("supervisor.db");
        let (sup, checkout, notice) =
            discard_with_fault(&state, &state.path().join("workroot"), move || {
                // Leave the checkout registry readable so that only the
                // prerequisite read fails, independently of the trash listing.
                let conn = rusqlite::Connection::open(&db).unwrap();
                conn.execute_batch(
                    "ALTER TABLE sessions RENAME COLUMN canonical_cwd TO hidden_cwd",
                )
                .unwrap();
                let error = crate::store::session_directory_entries(&conn).unwrap_err();
                assert!(format!("{error:#}").contains("canonical_cwd"), "{error:#}");
            })
            .await;
        let listing = sup.list_checkout_trash(false).await.unwrap();
        assert!(
            listing.issues.is_empty() && !listing.removing,
            "{listing:?}"
        );
        assert_eq!(listing.checkouts.len(), 1);
        let row = &listing.checkouts[0];
        assert_eq!(row.id, checkout);
        assert!(!row.removing);
        let failure = row.stuck.as_ref().unwrap();
        assert!(failure.reason.contains("canonical_cwd"), "{failure:?}");
        assert!(notice.contains(&failure.reason), "{notice}");
    }

    /// The Delete has committed by the time the move fails. The first
    /// listing must have the reason even though nothing was queued. A
    /// refused Retry must replace that reason on the same checkout.
    #[farhelm_testtrace::test]
    async fn a_failed_discard_move_and_retry_each_show_their_own_reason() {
        let state = StateDir::new();
        let root = state.path().join("workroot");
        let parked = state.path().join("parked");
        // Swap out the root after journaling. Unlike chmod, this refuses
        // the move even when the test has permission to write anywhere.
        let (sup, checkout, notice) = discard_with_fault(&state, &root, {
            let root = root.clone();
            let parked = parked.clone();
            move || {
                std::fs::rename(&root, &parked).unwrap();
                std::fs::create_dir(&root).unwrap();
            }
        })
        .await;
        let first = sup.list_checkout_trash(false).await.unwrap();
        assert!(first.issues.is_empty() && !first.removing, "{first:?}");
        assert_eq!(first.checkouts.len(), 1);
        let row = &first.checkouts[0];
        assert_eq!(row.id, checkout);
        assert!(!row.removing);
        let failure = row.stuck.as_ref().unwrap();
        assert!(failure.reason.contains("no longer matches"), "{failure:?}");
        assert!(!notice.contains("identity mismatch"), "{notice}");
        assert!(notice.contains("when this host's Farhelm supervisor next starts"));
        assert!(notice.contains(&failure.reason));
        assert!(failure.at > 0);

        // Restore the real root, then exercise a different refusal by
        // protecting the original archive with a retained session.
        std::fs::remove_dir(&root).unwrap();
        std::fs::rename(&parked, &root).unwrap();
        let archive = root
            .join(crate::working_copies::ARCHIVE_DIR_NAME)
            .join(&row.name);
        assert!(archive.join("file.txt").is_file());
        seeded_session(&sup, "s-b", archive.to_str().unwrap()).await;
        let paths = crate::store::session_directory_entries(&sup.store.conn.lock()).unwrap();
        assert!(paths.iter().any(|entry| entry.paths.contains(&archive)));
        // No worker runs in this fixture. An erroneously accepted Retry
        // would wait forever for the worker to pick up the checkout.
        let retry = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            sup.delete_checkout_trash(vec![checkout.clone()]),
        )
        .await
        .unwrap_or_else(|_| panic!("Retry stalled, archive exists={}", archive.exists()))
        .unwrap();
        assert!(retry.removed.is_empty());
        assert_eq!(retry.issues.len(), 1);
        assert!(
            retry.issues[0]
                .message
                .contains("The session 's-b' still uses this folder. Delete that session first.")
        );
        let second = sup.list_checkout_trash(false).await.unwrap();
        assert!(second.issues.is_empty() && !second.removing, "{second:?}");
        assert_eq!(second.checkouts.len(), 1);
        let row = &second.checkouts[0];
        assert_eq!(row.id, checkout);
        assert!(!row.removing);
        assert_eq!(row.stuck.as_ref().unwrap().reason, retry.issues[0].message);
    }

    /// Why: a crash right after the environment Delete's final transaction
    /// must not leave a discarded checkout behind as an ordinary archive the
    /// user is offered back, nor lose the removal for good. Spec: once the
    /// transaction that removes the session commits, with nothing after it
    /// run (the archive moved, the session's row deleted with the checkout in
    /// the discard list), the registry row is journaled for removal, a trash
    /// listing shows it as being removed, and startup's recovery picks it up.
    #[farhelm_testtrace::test]
    async fn a_discarded_checkout_is_journaled_in_the_deleting_transaction() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let root = state.path().join("workroot");
        std::fs::create_dir_all(&root).expect("the checkout root");
        let id = planted_checkout(&sup, &root, "doomed", &["s-a"]);
        seeded_session(&sup, "s-a", &root.join("doomed").to_string_lossy()).await;

        // The two steps `finish_teardown` takes before the boundary: the
        // checked move into the trash, then the deleting transaction.
        let registry = sup.store.working_copy_rows().await.expect("registry");
        let row = registry
            .iter()
            .find(|row| row.id == id)
            .expect("the planted row")
            .clone();
        let moved = sup
            .archive_last_reference(&row, &registry, "s-a")
            .await
            .unwrap_or_else(|_| panic!("move the checkout into the trash"));
        assert!(moved, "premise: the checkout moved into the trash");
        sup.store
            .delete_session_archiving_memberships("s-a", &[], std::slice::from_ref(&id))
            .await
            .expect("the deleting transaction");

        let journaled = crate::working_copies::get_working_copy(&sup.store.conn.lock(), &id)
            .expect("read the row")
            .expect("the retired row stays until its removal finishes");
        assert!(
            crate::checkout_trash::is_removing(&journaled),
            "the removal is journaled in the same transaction: {journaled:?}"
        );
        let listing = crate::checkout_trash::list(&sup.store.conn, false).expect("list the trash");
        assert!(
            listing
                .checkouts
                .iter()
                .all(|archive| archive.id != id || archive.removing),
            "never listed as an ordinary archive: {listing:?}"
        );
        let resumed =
            crate::checkout_trash::resume_retirements(&sup.store.conn, &[], &mut |_, _| {});
        assert_eq!(resumed, vec![id], "startup carries the removal on");
    }

    /// E1 (Design E): the last-reference delete archives the checkout —
    /// exact contents appear ONCE under .farhelm-trash,
    /// the source path is gone, the registry row retires — while a
    /// multi-member delete moves NOTHING, and an unmanaged directory is
    /// never touched.
    ///
    /// Preparation state and its lock survive owner deletion with a borrower
    /// and a failed last Delete; successful final retirement removes both.
    /// This keeps cleanup tied to durable checkout lifetime.
    ///
    /// The fixture plants registry rows through the SAME `&Connection`
    /// primitives production composes (`record_planned` + `allocate` +
    /// `add_member`), so `allocate`'s exclusive mkdir and identity capture
    /// are the real ones.
    #[farhelm_testtrace::test]
    async fn deleting_the_last_reference_archives_and_other_members_hold_the_directory() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let root = state.path().join("workroot");
        std::fs::create_dir_all(&root).expect("the checkout root");
        let team_id;
        {
            let conn = sup.store.conn.lock();
            let team = crate::working_copies::record_planned(
                &conn,
                &crate::working_copies::PlannedWorkingCopy {
                    id: uuid::Uuid::new_v4().to_string(),
                    canonical_root: root.to_string_lossy().into_owned(),
                    repo_owner: "octo".to_string(),
                    repo_name: "team".to_string(),
                    original_basename: "team".to_string(),
                    origin_session_id: "s-a".to_string(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .expect("record the team checkout plan");
            let team_dir = crate::working_copies::allocate(&conn, &team.id, None)
                .expect("allocate the team checkout");
            crate::working_copies::add_member(&conn, "s-b", &team.id)
                .expect("attach the second member");
            team_id = team.id;
            let nested = crate::working_copies::record_planned(
                &conn,
                &crate::working_copies::PlannedWorkingCopy {
                    id: uuid::Uuid::new_v4().to_string(),
                    canonical_root: root.to_string_lossy().into_owned(),
                    repo_owner: "octo".to_string(),
                    repo_name: "nested".to_string(),
                    original_basename: "nested".to_string(),
                    origin_session_id: "s-c".to_string(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .expect("record the nested checkout plan");
            crate::working_copies::allocate(&conn, &nested.id, None)
                .expect("allocate the nested checkout");
            std::fs::write(team_dir.canonical_path.join("file.txt"), "contents")
                .expect("seed the checkout's contents");
        }
        let team_path = root.join("team");
        let nested_path = root.join("nested");
        let unmanaged = root.join("unmanaged");
        std::fs::create_dir_all(&unmanaged).expect("the unmanaged directory");
        std::fs::write(unmanaged.join("keep.txt"), "keep").expect("seed the stranger");

        let entry_a = seeded_session(&sup, "s-a", &team_path.to_string_lossy()).await;
        let _entry_b = seeded_session(&sup, "s-b", &team_path.to_string_lossy()).await;
        let entry_c = seeded_session(&sup, "s-c", &nested_path.to_string_lossy()).await;
        let (preparation, preparation_lock) = preparation_files(state.path(), &team_id);
        let prepared_bytes = std::fs::read(&preparation).unwrap();
        assert_eq!(std::fs::read(&preparation).unwrap(), prepared_bytes);
        assert!(preparation_lock.is_file());
        assert_eq!(
            sup.store.working_copy_member_count(&team_id).await.unwrap(),
            2
        );

        // Delete A: B still holds the checkout — no move, row gone, path
        // unchanged, membership down to one.
        let first = sup
            .teardown_session(&entry_a, "s-a", test_admission(&sup).await)
            .await
            .unwrap_or_else(|_| panic!("delete the first member"));
        assert!(!first.archived, "another member keeps the checkout live");
        assert!(
            team_path.join("file.txt").exists(),
            "a delete that leaves another member must not move the checkout"
        );
        assert!(
            sup.store.session("s-a").await.expect("read").is_none(),
            "the first member's row is gone"
        );
        assert_eq!(
            sup.store
                .working_copy_member_count(&team_id)
                .await
                .expect("member count"),
            1,
            "the surviving member keeps its membership"
        );
        assert_eq!(std::fs::read(&preparation).unwrap(), prepared_bytes);
        assert!(preparation_lock.is_file());

        // Delete B: last reference — archive, source gone, retired record.
        let entry_b = sup
            .sessions
            .lock()
            .await
            .get("s-b")
            .cloned()
            .expect("the surviving member reloads");
        let last = sup
            .teardown_session(&entry_b, "s-b", test_admission(&sup).await)
            .await
            .unwrap_or_else(|_| panic!("delete the last member"));
        assert!(
            last.archived,
            "only the last-reference Delete earns an archive cue"
        );
        assert!(!preparation.exists());
        assert!(!preparation_lock.exists());
        assert!(
            !team_path.exists(),
            "the last-reference delete vacates the source path"
        );
        let archive_root = root.join(crate::working_copies::ARCHIVE_DIR_NAME);
        let archived: Vec<_> = std::fs::read_dir(&archive_root)
            .expect("the archive directory")
            .collect();
        assert_eq!(
            archived.len(),
            1,
            "the checkout's contents appear exactly once in the archive"
        );
        assert!(
            archived[0]
                .as_ref()
                .unwrap()
                .path()
                .join("file.txt")
                .exists(),
            "the contents moved, not copied-and-dropped"
        );
        let team_row = sup
            .store
            .working_copy_rows()
            .await
            .expect("read the registry")
            .into_iter()
            .find(|row| row.id == team_id)
            .expect("the archived row survives as evidence history");
        assert_eq!(
            team_row.allocation_state,
            crate::working_copies::AllocationState::Retired,
            "the settled archive retires its record"
        );

        // Delete C: the second checkout archives the same way.
        sup.teardown_session(&entry_c, "s-c", test_admission(&sup).await)
            .await
            .unwrap_or_else(|_| panic!("delete the nested checkout's last member"));
        assert!(
            !nested_path.exists(),
            "the nested checkout's source is gone"
        );
        assert_eq!(
            std::fs::read_dir(&archive_root)
                .expect("the archive directory")
                .count(),
            2,
            "each checkout is archived exactly once"
        );

        // The unmanaged directory is untouched, always.
        assert!(
            unmanaged.join("keep.txt").exists(),
            "an unrelated unmanaged directory is never moved or removed"
        );
    }

    /// E2/E3 shared premise, fail-closed arm: a foreign object at a managed
    /// checkout's recorded source refuses the delete's move, retains the
    /// session row, and leaves the stranger untouched.
    #[farhelm_testtrace::test]
    async fn deleting_refuses_to_move_a_stranger_at_the_recorded_source() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let root = state.path().join("workroot");
        std::fs::create_dir_all(&root).expect("the checkout root");
        let checkout_id;
        {
            let conn = sup.store.conn.lock();
            let plan = crate::working_copies::record_planned(
                &conn,
                &crate::working_copies::PlannedWorkingCopy {
                    id: uuid::Uuid::new_v4().to_string(),
                    canonical_root: root.to_string_lossy().into_owned(),
                    repo_owner: "octo".to_string(),
                    repo_name: "swap".to_string(),
                    original_basename: "swap".to_string(),
                    origin_session_id: "s-swap".to_string(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .expect("record the checkout plan");
            let accepted = crate::working_copies::allocate(&conn, &plan.id, None)
                .expect("allocate the checkout");
            checkout_id = plan.id;
            // The stranger replaces the checkout after capture: identity
            // evidence now disagrees, and the delete must not move it. A
            // plain remove+recreate can be silently RE-IDENTIFIED by the
            // filesystem (freed inode numbers are reused immediately), so
            // the stranger is created only once its (dev,ino) provably
            // differs from the captured identity — retrying through filler
            // directories otherwise.
            std::fs::remove_dir_all(&accepted.canonical_path).expect("vacate the source");
            // Fillers are KEPT (removed only after the stranger differs):
            // removing them as we go would hand the freed low inode number
            // straight back to the next allocation and the loop would
            // never advance on a lowest-free allocator.
            let mut filler_root = accepted
                .canonical_path
                .parent()
                .unwrap()
                .join("stranger-fx");
            let mut made_fillers = 0usize;
            let mut differs = false;
            for _ in 0..64 {
                std::fs::create_dir_all(&accepted.canonical_path).expect("plant the stranger");
                let stranger =
                    std::fs::symlink_metadata(&accepted.canonical_path).expect("stat the stranger");
                use std::os::unix::fs::MetadataExt as _;
                if (stranger.dev(), stranger.ino()) != accepted.identity {
                    differs = true;
                    break;
                }
                std::fs::remove_dir_all(&accepted.canonical_path)
                    .expect("retry past an inode-number reuse");
                std::fs::create_dir_all(filler_root.join(format!("f{made_fillers}")))
                    .expect("consume an inode number");
                made_fillers += 1;
                filler_root = filler_root.join(format!("n{made_fillers}"));
            }
            // A filesystem that immediately gives the stranger a different
            // inode never needed fillers and has no filler directory to remove.
            if made_fillers != 0 {
                std::fs::remove_dir_all(
                    accepted
                        .canonical_path
                        .parent()
                        .unwrap()
                        .join("stranger-fx"),
                )
                .expect("drop the identity shifters");
            }
            assert!(
                differs,
                "the fixture could not mint a stranger with a different identity"
            );
        }
        let entry = seeded_session(&sup, "s-swap", &root.join("swap").to_string_lossy()).await;
        let result = sup
            .teardown_session(&entry, "s-swap", test_admission(&sup).await)
            .await;
        // Archiving never blocks Delete (R-0H21T):
        // the session goes, the checkout is released, and the reply names
        // the folder left in place. What must never happen is the move.
        let Ok(farhelm_proto::SessionDeleteOutcome {
            notice: Some(notice),
            archived: false,
            ..
        }) = result
        else {
            panic!("a foreign object at the recorded source still deletes, with a notice");
        };
        assert!(
            notice.contains(&root.join("swap").display().to_string())
                && !notice.contains("archive")
                && !notice.to_lowercase().contains("delete it yourself")
                && notice.contains("Check what it contains"),
            "the notice names the folder left in place: {notice}"
        );
        assert!(
            sup.store.session("s-swap").await.expect("read").is_none(),
            "the session is deleted"
        );
        assert!(
            !sup.store
                .working_copy_rows()
                .await
                .expect("read the registry")
                .into_iter()
                .any(|row| row.id == checkout_id),
            "the checkout is released from Farhelm's management"
        );
        assert!(
            root.join("swap").exists(),
            "the stranger at the recorded path is untouched"
        );
    }

    /// Planned rows deliberately lack an accepted path. Explicit Delete must
    /// still name the candidate it leaves untouched, without adopting its inode
    /// or treating that diagnostic path as authority to archive unknown content.
    ///
    /// The name goes into the Delete's own notice and its list of paths
    /// for copying as well as the log. R-74JV4
    /// makes the user, who deleted the session from
    /// the UI and never sees the supervisor log, the one who must learn a
    /// folder was left behind.
    #[farhelm_testtrace::test]
    async fn deleting_an_unresolved_plan_names_and_preserves_the_unknown_path() {
        use std::os::unix::fs::MetadataExt;
        let capture = farhelm_testtrace::current_capture().expect("test capture");
        let state = StateDir::new();
        let root = state.path().join("workroot");
        let unknown = root.join("unknown");
        std::fs::create_dir_all(&unknown).unwrap();
        std::fs::write(unknown.join("payload"), b"not adopted").unwrap();
        let identity = std::fs::symlink_metadata(&unknown).unwrap();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let entry = seeded_session(&sup, "planned-origin", unknown.to_str().unwrap()).await;
        let checkout_id = uuid::Uuid::new_v4().to_string();
        {
            let conn = sup.store.conn.lock();
            let plan = crate::working_copies::record_planned(
                &conn,
                &crate::working_copies::PlannedWorkingCopy {
                    id: checkout_id.clone(),
                    canonical_root: root.to_str().unwrap().into(),
                    repo_owner: "acme".into(),
                    repo_name: "unknown".into(),
                    original_basename: "unknown".into(),
                    origin_session_id: "planned-origin".into(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .unwrap();
            assert!(plan.canonical_path.is_none() && plan.path_identity.is_none());
            crate::working_copies::add_member(&conn, "planned-origin", &checkout_id).unwrap();
            conn.execute(
                "UPDATE sessions SET canonical_cwd = NULL WHERE id = 'planned-origin'",
                [],
            )
            .unwrap();
        }
        assert_eq!(
            sup.store
                .working_copy_member_count(&checkout_id)
                .await
                .unwrap(),
            1
        );
        let Ok(farhelm_proto::SessionDeleteOutcome {
            notice: Some(notice),
            notice_paths,
            archived: false,
            ..
        }) = sup
            .teardown_session(&entry, "planned-origin", test_admission(&sup).await)
            .await
        else {
            panic!("explicit Delete retires only the unresolved metadata, with a notice");
        };
        assert_eq!(notice_paths, [unknown.to_str().unwrap()]);
        assert!(
            notice.contains(unknown.to_str().unwrap()) && notice.contains("left untouched"),
            "the Delete's own result names the preserved path: {notice}"
        );
        let warnings = capture
            .matching("delete retired an unresolved checkout plan")
            .unwrap();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].level, "WARN");
        assert_eq!(
            warnings[0].fields.get("path").map(String::as_str),
            unknown.to_str()
        );
        assert_eq!(
            warnings[0].fields.get("session").map(String::as_str),
            Some("planned-origin")
        );
        assert!(sup.store.session("planned-origin").await.unwrap().is_none());
        assert_eq!(
            sup.store
                .working_copy_member_count(&checkout_id)
                .await
                .unwrap(),
            0
        );
        assert!(sup.store.working_copy_rows().await.unwrap().is_empty());
        let after = std::fs::symlink_metadata(&unknown).unwrap();
        assert_eq!((after.dev(), after.ino()), (identity.dev(), identity.ino()));
        assert_eq!(
            std::fs::read(unknown.join("payload")).unwrap(),
            b"not adopted"
        );
        assert!(!root.join(crate::working_copies::ARCHIVE_DIR_NAME).exists());
    }

    /// Startup must refuse an otherwise valid pending archive when its path
    /// overlaps another active record. A separate nonoverlapping fixture proves
    /// that matching identities and the journal really permit ordinary recovery.
    #[farhelm_testtrace::test]
    async fn startup_archive_recovery_preserves_overlapping_registry_evidence() {
        use std::os::unix::fs::MetadataExt;
        for overlapping in [true, false] {
            let state = StateDir::new();
            let root = state.path().join("workroot");
            std::fs::create_dir(&root).unwrap();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            let mut allocated = Vec::new();
            for (id, basename, checkout_root) in [
                ("outer-origin", "outer", root.clone()),
                (
                    "inner-origin",
                    "inner",
                    if overlapping {
                        root.join("outer")
                    } else {
                        root.clone()
                    },
                ),
            ] {
                let accepted = {
                    let conn = sup.store.conn.lock();
                    let plan = crate::working_copies::record_planned(
                        &conn,
                        &crate::working_copies::PlannedWorkingCopy {
                            id: uuid::Uuid::new_v4().to_string(),
                            canonical_root: checkout_root.to_str().unwrap().into(),
                            repo_owner: "acme".into(),
                            repo_name: basename.into(),
                            original_basename: basename.into(),
                            origin_session_id: id.into(),
                            root_identity: None,
                            preparation_snapshot: None,
                        },
                    )
                    .unwrap();
                    crate::working_copies::allocate(&conn, &plan.id, None).unwrap()
                };
                seeded_session(&sup, id, accepted.canonical_path.to_str().unwrap()).await;
                std::fs::write(accepted.canonical_path.join("payload"), basename).unwrap();
                allocated.push(accepted);
            }
            let outer = &allocated[0];
            let inner = &allocated[1];
            let archive_root = root.join(crate::working_copies::ARCHIVE_DIR_NAME);
            let destination = archive_root.join("outer-journaled");
            {
                let conn = sup.store.conn.lock();
                assert_eq!(conn.execute(
                    "UPDATE working_copies SET allocation_state = 'archive_pending', archive_destination = 'outer-journaled' WHERE id = ?1",
                    [&outer.row.id],
                ).unwrap(), 1);
            }
            let before = sup.store.working_copy_rows().await.unwrap();
            assert_eq!(before.len(), 2);
            for accepted in &allocated {
                assert_eq!(
                    crate::working_copies::verify_identity(&accepted.row).unwrap(),
                    crate::working_copies::IdentityStatus::Matches
                );
                assert!(crate::working_copies::verified_root(&accepted.row).is_ok());
            }
            let memberships = (
                sup.store
                    .member_working_copies_all("outer-origin")
                    .await
                    .unwrap()
                    .len(),
                sup.store
                    .member_working_copies_all("inner-origin")
                    .await
                    .unwrap()
                    .len(),
            );
            assert!(!archive_root.exists());
            drop(sup);
            let reopened = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            assert!(
                reopened.owns_state_dir(),
                "recovery must own the state directory"
            );
            let after = reopened.store.working_copy_rows().await.unwrap();
            assert_eq!(after.len(), before.len());
            for row in before {
                let retained = after
                    .iter()
                    .find(|candidate| candidate.id == row.id)
                    .unwrap();
                assert_eq!(retained.allocation_state, row.allocation_state);
                assert_eq!(retained.archive_destination, row.archive_destination);
                assert_eq!(retained.path_identity, row.path_identity);
                assert_eq!(retained.canonical_path, row.canonical_path);
            }
            assert_eq!(
                reopened
                    .store
                    .member_working_copies_all("outer-origin")
                    .await
                    .unwrap()
                    .len(),
                memberships.0
            );
            assert_eq!(
                reopened
                    .store
                    .member_working_copies_all("inner-origin")
                    .await
                    .unwrap()
                    .len(),
                memberships.1
            );
            assert!(
                reopened
                    .store
                    .session("outer-origin")
                    .await
                    .unwrap()
                    .is_some()
            );
            assert!(
                reopened
                    .store
                    .session("inner-origin")
                    .await
                    .unwrap()
                    .is_some()
            );
            let surviving_outer = if overlapping {
                assert!(
                    !archive_root.exists(),
                    "refusal precedes archive directory creation"
                );
                outer.canonical_path.clone()
            } else {
                assert!(!outer.canonical_path.exists());
                assert_eq!(std::fs::read_dir(&archive_root).unwrap().count(), 1);
                destination
            };
            let metadata = std::fs::metadata(&surviving_outer).unwrap();
            assert_eq!((metadata.dev(), metadata.ino()), outer.identity);
            assert_eq!(
                std::fs::read(surviving_outer.join("payload")).unwrap(),
                b"outer"
            );
            let metadata = std::fs::metadata(&inner.canonical_path).unwrap();
            assert_eq!((metadata.dev(), metadata.ino()), inner.identity);
            assert_eq!(
                std::fs::read(inner.canonical_path.join("payload")).unwrap(),
                b"inner"
            );
        }
    }

    /// A moved or replaced checkout root never makes Delete touch the
    /// checkout, and never blocks the Delete either.
    ///
    /// Why it matters: a removed, recreated or symlink-swapped root used to
    /// make every Delete (and restart) of the session fail forever. R-0H21T
    /// makes archiving never block Delete; the
    /// safety that remains is that the checkout, wherever it now lives, is
    /// neither moved nor treated as gone. Specified: the delete succeeds with
    /// a notice, the checkout's record is released, and the real checkout
    /// under the moved root is untouched.
    #[farhelm_testtrace::test]
    async fn deleting_with_a_replaced_root_releases_the_checkout_untouched() {
        use std::os::unix::fs::MetadataExt;
        for replacement in ["empty", "symlink", "absent", "link-to-original"] {
            let state = StateDir::new();
            let root = state.path().join("workroot");
            let parked = state.path().join("parked");
            let foreign = state.path().join("foreign");
            std::fs::create_dir(&root).unwrap();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            let checkout_id = uuid::Uuid::new_v4().to_string();
            let accepted = {
                let conn = sup.store.conn.lock();
                crate::working_copies::record_planned(
                    &conn,
                    &crate::working_copies::PlannedWorkingCopy {
                        id: checkout_id.clone(),
                        canonical_root: root.to_str().unwrap().into(),
                        repo_owner: "acme".into(),
                        repo_name: "bar".into(),
                        original_basename: "bar".into(),
                        origin_session_id: "missing-origin".into(),
                        root_identity: None,
                        preparation_snapshot: None,
                    },
                )
                .unwrap();
                crate::working_copies::allocate(&conn, &checkout_id, None).unwrap()
            };
            seeded_session(&sup, "missing-origin", root.join("bar").to_str().unwrap()).await;
            let (preparation, preparation_lock) = preparation_files(state.path(), &checkout_id);
            std::fs::write(root.join("bar/payload"), b"owned bytes").unwrap();
            std::fs::rename(&root, &parked).unwrap();
            if replacement == "symlink" {
                std::fs::create_dir(&foreign).unwrap();
                std::os::unix::fs::symlink(&foreign, &root).unwrap();
            } else if replacement == "empty" {
                std::fs::create_dir(&root).unwrap();
            } else if replacement == "link-to-original" {
                // The original checkout is still reachable. Only its
                // parent fails the no-follow check, so name that parent.
                std::os::unix::fs::symlink(&parked, &root).unwrap();
                assert!(matches!(
                    crate::working_copies::verify_identity(&accepted.row).unwrap(),
                    crate::working_copies::IdentityStatus::Matches
                ));
                assert!(matches!(
                    crate::working_copies::verified_root(&accepted.row),
                    Err(crate::working_copies::WorkingCopyError::IdentityMismatch { path }) if path == root
                ));
            }
            let entry = sup
                .sessions
                .lock()
                .await
                .get("missing-origin")
                .cloned()
                .unwrap();
            // Archiving never blocks Delete (R-0H21T): a replaced root
            // completes the delete with a notice and releases the checkout. What must never happen
            // is treating the checkout as gone and touching it, wherever it now lives.
            let Ok(farhelm_proto::SessionDeleteOutcome {
                notice: Some(notice),
                archived: false,
                ..
            }) = sup
                .teardown_session(&entry, "missing-origin", test_admission(&sup).await)
                .await
            else {
                panic!("a replaced root still deletes the session, with a notice");
            };
            if replacement == "link-to-original" {
                assert!(
                    notice.contains(&format!(
                        "the folder at {} is not the one Farhelm recorded",
                        root.display()
                    )),
                    "{notice}"
                );
                assert!(
                    !notice.to_lowercase().contains("delete it yourself"),
                    "{notice}"
                );
            } else {
                let missing = if replacement == "absent" {
                    format!("The checkout folder {}", root.display())
                } else {
                    format!("The checkout at {}", root.join("bar").display())
                };
                assert!(
                    notice.contains(&format!("{missing} is not there now")),
                    "{notice}"
                );
                assert!(
                    notice.contains("bar") && notice.contains("nothing was moved"),
                    "{notice}"
                );
                assert!(
                    !notice.contains("stays where it is") && !notice.contains("alone"),
                    "{notice}"
                );
            }
            assert!(sup.store.session("missing-origin").await.unwrap().is_none());
            assert!(
                !sup.store
                    .working_copy_rows()
                    .await
                    .unwrap()
                    .iter()
                    .any(|row| row.id == checkout_id),
                "the checkout is released from Farhelm's management"
            );
            let metadata = std::fs::metadata(parked.join("bar")).unwrap();
            assert_eq!(
                (metadata.dev(), metadata.ino()),
                accepted.identity,
                "the real checkout under the moved root is untouched"
            );
            assert_eq!(
                std::fs::read(parked.join("bar/payload")).unwrap(),
                b"owned bytes"
            );
            assert!(!root.join(crate::working_copies::ARCHIVE_DIR_NAME).exists());
            assert!(
                !parked
                    .join(crate::working_copies::ARCHIVE_DIR_NAME)
                    .exists()
            );
            let _ = (&preparation, &preparation_lock);
        }
    }

    /// An interrupted archive refused for overlapping registry records still
    /// completes the Delete with a notice naming its journaled destination.
    ///
    /// Why it matters: the overlap makes any further move unsafe, but the
    /// interrupted rename may already have happened, and Delete forgets the
    /// record right after. Saying the checkout stayed at its source would
    /// hide where it went. Specified: with a pending archive whose rename
    /// completed and another active record overlapping its path, Delete
    /// succeeds, both folders are untouched, the notice names the journaled
    /// destination and does not claim the checkout stayed put, and the
    /// checkout is released.
    #[farhelm_testtrace::test]
    async fn an_overlap_refusal_of_a_pending_archive_names_its_destination() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let root = state.path().join("workroot");
        std::fs::create_dir(&root).unwrap();
        let archive_root = root.join(crate::working_copies::ARCHIVE_DIR_NAME);
        std::fs::create_dir(&archive_root).unwrap();
        let source = root.join("checkout");
        let destination = archive_root.join("checkout-journaled");
        let checkout_id = uuid::Uuid::new_v4().to_string();
        {
            let conn = sup.store.conn.lock();
            for (id, basename, origin) in [
                (checkout_id.as_str(), "checkout", "overlapped"),
                ("overlapping", "other", "other-origin"),
            ] {
                crate::working_copies::record_planned(
                    &conn,
                    &crate::working_copies::PlannedWorkingCopy {
                        id: id.to_string(),
                        canonical_root: root.to_str().unwrap().into(),
                        repo_owner: "acme".into(),
                        repo_name: basename.into(),
                        original_basename: basename.into(),
                        origin_session_id: origin.into(),
                        root_identity: None,
                        preparation_snapshot: None,
                    },
                )
                .unwrap();
                crate::working_copies::allocate(&conn, id, None).unwrap();
            }
            // Corrupt evidence the admission rule never produces: another
            // active record inside this checkout's path.
            conn.execute(
                "UPDATE working_copies SET canonical_path = ?2 WHERE id = ?1",
                rusqlite::params![
                    "overlapping",
                    source.join("inner").to_string_lossy().into_owned()
                ],
            )
            .unwrap();
            // An interrupted archive whose rename went through.
            conn.execute(
                "UPDATE working_copies SET allocation_state = ?2, archive_destination = ?3 \
                 WHERE id = ?1",
                rusqlite::params![
                    checkout_id,
                    crate::working_copies::AllocationState::ArchivePending.as_str(),
                    "checkout-journaled",
                ],
            )
            .unwrap();
        }
        std::fs::write(source.join("owned"), b"uncommitted content").unwrap();
        std::fs::rename(&source, &destination).unwrap();
        let entry = seeded_session(&sup, "overlapped", source.to_str().unwrap()).await;

        let Ok(farhelm_proto::SessionDeleteOutcome {
            notice: Some(notice),
            archived: false,
            ..
        }) = sup
            .teardown_session(&entry, "overlapped", test_admission(&sup).await)
            .await
        else {
            panic!("an overlap refusal still deletes the session, with a notice");
        };
        assert!(
            notice.contains("another session's checkout overlaps")
                && !notice.to_lowercase().contains("delete it yourself")
                && notice.contains(&destination.display().to_string())
                && !notice.contains("stays where it is"),
            "the notice names where the checkout may be: {notice}"
        );
        assert_eq!(
            std::fs::read(destination.join("owned")).unwrap(),
            b"uncommitted content"
        );
        assert!(
            root.join("other").is_dir(),
            "the other checkout is untouched"
        );
        assert!(sup.store.session("overlapped").await.unwrap().is_none());
        assert!(
            !sup.store
                .working_copy_rows()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == checkout_id),
            "the checkout is released from Farhelm's management"
        );
    }

    /// When the filesystem refuses the archive rename outright, Delete
    /// completes with a notice that the checkout stayed where it was.
    ///
    /// Why it matters: a refusal (an unsupported no-overwrite rename, a
    /// permission problem) moves nothing, so a notice saying the folder "may
    /// be" in the archive would send the user looking for a folder that was
    /// never moved. Specified, with a read-only archive folder producing a
    /// real `EACCES`: Delete succeeds, the notice says the checkout stays
    /// where it is and names its path, the folder and its contents are
    /// untouched, the archive is empty, and the checkout is released.
    #[farhelm_testtrace::test]
    async fn a_refused_archive_rename_leaves_the_checkout_with_a_notice() {
        use std::os::unix::fs::PermissionsExt;
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let root = state.path().join("workroot");
        std::fs::create_dir(&root).unwrap();
        let archive_root = root.join(crate::working_copies::ARCHIVE_DIR_NAME);
        std::fs::create_dir(&archive_root).unwrap();
        let checkout_id = uuid::Uuid::new_v4().to_string();
        {
            let conn = sup.store.conn.lock();
            crate::working_copies::record_planned(
                &conn,
                &crate::working_copies::PlannedWorkingCopy {
                    id: checkout_id.clone(),
                    canonical_root: root.to_str().unwrap().into(),
                    repo_owner: "acme".into(),
                    repo_name: "checkout".into(),
                    original_basename: "checkout".into(),
                    origin_session_id: "refused".into(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .unwrap();
            crate::working_copies::allocate(&conn, &checkout_id, None).unwrap();
        }
        let source = root.join("checkout");
        std::fs::write(source.join("owned"), b"uncommitted content").unwrap();
        let entry = seeded_session(&sup, "refused", source.to_str().unwrap()).await;
        std::fs::set_permissions(&archive_root, std::fs::Permissions::from_mode(0o555)).unwrap();
        // A privileged test process ignores directory permissions, and then
        // there is no refusal to observe.
        if std::fs::create_dir(archive_root.join("probe")).is_ok() {
            std::fs::set_permissions(&archive_root, std::fs::Permissions::from_mode(0o755))
                .unwrap();
            eprintln!("SKIPPED: directory permissions are not enforced for this process");
            return;
        }

        let result = sup
            .teardown_session(&entry, "refused", test_admission(&sup).await)
            .await;
        std::fs::set_permissions(&archive_root, std::fs::Permissions::from_mode(0o755)).unwrap();
        let Ok(farhelm_proto::SessionDeleteOutcome {
            notice: Some(notice),
            notice_paths,
            archived: false,
            ..
        }) = result
        else {
            panic!("a refused archive rename still deletes the session, with a notice");
        };
        assert_eq!(notice_paths, [source.to_str().unwrap()]);
        assert!(
            notice.contains("stays where it is")
                && notice.contains(&source.display().to_string())
                && !notice.contains("archive")
                && notice.contains("filesystem refused"),
            "the notice says the folder did not move and names it: {notice}"
        );
        assert_eq!(
            std::fs::read(source.join("owned")).unwrap(),
            b"uncommitted content"
        );
        assert_eq!(std::fs::read_dir(&archive_root).unwrap().count(), 0);
        assert!(sup.store.session("refused").await.unwrap().is_none());
        assert!(
            !sup.store
                .working_copy_rows()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == checkout_id),
            "the checkout is released from Farhelm's management"
        );
    }

    /// An archive attempt that fails before it could move anything says that
    /// the checkout stayed where it was, and does not send the user to the
    /// trash.
    ///
    /// Why it matters: Delete used to say that the folder "may be" in the
    /// trash after any failure but a refused rename. When the trash folder
    /// itself could not be used, nothing had moved, and the user was sent
    /// looking for the folder in a place that need not even exist.
    /// Specified, with a plain file where the trash folder belongs (which
    /// fails for a privileged test process too): Delete succeeds, its notice
    /// says the checkout stays where it is, names its path and does not say
    /// that it may have moved, and the folder and its contents are untouched.
    #[farhelm_testtrace::test]
    async fn an_archive_that_never_journaled_a_move_leaves_the_checkout_with_a_notice() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let root = state.path().join("workroot");
        std::fs::create_dir(&root).expect("the checkout root");
        planted_checkout(&sup, &root, "kept", &["s-a"]);
        let source = root.join("kept");
        let entry = seeded_session(&sup, "s-a", &source.to_string_lossy()).await;
        std::fs::write(root.join(crate::working_copies::ARCHIVE_DIR_NAME), b"")
            .expect("a file where the trash folder belongs");

        let deleted = sup
            .teardown_session(&entry, "s-a", test_admission(&sup).await)
            .await
            .unwrap_or_else(|_| panic!("an archive failure never blocks the Delete"));

        assert!(!deleted.archived, "nothing was archived");
        let notice = deleted.notice.expect("the checkout left behind is named");
        assert!(
            notice.contains("stays where it is")
                && notice.contains(&source.display().to_string())
                && !notice.contains("may be"),
            "the notice says the folder did not move and names it: {notice}"
        );
        assert_eq!(
            std::fs::read(source.join("file.txt")).expect("the untouched folder"),
            b"contents"
        );
        assert!(sup.store.session("s-a").await.unwrap().is_none());
    }

    /// A crash recovery that moves the checkout under a fresh name and then
    /// fails its durability barrier completes the Delete with a notice naming
    /// the name the folder actually reached.
    ///
    /// Why it matters: recovery re-journals a new destination when a foreign
    /// directory holds the old one, so the destination recorded before the
    /// recovery names a folder that is not ours. A notice built from that
    /// stale record would send the user to a stranger's folder and omit where
    /// the checkout went, just before Delete forgets the record. Specified:
    /// with a pending archive whose journaled name is occupied by a foreign
    /// directory and a failing parent barrier, Delete succeeds, its notice
    /// names the checkout's new location, the foreign directory is untouched,
    /// and the checkout is released.
    #[farhelm_testtrace::test]
    async fn recovery_barrier_failure_names_the_rejournaled_destination() {
        let state = StateDir::new();
        let root = state.path().join("workroot");
        std::fs::create_dir(&root).unwrap();
        let source = root.join("checkout");
        let archive_root = root.join(crate::working_copies::ARCHIVE_DIR_NAME);
        std::fs::create_dir(&archive_root).unwrap();
        let sync: crate::working_copies::ArchiveParentSync = Arc::new(|_, _| {
            Err(std::io::Error::other(
                "injected archive parent sync failure",
            ))
        });
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: crate::service::FaultHooks {
                    archive_parent_sync: Some(sync),
                    ..crate::service::FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .unwrap();
        let checkout_id = uuid::Uuid::new_v4().to_string();
        {
            let conn = sup.store.conn.lock();
            crate::working_copies::record_planned(
                &conn,
                &crate::working_copies::PlannedWorkingCopy {
                    id: checkout_id.clone(),
                    canonical_root: root.to_str().unwrap().into(),
                    repo_owner: "acme".into(),
                    repo_name: "checkout".into(),
                    original_basename: "checkout".into(),
                    origin_session_id: "recovering".into(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .unwrap();
            crate::working_copies::allocate(&conn, &checkout_id, None).unwrap();
            // The state an interrupted archive leaves: journaled, not moved.
            conn.execute(
                "UPDATE working_copies SET allocation_state = ?2, archive_destination = ?3 \
                 WHERE id = ?1",
                rusqlite::params![
                    checkout_id,
                    crate::working_copies::AllocationState::ArchivePending.as_str(),
                    "checkout-old",
                ],
            )
            .unwrap();
        }
        let foreign = archive_root.join("checkout-old");
        std::fs::create_dir(&foreign).unwrap();
        std::fs::write(foreign.join("theirs"), b"not ours").unwrap();
        let entry = seeded_session(&sup, "recovering", source.to_str().unwrap()).await;

        let Ok(farhelm_proto::SessionDeleteOutcome {
            notice: Some(notice),
            archived: false,
            ..
        }) = sup
            .teardown_session(&entry, "recovering", test_admission(&sup).await)
            .await
        else {
            panic!("a failed recovery barrier still deletes the session, with a notice");
        };
        let moved: Vec<_> = std::fs::read_dir(&archive_root)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path != &foreign)
            .collect();
        assert_eq!(
            moved.len(),
            1,
            "recovery moved the checkout under a new name"
        );
        assert!(
            notice.contains(&moved[0].display().to_string()),
            "the notice names where the checkout went: {notice}"
        );
        assert!(
            !notice.contains(&foreign.display().to_string()),
            "the notice must not send the user to the foreign folder: {notice}"
        );
        assert_eq!(std::fs::read(foreign.join("theirs")).unwrap(), b"not ours");
        assert!(sup.store.session("recovering").await.unwrap().is_none());
        assert!(
            !sup.store
                .working_copy_rows()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == checkout_id),
            "the checkout is released from Farhelm's management"
        );
    }

    /// A failed durability barrier after the archive rename completes the
    /// Delete with a notice that does not claim the folder stayed put.
    ///
    /// Why it matters: this failure used to keep the session and its journal
    /// for a retry that could repeat the failure forever; R-0H21T makes
    /// archiving never block Delete. Because the
    /// rename already happened, the notice must name the archive destination the folder may be at
    /// and offer both paths for copying, source first. Specified, for either failing parent barrier: the
    /// delete succeeds with such a notice, the checkout is released, and the
    /// moved checkout is intact exactly once in the archive. This drives the
    /// actual fsync seam, not a failure next to it.
    #[farhelm_testtrace::test]
    async fn archive_parent_sync_failure_completes_delete_with_a_notice() {
        use std::os::unix::fs::MetadataExt;
        use std::sync::atomic::{AtomicBool, Ordering};

        for fail_archive_parent in [true, false] {
            let state = StateDir::new();
            let root = state.path().join("workroot");
            std::fs::create_dir(&root).unwrap();
            let source = root.join("checkout");
            let archive_root = root.join(crate::working_copies::ARCHIVE_DIR_NAME);
            std::fs::create_dir(&archive_root).unwrap();
            let fail_path = if fail_archive_parent {
                archive_root.clone()
            } else {
                root.clone()
            };
            let failing = Arc::new(AtomicBool::new(true));
            let calls = Arc::new(std::sync::Mutex::new(Vec::new()));
            let sync: crate::working_copies::ArchiveParentSync = {
                let failing = failing.clone();
                let calls = calls.clone();
                Arc::new(move |path, file| {
                    let actual = file.metadata()?;
                    let expected = std::fs::metadata(path)?;
                    assert_eq!(
                        (actual.dev(), actual.ino()),
                        (expected.dev(), expected.ino())
                    );
                    calls.lock().unwrap().push(path.to_path_buf());
                    if path == fail_path && failing.load(Ordering::SeqCst) {
                        Err(std::io::Error::other(
                            "injected archive parent sync failure",
                        ))
                    } else {
                        file.sync_all()
                    }
                })
            };
            let mut sup = Supervisor::new_with_seams(
                state.path(),
                dummy_exe(),
                SupervisorTimeouts::default(),
                SupervisorSeams {
                    faults: crate::service::FaultHooks {
                        archive_parent_sync: Some(sync.clone()),
                        ..crate::service::FaultHooks::default()
                    },
                    ..SupervisorSeams::default()
                },
            )
            .await
            .unwrap();
            let checkout_id = uuid::Uuid::new_v4().to_string();
            let owned_identity = {
                let conn = sup.store.conn.lock();
                crate::working_copies::record_planned(
                    &conn,
                    &crate::working_copies::PlannedWorkingCopy {
                        id: checkout_id.clone(),
                        canonical_root: root.to_str().unwrap().into(),
                        repo_owner: "acme".into(),
                        repo_name: "checkout".into(),
                        original_basename: "checkout".into(),
                        origin_session_id: "sync-origin".into(),
                        root_identity: None,
                        preparation_snapshot: None,
                    },
                )
                .unwrap();
                crate::working_copies::allocate(&conn, &checkout_id, None)
                    .unwrap()
                    .identity
            };
            let mut entry = seeded_session(&sup, "sync-origin", source.to_str().unwrap()).await;
            std::fs::write(source.join("owned"), b"uncommitted content").unwrap();
            assert_eq!(
                sup.store
                    .working_copy_member_count(&checkout_id)
                    .await
                    .unwrap(),
                1
            );
            let result = sup
                .teardown_session(&entry, "sync-origin", test_admission(&sup).await)
                .await;
            // Archiving never blocks Delete (R-0H21T). The rename has already
            // happened when the durability barrier fails, so the notice must not claim the folder
            // stayed put.
            let Ok(farhelm_proto::SessionDeleteOutcome {
                notice: Some(notice),
                notice_paths,
                archived: false,
                ..
            }) = result
            else {
                panic!("a failed archive barrier still deletes the session, with a notice");
            };
            assert!(
                notice.contains("injected archive parent sync failure")
                    && !notice.contains("stays where it is"),
                "{notice}"
            );
            let expected_calls = if fail_archive_parent {
                vec![archive_root.clone()]
            } else {
                vec![archive_root.clone(), root.clone()]
            };
            assert_eq!(*calls.lock().unwrap(), expected_calls);
            assert!(sup.store.session("sync-origin").await.unwrap().is_none());
            assert!(
                !sup.store
                    .working_copy_rows()
                    .await
                    .unwrap()
                    .iter()
                    .any(|row| row.id == checkout_id),
                "the checkout is released from Farhelm's management"
            );
            let moved: Vec<_> = std::fs::read_dir(&archive_root)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .collect();
            assert_eq!(moved.len(), 1, "the checkout was moved exactly once");
            assert_eq!(
                notice_paths,
                [source.to_str().unwrap(), moved[0].to_str().unwrap()]
            );
            assert!(
                notice.contains(&moved[0].display().to_string()),
                "the notice names the archive destination the folder reached: {notice}"
            );
            let metadata = std::fs::metadata(&moved[0]).unwrap();
            assert_eq!((metadata.dev(), metadata.ino()), owned_identity);
            assert_eq!(
                std::fs::read(moved[0].join("owned")).unwrap(),
                b"uncommitted content"
            );
            assert!(!source.exists(), "the failure came after the real rename");
            let _ = (&failing, &mut entry, &mut sup);
        }
    }

    /// F10/R1.6: after rename but before metadata settlement, the journal's
    /// matching destination is authoritative even if someone reuses the old
    /// source name. Reopen and Delete must finish the original move without
    /// moving, deleting, or adopting that foreign directory.
    /// A post-commit preparation unlink failure preserves diagnostic evidence
    /// without undoing retirement or triggering another move after reopening.
    #[farhelm_testtrace::test]
    async fn delete_after_reopen_preserves_foreign_source_when_archive_destination_matches() {
        use std::os::unix::fs::MetadataExt;
        let state = StateDir::new();
        let root = state.path().join("workroot");
        std::fs::create_dir(&root).unwrap();
        let source = root.join("checkout");
        let archive_root = root.join(crate::working_copies::ARCHIVE_DIR_NAME);
        let destination = archive_root.join("checkout-journaled");
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let checkout_id = uuid::Uuid::new_v4().to_string();
        let owned_identity = {
            let conn = sup.store.conn.lock();
            crate::working_copies::record_planned(
                &conn,
                &crate::working_copies::PlannedWorkingCopy {
                    id: checkout_id.clone(),
                    canonical_root: root.to_str().unwrap().into(),
                    repo_owner: "acme".into(),
                    repo_name: "bar".into(),
                    original_basename: "checkout".into(),
                    origin_session_id: "archive-origin".into(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .unwrap();
            crate::working_copies::allocate(&conn, &checkout_id, None)
                .unwrap()
                .identity
        };
        let entry = seeded_session(&sup, "archive-origin", source.to_str().unwrap()).await;
        let (preparation, preparation_lock) = preparation_files(state.path(), &checkout_id);
        let prepared_bytes = std::fs::read(&preparation).unwrap();
        // A directory at the lock pathname causes a real unlink failure,
        // independent of uid. The completed archive must still retire once.
        std::fs::remove_file(&preparation_lock).unwrap();
        std::fs::create_dir(&preparation_lock).unwrap();
        std::fs::write(source.join("owned"), b"original checkout").unwrap();
        std::fs::create_dir(&archive_root).unwrap();
        {
            let conn = sup.store.conn.lock();
            assert_eq!(conn.execute(
                "UPDATE working_copies SET allocation_state = 'archive_pending', archive_destination = ?2 WHERE id = ?1",
                rusqlite::params![checkout_id, "checkout-journaled"],
            ).unwrap(), 1);
        }
        // Model the precise crash boundary: journal committed and filesystem
        // rename completed, while the session and its membership remain.
        std::fs::rename(&source, &destination).unwrap();
        std::fs::create_dir(&source).unwrap();
        std::fs::write(source.join("foreign"), b"leave me here").unwrap();
        let foreign = std::fs::metadata(&source).unwrap();
        let archived = std::fs::metadata(&destination).unwrap();
        assert_eq!((archived.dev(), archived.ino()), owned_identity);
        assert_ne!((foreign.dev(), foreign.ino()), owned_identity);
        assert_eq!(
            sup.store
                .working_copy_member_count(&checkout_id)
                .await
                .unwrap(),
            1
        );
        drop(entry);
        drop(sup);

        let reopened = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let row = reopened
            .store
            .working_copy_rows()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == checkout_id)
            .unwrap();
        assert_eq!(
            row.allocation_state,
            crate::working_copies::AllocationState::ArchivePending
        );
        let entry = reopened
            .sessions
            .lock()
            .await
            .get("archive-origin")
            .cloned()
            .unwrap();
        let deletion = reopened
            .teardown_session(&entry, "archive-origin", test_admission(&reopened).await)
            .await
            .unwrap_or_else(|_| panic!("Delete must settle the matching archived identity"));
        assert!(
            deletion.archived,
            "recovered committed move carries the archive fact"
        );
        assert!(
            reopened
                .store
                .session("archive-origin")
                .await
                .unwrap()
                .is_none()
        );
        assert_eq!(
            reopened
                .store
                .working_copy_member_count(&checkout_id)
                .await
                .unwrap(),
            0
        );
        let row = reopened
            .store
            .working_copy_rows()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == checkout_id)
            .unwrap();
        assert_eq!(
            row.allocation_state,
            crate::working_copies::AllocationState::Retired
        );
        let after = std::fs::metadata(&source).unwrap();
        assert_eq!((after.dev(), after.ino()), (foreign.dev(), foreign.ino()));
        assert_eq!(
            std::fs::read(source.join("foreign")).unwrap(),
            b"leave me here"
        );
        assert_eq!(
            std::fs::read(destination.join("owned")).unwrap(),
            b"original checkout"
        );
        assert_eq!(std::fs::read_dir(&archive_root).unwrap().count(), 1);
        assert_eq!(std::fs::read(&preparation).unwrap(), prepared_bytes);
        assert!(
            preparation_lock.is_dir(),
            "failed cleanup preserves the offending artifact"
        );
        let warnings = farhelm_testtrace::current_capture()
            .unwrap()
            .matching("checkout retirement committed but preparation cleanup failed")
            .unwrap();
        assert_eq!(warnings.len(), 1);
        assert_eq!(
            warnings[0].fields.get("path").map(String::as_str),
            preparation_lock.to_str()
        );
        assert_eq!(warnings[0].fields.get("working_copy"), Some(&checkout_id));
        drop(entry);
        drop(reopened);
        let reopened = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        assert!(
            reopened
                .store
                .session("archive-origin")
                .await
                .unwrap()
                .is_none()
        );
        let metadata = std::fs::metadata(&destination).unwrap();
        assert_eq!((metadata.dev(), metadata.ino()), owned_identity);
        assert_eq!(std::fs::read_dir(&archive_root).unwrap().count(), 1);
        assert_eq!(std::fs::read(&preparation).unwrap(), prepared_bytes);
        assert!(preparation_lock.is_dir());
    }

    /// A real Existing create queued behind last-reference Delete must
    /// revalidate the now-absent cwd and insert no session or membership.
    #[farhelm_testtrace::test]
    async fn existing_create_after_last_reference_delete_refuses_the_archived_path() {
        existing_create_races_last_reference_delete(false).await;
    }

    /// A real Existing create admitted first must commit its reference before
    /// Delete counts members, preserving the directory for the new borrower.
    #[farhelm_testtrace::test]
    async fn existing_create_before_last_reference_delete_preserves_the_checkout() {
        existing_create_races_last_reference_delete(true).await;
    }

    /// Exercise both admission orders with the production create and teardown
    /// paths. The chosen winner holds admission before either path starts;
    /// actual Pending acquisition proves contention. Both paths then run to
    /// completion, and durable membership plus sentinel location distinguish
    /// an admitted borrower from a mere mutex handoff.
    async fn existing_create_races_last_reference_delete(create_first: bool) {
        let state = StateDir::new();
        let waiting = Arc::new(tokio::sync::Notify::new());
        let signal = waiting.clone();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: crate::service::FaultHooks {
                    create_directory_waiting: Some(Arc::new(move || signal.notify_one())),
                    ..crate::service::FaultHooks::default()
                },
                ..host_seams()
            },
        )
        .await
        .expect("supervisor");
        let root = state.path().join("workroot");
        std::fs::create_dir_all(&root).expect("the checkout root");
        let working_copy_id;
        {
            let conn = sup.store.conn.lock();
            let plan = crate::working_copies::record_planned(
                &conn,
                &crate::working_copies::PlannedWorkingCopy {
                    id: uuid::Uuid::new_v4().to_string(),
                    canonical_root: root.to_string_lossy().into_owned(),
                    repo_owner: "octo".to_string(),
                    repo_name: "race".to_string(),
                    original_basename: "race".to_string(),
                    origin_session_id: "s-race".to_string(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .expect("record the checkout plan");
            crate::working_copies::allocate(&conn, &plan.id, None).expect("allocate the checkout");
            working_copy_id = plan.id;
        }
        let source = root.join("race");
        let cwd = source.to_str().unwrap();
        std::fs::write(source.join("sentinel"), b"keep").unwrap();
        let entry = seeded_session(&sup, "s-race", cwd).await;
        assert_eq!(
            sup.store
                .working_copy_member_count(&working_copy_id)
                .await
                .unwrap(),
            1
        );
        assert!(sup.store.session("s-race").await.unwrap().is_some());
        assert!(source.is_dir());
        let inputs = CreateInputs {
            extra_instructions: None,
            setup_persistent_hooks: false,
            synthetic_prompt: false,
            prompt: None,
            named_start: None,
            cwd,
            github_checkout: None,
            launch: SessionLaunch::plain_command("agent"),
            title: None,
            cols: 80,
            rows: 24,
        };
        if create_first {
            let guards = sup.admit_create(None).await.unwrap();
            let admission = Arc::clone(&sup.working_copy_operations).lock_owned();
            tokio::pin!(admission);
            std::future::poll_fn(|cx| {
                assert!(
                    std::future::Future::poll(admission.as_mut(), cx).is_pending(),
                    "Delete must queue behind the admitted create"
                );
                std::task::Poll::Ready(())
            })
            .await;
            let (created, deleted) =
                tokio::time::timeout(std::time::Duration::from_secs(10), async {
                    tokio::join!(
                        sup.create_session_admitted(inputs, None, guards, None),
                        async {
                            sup.teardown_session(&entry, "s-race", admission.await)
                                .await
                        }
                    )
                })
                .await
                .expect("create and Delete complete");
            let created = created.expect("admitted Existing create succeeds");
            deleted.unwrap_or_else(|_| panic!("Delete succeeds with a borrower"));
            assert_eq!(
                sup.store
                    .working_copy_member_count(&working_copy_id)
                    .await
                    .unwrap(),
                1
            );
            assert!(sup.store.session(&created.id).await.unwrap().is_some());
            assert_eq!(std::fs::read(source.join("sentinel")).unwrap(), b"keep");
            assert!(!root.join(crate::working_copies::ARCHIVE_DIR_NAME).exists());
        } else {
            let guard = test_admission(&sup).await;
            let delete = sup.teardown_session(&entry, "s-race", guard);
            let create = sup.create_session(inputs, None);
            tokio::pin!(create);
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                tokio::select! {
                    _ = &mut create => panic!("create must wait behind Delete"),
                    _ = waiting.notified() => {},
                }
            })
            .await
            .expect("create observes Pending directory admission");
            let (deleted, refused) =
                tokio::time::timeout(std::time::Duration::from_secs(10), async {
                    tokio::join!(delete, &mut create)
                })
                .await
                .expect("Delete and create complete");
            deleted.unwrap_or_else(|_| panic!("last-reference Delete succeeds"));
            let refused = refused.expect_err("create revalidates the archived cwd");
            assert!(
                format!("{refused:#}").contains("working directory"),
                "{refused:#}"
            );
            assert!(!source.exists());
            assert_eq!(
                sup.store
                    .working_copy_member_count(&working_copy_id)
                    .await
                    .unwrap(),
                0
            );
            assert!(sup.store.load_all().await.unwrap().is_empty());
            let archives: Vec<_> =
                std::fs::read_dir(root.join(crate::working_copies::ARCHIVE_DIR_NAME))
                    .unwrap()
                    .map(|entry| entry.unwrap().path())
                    .collect();
            assert_eq!(archives.len(), 1);
            assert_eq!(
                std::fs::read(archives[0].join("sentinel")).unwrap(),
                b"keep"
            );
        }
        assert!(sup.store.session("s-race").await.unwrap().is_none());
    }

    // -----------------------------------------------------------------
    // Orderly stop: `shutdown_output_clients`
    // -----------------------------------------------------------------

    /// Spec: the stop budget includes waiting for the `attachments` lock.
    ///
    /// Why: an in-flight attach holds that lock across its setup, so a budget
    /// that started only after acquiring it would not bound the stop at all;
    /// a wedged attach would hang a desktop quit or outlast systemd's stop
    /// timeout.
    #[farhelm_testtrace::test]
    async fn the_stop_budget_covers_the_attachments_lock() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let held = sup.attachments.lock().await;
        assert!(
            !sup.shutdown_output_clients(std::time::Duration::from_millis(100))
                .await,
            "a stop must give up while the attachments lock is held past its budget"
        );
        drop(held);
    }
}
