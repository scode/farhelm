//! Replace keeps the session and its tabs, but gives the new agent a
//! launch of its own. Check the settings as for Create. Unlike Restart,
//! we need neither a usable conversation nor a way to resume the old
//! agent. Even identical settings start fresh unless the caller names a
//! conversation. A bulk request has to leave a resumable session alone.
//! An agent can deliberately replace one, but can't interrupt another
//! command or an unfinished start to do it.
//!
//! The old agent decides how to stop. The new one decides how to start.
//! Both go through the same relaunch and undo as Restart, with a different
//! claim. Only a successful undo may bring the old agent's history back.

use std::sync::Arc;

use anyhow::{Context, ensure};
use farhelm_proto::{
    CreateFields, FailedRun, NamedConversationStart, ResumeGoalConsent, SessionInfo, SessionLaunch,
};

pub(super) use super::replace_start::Stopped;
use super::{
    SessionEntry, Supervisor, canonical_cwd_text, ensure_cwd_identity, ensure_cwd_usable,
    ensure_title_printable, relaunch::ReplaceFailure, require_active_launch,
    require_supported_launch, resume_goal::Resume, runs_direct, truncate_for_error,
    validate_launch_start,
};
use crate::recipe_credentials::RecipeCredentials;
use crate::service::{session_hosts, status};
use crate::store::LastOutcome;

/// Who requested the replacement determines which preconditions apply.
/// Only the app's single-session request can name a conversation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    App,
    Bulk,
    Agent,
}

/// Permission to stop the old agent. Even Always is subject to the
/// caller's launch and failed-run checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Consent {
    Ended,
    Idle,
    Always,
}

/// The caller can ask for permission and retry this same launch.
/// Keep this distinct from conflicts that no answer can resolve.
#[derive(Debug, thiserror::Error)]
#[error(
    "Farhelm can't verify this agent's state. Confirm that you want to end it before trying Replace again."
)]
pub(crate) struct NeedsUnknownConsent;

/// Only these observations during ordinary settlement warrant
/// trying the stronger cleanup. A failed pin, for instance, must refuse
/// even if the caller is willing to stop a working agent.
#[derive(Debug, thiserror::Error)]
pub(super) enum NeedsCleanup {
    /// No host accounted for the launch. Check its scopes even if
    /// the recorded exit still stands.
    #[error("Farhelm couldn't find the old agent's host.")]
    LostRuntime,
    #[error(
        "Another agent started in this session after the one shown. Farhelm couldn't replace it."
    )]
    OtherAgent,
    #[error(
        "Farhelm can't tell whether the agent is still running. Check the session and try again."
    )]
    Unreadable,
}

/// The tabs can make a session show as unknown on their own. Nothing
/// about a tab grants permission to end an unreadable agent host.
pub(super) fn unknown_agent(entry: &SessionEntry) -> bool {
    matches!(
        status::entry_evidence(entry),
        status::TerminalEvidence::Unattributed
    ) || matches!(
        *entry.run.outcome.lock().expect("outcome mutex poisoned"),
        LastOutcome::Launching
    )
}

impl Consent {
    /// Apply only to the listed run. Settlement verifies the identity
    /// of leftovers separately (R-FWBYQ).
    pub(super) fn check(self, running: bool, working: bool) -> anyhow::Result<()> {
        ensure!(
            !running || self != Self::Ended,
            "This session's agent is still running. Check the session before trying Replace again."
        );
        ensure!(
            !running || !working || self != Self::Idle,
            "This session's agent is working. Confirm that you want to stop it before trying Replace again."
        );
        Ok(())
    }
}

