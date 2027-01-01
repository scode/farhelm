//! Durable conversation identities and report reconciliation.
//!
//! Only accepted reports introduce new identities. A directly integrated
//! agent can also explicitly withdraw one before publishing a new root.
//! Historical stored identities remain usable regardless of their
//! source. This module never selects a vendor
//! record by searching a directory. Each refresh takes the session's report claim
//! before copying the stored binding into its mirror. It never reads Codex or
//! Grok vendor files; reports establish readiness and Restart checks it when used.
//! The ticker refreshes without a polling helm. Startup, reload and Restart
//! also reconcile; ordinary replies read the state those passes leave.

use super::core::{SessionEntry, Supervisor};
use crate::agent_kind::screen_reader::{ScreenState, reader_for};
use crate::launch::LaunchArtifacts;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tracing::warn;

/// The durable report write exposed to fault-injection tests.
/// A failed write must leave the in-memory Resume promise unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureWrite {
    /// The report handler's durable identity transaction.
    Report,
}

/// Inject a report-write failure without replacing the store itself.
/// Production installs none; tests use this to prove that memory never
/// advertises an identity whose transaction failed.
pub type CaptureStoreFault = Arc<dyn Fn(CaptureWrite, &str) -> anyhow::Result<()> + Send + Sync>;

/// Pause report admission at a named boundary in concurrency tests.
/// The boxed future lets a test supply an asynchronous barrier without changing
/// the production admission path or holding a synchronous lock across an await.
pub type CaptureGate =
    Arc<dyn Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> + Send + Sync>;

/// The durable identity mirrored for a session's offer surfaces.
///
/// Source is deliberately absent: historical identities and accepted reports
/// carry the same Resume promise. Readiness and ownership requirements remain
/// the integration's decision, with the durable ownership version alongside the
/// identity so memory and row-derived offers use the same evidence.
#[derive(Debug, Clone)]
pub(crate) enum CaptureState {
    /// No stored conversation is available. A direct agent with an
    /// unconfirmed root also withholds the runtime fallback.
    Unclaimed,
    /// A committed identity, loaded from a row or installed after a report write.
    /// Another accepted report can replace it when the agent starts a new
    /// conversation. No speculative identity is ever published here.
    Reported {
        conversation: String,
        ownership_version: i64,
    },
}

/// The runtime can adopt its host before the session map exists. Give
/// it the same capture claim as report admission, and bind the session
/// entry to the same mirror whichever of them gets there first.
#[derive(Clone, Debug)]
pub(crate) struct DirectCapture {
    id: String,
    generation: i64,
    store: crate::store::SessionStore,
    locks: Arc<super::core::KeyedLocks>,
    may_record: Arc<std::sync::atomic::AtomicBool>,
    mirror: Arc<OnceLock<Arc<Mutex<CaptureState>>>>,
    hints: Arc<OnceLock<Arc<super::hints::ChangeHints>>>,
}

impl DirectCapture {
    /// Bind the write to the row's generation. Its adopted host can
    /// still carry an earlier generation after an unsuccessful Restart.
    pub(super) fn new(
        id: &str,
        generation: i64,
        store: &crate::store::SessionStore,
        locks: &Arc<super::core::KeyedLocks>,
        may_record: &Arc<std::sync::atomic::AtomicBool>,
    ) -> Self {
        Self {
            id: id.to_owned(),
            generation,
            store: store.clone(),
            locks: Arc::clone(locks),
            may_record: Arc::clone(may_record),
            mirror: Default::default(),
            hints: Default::default(),
        }
    }

    /// A withdrawal before entry publication wins over the older row
    /// the reload read. A second reload keeps a held runtime's mirror.
    pub(super) fn mirror(&self, initial: CaptureState) -> Arc<Mutex<CaptureState>> {
        Arc::clone(self.mirror.get_or_init(|| Arc::new(Mutex::new(initial))))
    }

    /// Startup has no listeners until the runtime's status watch starts.
    pub(super) fn watch(&self, hints: &Arc<super::hints::ChangeHints>) {
        self.hints.get_or_init(|| Arc::clone(hints));
    }

    /// Serialize with the ticker's second read of the runtime report.
    /// The runtime must already have stopped reporting the old ID. It
    /// must hold no state lock here, as offer computation can take that
    /// lock under the mirror mutex.
    pub(crate) async fn withdraw(&self, closed: impl FnOnce() -> bool) -> anyhow::Result<()> {
        let _claim = self.locks.claim(&self.id).await;
        // A failed Delete can reopen the same generation while this
        // runtime waits. The closed runtime has no viewers, and its
        // replacement will repeat any withdrawal the host saved.
        anyhow::ensure!(!closed(), "the agent runtime was closed");
        anyhow::ensure!(
            self.may_record.load(Ordering::SeqCst),
            "session recording is unavailable"
        );
        anyhow::ensure!(
            self.store
                .withdraw_direct_conversation(&self.id, self.generation)
                .await?,
            "the session changed before the previous conversation could be withdrawn"
        );
        let mirror = self.mirror(CaptureState::Unclaimed);
        let mut state = mirror.lock().expect("capture mutex poisoned");
        if state.committed_conversation().is_some() {
            *state = CaptureState::Unclaimed;
            if let Some(hints) = self.hints.get() {
                hints.mark();
            }
        }
        Ok(())
    }
}

impl CaptureState {
    /// A direct agent can change the offer before its entry exists.
    /// Other sessions always start with the value read by the caller.
    pub(super) fn for_run(
        self,
        direct: Option<&crate::direct_agent::DirectAgentHandle>,
    ) -> Arc<Mutex<Self>> {
        match direct.and_then(|handle| handle.capture()) {
            Some(capture) => capture.mirror(self),
            None => Arc::new(Mutex::new(self)),
        }
    }

    /// The committed identity used to construct the session's restart offer.
    pub(crate) fn committed_conversation(&self) -> Option<&str> {
        match self {
            Self::Unclaimed => None,
            Self::Reported { conversation, .. } => Some(conversation),
        }
    }

    /// Ownership proof travels with the identity, including unknown versions.
    /// Callers must not normalize it: an integration can refuse an unfamiliar
    /// version while preserving the underlying data for a later build.
    pub(crate) fn committed_ownership_version(&self) -> Option<i64> {
        match self {
            Self::Unclaimed => None,
            Self::Reported {
                ownership_version, ..
            } => Some(*ownership_version),
        }
    }

    /// Publish a committed report, including replacements after `/clear` or `/new`.
    /// An empty observation cannot erase a stored identity. A direct
    /// agent's explicit withdrawal goes through [`DirectCapture::withdraw`].
    pub(crate) fn advance(&mut self, next: CaptureState) -> bool {
        if matches!(next, Self::Reported { .. }) {
            *self = next;
            true
        } else {
            false
        }
    }
}

/// Give injected reporters time to respond once their report is due ([`silent_hook_clock`]).
/// This diagnostic budget is independent of identity admission: expiry neither
/// changes the restart offer nor prevents a later report from being accepted.
const REPORT_WARNING_AFTER: Duration = Duration::from_secs(65);

impl Supervisor {
    /// Apply the reports hooks have dropped, then refresh report-backed
    /// readiness on the periodic ticker, startup, reload and Restart. Each session's
    /// capture claim serializes its row and mirror update with report
    /// admission; dropped reports are applied first so a refresh, and any
    /// Restart that reads capture state after this pass, sees them — unless
    /// another drain is already running, in which case that drain applies
    /// them and this pass does not wait for it.
    pub(crate) async fn capture_now(&self) {
        self.capture_pass(false).await;
    }

