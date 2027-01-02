//! Applying conversation reports that hooks dropped as files.
//!
//! A hook writes its report into the session's drop directory and exits
//! (`crate::hook_report` owns the format and the layout). This module is the
//! supervisor's half: a recursive file watcher runs this drain promptly, and
//! every reconciliation pass (`Supervisor::capture_now`: the two-second ticker,
//! startup, reload and Restart) runs it as well. Bulk Replace drains only
//! its source, before creating the replacement and again before deleting
//! the source. Each drain takes every waiting
//! report, runs it through admission (the per-kind attribution and the
//! five-step capture transaction, `Supervisor::report_conversation`), and
//! deletes it once the outcome is settled.
//!
//! # What a pass does
//!
//! 1. Nothing at all while the supervisor is not recording (replaced or
//!    shutting down): accepting a report is a conclusion it has no standing to
//!    draw, and the file stays for whoever records next.
//! 2. For each published session with a drop directory, put back any slot a
//!    previous supervisor took and died holding, remove temporary files no
//!    hook can still be writing, take every waiting slot, then apply them in
//!    [`Slot::DRAIN_ORDER`] (Grok's selection before its enrichment).
//! 3. Remove the drop directory of any session the store no longer has; a
//!    hook racing a delete can recreate one after the delete removed it.
//!
//! Directories of sessions that exist but are not published yet (a create or
//! relaunch still in its publication gap) are left alone: their reports wait
//! for the next pass after publication.
//!
//! Every settled report leaves a verdict line in the session's hook log
//! (`acked`, or `refused` with the reason), beside the line the hook wrote
//! when it dropped it, and refusals are also logged by the supervisor itself.
//!
//! # Settled versus retried
//!
//! A slot is taken by renaming it to a private name, so a hook replacing the
//! slot meanwhile writes a fresh file rather than having its newer report
//! deleted with the old one. The taken report is then either settled —
//! accepted, or refused for a reason a retry cannot change (wrong kind, wrong
//! launch, failed attribution, malformed) — and deleted, or it hit something
//! transient. An `Internal` refusal includes a store that could not be read
//! or an anchor that may still come: the session is not published yet, its
//! terminal host is there but can't be read, or its launch record can't be
//! read. An entry a relaunch has already moved past also retries. Put the
//! report back for a later pass unless a newer one has refilled the slot. If
//! that loses a prompt or `Stop`, a file named under
//! [`hook_report::LOST_PREFIX`] tells the next pass. A
//! retry ends that session's pass, so Grok's enrichment is never judged
//! before its selection.
//!
//! Putting a report back is itself a file event, which wakes the watch task
//! for another pass. That task waits longer after each pass that put
//! something back (`super::report_watch`), so a pass says whether it did.
//!
//! Admission also answers `Internal` when it could not read the pinned
//! process, or a Codex or Grok report's conversation files, but only for
//! [`READ_RETRY_WINDOW`] (R-ARERC; `Supervisor::retry_failed_report_read`).
//! Those reads can fail for good, for example on a file with the wrong
//! permissions, and a report that waited forever would keep bulk Replace
//! refusing the session and repeat the read on every pass. A Grok report put
//! back for its conversation files has already changed the session's stored
//! conversation; only the file check is repeated (R-WAVPT).
//!
//! # Tying a report to its launch
//!
//! Every report, whatever its vendor, must carry the hook's recorded process
//! chain, and the chain must reach the session's CURRENT terminal root
//! process (`procs::anchor_chain`), matching the pid and its recorded start
//! identity when available. A host adopted after its child already exited
//! can have only the pid (see `Supervisor::owned_terminal_anchor`). The
//! recorded anchor can outlive the host, so final reports still go through
//! ordinary attribution. A chain that misses the current anchor is refused.
//!
//! A session published without a terminal has no such anchor, for example
//! after a reboot. Its reports are tied to the launch by the socket name the
//! launch recorded: the chain must contain the host that served it, and the
//! link below that host is the root (`Supervisor::host_agent_anchor`). A
//! report whose chain was cut short below the host is refused, and so is any
//! report of a launch that recorded no socket. Nothing can tie those to a
//! launch any more, and keeping them would block bulk Replace for good.
//!
//! The per-kind attribution (Claude's position, Codex's, Grok's and OMP's
//! corridors) then reads the same anchored chain.

use super::core::{RequestError, SessionEntry, Supervisor};
use crate::hook_report::{self, HookReport, ReportAdmission, Slot};
use farhelm_proto::ErrorKind;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::warn;

/// Byte cap on a report's `conversation`, checked before anything else reads
/// it.
///
/// This envelope must fit either locator-reporting vendor's encoded ID and
/// file locator. Ordinary Claude, Codex, and Goose IDs still have a separate
/// 128-byte limit; accepting an envelope of this size does not make an
/// equally large ID valid.
pub(crate) const MAX_CONVERSATION_BYTES: usize = crate::agent_kind::MAX_LOCATOR_BYTES;

/// Byte cap on a report's `source` — the vendor's own word for why the hook
/// fired (`startup`, `resume`, `clear`, `compact`, ...).
///
/// Unlike the conversation id, this field is never stored and never reaches
/// an argv; it only ever appears in log lines. That is exactly why it needs a
/// bound of its own. A `source` is not validated for shape — a vendor may add
/// an event name at any time, and refusing an unrecognized one would throw
/// away a perfectly good report over a diagnostic string — so the field is
/// whatever the report says, and the report is written by a process inside
/// the agent's tree. Without a cap, one such process turns the supervisor log
/// into an unbounded write target.
const MAX_SOURCE_BYTES: usize = 64;

/// Longest reason a report may give for where its ancestry collection
/// stopped, once it is quoted into a refusal.
const MAX_ENDED_BYTES: usize = 256;

/// How old a hook's temporary file must be before a pass removes it. A hook
/// writes and renames its report within milliseconds; anything this old
/// belongs to a hook that died between the two.
const STALE_TEMP_AGE: Duration = Duration::from_secs(10 * 60);

/// How long a session's reports are kept when a process or conversation file
/// they need cannot be read. Long enough for a passing shortage, such as of
/// file descriptors, and short enough that a read which never works does not
/// hold the report back for good. This also bounds Restart's wait. Keep
/// its advice to try again in a minute in sync.
const READ_RETRY_WINDOW: Duration = Duration::from_secs(60);

/// What the supervisor remembers about a session whose waiting report was put
/// back, until one of its reports settles or a drain finds none waiting.
///
/// In memory only: a supervisor restart warns again and starts a new window,
/// which only allows more retries.
#[derive(Debug, Default)]
pub(super) struct ReportRetry {
    /// Whether the retry was already logged at warn. A retry repeats on every
    /// pass while its cause lasts, so later ones log at debug.
    warned: bool,
    /// When a process or conversation file read first failed. Only those
    /// reads set it. A store or terminal host that cannot be read retries for
    /// as long as it lasts and must not use up the window.
    first_failed_read: Option<Instant>,
}

