//! Codex's stateful supervisor behavior: click-time verification of its
//! reported binding, and its proven report admission (foreground-process
//! attribution plus root record validation).

use super::super::*;
use crate::agent_kind::report_pin::{PinDecision, ReportPin};
use crate::hook_report::ReportAdmission;

impl Supervisor {
    /// Check the admitted exact file only when Restart is about to use it.
    /// Missing evidence withdraws durably and notifies; conflicting metadata
    /// withdraws silently. An I/O failure refuses this attempt while retaining
    /// the offer, since no background verifier will restore a transient loss.
    pub(in crate::service::core) async fn verify_codex_resume(
        &self,
        session_id: &str,
        snapshot: &SessionSnapshot,
        launch: &SessionLaunch,
    ) -> anyhow::Result<()> {
        let stored = snapshot
            .captured_conversation
            .as_deref()
            .context("a Codex resume offer has no durable locator")?;
        let mut locator = crate::agent_kind::codex::CodexLocator::parse(stored)?;
        let verdict = locator.verify().await;
        if let Err(error) = &verdict
            && record_read_is_transient(error)
        {
            return Err(RequestError::new(
                ErrorKind::Conflict,
                format!("Farhelm couldn't read the Codex transcript ({error:#}). Please try Restart again."),
            )
            .into());
        }
        if locator.resumable {
            return Ok(());
        }
        let path = locator
            .session_file
            .as_deref()
            .context("a Codex resume offer has no transcript path")?;
        let replacement = locator.encode()?;
        let withdrawn = self
            .store
            .replace_reported_conversation_if_current(
                session_id,
                snapshot.generation,
                Some(stored),
                &replacement,
            )
            .await?;
        // The existing check also counts a transcript missing its first
        // complete record as absent. Don't imply that the path must be gone.
        let problem = if verdict.is_ok() {
            format!("The Codex transcript at {path} was missing or incomplete.")
        } else {
            format!("Farhelm couldn't verify the Codex conversation in {path}.")
        };
        self.refuse_invalid_resume(
            session_id,
            snapshot.generation,
            launch,
            withdrawn,
            verdict.is_ok(),
            problem,
        )
        .await
    }

