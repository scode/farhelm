//! Consent for work Codex can start on resume without another prompt.
//!
//! The inspection precedes goal consent and takes no locks across the user's
//! decision. The mutation has to establish the same facts for itself, even
//! when the earlier answer was that no goal was active.

use farhelm_proto::{
    ErrorKind, NamedConversationStart, ResumeGoal, ResumeGoalConsent, SessionLaunch,
};

use super::{KeyedGuard, LaunchRequest, RequestError, Supervisor};
use crate::direct_agent::codex::probe::{self, Goal, ProbeError};
use crate::store::StoredSession;

/// Facts from the actual launch path. A named start may borrow a capture
/// from another row. An ordinary Restart must still own its own capture.
pub(super) struct Resume<'a> {
    /// Restart alone binds the inspection to a stored launch and posts a
    /// warning there if the thread can't be read. Replace takes a named
    /// Create's inspection, even when reopening the old agent's own thread.
    pub replacing: Option<(&'a str, &'a SessionLaunch)>,
    pub named: bool,
    pub launch: &'a SessionLaunch,
    pub thread_id: &'a str,
    pub cwd: &'a str,
    pub bulk: bool,
    pub consent: Option<&'a ResumeGoalConsent>,
}

fn conflict(message: impl Into<String>) -> RequestError {
    RequestError::new(ErrorKind::Conflict, message)
}

/// Inspection reserves nothing. Every mutation excludes competing owners,
/// including when Create has no session of its own yet.
enum Ownership<'a> {
    Inspect,
    Exclusive { own_session: Option<&'a str> },
}

impl Resume<'_> {
    /// Bind both sides of a launch edit. A card approving A to B must
    /// cease to apply if another viewer changes the stored A to C.
    pub(super) fn approved_goal(&self) -> Result<ResumeGoal, RequestError> {
        let Some(answer) = self.consent.filter(|answer| {
            answer.thread_id == self.thread_id
                && &answer.launch == self.launch
                && answer.expected_launch.as_ref() == self.replacing.map(|(_, launch)| launch)
        }) else {
            return Err(conflict(
                "Check this conversation's goal again before resuming it.",
            ));
        };
        if self.bulk && answer.goal.requires_consent() {
            return Err(conflict(
                "This conversation may resume work automatically. Use Restart on this session alone.",
            ));
        }
        Ok(answer.goal)
    }

    /// A goal can become active after a marked Restart saw it inactive.
    /// Retrying the batch cannot grant consent, so point to the one action
    /// where the user can review the new goal.
    pub(super) fn check_goal(
        &self,
        approved: ResumeGoal,
        current: ResumeGoal,
    ) -> Result<(), RequestError> {
        if current == approved {
            return Ok(());
        }
        Err(conflict(if self.bulk {
            "The conversation's goal changed. Use Restart on this session alone."
        } else {
            "The conversation's goal changed. Check it again before resuming."
        }))
    }

    /// Look only at current bindings. A launch record, a runtime's last
    /// answer or an ID in a template can all outlive a successful clear.
    pub(super) fn captures(&self, row: &StoredSession) -> bool {
        (self.named || self.replacing.is_some_and(|(id, _)| row.id == id))
            && row.agent_kind().requires_goal_inspection()
            && row.terminal_kind == crate::store::TerminalKind::AgentHost
            && row.launch.agent_selection().is_some()
            && row.canonical_cwd.as_deref() == Some(self.cwd)
            && row.captured_conversation.as_deref() == Some(self.thread_id)
            && crate::agent_kind::accepts_stored_conversation(row.agent_kind(), self.thread_id)
    }
}