/// The expected values come from the session the caller saw. A restored
/// backup can reuse a launch number for another agent, and a restart
/// can reuse the same settings and agent ID at a new number.
#[derive(Clone)]
pub(crate) struct ReplaceRequest {
    pub(crate) session_id: String,
    pub(crate) expected_generation: i64,
    pub(crate) expected_agent_instance: Option<String>,
    pub(crate) expected_launch: SessionLaunch,
    /// None reuses the saved settings, subject to Create's checks.
    pub(crate) launch: Option<SessionLaunch>,
    pub(crate) named_start: Option<NamedConversationStart>,
    pub(crate) goal_consent: Option<ResumeGoalConsent>,
    pub(crate) prompt: Option<String>,
    pub(crate) synthetic_prompt: bool,
    pub(crate) title: Option<String>,
    pub(crate) extra_instructions: Option<String>,
    pub(crate) setup_persistent_hooks: bool,
    pub(crate) consent: Consent,
    /// Permission to end a run whose state Farhelm can't establish.
    /// Even Always only answers the question about work.
    pub(crate) allow_unknown: bool,
    pub(crate) failed_run: Option<FailedRun>,
    /// The real path the caller approved, even for a session that
    /// predates recording the real path. Required for an agent's request.
    pub(crate) approved_cwd: Option<String>,
    pub(crate) source: Source,
}

/// Keep the caller's observations and both answers intact until we can
/// check them against the session under its lifecycle lock.
impl From<farhelm_proto::ReplaceAgentRequest> for ReplaceRequest {
    fn from(request: farhelm_proto::ReplaceAgentRequest) -> Self {
        use farhelm_proto::{ReplaceConsent, ReplaceSource};
        Self {
            session_id: request.session_id,
            expected_generation: request.expected_generation,
            expected_agent_instance: request.expected_agent_instance,
            expected_launch: request.expected_launch,
            launch: request.launch,
            named_start: request.named_start,
            goal_consent: request.goal_consent,
            prompt: request.prompt,
            synthetic_prompt: request.synthetic_prompt,
            title: request.title,
            extra_instructions: request.extra_instructions,
            setup_persistent_hooks: request.setup_persistent_hooks,
            consent: match request.consent {
                ReplaceConsent::Ended => Consent::Ended,
                ReplaceConsent::Idle => Consent::Idle,
                ReplaceConsent::Always => Consent::Always,
            },
            allow_unknown: request.allow_unknown,
            failed_run: request.failed_run,
            approved_cwd: request.approved_cwd,
            source: match request.source {
                ReplaceSource::App => Source::App,
                ReplaceSource::Bulk => Source::Bulk,
                ReplaceSource::Agent => Source::Agent,
            },
        }
    }
}

/// Only this launch may use the resolved command, credential snapshot
/// and adapter installation. Save the ordinary launch for future starts.
pub(crate) struct Prepared {
    pub(crate) launch: SessionLaunch,
    pub(crate) launch_cwd: String,
    pub(crate) argv: Vec<String>,
    pub(crate) session_token: String,
    pub(crate) credentials: Option<RecipeCredentials>,
    pub(crate) installation: Option<crate::direct_agent::claude::probe::Installation>,
}

impl ReplaceRequest {
    /// Decide what to run before taking any lock. Reusing `expected_launch`
    /// is safe only because `check_source` compares it under the lifecycle lock.
    fn validate(&self, sup: &Supervisor) -> anyhow::Result<Vec<String>> {
        ensure!(
            self.source == Source::App || self.named_start.is_none(),
            "Only Replace on a single session in the app can open a named conversation."
        );
        ensure!(
            self.source != Source::Agent || self.approved_cwd.is_some(),
            "An agent's Replace needs the folder approved for this session."
        );
        let launch = self.launch.as_ref().unwrap_or(&self.expected_launch);
        ensure!(
            !matches!(launch, SessionLaunch::Legacy { .. }),
            "This older session has no saved launch settings. Choose Replace with… in the app."
        );
        require_supported_launch(launch)?;
        let argv = validate_launch_start(
            launch,
            self.prompt.as_deref(),
            self.named_start.as_ref(),
            false,
        )?;
        sup.validate_start_program(launch, &argv)?;
        ensure!(
            !self.synthetic_prompt
                || (self.prompt.is_some()
                    && launch
                        .agent_selection()
                        .is_some_and(|selection| selection.harness.requires_claude_consent())),
            "Agent attribution requires an initial Claude (Farhelm) prompt."
        );
        if let Some(title) = &self.title {
            ensure_title_printable(title)?;
        }
        Ok(argv)
    }

