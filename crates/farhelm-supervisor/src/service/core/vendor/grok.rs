//! Grok report admission and the final check of a saved Restart target.
//!
//! Both launch types use the same hook and pin. The launch on the
//! generation-fenced row determines which process and file proofs apply.

use super::super::*;
use crate::agent_kind::grok::GrokLocator;
use crate::agent_kind::report_pin::{PinDecision, ReportPin};
use crate::hook_report::ReportAdmission;
use crate::service::notifications::{
    GROK_PIN_CORRECTED_TEXT, NotificationKind, OLD_GROK_PIN_CORRECTED_TEXT,
};

impl Supervisor {
    /// Recheck the exact Grok Build records before stopping anything. An
    /// I/O failure leaves the offer intact for another attempt. Inconsistent
    /// or missing evidence withdraws the offer only if the locator and
    /// generation still match. The UUID and timestamp survive either way.
    pub(in crate::service::core) async fn verify_grok_resume(
        &self,
        session_id: &str,
        snapshot: &SessionSnapshot,
        launch: &SessionLaunch,
    ) -> anyhow::Result<()> {
        let stored = snapshot.captured_conversation.as_deref().ok_or_else(|| {
            anyhow::anyhow!("a Grok resume offer has no durable conversation locator")
        })?;
        let mut locator = GrokLocator::parse(stored).context("decoding the Grok resume locator")?;
        // Only a unified launch with proven ownership can have this
        // offer. Checking old files here could withdraw a capture that
        // an incompatible command is supposed to leave intact.
        if snapshot.restart_offer != RestartOffer::Resume || !locator.is_unified() {
            return Err(RequestError::new(
                ErrorKind::Conflict,
                "this session has no verified Grok Build 2.x Restart target",
            )
            .into());
        }
        let path = locator
            .session_file
            .as_deref()
            .context("a Grok resume offer has no transcript path")?;
        let missing = match locator.verify_exact_files().await {
            Ok(true) => return Ok(()),
            Ok(false) => true,
            Err(error) if record_read_is_transient(&error) => {
                return Err(RequestError::new(
                    ErrorKind::Conflict,
                    format!(
                        "Farhelm couldn't read the Grok Build 2.x conversation files for {path} \
                         ({error:#}). Please try Restart again."
                    ),
                )
                .into());
            }
            Err(_) => false,
        };
        locator.resumable = false;
        let replacement = locator.encode()?;
        let withdrawn = self
            .store
            .replace_reported_conversation_if_current(
                session_id,
                snapshot.generation,
                Some(stored),
                &replacement,
            )
            .await
            .context("invalidating a stale Grok resume locator")?;
        // Grok needs the saved session as well as the transcript. The
        // verdict doesn't say which of those files was missing.
        let problem = if missing {
            format!(
                "A file needed to resume the Grok Build 2.x conversation with transcript {path} was missing."
            )
        } else {
            format!(
                "Farhelm couldn't verify the Grok Build 2.x conversation with transcript {path}."
            )
        };
        self.refuse_invalid_resume(
            session_id,
            snapshot.generation,
            launch,
            withdrawn,
            missing,
            problem,
        )
        .await
    }