    /// [`Supervisor::capture_now`], with the choice of whether the report
    /// drain waits for one already running (see `apply_report_files`).
    pub(crate) async fn capture_pass(&self, wait_for_drain: bool) {
        let entries: Vec<Arc<SessionEntry>> =
            self.sessions.lock().await.values().cloned().collect();
        self.apply_report_files(&entries, wait_for_drain).await;
        refresh_report_only_captures(self, &entries, wait_for_drain).await;
        let silent = report_liveness_tripwire(&entries, REPORT_WARNING_AFTER, Instant::now());
        for entry in silent {
            self.notify_hook_silent(&entry).await;
        }
        self.resolve_resumable_notifications(&entries).await;
    }

    /// Turn one tripwire firing into the session's notification (R-C7QWK).
    /// The store records it only while that launch's row still holds
    /// no captured conversation, checked in the same statement as the insert:
    /// a report committed between this pass's mirror refresh and the tripwire
    /// is not in the capture state yet, and a notification, unlike the log
    /// line, must be true when recorded (the plan's M10).
    /// The same admission refuses a launch that has ended, since its end may
    /// be committed during this pass, after the tripwire looked: the agent
    /// exited, or an exec that failed after publishing handoff left none to
    /// receive the prompt.
    ///
    /// A launch already told that its OMP reporter does not match is not told
    /// again that its hook never reported: it is the same cause, and that
    /// notification already says what the user loses.
    /// A launch without a resume command can still report a conversation,
    /// but silence cannot take away a Restart option it never had.
    ///
    /// An agent whose report is only due after its first reply (Pi, OMP;
    /// `RestartReadiness::due_by_first_prompt`) is not told at all: a first
    /// turn can outlast any wait, so the silence proves nothing. The log line
    /// the tripwire writes stays, as the diagnostic it always was.
    async fn notify_hook_silent(&self, entry: &SessionEntry) {
        if entry.snapshot.resume_template.is_none()
            || !entry
                .snapshot
                .kind
                .restart_readiness()
                .is_some_and(farhelm_proto::RestartReadiness::due_by_first_prompt)
        {
            return;
        }
        let id = entry.info.id.as_str();
        let mismatch = super::notifications::NotificationKind::ReporterMismatch.as_str();
        match self
            .store
            .has_session_notification(id, entry.generation, mismatch)
            .await
        {
            Ok(false) => {}
            Ok(true) => return,
            Err(error) => {
                warn!(session = %id, error = %format!("{error:#}"),
                    "could not check a silent hook's other notifications");
                return;
            }
        }
        self.notify_session(
            entry.info.id.as_str(),
            entry.generation,
            super::notifications::NotificationKind::HookSilent,
            &super::notifications::hook_silent_text(
                entry.snapshot.kind,
                entry.info.launch.launch_kind(),
                entry.info.launch.reports_before_records(),
            ),
        )
        .await;
    }
}

/// Snapshot the launch's handoff proof before input is queued.
///
/// An Enter queued during preparation may return just as the marker appears.
/// Reading afterward would let that later handoff qualify an earlier line.
/// Look outside the attachment lock so a filesystem delay cannot hold up other
/// terminals. A missed marker gets another chance on the next frame.
pub(super) async fn handoff_seen_before_input(state_dir: &Path, entry: &SessionEntry) -> bool {
    if !entry.run.hooked.load(Ordering::Relaxed) {
        return false;
    }
    if entry.run.handoff_seen.load(Ordering::Relaxed) {
        return true;
    }
    let artifacts = LaunchArtifacts::for_launch(state_dir, &entry.info.id, entry.generation);
    let seen = tokio::fs::symlink_metadata(artifacts.handoff())
        .await
        .is_ok_and(|metadata| metadata.is_file());
    if seen {
        entry.run.handoff_seen.store(true, Ordering::Relaxed);
    }
    seen
}

/// Remember the first submitted line queued after shim handoff to the
/// launch's agent terminal, outside a recognized dialog. The silent-hook
/// clock starts here, or at the work that follows ([`silent_hook_clock`]).
///
/// A launch can sit idle indefinitely before Codex has a prompt to report, so
/// launch time is not a useful anchor, and neither is any input at all: the
/// terminal answers the agent TUI's own queries (device attributes, cursor
/// position, colour queries, focus reports) without the user typing anything,
/// and a clock started by those used to fire for an agent nobody had prompted.
/// The caller therefore calls this only for delivered input containing a
/// carriage return ([`submits_a_line`]). The query answers never reach that
/// check (the supervisor's own emulator writes them to the terminal host,
/// apart from viewer input), and the focus reports the supervisor encodes
/// from the client's focus messages, `CSI I` and `CSI O`, carry no carriage
/// return. That firing is a user-facing notification, so it must be true
/// (R-C7QWK). The whole frame must have been accepted for the
/// terminal (`grid_stream::HostAttach::queue_for_pump`).
/// `before_input` must be the latest reading taken before delivery:
/// answering a dialog can dismiss it before the send completes, but that Enter
/// gave the agent no prompt to report. An outdated waiting reading can defer
/// the clock to another Enter. Handoff must also be the reading from before
/// delivery, even when another attachment has since seen the marker.
pub(crate) fn note_first_input(entry: &SessionEntry, before_input: ScreenState, handed_off: bool) {
    if !handed_off || before_input == ScreenState::Waiting {
        return;
    }
    entry
        .run
        .first_input
        .lock()
        .expect("first-input mutex poisoned")
        .get_or_insert_with(Instant::now);
}

/// Whether one input frame to the agent terminal submits a line: whether it
/// holds an Enter that is not part of something else.
///
/// Such a frame can start the silent-hook clock ([`note_first_input`]),
/// because an agent has nothing to report before the user submits something,
/// and its firing is a user-facing notification that must be true (R-C7QWK).
/// A carriage return counts unless it is preceded by ESC: Farhelm's own
/// Shift+Enter (and Alt+Enter) sends `ESC CR` precisely so the agent inserts
/// a newline instead of submitting (R-69Y1W).
///
/// Pastes are not this function's business. The grid sender judges a paste
/// whole once its last part arrives and never asks here about a bracketed
/// one (`grid_stream.rs`, `collect_paste`, R-SQ4MM), and the encoder strips
/// every ESC from a paste's text, so an unbracketed paste classified here
/// carries no markers. A `Text` frame is classified
/// as sent: a client that types the marker bytes itself gets no paste
/// treatment. This used to skip carriage returns between xterm.js-style
/// markers in the same frame; the desktop app sends every paste as paste
/// messages, so that scan had nothing left to match.
///
/// The terminal's automatic replies to the agent's own queries are not
/// viewer input at all ([`note_first_input`]). This only classifies bytes:
/// [`note_first_input`] separately excludes an Enter while the latest
/// pre-delivery screen reading shows a dialog.
pub(crate) fn submits_a_line(frame: &[u8]) -> bool {
    frame
        .iter()
        .enumerate()
        .any(|(index, &byte)| byte == b'\r' && (index == 0 || frame[index - 1] != 0x1b))
}

/// Publish an identity and immediately hint a changed restart offer or explanation.
/// A refresh may be cancelled after publishing one session, so delaying the hint
/// until the whole pass finishes would lose that session's update.
pub(crate) fn advance_capture(
    sup: &Supervisor,
    entry: &SessionEntry,
    state: &mut CaptureState,
    next: CaptureState,
) -> bool {
    // Taken under the caller's capture lock (`state`): the runtime's lock
    // nests inside it, which `status::entry_restart_offer` explains.
    let continues_none = super::status::continues_no_conversation(entry);
    let fields = |state: &CaptureState| super::status::restart_fields(entry, continues_none, state);
    let before = fields(state);
    let advanced = state.advance(next);
    if fields(state) != before {
        sup.hint_sessions_changed();
    }
    advanced
}