    /// Losing a runtime needn't invalidate a recorded exit. Conversely,
    /// a readable screen doesn't establish that a launch was confirmed.
    pub(super) fn check_unknown(&self, entry: &SessionEntry) -> anyhow::Result<()> {
        if !self.allow_unknown {
            let reading = entry.direct.as_ref().map(|old| old.reading());
            let shown = status::agent_info_with_direct(entry, reading.as_ref());
            ensure!(shown.agent_known_ended(), NeedsUnknownConsent);
        }
        Ok(())
    }

    /// An unidentified failure can match only another unidentified
    /// failure of this launch. A healthy chat can also have no run ID.
    pub(super) fn check_failure(&self, current: Option<FailedRun>) -> anyhow::Result<()> {
        let Some(expected) = self.failed_run else {
            return Ok(());
        };
        if expected == FailedRun::Unknown && current == Some(FailedRun::Unknown) {
            ensure!(self.allow_unknown, NeedsUnknownConsent);
            return Ok(());
        }
        expected.check(current).map_err(anyhow::Error::msg)
    }

    /// A failed chat can keep running and can exit before the user
    /// answers. Compare the raw identity even after that exit.
    pub(super) fn check_consent(
        &self,
        entry: &SessionEntry,
        running: bool,
        working: bool,
    ) -> anyhow::Result<()> {
        if self.failed_run.is_some() {
            self.check_failure(status::entry_info_and_failed_run(entry).1)?;
        }
        self.consent.check(running, working)
    }

    /// Take the one listing settlement will use under the lifecycle
    /// lock. Check the file type before any reader can follow a symlink
    /// or block on a pipe, as Delete does. Tab records don't participate.
    ///
    /// Settlement can signal an unfinished starter. For an agent's
    /// request, first verify every starter is already gone, even for
    /// a host the supervisor holds (R-0RPAD). The lifecycle lock keeps
    /// another launch from replacing a record before settlement.
    async fn checked_launch_files(
        &self,
        sup: &Supervisor,
        entry: &SessionEntry,
    ) -> anyhow::Result<session_hosts::LaunchFiles> {
        let mut files = sup
            .launch_files_of(&self.session_id)
            .await
            .context("Farhelm couldn't list the session's launches. Try again.")?;
        // The held terminal can be older than the row after an undo.
        // Both stop paths need to know if a second record names it.
        // Lost-agent teardown skips records by socket alone (R-RZ3CE).
        // Use the original adoption even if the last retry failed.
        let held = entry
            .terminal
            .as_ref()
            .and_then(|host| host.adopted_agent_generation());
        for path in std::mem::take(&mut files.records) {
            let Some((_, crate::launch::LaunchFileOf::Launch(generation))) = path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(crate::launch::parse_launch_file_name)
            else {
                continue;
            };
            let damaged = || session_hosts::damaged_record_message(&path, true);
            if !tokio::fs::symlink_metadata(&path)
                .await
                .is_ok_and(|meta| meta.is_file())
            {
                anyhow::bail!(damaged());
            }
            if self.source == Source::Agent || held.is_some() {
                let starter = match session_hosts::read_session_record(&path).await {
                    Ok(Some(session_hosts::SessionRecord::Terminal(record))) => {
                        if let Some(held) = held {
                            let name = entry
                                .terminal
                                .as_ref()
                                .and_then(|host| host.socket().file_name());
                            let same_socket = sup.recorded_socket(&record)?.file_name() == name;
                            if same_socket != (generation == held) {
                                // Freeing a tab doesn't fix a different socket
                                // recorded at the held number. Restart skips
                                // that record and advances past its number.
                                let next = if same_socket {
                                    "try again."
                                } else {
                                    "restart this session before trying Replace again. If you can't restart this session, rebooting the host ends all terminals on it. After a reboot, try again."
                                };
                                sup.check_unheld_terminal(
                                    &sup.held_terminals().await.sockets,
                                    &self.session_id,
                                    record.socket.as_str().as_ref(),
                                    false,
                                    next,
                                )
                                .await
                                .map_err(|why| {
                                    session_hosts::replacement_conflict(Some(&path), why)
                                })?;
                                anyhow::bail!(session_hosts::DUPLICATE_TERMINALS);
                            }
                        }
                        record.starter
                    }
                    Ok(Some(session_hosts::SessionRecord::Agent(record))) => record.starter,
                    Ok(None) | Err(_) => anyhow::bail!(damaged()),
                };
                if self.source == Source::Agent
                    && starter
                        .is_running()
                        .map_err(anyhow::Error::msg)
                        .context("Farhelm couldn't check the startup process. Try again.")?
                {
                    return Err(super::RequestError::new(
                        farhelm_proto::ErrorKind::Conflict,
                        "A startup process for the original session is still running.",
                    )
                    .into());
                }
            }
            files.records.push(path);
        }
        Ok(files)
    }