impl Supervisor {
    /// A capture establishes where the thread belongs. For the launcher it
    /// also supplies the probe command, since the proposed edit can still
    /// need approval. For an agent the helm has already authorized exactly
    /// one command. Even a stored wrapper can have side effects on this host.
    pub(crate) async fn inspect_resume_goal(
        &self,
        session_id: Option<String>,
        cwd: Option<String>,
        named_start: Option<NamedConversationStart>,
        with: Option<SessionLaunch>,
        use_authorized_launch: bool,
    ) -> anyhow::Result<ResumeGoalConsent> {
        if use_authorized_launch && with.is_none() {
            return Err(conflict("Checking the goal requires the approved launch.").into());
        }
        let (row, cwd) = match (session_id, cwd) {
            (Some(id), None) => {
                let row = self.store.session(&id).await?.ok_or_else(|| {
                    RequestError::new(ErrorKind::NotFound, "The session no longer exists.")
                })?;
                if use_authorized_launch {
                    // Agents can only request plain Restart. A Restart with
                    // during the approval wait may have changed the command.
                    if named_start.is_some() || with.as_ref() != Some(&row.launch) {
                        return Err(
                            conflict("The session's launch changed. Try Restart again.").into()
                        );
                    }
                } else if let Some(launch) = &with {
                    super::validate_restart_with(launch)?;
                    if let Some(reason) = super::restart_with_refusal(&row.launch, launch) {
                        return Err(conflict(reason).into());
                    }
                }
                let cwd = super::ensure_cwd_identity(&row.cwd, row.canonical_cwd.as_deref())
                    .await?
                    .ok_or_else(|| conflict("This session has no verified working folder."))?;
                (Some(row), cwd)
            }
            (None, Some(cwd)) if named_start.is_some() => {
                let cwd = super::expand_tilde_cwd(&cwd, self.user_home.as_deref())?;
                // Check before resolving. Otherwise "." would silently
                // select the supervisor's own working directory.
                super::ensure_cwd_usable(&cwd).await?;
                let canonical = tokio::fs::canonicalize(cwd.as_ref()).await?;
                (None, super::canonical_cwd_text(&cwd, canonical)?)
            }
            _ => {
                return Err(RequestError::new(
                    ErrorKind::InvalidRequest,
                    "Specify a session to restart or a conversation ID and folder.",
                )
                .into());
            }
        };
        let launch = with
            .or_else(|| row.as_ref().map(|row| row.launch.clone()))
            .filter(|launch| {
                launch.agent_kind().requires_goal_inspection() && launch.agent_selection().is_some()
            })
            .ok_or_else(|| conflict("Farhelm can't check the goal for this launch."))?;
        let thread_id = if let Some(named) = &named_start {
            super::validate_named_start(&launch, named)
                .map_err(|reason| RequestError::new(ErrorKind::InvalidRequest, reason))?;
            named.conversation.clone()
        } else {
            row.as_ref()
                .and_then(|row| row.captured_conversation.clone())
                .ok_or_else(|| conflict("This session has no saved conversation to resume."))?
        };
        let resume = Resume {
            replacing: row.as_ref().map(|row| (row.id.as_str(), &row.launch)),
            named: named_start.is_some(),
            launch: &launch,
            thread_id: &thread_id,
            cwd: &cwd,
            bulk: false,
            consent: None,
        };
        let source = self.resume_source(&resume, Ownership::Inspect).await?;
        let probe_launch = if use_authorized_launch {
            // Plain Restart's capture lookup rereads the session. Refuse
            // a concurrent edit even if it kept the same thread.
            if row.is_some() && source.launch != launch {
                return Err(conflict("The session's launch changed. Try Restart again.").into());
            }
            &launch
        } else {
            &source.launch
        };
        let goal = self
            .read_resume_goal(probe_launch, &resume)
            .await?
            .unwrap_or(ResumeGoal::Unknown);
        Ok(ResumeGoalConsent {
            thread_id,
            goal,
            launch,
            expected_launch: row.map(|row| row.launch),
        })
    }

    /// A named create must prove a capture in the launch directory even
    /// though the new session has no capture of its own.
    pub(super) async fn check_named_create(
        &self,
        request: &LaunchRequest,
        consent: Option<&ResumeGoalConsent>,
    ) -> anyhow::Result<Option<KeyedGuard>> {
        let Some(thread_id) = request
            .named_conversation
            .as_deref()
            .filter(|_| request.launch.agent_kind().requires_goal_inspection())
        else {
            return Ok(None);
        };
        let cwd = request.canonical_cwd.as_deref().ok_or_else(|| {
            conflict("Resuming a conversation by ID requires a verified working folder.")
        })?;
        self.claim_resume(&Resume {
            replacing: None,
            named: true,
            launch: &request.launch,
            thread_id,
            cwd,
            bulk: false,
            consent,
        })
        .await
    }

    /// Serialize competing launches on this supervisor through publication.
    /// A terminal or an outside process can still open the thread separately.
    pub(super) async fn claim_resume(
        &self,
        resume: &Resume<'_>,
    ) -> anyhow::Result<Option<KeyedGuard>> {
        self.claim_resume_excluding(resume, resume.replacing.map(|(id, _)| id))
            .await
    }

    /// Both Restart and Replace stop their own agent before resuming.
    /// Exclude it from competing owners even for an inspection that
    /// names no previous launch.
    pub(super) async fn claim_resume_excluding(
        &self,
        resume: &Resume<'_>,
        own_session: Option<&str>,
    ) -> anyhow::Result<Option<KeyedGuard>> {
        if !resume.launch.agent_kind().requires_goal_inspection() {
            return Ok(None);
        }
        let claim = self
            .resume_locks
            .try_claim(resume.thread_id)
            .ok_or_else(|| conflict("Another session is already opening this conversation."))?;
        self.verify_resume_excluding(resume, own_session).await?;
        Ok(Some(claim))
    }

    /// An unknown goal is approvable. An unverified thread is not. Check
    /// the local evidence again after the probe, which can take seconds.
    pub(super) async fn verify_resume(&self, resume: &Resume<'_>) -> anyhow::Result<()> {
        self.verify_resume_excluding(resume, resume.replacing.map(|(id, _)| id))
            .await
    }