impl ReportRetry {
    /// Whether a read that failed at `now` is worth trying again, counting
    /// from the first such failure. Takes the time so tests need not wait.
    fn retry_failed_read(&mut self, now: Instant) -> bool {
        self.first_failed_read.get_or_insert(now);
        self.active_failed_read(now)
    }

    /// Checking for a pending read must never start or extend its window.
    fn active_failed_read(&self, now: Instant) -> bool {
        self.first_failed_read
            .is_some_and(|first| now.saturating_duration_since(first) < READ_RETRY_WINDOW)
    }
}

/// What a pass does with a report it took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Disposition {
    /// Accepted or definitively refused: delete it.
    Settled,
    /// Blocked by something a later pass may not meet: put it back, and stop
    /// this session's pass.
    Retry,
}

impl Supervisor {
    /// Bulk Replace needs a definite verdict for every published report
    /// in this session. A timer pass can leave a retry for the next tick,
    /// but deleting the source would remove the only copy of that report.
    /// The caller holds `report_drain` through the offer decision, then
    /// checks the returned directory for refills before releasing it.
    pub(super) async fn drain_before_bulk_replace(
        &self,
        entry: &SessionEntry,
    ) -> Result<std::path::PathBuf, RequestError> {
        let uncertain = || {
            RequestError::new(
                ErrorKind::Conflict,
                "Farhelm couldn't check whether you can resume the original session. Check the session list for a replacement. \
                 If none appeared, try again in a moment. Use Restart if available to keep the conversation. \
                 To start over and discard the conversation, choose Replace in the original session's menu.",
            )
        };
        let dir =
            hook_report::session_dir(&self.state_dir, &entry.info.id).ok_or_else(uncertain)?;
        if !self.may_record()
            || drain_session_dir(&dir, |report| self.admit_report_file(entry, report)).await
                == Disposition::Retry
        {
            return Err(uncertain());
        }
        Ok(dir)
    }