    /// Admit a verified record from the process that ran the Codex hook.
    /// First admission pins; a recorded ancestor can correct a child-first
    /// pin, while a dead pin releases for a fresh process outside its chain.
    /// The capture claim and durable CAS keep process authority and the exact
    /// conversation binding together across reports, reloads and relaunches.
    pub(in crate::service::core) async fn report_codex_conversation(
        &self,
        id: &str,
        report: ReportedConversation,
        kind: AgentKind,
        generation: i64,
        entry: Option<Arc<SessionEntry>>,
    ) -> Result<ReportAdmission, RequestError> {
        let ReportedConversation {
            event_time: _,
            vendor: _,
            mut conversation,
            source,
            transcript_path,
            hook_event_name,
            ancestry,
            launch_generation: _,
        } = report;
        if !crate::agent_kind::codex::is_foreground_report(
            &source,
            hook_event_name.as_ref().and_then(serde_json::Value::as_str),
        ) {
            return Err(RequestError::new(
                ErrorKind::InvalidRequest,
                "Codex reported an unsupported foreground transition",
            ));
        }
        let chain = ancestry.ok_or_else(|| {
            RequestError::new(
                ErrorKind::Conflict,
                "the Codex report carries no process ancestry reaching this session's \
                 terminal root process",
            )
        })?;
        if let Some(gate) = self.seams.faults.codex_report_gate() {
            gate().await;
        }
        // Step 2: the capture claim, then the authoritative reload. A
        // readiness change in the previous conversation must neither discard
        // a legitimate clear nor let a repeated report forget a newly
        // established persistent thread, which is why the binding below is
        // read only after the claim excludes competing reports. The foreground and
        // exact-record proofs stay under that same claim so a competing report cannot
        // change the binding between either proof and the generation-fenced
        // write; moving them out would turn contention into a refusal again.
        // The claim is unbounded because all work under it is local.
        let _capture_claim = self.claim_capture_for_report(id).await;
        let row = self
            .store
            .session(id)
            .await
            .map_err(|_| {
                RequestError::new(ErrorKind::Internal, "could not verify the Codex launch")
            })?
            .ok_or_else(|| {
                RequestError::new(ErrorKind::NotFound, "the Codex session no longer exists")
            })?;
        if row.generation != generation || row.agent_kind() != kind {
            return Err(RequestError::new(
                ErrorKind::Conflict,
                "this session has moved on to another launch",
            ));
        }
        let enrichment =
            hook_event_name.as_ref().and_then(serde_json::Value::as_str) == Some("Stop");
        // Attribution must precede Stop's confirmation-only returns: a recorded
        // ancestor's Stop is a selection of its own record, not an enrichment
        // of the child conversation we previously followed by mistake.
        let attribution =
            crate::procs::positional_corridor(&chain, crate::procs::PositionalReporter::BuiltIn)
                .map_err(|reason| RequestError::new(ErrorKind::Conflict, reason))?;
        let stored_pin = self.store.report_pin(id).await.map_err(|_| {
            RequestError::new(
                ErrorKind::Internal,
                "could not read the Codex reporting-process pin",
            )
        })?;
        let pin = stored_pin
            .as_deref()
            .map(serde_json::from_str::<ReportPin>)
            .transpose()
            .map_err(|_| {
                RequestError::new(
                    ErrorKind::Internal,
                    "the Codex reporting-process pin is invalid",
                )
            })?;
        let decision = self
            .judge_report_pin(pin.as_ref(), attribution.emitter, &chain)
            .map_err(|reason| {
                // An unreadable process is not a refusal yet (R-JZY2N).
                let kind = if self.retry_failed_report_read(id) {
                    ErrorKind::Internal
                } else {
                    ErrorKind::Conflict
                };
                RequestError::new(kind, reason)
            })?;
        if decision == PinDecision::Refuse {
            if enrichment {
                return Ok(ReportAdmission::Ignored);
            }
            return Err(RequestError::new(
                ErrorKind::Conflict,
                "a process other than the pinned process cannot report a Codex conversation for this launch",
            ));
        }
        let correction = decision == PinDecision::Correct;
        let mut locator = crate::agent_kind::codex::CodexLocator::reported(
            conversation,
            transcript_path,
            hook_event_name,
        )
        .map_err(|error| RequestError::new(ErrorKind::InvalidRequest, error.to_string()))?;
        if enrichment && !correction {
            // The pinned process's Stop is confirmation. An already-ready binding
            // is rejected here before any transcript read, including after its
            // file disappears. Only Restart decides that offer is stale.
            let Some(previous) = row
                .captured_conversation
                .as_deref()
                .and_then(|value| crate::agent_kind::codex::CodexLocator::parse(value).ok())
            else {
                return Ok(ReportAdmission::Ignored);
            };
            if row.capture_ownership_version != 1
                || previous.resumable
                || previous.thread_id.is_some()
                || previous.runtime_session_id != locator.runtime_session_id
            {
                return Ok(ReportAdmission::Ignored);
            }
            if let Some(path) = previous.session_file.as_ref() {
                if locator
                    .session_file
                    .as_ref()
                    .is_some_and(|incoming| incoming != path)
                {
                    return Err(RequestError::new(
                        ErrorKind::Conflict,
                        "the Codex confirmation names a different transcript",
                    ));
                }
                locator.session_file = Some(path.clone());
            }
            locator.thread_id = previous.thread_id;
        }
        // Repeating a report is not permission to rebind an already-known
        // file to another persistent thread. Keep that expectation even
        // after Restart has withdrawn readiness; a legitimate clear/new
        // names a different runtime or path and can establish a new binding.
        if !correction
            && let Some(previous) = row
                .captured_conversation
                .as_deref()
                .and_then(|value| crate::agent_kind::codex::CodexLocator::parse(value).ok())
            && previous.runtime_session_id == locator.runtime_session_id
            && previous.session_file == locator.session_file
        {
            locator.thread_id = previous.thread_id;
        }
        locator.verify().await.map_err(|error| {
            // Only a failed read is worth another try. What the record says, or
            // that it says nothing usable, is a verdict on this report.
            let kind = if record_read_is_transient(&error) && self.retry_failed_report_read(id) {
                ErrorKind::Internal
            } else {
                ErrorKind::InvalidRequest
            };
            RequestError::new(
                kind,
                format!("the Codex report's exact record could not be verified: {error}"),
            )
        })?;
        if !locator.resumable && enrichment {
            return Ok(ReportAdmission::Ignored);
        }
        if !locator.resumable && source != "clear" {
            return Err(RequestError::new(
                ErrorKind::Conflict,
                "the Codex report has no persisted root record; the current foreground identity was not changed",
            ));
        }
        info!(target: LOG_TARGET,
            session = %id, generation, emitter_pid = attribution.emitter.pid,
            runtime_session = %locator.runtime_session_id,
            persistent_thread = ?locator.thread_id, resumable = locator.resumable,
            "attributed a Codex foreground conversation report"
        );
        conversation = locator
            .encode()
            .map_err(|error| RequestError::new(ErrorKind::InvalidRequest, error.to_string()))?;
        let replacement_pin = ReportPin::replacement_json(
            stored_pin.as_deref().zip(pin.as_ref()),
            attribution.emitter,
            attribution.ancestors,
        )
        .map_err(|error| RequestError::new(ErrorKind::Internal, error.to_string()))?;
        // Step 4: the atomic CAS over the COMPLETE prior binding —
        // generation plus exact locator plus proof version plus process pin — committing
        // identity, locator, pin, provenance 1, source, readiness, and the
        // ambiguity reset together. Only this transaction may
        // establish version 1.
        //
        // The injected failure STANDS IN for the store call rather than
        // preceding it, so a test can exercise this function's own failure
        // path without a store that is genuinely broken.
        let injected = self
            .seams
            .faults
            .capture_store_fault()
            .as_ref()
            .map(|fault| fault(crate::service::capture::CaptureWrite::Report, id));
        let written = match injected {
            Some(Err(e)) => Err(e),
            // The capture claim excludes report/Restart interleavings, while
            // the durable precondition also fences lifecycle changes and
            // preserves the exact binding that authorized verification.
            _ => {
                self.store
                    .admit_pinned_conversation(
                        &row,
                        stored_pin.as_deref(),
                        &conversation,
                        &replacement_pin,
                        1,
                        correction.then_some((
                            crate::service::notifications::NotificationKind::CodexPinCorrected
                                .as_str(),
                            crate::service::notifications::CODEX_PIN_CORRECTED_TEXT,
                        )),
                    )
                    .await
            }
        };
        let admission = self.finish_reported_admission(
            id,
            written,
            &conversation,
            &source,
            generation,
            entry,
            1,
        )?;
        // The warning committed with the correction. A crash before this mirror
        // only delays its visibility: the next supervisor reloads the durable row.
        if correction && self.reload_notification_cell(id).await {
            self.hint_sessions_changed();
        }
        Ok(admission)
    }
}