/// Reconcile each reported row under the same claim used for admission.
/// Startup reports can precede entry publication, and Restart can withdraw
/// readiness independently. Reloading only after taking the claim
/// prevents an older observation from overwriting a newer accepted report.
/// Historical non-hook identities are left intact without re-verification.
/// Periodic refresh skips busy claims so watch admissions cannot stall the
/// ticker; decision-time callers wait for the serialized observation.
async fn refresh_report_only_captures(sup: &Supervisor, entries: &[Arc<SessionEntry>], wait: bool) {
    for entry in entries {
        // Every integrated kind, asked of the integration seam rather than
        // listed here: a hand-written list silently skipped any kind added
        // later, leaving its reported identity unmirrored.
        if crate::agent_kind::integration_for(entry.snapshot.kind).is_none() {
            continue;
        }
        // The ticker must skip an admission that owns this claim rather than
        // parking all sampling behind that session's exact-file verification.
        // Restart and explicit reconciliation still need a completed refresh.
        let _claim = if wait {
            sup.capture_locks.claim(&entry.info.id).await
        } else {
            let Some(claim) = sup.capture_locks.try_claim(&entry.info.id) else {
                continue;
            };
            claim
        };
        let before = entry
            .run
            .capture
            .lock()
            .expect("capture mutex poisoned")
            .committed_conversation()
            .map(str::to_string);
        let row = match sup.store.session(&entry.info.id).await {
            Ok(Some(row)) => row,
            Ok(None) => continue,
            Err(error) => {
                warn!(session = %entry.info.id, %error, "could not refresh reported conversation");
                continue;
            }
        };
        if row.generation != entry.generation
            || row.agent_kind() != entry.snapshot.kind
            || row.conversation_source.as_deref() != Some("hook")
        {
            continue;
        }
        let kind = row.agent_kind();
        let Some(conversation) = row.captured_conversation else {
            continue;
        };
        // A stored value, not a hook report: Claude's may be the locator admission built from its report.
        if !crate::agent_kind::accepts_stored_conversation(kind, &conversation) {
            continue;
        }
        let ownership_version = row.capture_ownership_version;
        let mut state = entry.run.capture.lock().expect("capture mutex poisoned");
        if state.committed_conversation() == before.as_deref() {
            advance_capture(
                sup,
                entry,
                &mut state,
                CaptureState::Reported {
                    conversation,
                    ownership_version,
                },
            );
        }
    }
}

/// Whether the wait for `kind`'s report starts when its agent is first seen
/// working, rather than at the first submitted line (R-JWRWJ).
///
/// That is so for an agent that reports only with a prompt, since the line
/// may have been a command it answers by itself (`/model`), after which no
/// report is due. It takes a reader that recognizes the agent at work.
/// Without one (Antigravity) the line stays the only evidence there is, and
/// the warning is worded for that (`notifications::hook_silent_text`).
pub(super) fn timed_from_seen_work(kind: farhelm_proto::AgentKind) -> bool {
    kind.restart_readiness()
        .is_some_and(farhelm_proto::RestartReadiness::comes_with_first_prompt)
        && reader_for(kind).has_screen_rules()
}

/// When the wait for this launch's report started: at the first qualifying
/// line, or at the first work seen after it ([`timed_from_seen_work`]).
/// `None` while the report is not due yet.
fn silent_hook_clock(entry: &SessionEntry) -> Option<Instant> {
    if timed_from_seen_work(entry.snapshot.kind) {
        entry
            .run
            .activity
            .lock()
            .expect("activity mutex poisoned")
            .work_after_input
    } else {
        *entry
            .run
            .first_input
            .lock()
            .expect("first-input mutex poisoned")
    }
}

/// Warn once when an injected hook has held no identity past its budget.
///
/// A launch that has ended is passed over: its agent can no longer report,
/// and the user learns nothing from hearing that it did not.
///
/// The capture mutex makes the identity check and latch atomic against both
/// another evaluation and report publication. A durable report whose mirror is
/// not published yet can still produce one spurious line; this diagnostic does
/// not serialize admission merely to make the log tidier. Carried Resume
/// identities suppress it even when the new launch's hook stays silent.
/// Returns the entries it warned for, which the capture pass turns into
/// notifications (this function holds a std mutex and records nothing
/// itself) and which expose actual emissions to tests without a tracing
/// subscriber.
fn report_liveness_tripwire(
    entries: &[Arc<SessionEntry>],
    timeout: Duration,
    now: Instant,
) -> Vec<Arc<SessionEntry>> {
    let ordering = std::sync::atomic::Ordering::Relaxed;
    let mut warned = Vec::new();
    for entry in entries {
        if !entry.run.hooked.load(ordering) {
            continue;
        }
        let Some(at) = silent_hook_clock(entry) else {
            continue;
        };
        if now.saturating_duration_since(at) < timeout {
            continue;
        }
        if entry
            .run
            .outcome
            .lock()
            .expect("outcome mutex poisoned")
            .is_terminal()
        {
            continue;
        }
        let warn_now = {
            let state = entry.run.capture.lock().expect("capture mutex poisoned");
            let first =
                state.committed_conversation().is_none() && !entry.run.hook_warned.load(ordering);
            if first {
                entry.run.hook_warned.store(true, ordering);
            }
            first
        };
        if warn_now {
            warned.push(Arc::clone(entry));
            warn!(session = %entry.info.id,
                "this session was launched with a conversation hook but holds no conversation identity");
        }
    }
    warned
}

#[cfg(test)]
mod tests {
    use super::super::core::tests::{StateDir, entry_with};
    use super::*;
    use crate::agent_kind::IntegrationSnapshot;
    use crate::store::LastOutcome;
    use farhelm_proto::AgentKind;

    /// A later report replaces the current identity, but an empty observation
    /// cannot withdraw it. Otherwise an overlapping refresh could erase a report.
    #[test]
    fn only_another_identity_can_replace_a_stored_identity() {
        let mut state = CaptureState::Reported {
            conversation: "first".into(),
            ownership_version: 1,
        };
        assert!(state.advance(CaptureState::Reported {
            conversation: "second".into(),
            ownership_version: 2,
        }));
        assert_eq!(state.committed_conversation(), Some("second"));
        assert!(!state.advance(CaptureState::Unclaimed));
        assert_eq!(state.committed_conversation(), Some("second"));
    }

    /// Build only the launch state the warning reads, without starting an agent.
    /// The kind is varied to ensure this diagnostic follows injection rather
    /// than a hard-coded subset of integrations. With `at`, a line was
    /// submitted and work recognized at that instant, which starts the clock
    /// whichever of the two `kind` is timed from.
    fn entry(
        kind: AgentKind,
        hooked: bool,
        at: Option<Instant>,
        identity: bool,
    ) -> Arc<SessionEntry> {
        let mut entry = entry_with(None, crate::store::LastOutcome::Running);
        entry.snapshot = IntegrationSnapshot {
            custom_reporting: None,
            restart_compatibility_refusal: None,
            kind,
            wrapper_prefix_words: 0,
            resume_template: None,
        };
        *entry.run.first_input.lock().unwrap() = at;
        entry.run.activity.lock().unwrap().work_after_input = at;
        entry
            .run
            .hooked
            .store(hooked, std::sync::atomic::Ordering::Relaxed);
        if identity {
            *entry.run.capture.lock().unwrap() = CaptureState::Reported {
                conversation: "stored-conversation".to_string(),
                ownership_version: 0,
            };
        }
        Arc::new(entry)
    }