    /// Apply every waiting report of the published `entries`, and remove the
    /// drop directories of sessions that no longer exist. See the module docs
    /// for the order and the settle/retry rule.
    ///
    /// Drains never overlap: the watch task, ticker, reload and Restart call this,
    /// and only one at a time gets the drain lock. That is what lets a pass
    /// treat a taken file it finds at its start as a leftover of a
    /// supervisor that died mid-pass (one supervisor holds a state directory
    /// at a time), rather than another pass's work.
    ///
    /// When another drain is already running, an ordinary caller
    /// (`wait: false`) skips draining rather than waiting: the running drain
    /// is applying the same files, and a drain can take as long as admission
    /// does (exact-record reads, a busy capture claim); a periodic pass need
    /// not repeat work the existing drain is already doing. A caller that needs every report
    /// already on disk judged when it returns (`wait: true`: the watch task,
    /// which must not lose an event to a concurrent drain; Restart, which
    /// is about to choose the conversation to resume, and the test seam)
    /// waits its turn instead.
    ///
    /// Answers [`Disposition::Retry`] when a session's drain put a report
    /// back, which the watch task slows down for, and `Settled` otherwise. A
    /// pass that did not run put nothing back, so it answers `Settled` too:
    /// that is not a claim that no report waits.
    pub(crate) async fn apply_report_files(
        &self,
        entries: &[Arc<SessionEntry>],
        wait: bool,
    ) -> Disposition {
        let mut pass = Disposition::Settled;
        if !self.may_record() {
            return pass;
        }
        let _drain = if wait {
            self.report_drain.lock().await
        } else {
            match self.report_drain.try_lock() {
                Ok(guard) => guard,
                Err(_) => return pass,
            }
        };
        // A waiting watch drain may acquire its turn after ownership was withdrawn.
        // Admission must still leave the files for the next recording supervisor.
        if !self.may_record() {
            return pass;
        }
        let root = self.state_dir.join(hook_report::REPORTS_DIR);
        let names = match dir_entry_names(&root).await {
            Ok(names) => {
                if let Some(gate) = self.seams.faults.report_drain_listed() {
                    gate().await;
                }
                names
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => {
                warn!(path = %root.display(), %error, "could not list waiting conversation reports");
                return pass;
            }
        };
        let mut retrying = std::collections::HashSet::new();
        for name in names {
            let dir = root.join(&name);
            match entries.iter().find(|entry| entry.info.id == name) {
                Some(entry) => {
                    let drained =
                        drain_session_dir(&dir, |report| self.admit_report_file(entry, report))
                            .await;
                    if drained == Disposition::Retry {
                        retrying.insert(entry.info.id.as_str());
                        pass = Disposition::Retry;
                    }
                }
                None => self.remove_orphan_dir(&name, &dir).await,
            }
        }
        // An empty or vanished directory gives admission no report to settle.
        // Don't keep refusing Restart on a report that's gone. A skipped or
        // failed listing above says nothing about which reports still wait.
        let mut retries = self
            .report_retries
            .lock()
            .expect("report retry map poisoned");
        if !retries.is_empty() {
            for entry in entries {
                if !retrying.contains(entry.info.id.as_str()) {
                    retries.remove(&entry.info.id);
                }
            }
        }
        pass
    }

    /// Settle or retry one taken report of a published session.
    ///
    /// A store that cannot be read and a row a relaunch has already moved
    /// past the published entry are both retries: the first may pass next
    /// time, and the second resolves when the relaunched entry is published.
    /// So is a pinned process, or a Codex or Grok conversation file, that cannot
    /// be read, for a limited time ([`Self::retry_failed_report_read`]). Settling a report ends that
    /// time and lets the session warn about its next retry.
    /// Every refusal is logged with its reason, since the hook that wrote the
    /// report is long gone and cannot see one.
    async fn admit_report_file(
        &self,
        entry: &SessionEntry,
        report: Result<HookReport, hook_report::ReadError>,
    ) -> Disposition {
        let disposition = self.judge_report_file(entry, report).await;
        if disposition == Disposition::Settled {
            self.report_retries
                .lock()
                .expect("report retry map poisoned")
                .remove(&entry.info.id);
        }
        disposition
    }

    /// Log that a session's waiting report is being kept for a later pass:
    /// at warn the first time for the session, at debug while the same cause
    /// keeps it waiting, so a long outage of the store or a terminal does not log a
    /// line every two seconds.
    fn note_retry(&self, id: &str, reason: &str, what: &str) {
        let warned = std::mem::replace(
            &mut self
                .report_retries
                .lock()
                .expect("report retry map poisoned")
                .entry(id.to_string())
                .or_default()
                .warned,
            true,
        );
        if warned {
            tracing::debug!(session = %id, %reason, "{what}");
        } else {
            warn!(session = %id, %reason, "{what}");
        }
    }

    /// Whether admission should keep a report because a process or
    /// conversation file it needs could not be read just now.
    ///
    /// While this answers true, the caller refuses with
    /// [`ErrorKind::Internal`], the one kind [`Self::judge_report_file`] puts
    /// back. That is a deliberate translation, not a pass-through of the OS
    /// error (R-R73TB): the failed read says something about this host at
    /// this moment and nothing about the report, which is what `Internal`
    /// means to the pickup. Once it answers false, the caller gives the
    /// verdict it has for evidence that is not there.
    ///
    /// Call it only for a failure a later read may not meet. A missing or
    /// malformed record is a verdict on the report and must not wait.
    pub(super) fn retry_failed_report_read(&self, id: &str) -> bool {
        self.report_retries
            .lock()
            .expect("report retry map poisoned")
            .entry(id.to_string())
            .or_default()
            .retry_failed_read(Instant::now())
    }

    /// Only a bounded retry can hold up Restart. A wait for the store or
    /// terminal host alone has no deadline and must never disable Restart.
    pub(super) fn has_active_failed_read_retry(&self, id: &str) -> bool {
        self.report_retries
            .lock()
            .expect("report retry map poisoned")
            .get(id)
            .is_some_and(|retry| retry.active_failed_read(Instant::now()))
    }

    /// Make a session's failed reads look a whole window old, so a test can
    /// observe the final verdict without waiting for it.
    #[cfg(test)]
    pub(super) fn expire_report_read_retries(&self, id: &str) {
        let expired = Instant::now()
            .checked_sub(READ_RETRY_WINDOW)
            .expect("the host has been up for longer than the retry window");
        let mut retries = self
            .report_retries
            .lock()
            .expect("report retry map poisoned");
        let retry = retries
            .get_mut(id)
            .expect("the session has a report waiting for a retry");
        assert!(
            retry.first_failed_read.is_some(),
            "the retry was not caused by a failed read"
        );
        retry.first_failed_read = Some(expired);
    }

    /// The decision behind [`Supervisor::admit_report_file`].
    async fn judge_report_file(
        &self,
        entry: &SessionEntry,
        report: Result<HookReport, hook_report::ReadError>,
    ) -> Disposition {
        let id = entry.info.id.as_str();
        let report = match report {
            Ok(report) => report,
            Err(hook_report::ReadError::Io(reason)) => {
                self.note_retry(
                    id,
                    &reason,
                    "could not read a conversation report yet; will retry",
                );
                return Disposition::Retry;
            }
            Err(hook_report::ReadError::Invalid(reason)) => {
                warn!(session = %id, %reason, "discarded a conversation report that could not be read");
                self.log_refusal(id, &format!("unreadable {reason}"), None);
                return Disposition::Settled;
            }
        };
        let row = match self.store.session(id).await {
            Ok(Some(row)) => row,
            Ok(None) => return Disposition::Settled,
            Err(error) => {
                self.note_retry(
                    id,
                    &format!("{error:#}"),
                    "could not read the session a conversation report is for; will retry",
                );
                return Disposition::Retry;
            }
        };
        if row.generation != entry.generation {
            return Disposition::Retry;
        }
        // Before the report is judged, and whoever sent it: a refused one may have replaced the pinned process's own.
        // Only Grok rows have a record to forget.
        if report.replaced_waiting
            && let Err(error) = self.forget_grok_at_rest(id, row.generation).await
        {
            self.note_retry(
                id,
                &format!("{error:#}"),
                "could not note that a conversation report was lost; will retry",
            );
            return Disposition::Retry;
        }
        let about = (report.conversation.clone(), report.source.clone());
        let about = (about.0.as_str(), about.1.as_str());
        let runtime_id = report.acknowledgment_runtime_id();
        match self.admit_hook_report(id, &row, report).await {
            Ok(admission) => {
                let line = hook_report::render_acknowledgment(
                    crate::store::now_unix().max(0) as u64,
                    about,
                    admission,
                    runtime_id.as_deref(),
                );
                self.append_verdict(id, &line);
                Disposition::Settled
            }
            Err(error)
                if error.kind == ErrorKind::Internal || self.relaunched_since(id, &row).await =>
            {
                self.note_retry(
                    id,
                    &error.message,
                    "could not apply a conversation report yet; will retry",
                );
                Disposition::Retry
            }
            Err(error) => {
                warn!(session = %id, reason = %error.message, "refused a conversation report");
                let detail = format!("{} {}", error_kind_word(error.kind), error.message);
                self.log_refusal(id, &detail, Some(about));
                Disposition::Settled
            }
        }
    }

    /// Whether the session has a different launch generation now than `row`,
    /// the one a report was checked against. A refusal that raced a relaunch
    /// says nothing about the report itself: it was judged against a terminal
    /// root and a generation that are no longer current, so it is put back to be judged
    /// against the launch that replaced them. A store that cannot be read
    /// counts as moved on too, for the same retry.
    async fn relaunched_since(&self, id: &str, row: &crate::store::StoredSession) -> bool {
        !matches!(
            self.store.session(id).await,
            Ok(Some(current)) if current.generation == row.generation
        )
    }

    /// Render a refusal with the verification error beside the original report's identity when it is known.
    fn log_refusal(&self, id: &str, detail: &str, about: Option<(&str, &str)>) {
        let line = hook_report::render_log_line(
            crate::store::now_unix().max(0) as u64,
            "refused",
            detail,
            about,
        );
        self.append_verdict(id, &line);
    }

    /// Leave the supervisor's decision beside the hook's own report, independently of the drop file's retirement.
    fn append_verdict(&self, id: &str, line: &str) {
        hook_report::append_hook_log(&super::core::hook_log_path(&self.state_dir, id), line);
    }

    /// Validate one dropped report, tie it to the session's current launch,
    /// and admit it: [`check_hook_report`], then the anchor at the current
    /// terminal root (see the module docs), then admission's own five steps on the
    /// anchored chain.
    pub(crate) async fn admit_hook_report(
        &self,
        id: &str,
        row: &crate::store::StoredSession,
        report: HookReport,
    ) -> Result<ReportAdmission, RequestError> {
        let source = check_hook_report(row, &report)?;
        let chain = report
            .chain()
            .map_err(|reason| RequestError::new(ErrorKind::InvalidRequest, reason))?
            .ok_or_else(|| {
                RequestError::new(
                    ErrorKind::Conflict,
                    "the report carries no process ancestry, so it cannot be tied to this \
                     session's current launch",
                )
            })?;
        let ancestry = crate::procs::Ancestry {
            links: chain,
            ended: report.ancestry_ended.as_deref().map(sanitized_ended),
        };
        let root = self.owned_terminal_anchor(row, &ancestry).await?;
        let anchored = crate::procs::anchor_chain(&ancestry.links, ancestry.ended.as_deref(), root)
            .map_err(|reason| RequestError::new(ErrorKind::Conflict, reason))?;
        self.report_conversation(
            id,
            super::core::ReportedConversation {
                vendor: report.vendor,
                conversation: report.conversation,
                source,
                transcript_path: report.transcript_path,
                hook_event_name: report.hook_event_name,
                event_time: report.event_time,
                ancestry: Some(anchored.to_vec()),
                launch_generation: Some(row.generation),
            },
        )
        .await
    }

    /// Remove a drop directory whose session the store no longer has.
    ///
    /// Delete removes the directory itself; this catches one a hook recreated
    /// afterwards, and names that are not session directories at all are
    /// left alone. A session with a row but no published entry is in its
    /// publication gap and keeps its directory, as does any session whose
    /// row could not be read.
    async fn remove_orphan_dir(&self, name: &str, dir: &Path) {
        if hook_report::session_dir(Path::new(""), name).is_none() {
            return;
        }
        if !matches!(self.store.session(name).await, Ok(None)) {
            return;
        }
        if let Err(error) = tokio::fs::remove_dir_all(dir).await
            && error.kind() != std::io::ErrorKind::NotFound
        {
            warn!(session = %name, %error, "could not remove a deleted session's waiting conversation reports");
        }
    }
}

/// The checks a report must pass before anything reads its evidence,
/// returning its `source` made safe for the log.
///
/// In this order, and for these reasons: the vendor must name this session's
/// durable kind before
/// anything vendor-specific is read; the conversation is bounded before it
/// reaches a log line or the store; a typed sub-agent marker refuses on every
/// kind, and one of an unexpected type refuses rather than being read as
/// absent; each vendor's source vocabulary is checked against the raw value
/// before it is sanitized for the log.
pub(crate) fn check_hook_report(
    row: &crate::store::StoredSession,
    report: &HookReport,
) -> Result<String, RequestError> {
    if crate::agent_kind::agent_kind_of_vendor(report.vendor) != row.agent_kind() {
        return Err(RequestError::new(
            ErrorKind::InvalidRequest,
            "the reported conversation identity does not match this session's agent kind",
        ));
    }
    if report.conversation.len() > MAX_CONVERSATION_BYTES {
        return Err(RequestError::new(
            ErrorKind::InvalidRequest,
            format!(
                "the reported conversation identity is {} bytes, more than this build stores",
                report.conversation.len()
            ),
        ));
    }
    match report.agent_id.as_ref() {
        None | Some(serde_json::Value::Null) => {}
        Some(serde_json::Value::String(marker)) if marker.is_empty() => {}
        Some(serde_json::Value::String(_)) => {
            return Err(RequestError::new(
                ErrorKind::InvalidRequest,
                "a delegated agent may not report its session's conversation",
            ));
        }
        Some(_) => {
            return Err(RequestError::new(
                ErrorKind::InvalidRequest,
                "the reported agent identity has an unexpected shape",
            ));
        }
    }
    if let Some(refusal) = crate::agent_kind::foreground_source_refusal(
        report.vendor,
        &report.source,
        report
            .hook_event_name
            .as_ref()
            .and_then(serde_json::Value::as_str),
    ) {
        return Err(RequestError::new(ErrorKind::InvalidRequest, refusal));
    }
    Ok(sanitized_source(&report.source))
}

/// Drain one session's drop directory: restore leftovers, sweep stale
/// temporary files, take every waiting slot, then hand the taken reports to
/// `apply` in [`Slot::DRAIN_ORDER`], deleting each one `apply` settles. When
/// `apply` asks for a retry, that report and every one not yet applied go
/// back into their slots (unless a newer report has refilled a slot) and the
/// pass for this directory ends.
///
/// Grok's prompt and `Stop` are applied in the order they happened when both
/// wait. A prompt selects only a conversation that was at rest (R-J5WYD), so a
/// `Stop` that came just before it has to be known first. Otherwise the prompt
/// goes first, since the `Stop` can belong to the conversation it selects.
/// If a prompt or `Stop` was lost before any pass applied it, every report of
/// this pass carries that news, so that no prompt is judged without it. A hook
/// says so for one it replaced, and the last pass for one it couldn't put back.
///
/// All slots are taken before any is applied, and in [`Slot::TAKE_ORDER`],
/// Grok's prompt before its enrichment. Grok waits for the `Stop` hook before it
/// submits a prompt queued behind the turn, so once that prompt can be taken,
/// the `Stop` is in its slot or an earlier pass has it. The other way round, a
/// pass could look for the `Stop` just too early and then take the prompt. The
/// selection comes last. That pairs it correctly with a
/// hook writing at the same time: Grok writes a selection before the
/// enrichments that follow it, so whatever enrichment this pass takes, the
/// selection it depends on (or a newer one) is already in its slot when the
/// pass takes that next. Taking the selection first could miss one written a
/// moment later and then judge its enrichment against the old selection,
/// refusing and losing it.
///
/// An empty listing skips all slot takes; a newly published report waits for
/// the next pass. Recovered taken files count as waiting reports even when the
/// original listing contained no public slot. Temporary-file cleanup still runs.
///
/// Generic over `apply` so the file handling can be tested without a
/// supervisor, a store, or a terminal.
pub(crate) async fn drain_session_dir<F, Fut>(dir: &Path, apply: F) -> Disposition
where
    F: FnMut(Result<HookReport, hook_report::ReadError>) -> Fut,
    Fut: std::future::Future<Output = Disposition>,
{
    drain_slots(dir, |_| {}, apply).await
}

/// [`drain_session_dir`], calling `before_take` just before it looks into each
/// slot. A hook can write at any of those points, and which report the pass
/// then misses depends on the order it takes the slots in. A test can't hit
/// them from outside.
async fn drain_slots<F, Fut>(
    dir: &Path,
    mut before_take: impl FnMut(Slot),
    mut apply: F,
) -> Disposition
where
    F: FnMut(Result<HookReport, hook_report::ReadError>) -> Fut,
    Fut: std::future::Future<Output = Disposition>,
{
    let names = match dir_entry_names(dir).await {
        Ok(names) => names,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Disposition::Settled,
        Err(error) => {
            warn!(path = %dir.display(), %error, "could not list a session's waiting conversation reports");
            return Disposition::Retry;
        }
    };
    let mut has_report = names.iter().any(|name| is_report_slot(name));
    let mut lost = names
        .iter()
        .any(|name| name.starts_with(hook_report::LOST_PREFIX));
    for name in &names {
        let path = dir.join(name);
        if let Some(rest) = name.strip_prefix(hook_report::TAKEN_PREFIX) {
            let slot = Slot::DRAIN_ORDER
                .into_iter()
                .find(|slot| rest.starts_with(&format!("{}-", slot.name())));
            match slot {
                Some(slot) => {
                    has_report = true;
                    lost |= put_back(&path, dir, slot).await;
                }
                None => {
                    let _ = tokio::fs::remove_file(&path).await;
                }
            }
        } else if name.starts_with(hook_report::TEMP_PREFIX) && is_stale(&path).await {
            let _ = tokio::fs::remove_file(&path).await;
        }
    }
    // A hook that publishes after an empty listing waits for the next pass.
    // Once any slot was observed or recovered, take ALL slots in the existing
    // order: selecting only listed slots can lose a concurrently written pair.
    if !has_report {
        return Disposition::Settled;
    }
    let mut taken = Vec::new();
    for slot in Slot::TAKE_ORDER {
        let slot_path = dir.join(slot.file_name());
        let private = dir.join(format!(
            "{}{}-{}",
            hook_report::TAKEN_PREFIX,
            slot.name(),
            uuid::Uuid::new_v4()
        ));
        before_take(slot);
        match tokio::fs::rename(&slot_path, &private).await {
            Ok(()) => taken.push((slot, private)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                // Applying only part of the set would judge a Grok
                // enrichment without the selection that could not be
                // taken, so everything taken goes back for a later pass.
                warn!(path = %slot_path.display(), %error, "could not take a waiting conversation report");
                for (slot, private) in taken {
                    put_back(&private, dir, slot).await;
                }
                return Disposition::Retry;
            }
        }
    }
    taken.sort_by_key(|(slot, _)| Slot::DRAIN_ORDER.iter().position(|order| order == slot));
    let mut waiting = Vec::new();
    for (slot, private) in taken {
        let read_from = private.clone();
        let report = tokio::task::spawn_blocking(move || hook_report::read_report(&read_from))
            .await
            .unwrap_or_else(|_| {
                // A read that panicked would panic again on the same file.
                Err(hook_report::ReadError::Invalid(
                    "reading it panicked".to_string(),
                ))
            });
        waiting.push((slot, private, report));
    }
    let at = |wanted| waiting.iter().position(|(slot, ..)| *slot == wanted);
    if let (Some(prompt), Some(enrichment)) = (at(Slot::Prompt), at(Slot::Enrichment))
        && let (Ok(prompted), Ok(enriched)) = (&waiting[prompt].2, &waiting[enrichment].2)
        && enriched.happened_before(prompted)
    {
        waiting.swap(prompt, enrichment);
    }
    // The first one has to carry it, so that it is known before anything is judged. The others carry it too because the
    // first may be the `SessionStart` that starts the record, which then has yet to hear of the loss.
    lost |= waiting
        .iter()
        .any(|(.., report)| report.as_ref().is_ok_and(|report| report.replaced_waiting));
    let mut told = false;
    for (.., report) in &mut waiting {
        if let Ok(report) = report {
            report.replaced_waiting = lost;
            told = lost;
        }
    }
    let mut pending = waiting.into_iter();
    while let Some((slot, private, report)) = pending.next() {
        match apply(report).await {
            Disposition::Settled => {
                if let Err(error) = tokio::fs::remove_file(&private).await {
                    warn!(path = %private.display(), %error, "could not remove a settled conversation report");
                }
            }
            Disposition::Retry => {
                put_back(&private, dir, slot).await;
                for (slot, private, _) in pending {
                    put_back(&private, dir, slot).await;
                }
                return Disposition::Retry;
            }
        }
    }
    if told {
        for name in Slot::DRAIN_ORDER.map(lost_name) {
            let _ = tokio::fs::remove_file(dir.join(name)).await;
        }
    }
    Disposition::Settled
}

/// A hook can refill a slot while the supervisor waits for capture or
/// reads the store. A failed recovery can also leave a taken file behind.
/// In either case bulk Replace refuses instead of draining in a loop.
pub(super) async fn reports_settled(dir: &Path) -> bool {
    match dir_entry_names(dir).await {
        Ok(names) => !names
            .iter()
            .any(|name| name.starts_with(hook_report::TAKEN_PREFIX) || is_report_slot(name)),
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    }
}

/// Only a file under a public slot's name is a published report. A temporary
/// file may still be incomplete, or left by a hook that died.
fn is_report_slot(name: &str) -> bool {
    Slot::TAKE_ORDER
        .into_iter()
        .any(|slot| name == slot.file_name())
}

/// The wire spelling of an [`ErrorKind`], for the hook log: routed through
/// serde so the log says exactly what the protocol calls it, and a new kind
/// cannot silently become a stale word here.
fn error_kind_word(kind: ErrorKind) -> String {
    match serde_json::to_value(kind) {
        Ok(serde_json::Value::String(word)) => word,
        _ => "unknown".to_string(),
    }
}

/// Return a taken report to its slot, unless a newer report has filled the
/// slot since, in which case the newer one wins and the taken one goes.
/// A hard link is the portable "rename unless the target exists".
///
/// Returns whether that lost a report whose loss matters
/// ([`Slot::loss_matters`]). The hook that wrote the newer one found the slot
/// empty, so it can't say so itself. The taken file then stays under
/// [`lost_name`] until a pass has acted on it, even in another supervisor.
async fn put_back(taken: &Path, dir: &Path, slot: Slot) -> bool {
    let public = dir.join(slot.file_name());
    match tokio::fs::hard_link(taken, &public).await {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            if slot.loss_matters() {
                // If this fails, the file is still a taken one, and the next pass tries again.
                let _ = tokio::fs::rename(taken, dir.join(lost_name(slot))).await;
                return true;
            }
        }
        Err(error) => {
            warn!(path = %public.display(), %error, "could not put a conversation report back for a later pass");
            return false;
        }
    }
    let _ = tokio::fs::remove_file(taken).await;
    false
}