    /// Refuse stale requests before settling anything. Live input can
    /// change the answer about work while we prepare the new launch, so
    /// both stop paths repeat that part just before stopping.
    fn check_source(&self, entry: &SessionEntry) -> anyhow::Result<()> {
        require_active_launch(&entry.info.launch)?;
        ensure!(
            !entry.has_duplicate_terminals(),
            session_hosts::DUPLICATE_TERMINALS
        );
        ensure!(
            entry.generation == self.expected_generation
                && entry.agent_instance == self.expected_agent_instance
                && entry.info.launch == self.expected_launch,
            "This session's launch changed. Check the session before trying Replace again."
        );
        CreateFields {
            cwd: &entry.info.cwd,
            launch: self.launch.as_ref().unwrap_or(&entry.info.launch),
            named_start: self.named_start.as_ref(),
            prompt: self.prompt.as_deref(),
            checkout_bytes: 0,
            title: self.title.as_deref(),
        }
        .check()
        .map_err(anyhow::Error::msg)?;

        // A confirmed launch can later lose its connection. An agent
        // may replace that one with consent, but never a launch Farhelm
        // hasn't confirmed, even if a terminal is present (R-0RPAD).
        if self.source == Source::Agent
            && *entry.run.outcome.lock().expect("outcome mutex poisoned") == LastOutcome::Launching
        {
            return Err(super::RequestError::new(
                farhelm_proto::ErrorKind::Conflict,
                "Farhelm never confirmed the original session's launch. It may still be starting.",
            )
            .into());
        }

        ensure!(
            entry.run.recovery != super::LaunchRecovery::FolderUnreadable,
            "Farhelm couldn't list this session's launches. Try again."
        );
        if unknown_agent(entry) {
            if let Some(old) = &entry.direct {
                super::direct_agents::check_lost_chat(
                    super::direct_agents::ChatFailure::of(entry),
                    self,
                    &old.status(),
                )?;
            } else {
                self.check_consent(entry, false, false)?;
            }
            return self.check_unknown(entry);
        }
        if let Some(old) = &entry.direct {
            let reading = old.status();
            let running = reading.agent_running().context(NeedsCleanup::Unreadable)?;
            self.check_consent(
                entry,
                running,
                reading
                    .session_status()
                    .reports_work(reading.has_background_work()),
            )
        } else if runs_direct(entry.snapshot.kind) {
            // A chat without a runtime may still have a host. Settlement
            // checks its agent before it can be swept.
            self.check_consent(entry, false, false)
        } else {
            self.check_terminal_consent(entry)
        }
    }

    /// Use the terminal's process for liveness and the latest screen
    /// reading for work. A failed probe can't establish an exit, even
    /// when the previous check saw no work.
    pub(super) fn check_terminal_consent(&self, entry: &SessionEntry) -> anyhow::Result<()> {
        let running = match entry.terminal.as_ref() {
            Some(terminal) => terminal.probe()?.live_pid().is_some(),
            None => false,
        };
        self.check_consent(
            entry,
            running,
            status::live_status(entry).reports_work(false),
        )
    }