    /// Keep the same exclusion across the stop. The old capture may
    /// still be the only one proving this thread belongs in this folder.
    pub(super) async fn verify_resume_excluding(
        &self,
        resume: &Resume<'_>,
        own_session: Option<&str>,
    ) -> anyhow::Result<()> {
        let approved = resume.approved_goal()?;
        self.resume_source(resume, Ownership::Exclusive { own_session })
            .await?;
        let current = self.read_resume_goal(resume.launch, resume).await?.map_err(|_| {
            if own_session.is_some() && resume.replacing.is_none() {
                return conflict("Codex could not verify the saved conversation in this folder. No notification was added. Check the conversation ID before trying Replace again.");
            }
            conflict("Codex could not verify the saved conversation in this folder. Nothing was started.")
        })?;
        resume.check_goal(approved, current)?;
        self.resume_source(resume, Ownership::Exclusive { own_session })
            .await?;
        Ok(())
    }

    /// A settled keyed Create may already own the thread on a retry.
    /// Inspections can read its metadata. Only a mutation about to launch
    /// another process needs exclusive ownership.
    async fn resume_source(
        &self,
        resume: &Resume<'_>,
        ownership: Ownership<'_>,
    ) -> anyhow::Result<StoredSession> {
        let rows = self.store.load_all().await?;
        if let Ownership::Exclusive { own_session } = ownership {
            let entries = self.sessions.lock().await.clone();
            for row in &rows {
                if own_session == Some(row.id.as_str()) {
                    continue;
                }
                let entry = entries
                    .get(&row.id)
                    .filter(|entry| entry.generation == row.generation);
                let owns = if row.agent_kind().requires_goal_inspection() {
                    row.captured_conversation.as_deref() == Some(resume.thread_id)
                        || entry
                            .and_then(|entry| entry.direct.as_ref())
                            .is_some_and(|runtime| runtime.may_own_thread(resume.thread_id))
                } else {
                    row.captured_conversation.as_deref().is_some_and(|value| {
                        super::terminal_owns_thread(row.agent_kind(), value, resume.thread_id)
                    })
                };
                // A durable Error alone does not prove exit. The runtime
                // knows whether the process survived its launch failure.
                if owns
                    && !entry.map_or_else(
                        || {
                            matches!(
                                row.outcome,
                                crate::store::LastOutcome::Exited { .. }
                                    | crate::store::LastOutcome::Interrupted
                            )
                        },
                        |entry| super::super::status::entry_info(entry).agent_known_ended(),
                    )
                {
                    return Err(conflict(
                        "Another session may still be using this conversation. Stop it before resuming here.",
                    ).into());
                }
            }
        }
        rows.into_iter().find(|row| resume.captures(row)).ok_or_else(|| {
            conflict("Farhelm can't find a saved Codex (Farhelm) conversation with that ID in this folder.").into()
        })
    }

    /// Run only a structured launch with its real cwd substitutions and
    /// wrapper. The same endpoint restriction applies as on a normal start.
    async fn read_resume_goal(
        &self,
        launch: &SessionLaunch,
        resume: &Resume<'_>,
    ) -> anyhow::Result<Result<ResumeGoal, ProbeError>> {
        self.direct_credentials(launch.agent_kind()).await?;
        let selection = launch
            .agent_selection()
            .ok_or_else(|| conflict("Checking a conversation's goal requires an agent launch."))?;
        let argv = crate::agent_kind::fill_cwd(
            launch.start_argv().map_err(anyhow::Error::msg)?,
            resume.cwd,
            Some(selection),
        );
        let argv = if selection.wrapper_prefix.is_some() {
            let count = crate::agent_kind::IntegrationSnapshot::of(launch).wrapper_prefix_words;
            vec![
                "bash".into(),
                "-c".into(),
                super::wrapped_agent_shell_line(&argv, count)?,
            ]
        } else {
            argv
        };
        let result = probe::inspect(
            self.probe_shell(resume.cwd).await,
            resume.cwd,
            self.session_bin_dir(),
            &argv,
            resume.thread_id,
        )
        .await;
        if matches!(result, Err(ProbeError::ThreadRead))
            && let Some((id, _)) = resume.replacing
            && let Some(row) = self.store.session(id).await?
            && resume.captures(&row)
        {
            // A named Restart can target this session's own capture too.
            // A refused read warrants a warning but can't prove deletion.
            self.notify_session(
                id,
                row.generation,
                super::super::notifications::NotificationKind::ThreadReadRefused,
                "Codex couldn't read the saved conversation. Check that it still exists before trying Restart again.",
            ).await;
        }
        Ok(result.map(|goal| match goal {
            Goal::Active(digest) => ResumeGoal::Active(digest),
            Goal::Inactive => ResumeGoal::Inactive,
            Goal::Unknown => ResumeGoal::Unknown,
        }))
    }
}