/// The one file that says a report for `slot` was lost. Losing another before a pass has acted on it adds nothing, so it
/// replaces the first, which keeps the directory bounded.
fn lost_name(slot: Slot) -> String {
    format!("{}{}", hook_report::LOST_PREFIX, slot.name())
}

/// Whether a temporary file is old enough that no hook is still writing it.
async fn is_stale(path: &Path) -> bool {
    match tokio::fs::metadata(path)
        .await
        .and_then(|meta| meta.modified())
    {
        Ok(modified) => modified.elapsed().is_ok_and(|age| age >= STALE_TEMP_AGE),
        Err(_) => false,
    }
}

/// The UTF-8 names in a directory; anything else in it is not ours.
async fn dir_entry_names(dir: &Path) -> std::io::Result<Vec<String>> {
    let mut names = Vec::new();
    let mut entries = tokio::fs::read_dir(dir).await?;
    while let Some(entry) = entries.next_entry().await? {
        if let Ok(name) = entry.file_name().into_string() {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// `source` reduced to something safe to put in a log line: at most
/// [`MAX_SOURCE_BYTES`] bytes, with every control character replaced.
///
/// Sanitizing rather than refusing, deliberately. The report itself is the
/// valuable thing and the `source` is a diagnostic beside it; rejecting a
/// report because its event name was odd would trade a correct resume for a
/// tidy log. So an over-long or control-laced value is trimmed and passed
/// on, and the report is judged on its identity alone.
///
/// Control characters are what make this more than a length cap. The log is
/// line-oriented and read by humans and by whatever tails it; a newline in
/// this field lets a process in the agent's tree forge log ENTRIES, and a
/// terminal escape lets it repaint the operator's screen. Replacement keeps
/// the value legible while making both impossible.
///
/// Truncation is on a CHARACTER boundary rather than a byte one — slicing a
/// `String` mid-UTF-8 would panic, and this input is untrusted.
fn sanitized_source(source: &str) -> String {
    bounded_printable(source, MAX_SOURCE_BYTES)
}

/// The report's account of where its ancestry collection stopped, made safe
/// to quote in a refusal the same way as `source`.
fn sanitized_ended(ended: &str) -> String {
    bounded_printable(ended, MAX_ENDED_BYTES)
}

/// At most `max_bytes` of `text`, cut on a character boundary, with every
/// control character replaced.
fn bounded_printable(text: &str, max_bytes: usize) -> String {
    text.chars()
        .map(|c| if c.is_control() { '\u{fffd}' } else { c })
        .scan(0usize, |used, c| {
            *used += c.len_utf8();
            (*used <= max_bytes).then_some(c)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::ReportVendor;
    use std::sync::Mutex;

    /// The `source` bound and control-character replacement, the hygiene
    /// that keeps a report's diagnostic field from becoming a log-forging or
    /// unbounded write target.
    ///
    /// The field is unvalidated by design — a vendor may add an event name
    /// at any time, and refusing an unrecognized one would throw away a
    /// good report over a diagnostic string — so whatever a process in the
    /// agent's tree writes ends up in the supervisor's log. Unbounded, that
    /// is an unbounded write target; with control characters intact, a
    /// newline forges log ENTRIES and an escape sequence repaints the
    /// operator's terminal.
    ///
    /// The multibyte case is not decoration: truncation has to land on a
    /// character boundary, because slicing a `String` mid-UTF-8 panics and
    /// this input is untrusted.
    #[test]
    fn a_reported_source_is_bounded_and_stripped_of_control_characters() {
        assert_eq!(sanitized_source("startup"), "startup");
        assert_eq!(
            sanitized_source("start\nup\u{1b}[2J"),
            "start\u{fffd}up\u{fffd}[2J",
            "newlines and escapes must not survive into a line-oriented log"
        );
        assert!(
            sanitized_source(&"a".repeat(4096)).len() <= MAX_SOURCE_BYTES,
            "an unbounded source must not become an unbounded log line"
        );
        // Four-byte characters, so a byte-indexed cap would land inside one.
        let wide = sanitized_source(&"🙂".repeat(64));
        assert!(wide.len() <= MAX_SOURCE_BYTES);
        assert_eq!(
            wide.chars().count(),
            MAX_SOURCE_BYTES / 4,
            "truncation lands on a character boundary rather than splitting one"
        );
    }

    /// The time a session's unreadable reports are kept starts at the first
    /// failed read and nothing else (R-ARERC). A store that could not be read
    /// for a while before it, which retries without a limit, must not leave
    /// the later read with no tries.
    ///
    /// Specified: a retry noted for another cause does not start the window;
    /// a failed read starts it and is worth repeating until a minute later;
    /// repeated failures do not move its end.
    #[test]
    fn only_failed_reads_use_up_the_retry_window() {
        let mut retry = ReportRetry {
            warned: true,
            first_failed_read: None,
        };
        let start = Instant::now();
        assert!(retry.retry_failed_read(start));
        for (seconds, again) in [(1, true), (59, true), (60, false), (600, false)] {
            assert_eq!(
                retry.retry_failed_read(start + Duration::from_secs(seconds)),
                again,
                "{seconds} seconds after the first failure"
            );
        }
    }

    /// Noting a retry for a cause other than a failed read leaves the window
    /// unstarted, through the map both share.
    #[farhelm_testtrace::test]
    async fn a_store_failure_does_not_start_the_read_window() {
        let state = super::super::core::tests::StateDir::new();
        let sup = Supervisor::new(state.path()).await.expect("supervisor");
        sup.note_retry("session-1", "the store is locked", "will retry");
        {
            let retries = sup.report_retries.lock().unwrap();
            let retry = &retries["session-1"];
            assert!(retry.warned, "the premise: the retry was noted");
            assert_eq!(retry.first_failed_read, None);
        }
        assert!(sup.retry_failed_report_read("session-1"));
        assert!(
            sup.report_retries.lock().unwrap()["session-1"]
                .first_failed_read
                .is_some()
        );
    }

    fn report(vendor: ReportVendor, event: Option<&str>, conversation: &str) -> HookReport {
        HookReport {
            event_time: None,
            replaced_waiting: false,
            version: hook_report::FORMAT_VERSION,
            vendor,
            conversation: conversation.to_string(),
            source: "startup".to_string(),
            transcript_path: None,
            hook_event_name: event.map(|e| serde_json::Value::String(e.to_string())),
            agent_id: None,
            ancestry: None,
            ancestry_ended: None,
        }
    }

    /// Write `report` the way a hook does and return the session's drop
    /// directory.
    fn drop_report(state: &Path, report: &HookReport) -> std::path::PathBuf {
        hook_report::write_report(state, "session-1", report).expect("write the report");
        hook_report::session_dir(state, "session-1").expect("valid id")
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .expect("drop dir")
            .map(|entry| entry.expect("entry").file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// Spec: a pass hands Codex and Grok selection to admission before their
    /// enrichment, and deletes each report once admission settles it.
    ///
    /// Why: an enrichment is refused unless its selection was applied, so
    /// applying them in the other order after a supervisor outage would
    /// discard the enrichment and keep a conversation without its record.
    #[farhelm_testtrace::test]
    async fn a_pass_applies_selection_before_enrichment_for_both_integrations() {
        for vendor in [ReportVendor::Codex, ReportVendor::Grok] {
            let state = farhelm_teststate::tempdir().expect("state dir");
            drop_report(state.path(), &report(vendor, Some("Stop"), "enrich"));
            let dir = drop_report(
                state.path(),
                &report(vendor, Some("SessionStart"), "select"),
            );
            let seen = Mutex::new(Vec::new());
            drain_session_dir(&dir, |report| {
                seen.lock()
                    .unwrap()
                    .push(report.expect("readable").conversation);
                async { Disposition::Settled }
            })
            .await;
            assert_eq!(*seen.lock().unwrap(), ["select", "enrich"]);
            assert!(names(&dir).is_empty(), "settled reports are deleted");
        }
    }

    /// Spec: after the selection, a waiting Grok prompt and `Stop` are applied
    /// in the order they happened. Without both times the prompt goes first.
    ///
    /// Why: a prompt that Grok sends by itself right after a `Stop` must be
    /// judged with that `Stop` known, or Restart moves to a conversation the
    /// user left. A `Stop` that ends the prompt's own turn is refused unless
    /// the prompt selected its conversation first (R-J5WYD).
    #[farhelm_testtrace::test]
    async fn a_pass_applies_grok_prompts_and_stops_in_the_order_they_happened() {
        for (stop_time, prompt_time, expected) in [
            (
                Some("2027-01-02T05:46:52.5Z"),
                Some("2027-01-02T05:46:53.3Z"),
                ["select", "stop", "prompt"],
            ),
            (
                Some("2027-01-02T05:46:58.2Z"),
                Some("2027-01-02T05:46:53.3Z"),
                ["select", "prompt", "stop"],
            ),
            (
                None,
                Some("2027-01-02T05:46:53.3Z"),
                ["select", "prompt", "stop"],
            ),
        ] {
            let state = farhelm_teststate::tempdir().expect("state dir");
            let timed = |event, name, time: Option<&str>| HookReport {
                event_time: time.map(str::to_owned),
                ..report(ReportVendor::Grok, Some(event), name)
            };
            drop_report(state.path(), &timed("Stop", "stop", stop_time));
            drop_report(
                state.path(),
                &timed("UserPromptSubmit", "prompt", prompt_time),
            );
            let dir = drop_report(state.path(), &timed("SessionStart", "select", None));
            let seen = Mutex::new(Vec::new());
            drain_session_dir(&dir, |report| {
                seen.lock()
                    .unwrap()
                    .push(report.expect("readable").conversation);
                async { Disposition::Settled }
            })
            .await;
            assert_eq!(*seen.lock().unwrap(), expected);
            assert!(names(&dir).is_empty(), "settled reports are deleted");
        }
    }

    /// Every report a pass applies says whether a waiting prompt or `Stop` was
    /// lost, whichever of them replaced it.
    ///
    /// Why: a lost `Stop` can make a prompt look like the user's return just as
    /// a lost prompt can (R-J5WYD), and the prompt may be applied before the
    /// `Stop` that says so. If the first one is the `SessionStart` that starts
    /// the record of conversations at rest, only a later one can tell it.
    #[farhelm_testtrace::test]
    async fn a_pass_reports_a_lost_prompt_or_stop_first() {
        for (again, expected) in [
            (None, [false; 3]),
            (Some("UserPromptSubmit"), [true; 3]),
            (Some("Stop"), [true; 3]),
        ] {
            let state = farhelm_teststate::tempdir().expect("state dir");
            let mut dir = None;
            for event in ["SessionStart", "UserPromptSubmit", "Stop"]
                .into_iter()
                .chain(again)
            {
                dir = Some(drop_report(
                    state.path(),
                    &report(ReportVendor::Grok, Some(event), event),
                ));
            }
            let seen = Mutex::new(Vec::new());
            drain_session_dir(&dir.expect("a drop directory"), |report| {
                seen.lock()
                    .unwrap()
                    .push(report.expect("readable").replaced_waiting);
                async { Disposition::Settled }
            })
            .await;
            assert_eq!(*seen.lock().unwrap(), expected, "{again:?}");
        }
    }

    /// Two reports written one after the other while a pass takes the slots are
    /// applied in that order, by this pass or the next. Specified: for a `Stop`
    /// and then a prompt, and for a `SessionStart` and then either, written
    /// just before the pass looks into any one of its slots.
    ///
    /// Why: Grok sends a queued prompt once the `Stop` before it is written. A
    /// pass that looked for the `Stop` first could miss it, take the prompt, and
    /// judge it as if the conversation had long been at rest (R-J5WYD). An
    /// enrichment applied before its selection is refused and lost.
    #[farhelm_testtrace::test]
    async fn a_pass_takes_what_was_written_before_a_report_after_it() {
        for events in [
            ["Stop", "UserPromptSubmit"],
            ["SessionStart", "UserPromptSubmit"],
            ["SessionStart", "Stop"],
        ] {
            for boundary in Slot::TAKE_ORDER {
                let state = farhelm_teststate::tempdir().expect("state dir");
                // A pass takes slots only if its listing found a report. This one's slot is none of Grok's.
                let dir = drop_report(
                    state.path(),
                    &report(ReportVendor::Claude, Some("SessionStart"), "waiting"),
                );
                let publish = |slot| {
                    if slot == boundary {
                        for (event, time) in events.into_iter().zip(["52.5", "53.3"]) {
                            let report = HookReport {
                                event_time: Some(format!("2027-01-02T05:46:{time}Z")),
                                ..report(ReportVendor::Grok, Some(event), event)
                            };
                            drop_report(state.path(), &report);
                        }
                    }
                };
                let seen = Mutex::new(Vec::new());
                let apply = |report: Result<HookReport, hook_report::ReadError>| {
                    seen.lock()
                        .unwrap()
                        .push(report.expect("readable").conversation);
                    async { Disposition::Settled }
                };
                drain_slots(&dir, publish, apply).await;
                drain_session_dir(&dir, apply).await;
                let mut seen = seen.into_inner().unwrap();
                seen.retain(|name| name != "waiting");
                assert_eq!(seen, events, "written before {boundary:?}");
            }
        }
    }

    /// A prompt or `Stop` that can't go back into its slot isn't forgotten.
    /// Specified: a hook fills the slot while a pass holds the report and the
    /// pass then has to retry; the newer report stays as the hook wrote it,
    /// unmarked; the next pass hands it over marked, also if that one has to
    /// retry again; once a pass settles it, the directory is empty and the next
    /// report is unmarked.
    ///
    /// Why: the hook found the slot empty, so only the supervisor knows that a
    /// report was lost. Were that lost too, a queued prompt could move Restart
    /// to a conversation the user left (R-J5WYD).
    #[farhelm_testtrace::test]
    async fn a_report_that_cannot_go_back_marks_the_next_pass() {
        for event in ["UserPromptSubmit", "Stop"] {
            let state = farhelm_teststate::tempdir().expect("state dir");
            let named = |name| report(ReportVendor::Grok, Some(event), name);
            let dir = drop_report(state.path(), &named("old"));
            drain_session_dir(&dir, |_| {
                drop_report(state.path(), &named("new"));
                async { Disposition::Retry }
            })
            .await;
            let slot = named("new").slot();
            let kept = hook_report::read_report(&dir.join(slot.file_name())).expect("readable");
            assert_eq!(
                (kept.conversation.as_str(), kept.replaced_waiting),
                ("new", false)
            );
            for (retry, next) in [(true, "new"), (false, "new"), (false, "later")] {
                if next == "later" {
                    assert!(names(&dir).is_empty(), "{event}: {:?}", names(&dir));
                    drop_report(state.path(), &named(next));
                }
                let seen = Mutex::new(Vec::new());
                drain_session_dir(&dir, |report| {
                    let report = report.expect("readable");
                    seen.lock()
                        .unwrap()
                        .push((report.conversation, report.replaced_waiting));
                    async move {
                        if retry {
                            Disposition::Retry
                        } else {
                            Disposition::Settled
                        }
                    }
                })
                .await;
                assert_eq!(
                    *seen.lock().unwrap(),
                    [(next.to_string(), next == "new")],
                    "{event}"
                );
            }
        }
    }

    /// Spec: a pass takes every waiting slot before it applies any, so a
    /// slot is already empty when an earlier report of the same pass is
    /// being applied.
    ///
    /// Why: a hook may write a selection and then its enrichment while a
    /// pass is running. Taking all slots first, the selection last,
    /// means any enrichment the pass holds was preceded by a selection the
    /// pass also holds (or a newer one), so the enrichment is never judged
    /// against a stale selection and lost.
    #[farhelm_testtrace::test]
    async fn a_pass_takes_every_slot_before_applying_any() {
        let state = farhelm_teststate::tempdir().expect("state dir");
        drop_report(
            state.path(),
            &report(ReportVendor::Grok, Some("Stop"), "enrich"),
        );
        let dir = drop_report(
            state.path(),
            &report(ReportVendor::Grok, Some("SessionStart"), "select"),
        );
        let seen = Mutex::new(Vec::new());
        drain_session_dir(&dir, |report| {
            let in_place = names(&dir)
                .into_iter()
                .filter(|name| !name.starts_with('.'))
                .collect::<Vec<_>>();
            seen.lock()
                .unwrap()
                .push((report.expect("readable").conversation, in_place));
            async { Disposition::Settled }
        })
        .await;
        let seen = seen.into_inner().unwrap();
        assert_eq!(seen[0].0, "select");
        assert!(
            seen[0].1.is_empty(),
            "the enrichment was already taken while the selection was applied: {:?}",
            seen[0].1
        );
    }

    /// Spec: a report file that fails to read (as opposed to failing to be
    /// a report) is handed over as an I/O error, so admission keeps it for a
    /// later pass instead of discarding it.
    ///
    /// Why: a descriptor shortage or a storage hiccup says nothing about the
    /// report, which may be the only record of a conversation switch made
    /// while the supervisor was down.
    #[farhelm_testtrace::test]
    async fn an_unreadable_file_is_kept_but_an_invalid_one_is_not() {
        let state = farhelm_teststate::tempdir().expect("state dir");
        let dir = drop_report(state.path(), &report(ReportVendor::Pi, None, "keep"));
        // A report the supervisor may not open fails the way an I/O error
        // does, and still hard-links back into its slot like any file.
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(
            dir.join("latest.json"),
            std::fs::Permissions::from_mode(0o000),
        )
        .unwrap();
        assert!(
            std::fs::read(dir.join("latest.json")).is_err(),
            "fixture premise: the report cannot be read (not running as root)"
        );
        let seen = Mutex::new(Vec::new());
        drain_session_dir(&dir, |report| {
            let retry = matches!(report, Err(hook_report::ReadError::Io(_)));
            seen.lock().unwrap().push(retry);
            async move {
                if retry {
                    Disposition::Retry
                } else {
                    Disposition::Settled
                }
            }
        })
        .await;
        assert_eq!(*seen.lock().unwrap(), [true], "an I/O failure reads as Io");
        assert!(dir.join("latest.json").exists(), "and the slot is kept");

        std::fs::remove_file(dir.join("latest.json")).unwrap();
        std::fs::write(dir.join("latest.json"), b"not a report").unwrap();
        let seen = Mutex::new(Vec::new());
        drain_session_dir(&dir, |report| {
            let invalid = matches!(report, Err(hook_report::ReadError::Invalid(_)));
            seen.lock().unwrap().push(invalid);
            async { Disposition::Settled }
        })
        .await;
        assert_eq!(
            *seen.lock().unwrap(),
            [true],
            "a damaged file reads as Invalid"
        );
        assert!(!dir.join("latest.json").exists(), "and is settled away");
    }

    /// Spec: an ordinary pass skips draining while another drain holds the
    /// lock, and a waiting pass (what Restart runs) waits for it instead.
    ///
    /// Why: Restart is about to choose the conversation to resume, and a
    /// report already on disk may name it; if Restart skipped a drain that
    /// was running, it could resume the conversation the agent left, and the
    /// report would then be discarded as belonging to the old launch. A
    /// session listing must not wait behind a slow admission, though.
    #[farhelm_testtrace::test]
    async fn restart_waits_for_a_running_drain_and_a_listing_does_not() {
        let state = super::super::core::tests::StateDir::new();
        let sup = Arc::new(Supervisor::new(state.path()).await.expect("supervisor"));
        let held = sup.report_drain.lock().await;
        tokio::time::timeout(Duration::from_secs(5), sup.capture_now())
            .await
            .expect("an ordinary pass skips a running drain");
        let waiting = tokio::spawn({
            let sup = Arc::clone(&sup);
            async move { sup.capture_pass(true).await }
        });
        // A pass that skipped the held drain would finish well inside this
        // window, as `capture_now` did above.
        // sleep-ok: observation window for a pass that must still be waiting.
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(!waiting.is_finished(), "a waiting pass waits for the drain");
        drop(held);
        tokio::time::timeout(Duration::from_secs(5), waiting)
            .await
            .expect("the waiting pass finishes once the drain is free")
            .expect("no panic");
    }

    /// Spec: a report admission could not settle goes back into its slot and
    /// ends the session's pass, so the slots after it wait too; a newer
    /// report that refilled the slot meanwhile wins over the one put back.
    ///
    /// Why: a transient failure (a store or terminal that could not be read)
    /// must not lose the report, and must not let Grok's enrichment be
    /// judged without its selection. And the latest report is the one that
    /// describes the agent now.
    #[farhelm_testtrace::test]
    async fn a_retried_report_returns_to_its_slot_unless_a_newer_one_arrived() {
        let state = farhelm_teststate::tempdir().expect("state dir");
        drop_report(
            state.path(),
            &report(ReportVendor::Grok, Some("Stop"), "enrich"),
        );
        let dir = drop_report(
            state.path(),
            &report(ReportVendor::Grok, Some("SessionStart"), "select"),
        );
        let calls = Mutex::new(0);
        drain_session_dir(&dir, |_| {
            *calls.lock().unwrap() += 1;
            async { Disposition::Retry }
        })
        .await;
        assert_eq!(*calls.lock().unwrap(), 1, "the retry ends the pass");
        assert_eq!(names(&dir), ["enrichment.json", "selection.json"]);

        let state = farhelm_teststate::tempdir().expect("state dir");
        let dir = drop_report(state.path(), &report(ReportVendor::Claude, None, "old"));
        let path = state.path().to_path_buf();
        drain_session_dir(&dir, |_| {
            drop_report(&path, &report(ReportVendor::Claude, None, "new"));
            async { Disposition::Retry }
        })
        .await;
        assert_eq!(names(&dir), ["latest.json"]);
        let kept = hook_report::read_report(&dir.join("latest.json")).expect("readable");
        assert_eq!(kept.conversation, "new", "the newer report wins");
    }

    /// Spec: a slot left taken by a supervisor that died mid-pass is put
    /// back and applied, an unreadable report is still handed over (and
    /// settled), and a fresh temporary file is left for the hook writing it.
    ///
    /// Why: a crash between taking and settling must not lose the report it
    /// held, and a pass must never pull a report out from under a hook that
    /// is still writing it.
    #[farhelm_testtrace::test]
    async fn leftovers_are_recovered_and_fresh_temporaries_left_alone() {
        let state = farhelm_teststate::tempdir().expect("state dir");
        let dir = drop_report(state.path(), &report(ReportVendor::Pi, None, "recovered"));
        std::fs::rename(dir.join("latest.json"), dir.join(".taken-latest-crashed")).unwrap();
        std::fs::write(dir.join(".tmp-latest-1-2"), b"in progress").unwrap();
        let seen = Mutex::new(Vec::new());
        drain_session_dir(&dir, |report| {
            seen.lock().unwrap().push(report.map(|r| r.conversation));
            async { Disposition::Settled }
        })
        .await;
        assert_eq!(*seen.lock().unwrap(), [Ok("recovered".to_string())]);
        assert_eq!(names(&dir), [".tmp-latest-1-2"]);

        std::fs::write(dir.join("latest.json"), b"not a report").unwrap();
        let seen = Mutex::new(Vec::new());
        drain_session_dir(&dir, |report| {
            seen.lock().unwrap().push(report.is_err());
            async { Disposition::Settled }
        })
        .await;
        assert_eq!(*seen.lock().unwrap(), [true]);
        assert_eq!(names(&dir), [".tmp-latest-1-2"]);
    }
}