    /// Use the named Create inspection. Restart's inspection would bind
    /// the old launch and refuse a change of agent type.
    fn resume<'a>(&'a self, prepared: &'a Prepared) -> Option<Resume<'a>> {
        let named = self.named_start.as_ref()?;
        prepared
            .launch
            .agent_kind()
            .requires_goal_inspection()
            .then_some(Resume {
                replacing: None,
                named: true,
                launch: &prepared.launch,
                thread_id: &named.conversation,
                cwd: &prepared.launch_cwd,
                bulk: false,
                consent: self.goal_consent.as_ref(),
            })
    }
}

impl Supervisor {
    /// Spawn before returning so even a disconnect before the first poll
    /// of the reply waiter leaves the task running. This task owns admission.
    /// Before dispatching a user request, arrange the approval
    /// exclusion in R-2K7GT and end any environment launch wait per R-XMMNT.
    /// Leave both alone for an agent request. Two agents can ask to replace
    /// each other, each already holding its own lock.
    pub(crate) fn replace_agent(
        self: &Arc<Self>,
        request: ReplaceRequest,
    ) -> impl Future<Output = Result<SessionInfo, ReplaceFailure>> + use<> {
        let sup = Arc::clone(self);
        let mutation = tokio::spawn(async move {
            let argv = request.validate(&sup)?;
            let id = &request.session_id;
            let _fence = match request.source {
                Source::App | Source::Bulk => sup.agent_request_locks.claim(id).await,
                Source::Agent => sup.agent_request_locks.try_claim(id).ok_or_else(|| {
                    anyhow::Error::new(super::RequestError::new(
                        farhelm_proto::ErrorKind::Conflict,
                        "No replacement was started. The target session has a Farhelm command in flight. Try again after it finishes.",
                    ))
                })?,
            };
            let _permit = sup
                .admission
                .acquire()
                .await
                .expect("admission semaphore is never closed");
            let (lifecycle, directory_admission) = sup.admit_relaunch(id, "Replace").await?;
            let entry = sup
                .sessions
                .lock()
                .await
                .get(id)
                .cloned()
                .with_context(|| format!("no such session: {}", truncate_for_error(id)))?;
            // An older session's alias may now lead into a managed
            // checkout it never joined. Keep admission until we know
            // whether the claim's new memberships survive the launch.
            if entry.canonical_cwd.is_some() {
                drop(directory_admission);
            }
            sup.capture_pass(true).await;
            request.check_source(&entry)?;
            sup.recheck_bulk_replace(&entry, &request).await?;
            let files = request.checked_launch_files(&sup, &entry).await?;

            // Undo restores the database's accepted choices. The host's
            // last observation alone can name a conversation for the
            // notification but can't authorize a later Restart.
            sup.commit_direct_conversation(&entry).await;
            sup.commit_direct_config_overrides(&entry, Some(&lifecycle))
                .await
                .context("Farhelm couldn't save the model and effort. Nothing was replaced.")?;

            let prepared = sup.prepare_replace(&entry, &request, argv).await?;
            // Another session must not take the thread between the first
            // check and publication, even while the old agent stops.
            let _claim = if let Some(resume) = request.resume(&prepared) {
                sup.claim_resume_excluding(&resume, Some(id)).await?
            } else {
                None
            };
            let mut result = sup
                .stop_and_replace(&entry, &request, prepared, &lifecycle, files)
                .await;
            if let Err(ReplaceFailure::Stopped(record) | ReplaceFailure::Restored(record)) =
                &mut result
            {
                // Undo publishes a different entry. Read the same offer as
                // List while another lifecycle operation still can't race us.
                let current = sup.sessions.lock().await.get(id).cloned();
                record.restart_offered = !record.deleted
                    && current.is_some_and(|entry| {
                        status::entry_info(&entry).restart_offer.can_restart()
                    });
            }
            let reply = match &mut result {
                Ok(session) => Some(session),
                Err(ReplaceFailure::Published(_, session)) => Some(session.as_mut()),
                Err(_) => None,
            };
            if let Some(reply) = reply {
                // A terminal starts with Unknown. It could even have exited
                // during old-host cleanup or the checkout metadata read.
                let current = sup.sessions.lock().await.get(id).cloned();
                if let Some(entry) = current {
                    let mut listed = status::entry_info(&entry);
                    listed.github_repo = reply.github_repo.take();
                    listed.working_copy = reply.working_copy.take();
                    *reply = listed;
                }
            }
            result
        });
        async move { mutation.await.map_err(ReplaceFailure::TaskFailed)? }
    }