    /// Admit a Grok callback only after establishing the reporting process's
    /// authority for this launch, including when replacing a dead pin.
    ///
    /// `SessionStart` is the only selecting event. Its vendor timestamp is
    /// compared while the capture claim is held, which keeps a delayed old
    /// callback from restoring a UUID displaced by `/new`, including after a
    /// supervisor restart. A recorded ancestor's selection has authority over
    /// a child-first choice regardless of timestamps. Enrichment belongs to
    /// the selected UUID and cannot take over from a pinned child.
    ///
    /// Unlike the other vendors' admission, this can fail after it stored the
    /// report: an `Internal` error for conversation files that could not be
    /// read comes once the selection is recorded as not ready, and puts the
    /// report back only so that the file check is repeated (R-WAVPT).
    pub(in crate::service::core) async fn report_grok_conversation(
        &self,
        id: &str,
        report: ReportedConversation,
        kind: AgentKind,
        generation: i64,
        entry: Option<Arc<SessionEntry>>,
    ) -> Result<ReportAdmission, RequestError> {
        let ReportedConversation {
            vendor: _,
            conversation,
            source,
            transcript_path,
            hook_event_name,
            ancestry,
            launch_generation: _,
        } = report;
        if transcript_path.is_some() {
            return Err(RequestError::new(
                ErrorKind::InvalidRequest,
                "Grok evidence must be carried in its bounded locator",
            ));
        }
        let event = hook_event_name
            .as_ref()
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                RequestError::new(ErrorKind::InvalidRequest, "Grok report has no event name")
            })?;
        if !matches!(event, "SessionStart" | "UserPromptSubmit" | "Stop") {
            return Err(RequestError::new(
                ErrorKind::InvalidRequest,
                "Grok reported an unsupported hook event",
            ));
        }
        if event == "SessionStart" && !matches!(source.as_str(), "new" | "load") {
            return Err(RequestError::new(
                ErrorKind::InvalidRequest,
                "Grok SessionStart requires source new or load",
            ));
        }
        let incoming = GrokLocator::parse(&conversation)
            .map_err(|error| RequestError::new(ErrorKind::InvalidRequest, error.to_string()))?;
        if (event == "SessionStart") != incoming.selected_at.is_some() {
            return Err(RequestError::new(
                ErrorKind::InvalidRequest,
                "Grok selection timestamps belong only to SessionStart reports",
            ));
        }
        let chain = ancestry.ok_or_else(|| {
            RequestError::new(
                ErrorKind::Conflict,
                "the Grok report carries no process ancestry reaching this session's \
                 terminal root process",
            )
        })?;

        // Keep the ordered selection and foreground proofs under the claim:
        // the reload must remain the binding those proofs and the
        // generation-fenced write agree on. Moving them before the claim
        // would let a refresh change that binding and turn contention into a
        // refusal again. The claim is unbounded because all work under it is
        // local.
        let _capture_claim = self.claim_capture_for_report(id).await;
        let row = self
            .store
            .session(id)
            .await
            .map_err(|_| {
                RequestError::new(ErrorKind::Internal, "could not verify the Grok launch")
            })?
            .ok_or_else(|| {
                RequestError::new(ErrorKind::NotFound, "the Grok session no longer exists")
            })?;
        if row.generation != generation || row.agent_kind() != kind {
            return Err(RequestError::new(
                ErrorKind::Conflict,
                "this session has moved on to another launch",
            ));
        }

        // Check the emitter for every report, including from a candidate
        // replacing a dead pin. A shared hook and an old pending report
        // can both outlive an upgrade of the supervisor.
        let unified = row.launch.is_grok_build();
        let mut incoming = incoming
            .for_launch(unified)
            .map_err(|error| RequestError::new(ErrorKind::InvalidRequest, error.to_string()))?;
        let attribution = crate::procs::grok_corridor(&chain, unified)
            .map_err(|reason| RequestError::new(ErrorKind::Conflict, reason))?;
        let stored_pin = self.store.report_pin(id).await.map_err(|_| {
            RequestError::new(
                ErrorKind::Internal,
                "could not read the Grok reporting-process pin",
            )
        })?;
        let pin = stored_pin
            .as_deref()
            .map(serde_json::from_str::<ReportPin>)
            .transpose()
            .map_err(|_| {
                RequestError::new(
                    ErrorKind::Internal,
                    "the Grok reporting-process pin is invalid",
                )
            })?;
        let decision = self
            .judge_report_pin(pin.as_ref(), attribution.emitter, &chain)
            .map_err(|reason| {
                // An unreadable process is not a refusal yet (R-ARERC).
                let kind = if self.retry_failed_report_read(id) {
                    ErrorKind::Internal
                } else {
                    ErrorKind::Conflict
                };
                RequestError::new(kind, reason)
            })?;
        let correction = decision == PinDecision::Correct;
        if event != "SessionStart" && decision != PinDecision::Accept {
            // A turn callback cannot select a different conversation, even from a recorded ancestor.
            return Ok(ReportAdmission::Ignored);
        }
        if decision == PinDecision::Refuse {
            return Err(RequestError::new(
                ErrorKind::Conflict,
                "the Grok report came from a process other than this launch's pinned emitter",
            ));
        }
        // What an earlier report already proved, for a check below that can't
        // read the files. A row at ownership version 0 never proved who
        // reported it, and this admission writes version 1 over it. A
        // correction replaces the earlier selection, so nothing carries over.
        let mut proven = None;
        if !correction {
            let previous = row
                .captured_conversation
                .as_deref()
                .map(GrokLocator::parse)
                .transpose()
                .map_err(|_| {
                    RequestError::new(
                        ErrorKind::Conflict,
                        "the durable Grok selection cannot be ordered safely",
                    )
                })?;
            if row.capture_ownership_version == 1 {
                proven.clone_from(&previous);
            }
            incoming = GrokLocator::merge_report(previous, incoming, event)
                .map_err(|error| RequestError::new(ErrorKind::Conflict, error.to_string()))?;
        }
        // A correcting ancestor verifies its own locator. The child's ordering stamp and path
        // belong to the displaced selection, even if both processes report the same UUID.
        // Missing or invalid records are a verdict and leave the selection not ready.
        let mut read_failure = None;
        if let Err(error) = incoming.verify().await
            && record_read_is_transient(&error)
        {
            // The failed read says nothing against the earlier proof, and Restart checks the
            // files again. The comparison comes after the merge, since a report without a
            // path inherits the earlier one.
            incoming.resumable = proven.is_some_and(|earlier| earlier.proves(&incoming));
            read_failure = (!incoming.resumable).then_some(error);
        }
        let unread = |error: &anyhow::Error| {
            RequestError::new(
                ErrorKind::Internal,
                format!(
                    "the reported Grok conversation was recorded, but its files could not be \
                     read: {error:#}"
                ),
            )
        };
        let conversation = incoming
            .encode()
            .map_err(|error| RequestError::new(ErrorKind::InvalidRequest, error.to_string()))?;
        let replacement_pin = ReportPin::replacement_json(
            stored_pin.as_deref().zip(pin.as_ref()),
            attribution.emitter,
            attribution.ancestors,
        )
        .map_err(|error| RequestError::new(ErrorKind::Internal, error.to_string()))?;
        // A repeat that still can't read the files finds the row as the first try left it. Passes
        // can follow each other within a tenth of a second, so don't write and log the same thing
        // on each.
        if let Some(error) = &read_failure
            && row.captured_conversation.as_deref() == Some(conversation.as_str())
            && row.capture_ownership_version == 1
            && stored_pin.as_deref() == Some(replacement_pin.as_str())
            && self.retry_failed_report_read(id)
        {
            return Err(unread(error));
        }
        info!(target: LOG_TARGET,
            session = %id,
            generation,
            emitter_pid = attribution.emitter.pid,
            grok_session = %incoming.session_id,
            resumable = incoming.resumable,
            event,
            "attributed a Grok foreground conversation report"
        );
        let injected = self
            .seams
            .faults
            .capture_store_fault()
            .as_ref()
            .map(|fault| fault(crate::service::capture::CaptureWrite::Report, id));
        let written = match injected {
            Some(Err(error)) => Err(error),
            _ => {
                self.store
                    .admit_pinned_conversation(
                        &row,
                        stored_pin.as_deref(),
                        &conversation,
                        &replacement_pin,
                        1,
                        correction.then_some((
                            NotificationKind::GrokPinCorrected.as_str(),
                            if unified {
                                GROK_PIN_CORRECTED_TEXT
                            } else {
                                OLD_GROK_PIN_CORRECTED_TEXT
                            },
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
        // Reload only after the correction and its notice have committed together.
        if correction && self.reload_notification_cell(id).await {
            self.hint_sessions_changed();
        }
        // Refuse only now, with the selection stored: the conversation it replaced must not stay on
        // offer while the files can't be read. `Internal` puts the report back, and admitting it
        // again changes nothing but readiness, since it names the same UUID and time. No later
        // report may come to repeat the check (R-WAVPT, R-ARERC).
        if let Some(error) = &read_failure
            && self.retry_failed_report_read(id)
        {
            return Err(unread(error));
        }
        Ok(admission)
    }
}