    /// Every injected integration warns once, a minute after its report was
    /// due: from the first work seen after the submitted line for Codex and
    /// Muse, whose report comes with a prompt, and from the line itself for
    /// the rest. Advancing the supplied clock proves both the exact boundary
    /// and the once-per-launch latch without scheduling or sleeps.
    #[test]
    fn hooked_launches_warn_once_after_input() {
        let line = Instant::now();
        let work = line + REPORT_WARNING_AFTER * 10;
        for &kind in AgentKind::ALL {
            let entry = entry(kind, true, Some(line), false);
            entry.run.activity.lock().unwrap().work_after_input = Some(work);
            let at = if matches!(kind, AgentKind::Codex | AgentKind::Muse) {
                work
            } else {
                line
            };
            let entries = [entry];
            assert_eq!(
                report_liveness_tripwire(
                    &entries,
                    REPORT_WARNING_AFTER,
                    at + REPORT_WARNING_AFTER - Duration::from_nanos(1)
                )
                .len(),
                0,
                "{kind:?}"
            );
            assert_eq!(
                report_liveness_tripwire(&entries, REPORT_WARNING_AFTER, at + REPORT_WARNING_AFTER)
                    .len(),
                1,
                "{kind:?}"
            );
            assert_eq!(
                report_liveness_tripwire(
                    &entries,
                    REPORT_WARNING_AFTER,
                    at + REPORT_WARNING_AFTER * 2
                )
                .len(),
                0,
                "{kind:?}"
            );
        }
    }

    /// Spec (R-C7QWK, R-JWRWJ): for Codex and Muse a submitted line that no
    /// recognized work follows never leads to the warning. Every other agent
    /// is warned about from the line alone, Antigravity included, whose work
    /// Farhelm cannot see.
    ///
    /// Why it matters: `/model` is a submitted line too, and Codex sends no
    /// prompt and so no report for it. The user was told that Restart could
    /// not resume a conversation that did not exist yet.
    #[test]
    fn a_submitted_command_is_no_missing_report_where_work_can_be_seen() {
        let line = Instant::now();
        for &kind in AgentKind::ALL {
            let entry = entry(kind, true, Some(line), false);
            entry.run.activity.lock().unwrap().work_after_input = None;
            let warned = report_liveness_tripwire(
                &[entry],
                REPORT_WARNING_AFTER,
                line + REPORT_WARNING_AFTER * 100,
            );
            assert_eq!(
                warned.is_empty(),
                matches!(kind, AgentKind::Codex | AgentKind::Muse),
                "{kind:?}"
            );
        }
    }

    /// Spec (R-C7QWK): a launch whose agent has ended, however it ended, is
    /// not warned about.
    ///
    /// Why it matters: an agent the user quit within the minute can no longer
    /// report anything, so the warning would only be noise on a session that
    /// is over.
    #[test]
    fn an_ended_launch_gets_no_silent_hook_warning() {
        let at = Instant::now();
        let due = at + REPORT_WARNING_AFTER;
        for &kind in AgentKind::ALL {
            for outcome in [
                LastOutcome::Exited {
                    exit_code: Some(0),
                    annotation: None,
                },
                LastOutcome::Interrupted,
                LastOutcome::Error {
                    detail: "exec failed".into(),
                },
            ] {
                let ended = entry(kind, true, Some(at), false);
                *ended.run.outcome.lock().unwrap() = outcome.clone();
                assert!(
                    report_liveness_tripwire(&[ended], REPORT_WARNING_AFTER, due).is_empty(),
                    "{kind:?} {outcome:?}"
                );
            }
            let running = entry(kind, true, Some(at), false);
            assert_eq!(
                report_liveness_tripwire(&[running], REPORT_WARNING_AFTER, due).len(),
                1,
                "fixture premise: {kind:?} is warned about while it runs"
            );
        }
    }

    /// The same terminal can take an Enter for preparation and then take one
    /// for the agent. A later handoff must not turn preparation input into a
    /// prompt, and only proof for this attempt qualifies the next line.
    #[farhelm_testtrace::test]
    async fn a_preparation_enter_stays_quiet_until_a_later_agent_enter() {
        let state = StateDir::new();
        let mut entry = entry(AgentKind::Claude, true, None, false);
        Arc::get_mut(&mut entry).unwrap().generation = 1;
        entry.run.handoff_seen.store(false, Ordering::Relaxed);
        let old = LaunchArtifacts::for_launch(state.path(), &entry.info.id, 0);
        let current = LaunchArtifacts::for_launch(state.path(), &entry.info.id, 1);
        std::fs::create_dir_all(current.spec().parent().unwrap()).unwrap();
        std::fs::write(old.handoff(), []).unwrap();
        std::fs::write(current.waypoint(), []).unwrap();
        std::os::unix::fs::symlink(old.handoff(), current.handoff()).unwrap();

        let during_preparation = handoff_seen_before_input(state.path(), &entry).await;
        assert!(!during_preparation);
        assert!(!entry.run.handoff_seen.load(Ordering::Relaxed));

        std::fs::remove_file(current.handoff()).unwrap();
        std::fs::write(current.handoff(), []).unwrap();
        let after_handoff = handoff_seen_before_input(state.path(), &entry).await;
        assert!(after_handoff);

        // The marker and the shared latch can both arrive before that first
        // frame is accounted for. Only the proof taken before it counts.
        note_first_input(&entry, ScreenState::Idle, during_preparation);
        assert!(entry.run.first_input.lock().unwrap().is_none());
        let entries = [entry];
        assert!(
            report_liveness_tripwire(
                &entries,
                REPORT_WARNING_AFTER,
                Instant::now() + REPORT_WARNING_AFTER,
            )
            .is_empty()
        );

        note_first_input(&entries[0], ScreenState::Idle, after_handoff);
        let first = entries[0].run.first_input.lock().unwrap().unwrap();
        let deadline = first + REPORT_WARNING_AFTER;
        assert_eq!(
            report_liveness_tripwire(&entries, REPORT_WARNING_AFTER, deadline).len(),
            1
        );
        assert!(report_liveness_tripwire(&entries, REPORT_WARNING_AFTER, deadline).is_empty());
    }

    /// An accepted report before expiry suppresses the warning, just as an
    /// identity carried across Resume does. A launch that never received a
    /// hook or never took input has no diagnostic deadline at all.
    #[test]
    fn identities_and_unstarted_deadlines_stay_silent() {
        let at = Instant::now();
        for &kind in AgentKind::ALL {
            let reported = entry(kind, true, Some(at), false);
            assert!(
                reported
                    .run
                    .capture
                    .lock()
                    .unwrap()
                    .advance(CaptureState::Reported {
                        conversation: "accepted-report".to_string(),
                        ownership_version: 1,
                    })
            );
            let entries = [
                reported,
                entry(kind, true, Some(at), true),
                entry(kind, false, Some(at), false),
                entry(kind, true, None, false),
            ];
            assert_eq!(
                report_liveness_tripwire(&entries, REPORT_WARNING_AFTER, at + REPORT_WARNING_AFTER)
                    .len(),
                0,
                "{kind:?}"
            );
        }
    }

    /// Seed `id`'s stored row the way a hooked Claude launch leaves it,
    /// with or without a captured conversation, and publish a matching entry
    /// whose clock ([`silent_hook_clock`]) started past the tripwire's budget.
    async fn silent_hook_session(sup: &Supervisor, id: &str, captured: Option<&str>) {
        silent_hook_session_of(sup, id, captured, AgentKind::Claude).await;
    }

    /// [`silent_hook_session`] for a launch integrated as `kind`, the part
    /// the silent-hook rule asks about.
    async fn silent_hook_session_of(
        sup: &Supervisor,
        id: &str,
        captured: Option<&str>,
        kind: AgentKind,
    ) {
        let launch = farhelm_proto::SessionLaunch::Legacy {
            invocation: "claude".into(),
            agent_kind: kind,
            resume_template: Some(vec![
                "claude".into(),
                "--resume".into(),
                "{conversation}".into(),
            ]),
        };
        seed_silent_hook_session(sup, id, captured, launch, false).await;
    }