    /// Both stop paths call this again after settlement. The lifecycle
    /// lock keeps the launch stable, but a first conversation report can
    /// make it resumable after the check at admission (R-M429Y).
    pub(super) async fn recheck_bulk_replace(
        &self,
        entry: &Arc<SessionEntry>,
        request: &ReplaceRequest,
    ) -> anyhow::Result<()> {
        if request.source == Source::Bulk {
            self.check_bulk_source(entry, super::BulkReplaceTarget::Agent)
                .await?;
        }
        Ok(())
    }

    /// Check the launch while the old agent can still be left alone.
    /// Use the resolved folder throughout, including for substitutions
    /// and probes. Only the listed folder keeps the original spelling.
    async fn prepare_replace(
        &self,
        entry: &SessionEntry,
        request: &ReplaceRequest,
        mut argv: Vec<String>,
    ) -> anyhow::Result<Prepared> {
        let id = &entry.info.id;
        let cwd = &entry.info.cwd;
        ensure_cwd_usable(cwd).await?;
        let launch_cwd = match ensure_cwd_identity(cwd, entry.canonical_cwd.as_deref()).await? {
            Some(path) => path,
            None => canonical_cwd_text(
                cwd,
                tokio::fs::canonicalize(cwd)
                    .await
                    .with_context(|| format!("Could not resolve the working folder {cwd}"))?,
            )?,
        };
        ensure!(
            request
                .approved_cwd
                .as_ref()
                .is_none_or(|approved| *approved == launch_cwd),
            "The working folder {cwd} no longer matches the approved folder. Check the folder and try again."
        );
        if entry.canonical_cwd.is_none() {
            // Under directory admission, apply Create's fence to the
            // exact path the claim will record. The session's existing
            // memberships can't tell us about a move pending there.
            self.refuse_pending_archive(cwd, Some(&launch_cwd)).await?;
        }
        self.check_scope_now(
            crate::scope::unit_name(id, entry.generation).as_deref(),
            "nothing was stopped or replaced",
        )
        .await?;
        let launch = request.launch.as_ref().unwrap_or(&entry.info.launch);
        self.check_restart_version(launch, &argv, &launch_cwd)
            .await?;
        let session_token = self
            .store
            .session_token(id)
            .await
            .context("reading this session's spawn credential for a replacement")?
            .context("the session vanished before its spawn credential could be read")?;
        let kind = launch.agent_kind();
        let credentials = if runs_direct(kind) {
            Some(self.direct_credentials(kind).await?)
        } else {
            None
        };
        let installation = if crate::direct_agent::needs_claude_adapter(kind) {
            Some(
                self.prepare_new_claude(launch, &launch_cwd, &mut argv)
                    .await
                    .map_err(anyhow::Error::msg)?,
            )
        } else {
            None
        };
        Ok(Prepared {
            launch: launch.clone(),
            launch_cwd,
            argv,
            session_token,
            credentials,
            installation,
        })
    }

    /// Keep the original thread claim through both checks. An edit
    /// during settlement can still spare the old agent, so probe before
    /// the final work check and close. An edit during the stop can only
    /// prevent the new start. Check again while the old capture remains.
    pub(super) async fn recheck_replace_goal(
        &self,
        request: &ReplaceRequest,
        prepared: &Prepared,
    ) -> anyhow::Result<()> {
        if let Some(resume) = request.resume(prepared) {
            self.verify_resume_excluding(&resume, Some(&request.session_id))
                .await?;
        }
        Ok(())
    }
}