    /// Keep the published launch and its snapshot in sync with the stored
    /// row. The kind alone can't distinguish report timing across versions
    /// of the same integration.
    async fn seed_silent_hook_session(
        sup: &Supervisor,
        id: &str,
        captured: Option<&str>,
        launch: farhelm_proto::SessionLaunch,
        handoff_marker_expected: bool,
    ) {
        let snapshot = IntegrationSnapshot::of(&launch);
        sup.store
            .insert_session(
                crate::store::StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: captured.map(|_| "hook".to_string()),
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: true,
                    handoff_marker_expected,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.to_string(),
                    title: id.to_string(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: launch.clone(),
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: crate::store::LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: captured.map(str::to_string),
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("seed the session row");
        let started = Instant::now()
            .checked_sub(REPORT_WARNING_AFTER + Duration::from_secs(1))
            .expect("a clock that has run for a minute");
        let mut published = entry_with(None, crate::store::LastOutcome::Running);
        published.info.id = id.to_string();
        published.info.agent_kind = snapshot.kind;
        published.info.launch = launch;
        published.snapshot = snapshot;
        *published.run.first_input.lock().unwrap() = Some(started);
        published.run.activity.lock().unwrap().work_after_input = Some(started);
        published
            .run
            .hooked
            .store(true, std::sync::atomic::Ordering::Relaxed);
        sup.sessions
            .lock()
            .await
            .insert(id.to_string(), Arc::new(published));
    }

    /// ID arrival and Restart readiness are separate. An ID alone prevents
    /// another warning, including during a long turn. An outstanding warning
    /// stays open until Resume, which even a verified old Grok report can't
    /// provide. Start after admission so these checks exercise the durable
    /// binding and the ordinary capture pass, independent of process proof.
    #[farhelm_testtrace::test]
    async fn late_grok_reports_suppress_new_warnings_but_only_resume_resolves_them() {
        use crate::agent_kind::grok::GrokLocator;
        use farhelm_proto::{CommandLaunch, LaunchHarness, RestartOffer, SessionLaunch};
        let state = StateDir::new();
        let sup = Supervisor::new(state.path()).await.unwrap();
        let conversation = uuid::Uuid::new_v4().to_string();
        let when = Some("2026-09-22T12:00:00Z");
        for (harness, id, expected) in [
            (LaunchHarness::Grok, "old", RestartOffer::NotCaptured),
            (LaunchHarness::GrokBuild, "unified", RestartOffer::Resume),
        ] {
            let launch = SessionLaunch::Command(CommandLaunch {
                agent: Some(harness),
                command: "grok --no-leader {farhelm_args}".into(),
                resume: Some("grok --no-leader {farhelm_args} --resume {conversation}".into()),
                custom_agent: None,
                yolo: false,
            });
            let on_time = format!("{id}-on-time");
            seed_silent_hook_session(&sup, id, None, launch.clone(), false).await;
            seed_silent_hook_session(&sup, &on_time, None, launch, false).await;
            let path = if harness.is_old_grok() {
                "/grok/updates.jsonl".to_string()
            } else {
                format!(
                    "/grok/agent-host/projects/work/agent-transcripts/{conversation}/{conversation}.jsonl"
                )
            };
            let mut locator =
                GrokLocator::reported(conversation.clone(), Some(path), when).unwrap();
            assert!(!locator.resumable);
            let pending = locator.encode().unwrap();
            assert!(
                sup.store
                    .admit_ownership_proven_conversation(&on_time, 0, None, 0, &pending)
                    .await
                    .unwrap()
            );
            sup.capture_pass(true).await;
            assert!(
                sup.store
                    .session_notifications(&on_time)
                    .await
                    .unwrap()
                    .is_empty()
            );
            let warnings = sup.store.session_notifications(id).await.unwrap();
            assert_eq!(warnings.len(), 1);
            let text = &warnings[0].text;
            assert!(text.contains("feedback from the help (?) menu"), "{text}");
            if harness.is_old_grok() {
                assert!(
                    text.contains("Grok (old)")
                        && text.contains("after your first prompt")
                        && text.contains("saved command and permissions"),
                    "{text}"
                );
            } else {
                assert!(
                    text.contains("at startup")
                        && text.contains("first reply")
                        && text.contains("when an existing conversation opens"),
                    "{text}"
                );
            }
            assert!(
                sup.store
                    .admit_ownership_proven_conversation(id, 0, None, 0, &pending)
                    .await
                    .unwrap()
            );
            sup.capture_pass(true).await;
            assert_eq!(sup.store.session_notifications(id).await.unwrap(), warnings);
            locator.resumable = true;
            let ready = locator.encode().unwrap();
            assert!(
                sup.store
                    .admit_ownership_proven_conversation(id, 0, Some(&pending), 1, &ready)
                    .await
                    .unwrap()
            );
            sup.capture_pass(true).await;
            let entry = sup.sessions.lock().await.get(id).cloned().unwrap();
            assert_eq!(
                super::super::status::session_restart_offer(&entry),
                expected
            );
            let after = sup.store.session_notifications(id).await.unwrap();
            assert_eq!(after.len(), 1);
            assert_eq!(after[0].seq, warnings[0].seq);
            assert_eq!(after[0].resolved, expected == RestartOffer::Resume);
        }
    }

    /// Spec (R-C7QWK, R-QCJFR): a hooked launch that has not reported a
    /// minute after the first submitted line gets exactly one notification
    /// when it can resume. A launch with a stored identity or without a
    /// resume command gets none. The silent launch here is legacy, so its warning must omit Restart with….
    ///
    /// Repeating the notice would fill the session's list with copies. The
    /// capture pass refreshes the reported session's stale mirror before
    /// checking for silence. With Resume off, the diagnostic still fires.
    #[farhelm_testtrace::test]
    async fn a_silent_hook_notifies_once_unless_the_store_holds_an_identity() {
        let state = StateDir::new();
        let sup = Supervisor::new(state.path()).await.expect("supervisor");
        silent_hook_session(&sup, "silent", None).await;
        silent_hook_session(&sup, "reported", Some("stored-conversation")).await;
        let no_resume = farhelm_proto::SessionLaunch::Command(farhelm_proto::CommandLaunch {
            command: "grok".into(),
            yolo: false,
            agent: Some(farhelm_proto::LaunchHarness::Grok),
            custom_agent: None,
            resume: None,
        });
        let snapshot = IntegrationSnapshot::of(&no_resume);
        assert!(
            snapshot.resume_template.is_none()
                && snapshot
                    .kind
                    .restart_readiness()
                    .is_some_and(farhelm_proto::RestartReadiness::due_by_first_prompt),
            "the launch would be eligible for a warning if it had a resume command"
        );
        seed_silent_hook_session(&sup, "resume-off", None, no_resume, false).await;
        // The same agent in an Agent launch can take a conversation ID.
        let agent = super::super::core::tests::named_test_launch();
        assert!(IntegrationSnapshot::of(&agent).resume_template.is_some());
        seed_silent_hook_session(&sup, "named", None, agent, false).await;

        sup.capture_pass(true).await;
        sup.capture_pass(true).await;

        let named = sup.store.session_notifications("named").await.unwrap();
        assert_eq!(named.len(), 1);
        assert!(named[0].text.contains("choose Restart with…"), "{named:?}");
        let silent = sup
            .store
            .session_notifications("silent")
            .await
            .expect("list");
        assert_eq!(silent.len(), 1, "one notification per launch: {silent:?}");
        assert_eq!(
            silent[0].text,
            super::super::notifications::hook_silent_text(
                AgentKind::Claude,
                farhelm_proto::LaunchKind::Legacy,
                false
            )
        );
        let entry = sup
            .sessions
            .lock()
            .await
            .get("silent")
            .cloned()
            .expect("entry");
        let info = super::super::status::entry_info(&entry);
        assert_eq!(
            info.notifications, silent,
            "replies carry the recorded notification"
        );

        assert!(
            sup.store
                .session_notifications("reported")
                .await
                .expect("list")
                .is_empty(),
            "a stored identity suppresses the notification"
        );
        assert!(
            sup.store
                .session_notifications("resume-off")
                .await
                .expect("list")
                .is_empty(),
            "a command with Resume off has no missing-resume warning"
        );
        assert!(
            sup.sessions.lock().await["resume-off"]
                .run
                .hook_warned
                .load(std::sync::atomic::Ordering::Relaxed),
            "the supervisor still records the tripwire diagnostic with Resume off"
        );
    }

    /// Periodic refresh must not park the entire ticker behind a report's
    /// capture claim. A decision-time refresh still converges after the claim
    /// becomes free, so skipping a busy session cannot weaken Restart's reads.
    #[farhelm_testtrace::test]
    async fn periodic_refresh_skips_a_capture_claim_held_by_report_admission() {
        let state = StateDir::new();
        let sup = Supervisor::new(state.path()).await.expect("supervisor");
        silent_hook_session(&sup, "busy-report", Some("stored-conversation")).await;
        let claim = sup.capture_locks.claim("busy-report").await;
        let drain = sup.report_drain.lock().await;
        assert!(sup.capture_locks.claimed_for_test("busy-report"));
        tokio::time::timeout(Duration::from_secs(5), sup.capture_now())
            .await
            .expect("periodic capture must skip both report-owned locks");
        drop(claim);
        drop(drain);
        sup.capture_pass(true).await;
        let entry = sup
            .sessions
            .lock()
            .await
            .get("busy-report")
            .cloned()
            .unwrap();
        assert_eq!(
            entry.run.capture.lock().unwrap().committed_conversation(),
            Some("stored-conversation")
        );
    }

    /// Reload restores either hook policy, but never an old input deadline.
    /// A hooked launch needs another qualifying Enter before it can warn, and
    /// another supervisor restart must keep its notification unique. These
    /// service clocks use an explicit past anchor instead of waiting a minute.
    #[farhelm_testtrace::test]
    async fn a_reloaded_hook_warns_after_new_input_and_keeps_one_notification() {
        for hooked in [false, true] {
            let state = StateDir::new();
            let sup = Supervisor::new(state.path()).await.unwrap();
            silent_hook_session(&sup, "reloaded", None).await;
            sup.store
                .record_launch_hooked("reloaded", 0, hooked)
                .await
                .unwrap();
            assert_eq!(
                sup.store
                    .session("reloaded")
                    .await
                    .unwrap()
                    .unwrap()
                    .launch_hooked,
                hooked
            );
            drop(sup);

            let mut prior_warning = None;
            for restart in 0..2 {
                let sup = Supervisor::new(state.path()).await.unwrap();
                let entry = sup.sessions.lock().await.get("reloaded").cloned().unwrap();
                assert_eq!(
                    entry.run.hooked.load(std::sync::atomic::Ordering::Relaxed),
                    hooked
                );
                assert!(entry.run.first_input.lock().unwrap().is_none());
                assert!(
                    !entry
                        .run
                        .hook_warned
                        .load(std::sync::atomic::Ordering::Relaxed)
                );
                // The seeded row has no terminal, so the reload concludes
                // that its agent ended, and an ended launch gets no warning
                // (R-C7QWK). Stand in for the agent that is still running,
                // which is the one this test is about, in the stored row
                // too: the store refuses the warning by what it holds.
                *entry.run.outcome.lock().unwrap() = LastOutcome::Running;
                sup.store
                    .conn
                    .lock()
                    .execute(
                        "UPDATE sessions SET outcome_state = 'running' WHERE id = 'reloaded'",
                        [],
                    )
                    .unwrap();
                sup.capture_pass(true).await;
                assert_eq!(
                    sup.store
                        .session_notifications("reloaded")
                        .await
                        .unwrap()
                        .len(),
                    usize::from(hooked && restart > 0),
                    "reload alone must add no notification"
                );

                let handed_off = handoff_seen_before_input(state.path(), &entry).await;
                assert_eq!(handed_off, hooked, "an older hooked launch needs no marker");
                note_first_input(&entry, ScreenState::Working, handed_off);
                assert_eq!(entry.run.first_input.lock().unwrap().is_some(), hooked);
                sup.capture_pass(true).await;
                assert_eq!(
                    sup.store
                        .session_notifications("reloaded")
                        .await
                        .unwrap()
                        .len(),
                    usize::from(hooked && restart > 0),
                    "a new Enter has not exhausted its budget"
                );
                if let Some(at) = entry.run.first_input.lock().unwrap().as_mut() {
                    *at = at
                        .checked_sub(REPORT_WARNING_AFTER + Duration::from_secs(1))
                        .unwrap();
                }
                sup.capture_pass(true).await;
                sup.capture_pass(true).await;
                let notifications = sup.store.session_notifications("reloaded").await.unwrap();
                assert_eq!(
                    notifications.len(),
                    usize::from(hooked),
                    "one notification across passes and supervisor restarts"
                );
                if let Some(prior) = prior_warning.as_ref() {
                    assert_eq!(
                        &notifications, prior,
                        "reload must preserve sequence and time, not reopen the warning as new"
                    );
                }
                prior_warning = Some(notifications);
            }
        }
    }

    /// A reload during preparation remembers that the current shim still
    /// owes a marker. Absence suppresses the clock until that shim hands off.
    #[farhelm_testtrace::test]
    async fn a_reloaded_current_launch_still_waits_for_handoff() {
        let state = StateDir::new();
        let id = "reloaded-current";
        let sup = Supervisor::new(state.path()).await.unwrap();
        seed_silent_hook_session(
            &sup,
            id,
            None,
            farhelm_proto::SessionLaunch::plain_command("agent"),
            true,
        )
        .await;
        drop(sup);

        let sup = Supervisor::new(state.path()).await.unwrap();
        let entry = sup.sessions.lock().await.get(id).cloned().unwrap();
        assert!(entry.run.hooked.load(Ordering::Relaxed));
        assert!(entry.run.first_input.lock().unwrap().is_none());
        let artifacts = LaunchArtifacts::for_launch(state.path(), id, entry.generation);
        assert!(!artifacts.handoff().exists());
        assert!(!handoff_seen_before_input(state.path(), &entry).await);

        std::fs::create_dir_all(artifacts.spec().parent().unwrap()).unwrap();
        std::fs::write(artifacts.handoff(), []).unwrap();
        assert!(handoff_seen_before_input(state.path(), &entry).await);
    }

    /// The shim publishes handoff immediately before exec. A viewer can
    /// submit a line in the interval before exec fails, but a startup error
    /// takes the place of the hook warning even if the mirror is still stale.
    /// The same goes for a launch whose agent exited.
    #[farhelm_testtrace::test]
    async fn exec_failure_after_handoff_suppresses_the_hook_warning() {
        let state = StateDir::new();
        let sup = Supervisor::new(state.path()).await.unwrap();
        let failure = crate::store::Transition::SentinelError {
            detail: "exec failed".to_string(),
            address: None,
            inferred: false,
        };
        let exit = crate::store::Transition::ObservedExit {
            exit_code: Some(0),
            stopped_before_start: false,
        };
        for (id, end) in [("failed-exec", failure), ("exited", exit)] {
            silent_hook_session(&sup, id, None).await;
            let entry = sup.sessions.lock().await[id].clone();
            assert!(
                entry.run.first_input.lock().unwrap().unwrap().elapsed() >= REPORT_WARNING_AFTER
            );
            assert!(entry.snapshot.resume_template.is_some());
            sup.store
                .transition(id, entry.generation, end)
                .await
                .unwrap();
            let stored = sup.store.session(id).await.unwrap().unwrap();
            assert!(
                stored.outcome.is_terminal(),
                "{id}: the premise: {:?}",
                stored.outcome
            );
            assert_eq!(*entry.run.outcome.lock().unwrap(), LastOutcome::Running);
            sup.notify_hook_silent(&entry).await;
            assert!(
                sup.store
                    .session_notifications(id)
                    .await
                    .unwrap()
                    .is_empty(),
                "{id}: the durable end refuses the warning"
            );

            *entry.run.outcome.lock().unwrap() = stored.outcome;
            assert!(
                report_liveness_tripwire(&[entry], REPORT_WARNING_AFTER, Instant::now()).is_empty(),
                "{id}: the mirrored end does too"
            );
        }
    }

    /// A late accepted identity must resolve the existing silent-hook warning,
    /// including a warning read from storage by a later supervisor. The normal
    /// capture pass must do this; relying only on the report transition misses
    /// startup admission before the session entry exists.
    #[farhelm_testtrace::test]
    async fn a_late_report_resolves_silent_hook_history_across_supervisor_restart() {
        for restart in [false, true] {
            let state = StateDir::new();
            let mut sup = Supervisor::new(state.path()).await.unwrap();
            silent_hook_session(&sup, "late", None).await;
            sup.capture_pass(true).await;
            let before = sup.store.session_notifications("late").await.unwrap();
            assert_eq!(before.len(), 1);
            assert!(
                !before[0].resolved,
                "fixture must first record a real warning"
            );
            assert!(
                sup.store
                    .replace_reported_conversation_if_current("late", 0, None, "late-conversation")
                    .await
                    .unwrap()
            );
            if restart {
                // Admission may persist before startup publishes an entry.
                // The constructor must load the warning and reconcile it.
                drop(sup);
                sup = Supervisor::new(state.path()).await.unwrap();
            } else {
                sup.capture_pass(true).await;
            }
            let published = sup.sessions.lock().await.get("late").cloned().unwrap();
            assert_eq!(
                super::super::status::session_restart_offer(&published),
                farhelm_proto::RestartOffer::Resume,
                "the late identity must actually restore Resume, restart={restart}"
            );
            let resolved = sup.store.session_notifications("late").await.unwrap();
            assert!(resolved[0].resolved, "restart={restart}");
            assert_eq!(
                (resolved[0].seq, resolved[0].at, &resolved[0].text),
                (before[0].seq, before[0].at, &before[0].text)
            );
            assert_eq!(
                super::super::notifications::notification_wire(
                    &published.session.notifications.lock().unwrap()
                ),
                resolved,
                "the listing cell must publish the resolution, restart={restart}"
            );
        }
    }

    /// Only unresolved warnings that Resume can resolve for this launch may
    /// open a resolve transaction. Old launches, setup failures, unknown kinds
    /// and resolved history remain visible without paying that cost every pass.
    /// SQLite's authorizer observes actual BEGIN statements, so a no-op SQL
    /// update cannot pass this test merely because it changes no rows.
    #[farhelm_testtrace::test]
    async fn notification_resolution_skips_transactions_without_eligible_history() {
        use rusqlite::hooks::{AuthAction, AuthContext, Authorization, TransactionOperation};
        use std::sync::atomic::{AtomicUsize, Ordering};

        let state = StateDir::new();
        let sup = Supervisor::new(state.path()).await.unwrap();
        let cases = [
            ("setup", "hook_not_added", false, false, false),
            ("reporter", "reporter_mismatch", false, false, false),
            ("unknown", "future_warning", false, false, false),
            ("older", "hook_silent", true, false, false),
            ("resolved", "resume_withdrawn", false, true, false),
            ("silent", "hook_silent", false, false, true),
            ("withdrawn", "resume_withdrawn", false, false, true),
        ];
        let mut entries = Vec::new();
        for (id, kind, older, resolved, should_resolve) in cases {
            silent_hook_session(&sup, id, Some("ready-conversation")).await;
            assert!(
                sup.store
                    .record_session_notification(id, 0, kind, "fixture warning", 100, false,)
                    .await
                    .unwrap()
            );
            if resolved {
                assert!(
                    sup.store
                        .resolve_session_notifications_if_current(
                            id,
                            0,
                            "ready-conversation",
                            &[kind],
                        )
                        .await
                        .unwrap()
                );
            }
            let mut published = sup.sessions.lock().await.remove(id).unwrap();
            let entry = Arc::get_mut(&mut published).unwrap();
            if older {
                sup.store
                    .conn
                    .lock()
                    .execute("UPDATE sessions SET generation = 1 WHERE id = ?1", [id])
                    .unwrap();
                entry.generation = 1;
            }
            assert!(
                entry
                    .run
                    .capture
                    .lock()
                    .unwrap()
                    .advance(CaptureState::Reported {
                        conversation: "ready-conversation".into(),
                        ownership_version: 0,
                    })
            );
            assert_eq!(
                super::super::status::session_restart_offer(entry),
                farhelm_proto::RestartOffer::Resume
            );
            sup.sessions
                .lock()
                .await
                .insert(id.into(), published.clone());
            sup.reload_notification_cell(id).await;
            let stored = sup.store.session_notification_records(id).await.unwrap();
            assert_eq!(stored.len(), 1);
            assert_eq!(stored[0].kind, kind);
            assert_eq!(stored[0].generation, 0);
            assert_eq!(stored[0].notification.resolved, resolved);
            entries.push((published, resolved, should_resolve));
        }

        let begins = Arc::new(AtomicUsize::new(0));
        let observed = begins.clone();
        sup.store
            .conn
            .lock()
            .authorizer(Some(move |context: AuthContext<'_>| {
                if let AuthAction::Transaction {
                    operation: TransactionOperation::Begin,
                } = context.action
                {
                    observed.fetch_add(1, Ordering::Relaxed);
                }
                Authorization::Allow
            }))
            .unwrap();
        for (entry, was_resolved, should_resolve) in entries {
            let before = begins.load(Ordering::Relaxed);
            sup.resolve_resumable_notifications(std::slice::from_ref(&entry))
                .await;
            assert_eq!(
                begins.load(Ordering::Relaxed) - before,
                usize::from(should_resolve),
                "{}",
                entry.info.id
            );
            let wire = sup.published_notifications(&entry.info.id).await;
            assert_eq!(wire.len(), 1);
            assert_eq!(
                wire[0].resolved,
                was_resolved || should_resolve,
                "{}",
                entry.info.id
            );
            let settled = begins.load(Ordering::Relaxed);
            sup.resolve_resumable_notifications(std::slice::from_ref(&entry))
                .await;
            assert_eq!(
                begins.load(Ordering::Relaxed),
                settled,
                "settled history must skip subsequent writes"
            );
        }
        sup.store
            .conn
            .lock()
            .authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
            .unwrap();
    }

    /// Spec (R-C7QWK): an agent that reports only after its first
    /// reply (Pi here; OMP alike) is never told its hook is silent, because a
    /// first turn can outlast any wait and the notification has to be true.
    #[farhelm_testtrace::test]
    async fn a_silent_hook_does_not_notify_for_an_agent_that_reports_after_its_reply() {
        let state = StateDir::new();
        let sup = Supervisor::new(state.path()).await.expect("supervisor");
        silent_hook_session_of(&sup, "pi-turn", None, AgentKind::Pi).await;

        sup.capture_pass(true).await;

        assert!(
            sup.store
                .session_notifications("pi-turn")
                .await
                .expect("list")
                .is_empty()
        );
    }

    /// Spec: the silent-hook notification is refused when the launch's
    /// stored row already holds a captured conversation even though the
    /// in-memory mirror does not yet (the store checks it in the same
    /// statement as the insert), and when the launch already has a
    /// reporter-mismatch notification (one cause, one notification).
    ///
    /// Why: the capture pass refreshes the mirror before the tripwire, so the
    /// end-to-end test above never reaches the stale-mirror case; calling the
    /// recorder directly with a stale mirror is what pins the durable guard.
    #[farhelm_testtrace::test]
    async fn a_silent_hook_is_not_recorded_over_a_stored_identity_or_a_reporter_mismatch() {
        let state = StateDir::new();
        let sup = Supervisor::new(state.path()).await.expect("supervisor");
        silent_hook_session(&sup, "stale-mirror", Some("stored-conversation")).await;
        let entry = sup
            .sessions
            .lock()
            .await
            .get("stale-mirror")
            .cloned()
            .expect("entry");
        assert!(
            entry
                .run
                .capture
                .lock()
                .unwrap()
                .committed_conversation()
                .is_none(),
            "premise: the mirror has not caught up with the stored identity"
        );
        sup.notify_hook_silent(&entry).await;
        assert!(
            sup.store
                .session_notifications("stale-mirror")
                .await
                .expect("list")
                .is_empty(),
            "a stored identity refuses the notification"
        );

        silent_hook_session(&sup, "mismatched", None).await;
        let entry = sup
            .sessions
            .lock()
            .await
            .get("mismatched")
            .cloned()
            .expect("entry");
        sup.notify_session(
            "mismatched",
            entry.generation,
            super::super::notifications::NotificationKind::ReporterMismatch,
            "mismatch",
        )
        .await;
        sup.notify_hook_silent(&entry).await;
        let texts: Vec<String> = sup
            .store
            .session_notifications("mismatched")
            .await
            .expect("list")
            .into_iter()
            .map(|notification| notification.text)
            .collect();
        assert_eq!(
            texts,
            vec!["mismatch".to_string()],
            "one cause, one notification"
        );
    }

    /// Spec: an Enter submits a line; Shift+Enter (`ESC CR`) and input with no
    /// carriage return at all (the terminal's automatic replies, a focus
    /// report) do not. Paste-marker bytes inside a frame are not a paste: a
    /// carriage return between them still counts, since bracketed pastes are
    /// judged whole by the grid sender
    /// (`grid_stream::tests::a_bracketed_paste_is_wrapped_once`) and never
    /// reach this classifier.
    ///
    /// Why: these are the inputs that start the silent-hook clock, whose
    /// firing tells the user Restart cannot resume. Counting a newline the
    /// user inserted while still composing their first prompt would tell them
    /// that a minute before the agent had anything to report. The marker case
    /// pins that the classifier no longer scans for pastes, so a reader does
    /// not mistake it for the place R-SQ4MM is kept.
    #[test]
    fn only_a_real_enter_submits_a_line() {
        assert!(submits_a_line(b"\r"));
        assert!(submits_a_line(b"hello\r"));
        assert!(!submits_a_line(b"\x1b\r"), "Shift+Enter inserts a newline");
        assert!(
            submits_a_line(b"\x1b[200~line one\rline two\x1b[201~"),
            "marker bytes in a frame are not a paste"
        );
        assert!(
            !submits_a_line(b"\x1b[?1;2c\x1b[12;40R\x1b]11;rgb:0000/0000/0000\x1b\\"),
            "terminal replies"
        );
        assert!(!submits_a_line(b"\x1b[I"), "a focus report");
        assert!(!submits_a_line(b""));
    }

    /// Answering a recognized dialog must not start a warning about a prompt
    /// the user has not submitted. Once the screen leaves that dialog, the next
    /// confirmed Enter starts the clock, and later input preserves its anchor.
    #[test]
    fn a_dialog_enter_waits_for_the_next_prompt_enter() {
        let entry = entry_with(None, crate::store::LastOutcome::Running);
        assert!(entry.run.first_input.lock().unwrap().is_none());

        note_first_input(&entry, ScreenState::Waiting, true);
        assert!(entry.run.first_input.lock().unwrap().is_none());

        note_first_input(&entry, ScreenState::Idle, true);
        let first = entry
            .run
            .first_input
            .lock()
            .unwrap()
            .expect("prompt anchor");
        note_first_input(&entry, ScreenState::Working, true);
        assert_eq!(*entry.run.first_input.lock().unwrap(), Some(first));
    }

    /// A run with no screen sample yet retains the existing Enter behavior.
    /// The dialog exclusion is evidence-based; requiring a sample would leave
    /// agents without dedicated readers unable to start the warning clock.
    #[test]
    fn an_enter_before_the_first_screen_sample_starts_the_clock() {
        let entry = entry_with(None, crate::store::LastOutcome::Running);
        let before_input = entry.run.activity.lock().unwrap().reading.state;
        assert_ne!(before_input, ScreenState::Waiting, "unsampled fixture");
        assert!(entry.run.first_input.lock().unwrap().is_none());

        note_first_input(&entry, before_input, true);

        assert!(entry.run.first_input.lock().unwrap().is_some());
    }

    /// A stored identity without ownership proof still leaves Restart unavailable. Clients need a hint
    /// to remove the explanation that applied while the session had no identity at all.
    #[farhelm_testtrace::test]
    async fn a_capture_can_remove_a_tracking_blocker_without_changing_the_offer() {
        let state = StateDir::new();
        let sup = Supervisor::new(state.path()).await.expect("supervisor");
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
        let mut entry = entry_with(None, crate::store::LastOutcome::Running);
        entry.snapshot.kind = AgentKind::Pi;
        entry.snapshot.resume_template = Some(vec!["pi".into(), "{conversation}".into()]);
        entry.run.tracking_skip = Some(farhelm_proto::TrackingSkip::HostPolicy);
        let before = super::super::status::entry_info(&entry);
        assert_eq!(before.tracking_skip, entry.run.tracking_skip);
        assert!(advance_capture(
            &sup,
            &entry,
            &mut entry.run.capture.lock().unwrap(),
            CaptureState::Reported {
                conversation: "historical".into(),
                ownership_version: 0
            },
        ));
        let after = super::super::status::entry_info(&entry);
        assert_eq!(after.restart_offer, before.restart_offer);
        assert_eq!(after.tracking_skip, None);
        hints
            .expect_hint("the tracking explanation disappeared")
            .await;
    }

    /// Spec: a capture-state advance that changes the session's restart
    /// offer marks a change hint before it returns, with no further await.
    ///
    /// Why: a capture pass publishes session by session and can be
    /// cancelled partway (for example during supervisor shutdown). Marking only when the whole pass finished would lose
    /// the hint for an offer already published, and the next pass would
    /// take that offer as its baseline and find nothing to hint.
    #[farhelm_testtrace::test]
    async fn an_advance_that_changes_the_restart_offer_hints_at_once() {
        let state = StateDir::new();
        let sup = Supervisor::new(state.path()).await.expect("supervisor");
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
        let mut entry = entry_with(None, crate::store::LastOutcome::Running);
        entry.snapshot = IntegrationSnapshot {
            custom_reporting: None,
            restart_compatibility_refusal: None,
            kind: AgentKind::Claude,
            wrapper_prefix_words: 0,
            resume_template: Some(vec![
                "claude".to_string(),
                "--resume".to_string(),
                "{conversation}".to_string(),
            ]),
        };
        let offer_before = super::super::status::session_restart_offer(&entry);

        let advanced = advance_capture(
            &sup,
            &entry,
            &mut entry.run.capture.lock().expect("capture mutex poisoned"),
            CaptureState::Reported {
                conversation: "0c3b1f6e-5a1d-4c55-9f7e-2d1f7b0a9e11".to_string(),
                ownership_version: 1,
            },
        );

        assert!(advanced, "fixture premise: the report advances the state");
        assert_ne!(
            super::super::status::session_restart_offer(&entry),
            offer_before,
            "fixture premise: the report changes the restart offer"
        );
        hints.expect_hint("the changed restart offer").await;
    }
}
