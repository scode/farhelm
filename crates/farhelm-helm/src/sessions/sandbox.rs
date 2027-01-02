//! Session controls adapt existing whole-machine operations for disposable
//! environments. The user's Delete of a session asks the environment's own
//! supervisor, which deletes the session and, if it was the last, seals
//! itself so the helm can destroy the environment (R-NE49M, R-CNY1E); the
//! helm never counts sessions itself. When that supervisor cannot be asked,
//! the helm's marker asks a client to offer the warned whole-environment
//! Delete, which destroys the resource without any count. Replace's internal
//! source removal remains a supervisor session operation that never seals.
//! Stop and suspend chains one or more ordinary Stops and the host's Suspend
//! under one reply bound ([`stop_and_suspend`], [`host_stop_and_suspend`]).
//! Both environment Deletes and the Retry of a failed destruction answer
//! within the same bound, their work carrying on past it
//! ([`environment_session_delete_carries_on`],
//! [`whole_environment_delete_carries_on`], [`retry_environment_delete`]).

use super::*;
use crate::environment::OnUnconfirmed;
use crate::environment::lifecycle::{self, LifecycleOp};
use farhelm_proto::{
    HostStopAndSuspendOutcome, HostStopAndSuspendRequest, HostStopSessionResult,
    HostSuspendOutcome, SuspendCause,
};
use farhelm_proto::{environment::CreationScope, recipes::RecipeSize};

/// The body of an environment create. Provider I/O and task lifetime remain in
/// the existing provisioning service.
///
/// `confirmed_size` stays optional: a launch the place does not ask about (a
/// container, or a Tensorlake account set to create without asking) sends
/// neither a confirmation nor any answered facts. A confirmation must name
/// both the displayed size and the scope of the work it covers.
///
/// The GUI builds this body from
/// `farhelm_proto::session_requests::EnvironmentCreateBody`; the fields are
/// visible to the sessions module so its client-body tests can check that the
/// two still agree.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EnvironmentCreateRequest {
    pub(super) recipe: String,
    pub(super) place: farhelm_proto::Place,
    #[serde(default)]
    pub(super) confirmed: bool,
    #[serde(default)]
    pub(super) confirmed_size: Option<RecipeSize>,
    pub(super) confirmed_scope: Option<CreationScope>,
    pub(super) name_kind: Option<farhelm_proto::launcher::TemplateNameKind>,
    pub(super) request: CreateReq,
}

/// Only the agent relay can supply a direct Allow. Keep it out of the wire
/// type even though both callers use the same registration and launch task.
/// An unanswered user request has no authority of its own. Keep it
/// distinct for admission (R-623VR).
pub(crate) enum EnvironmentConsent {
    Unconfirmed,
    Confirmed {
        size: RecipeSize,
        scope: CreationScope,
    },
    AgentAllowed {
        scope: CreationScope,
        place_pin: Option<crate::environment::PlacePin>,
    },
}

/// `POST /api/environment-sessions`: admit one launch into a new disposable
/// environment and answer 202 with its run, `{host_id, run_id}`, as soon as
/// it is admitted.
///
/// The launch takes minutes (preparing the recipe, creating the sandbox or
/// container, starting Farhelm in it), far longer than the UI channel lets one
/// command hold up the commands behind it, so the route takes the accepted
/// form (R-JC44E). The outcome lands in the new
/// environment host's run in the pushed host progress: completed, with the
/// session already in the session listing under that host, or failed with the
/// full reason, which stays listed even after cleanup removes the host
/// (`ProvisioningService::runs`). Show the message whole (R-0NTQR). A panic
/// or an unanswered session create followed by failed cleanup leaves the
/// outcome unknown. In either case the message says to check Hosts.
///
/// What is refused before admission is an ordinary error reply with nothing
/// registered. Examples include missing or stale consent (a confirmation that
/// names no size, or a size that no longer matches the recipe), an unreadable
/// request, and an unavailable recipe or place. The helm owns launch and
/// cleanup after admission, so both survive a client disconnect.
pub(crate) async fn create_environment_session(
    State(state): State<Arc<AppState>>,
    axum::Json(request): axum::Json<EnvironmentCreateRequest>,
) -> axum::response::Response {
    let result = crate::run_owned(async move {
        let consent = match (
            request.confirmed,
            request.confirmed_size,
            request.confirmed_scope,
        ) {
            (true, Some(size), Some(scope)) => EnvironmentConsent::Confirmed { size, scope },
            (false, None, None) => EnvironmentConsent::Unconfirmed,
            _ => {
                return Err(invalid_request(
                    "Review the recipe size and setup details before launching.".into(),
                ));
            }
        };
        Arc::clone(&state.provisioning)
            .start_session_environment(
                state,
                request.recipe,
                request.place,
                request.request,
                request.name_kind,
                consent,
            )
            .await
    })
    .await;
    match result {
        // The run publishes the launch's end, so the task's own result,
        // which only an in-process caller (an agent's request) waits for, is
        // not needed here; dropping it cancels nothing.
        Ok((accepted, _result)) => {
            (axum::http::StatusCode::ACCEPTED, axum::Json(accepted)).into_response()
        }
        Err(error) => crate::provisioning::provisioning_error(error),
    }
}

/// The helm has no confirmed decision for an environment session's Delete.
/// The request may have stayed unsent, for instance because the environment
/// was suspended, paused or unreachable, or it may have gone unanswered.
/// The HTTP edge marks the reply with
/// `ENVIRONMENT_UNASKED_HEADER`, which asks a client to offer the warned
/// whole-environment Delete; the helm itself never escalates.
///
/// The text says what is known: an unanswered request may still have been
/// acted on, which the next listing shows (a seal included, which the helm
/// then finishes).
///
/// The route answers within the host reply bound, so the marker reaches the
/// caller only when this is decided in time: at once when the helm is not
/// connected, which is the common case, or when the connection ends early.
/// For one decided later (a connection that ends after the bound, or the reply
/// deadline below) the caller has the bound's 504 instead
/// ([`environment_session_delete_carries_on`]), and the text goes to the
/// notices bell.
#[derive(Debug, thiserror::Error)]
#[error("{text}")]
pub(crate) struct EnvironmentUnasked {
    text: String,
    may_have_deleted: bool,
}

impl EnvironmentUnasked {
    /// The request never reached the environment's supervisor. `text` must say
    /// that nothing was deleted.
    fn nothing_deleted(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            may_have_deleted: false,
        }
    }

    /// The request was sent and no usable answer came. `text` must not claim
    /// either outcome.
    fn unconfirmed(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            may_have_deleted: true,
        }
    }

    /// Judge a request that ended in `error` rather than in an answer from the
    /// environment's supervisor. Only one that was never sent is known to have
    /// deleted nothing.
    pub(super) fn after(error: &anyhow::Error) -> Self {
        let lost = crate::find_cause::<crate::SupervisorTransportError>(error);
        if matches!(lost, Some(crate::SupervisorTransportError::NotSent)) {
            Self::nothing_deleted(format!(
                "the request was not sent to this environment's own Farhelm, so nothing was \
                 deleted: {error:#}"
            ))
        } else {
            Self::unconfirmed(format!(
                "the connection to this environment's own Farhelm ended before it answered, \
                 so Farhelm cannot tell whether the session was deleted: {error:#}"
            ))
        }
    }

    /// Whether the session, or with it the environment, may be deleted after
    /// all.
    pub(super) fn may_have_deleted(&self) -> bool {
        self.may_have_deleted
    }
}

/// How long the helm waits for its turn among a host's environment session
/// Deletes before answering "busy" (`ConnectionManager::environment_delete_turn`).
/// A turn lasts one supervisor request, so a whole queue of a bulk Delete's
/// sessions fits; a turn held longer means something is wrong, and the Delete
/// gives up rather than wait without a bound. The route's own reply comes
/// sooner, at the host reply bound, so the user reads a "busy" decided here in
/// the notices bell, and the session stays listed.
pub(crate) const ENVIRONMENT_DELETE_TURN_WAIT: std::time::Duration =
    std::time::Duration::from_secs(60);

/// How long the helm waits for an environment's supervisor to answer an
/// environment session Delete before reporting an unconfirmed outcome.
///
/// Above everything the supervisor may spend before it answers: its bounded
/// wait for its own locks (`SEAL_DELETE_ADMISSION_WAIT` there, 30 seconds),
/// then a teardown whose terminal-host settling and ending each have their
/// own budget (`DELETE_HOST_END_BUDGET`, 60 seconds each), and the process
/// sweep and checkout move, which are ordinarily seconds. Four minutes leaves
/// room for those on a slow machine; a request still unanswered then has
/// almost certainly lost its connection.
pub(crate) const ENVIRONMENT_DELETE_REPLY_DEADLINE: std::time::Duration =
    std::time::Duration::from_secs(240);

/// The user's Delete of a session in a disposable environment, after the
/// confirmation that states both outcomes (R-CGF1W).
///
/// Refuse a known change of agent before denying that agent's cards.
/// Then deny the target agent's pending approval cards (a spawn card still
/// waiting would hold the agent fence the supervisor waits for); wait for
/// this host's turn among environment Deletes; take the host's provisioning
/// lock without waiting, so a setup, update, Suspend, Resume or
/// whole-environment Delete answers "busy"; re-read the row under that lock
/// and require a session-owned host whose removal deletes its machine; then,
/// only while the helm is connected to the environment's supervisor, send
/// `DeleteSessionOrSeal` with a reply deadline. The confirmation covers
/// all tabs. Only the supervisor can verify the failed run shown for a
/// direct Error, before it can seal the environment.
///
/// `Deleted` forgets the session locally and reports the supervisor's own
/// count; `Sealed` destroys the environment under the lock already held
/// (`hosts::finish_sealed_environment`); a `NotFound` from the supervisor
/// means an earlier attempt deleted only this session and is forgotten as a
/// success. Not connected, not sent, unanswered or past the deadline is
/// [`EnvironmentUnasked`]. A refusal that would offer a stronger Delete
/// on a standalone host explains what removing the whole environment
/// would cost before pointing to Hosts. Other supervisor refusals pass
/// through unchanged.
///
/// Unbounded itself: the route runs it on a task of its own under the host
/// reply bound, so it finishes, seal and destruction included, whether or not
/// anyone still waits ([`environment_session_delete_carries_on`]).
pub(super) async fn delete_environment_session(
    state: &Arc<AppState>,
    key: &store::SessionKey,
    session_title: &str,
    failed_run: Option<farhelm_proto::FailedRun>,
    expected_agent_instance: Option<String>,
) -> anyhow::Result<farhelm_proto::SessionDeleteOutcome> {
    if !crate::hosts::registry_row(state, key.host)
        .await?
        .is_session_owned()
    {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            "this session no longer belongs to a disposable environment".into(),
        )));
    }
    /// "Busy" is decided before the request is sent. Say so, because a client
    /// can read it in the notices bell long after it asked.
    const BUSY: &str = "nothing was deleted";
    // An agent inside an environment can't launch another one (R-53E06), so
    // no launch wait can hold this Delete up.
    check_delete_target(state, key, expected_agent_instance.as_deref()).await?;
    let _denied =
        state
            .approvals
            .deny_session(key, expected_agent_instance.as_deref(), LaunchWaits::Keep);
    let _turn = tokio::time::timeout(
        ENVIRONMENT_DELETE_TURN_WAIT,
        state.manager.environment_delete_turn(key.host),
    )
    .await
    .map_err(|_| anyhow::Error::new(lifecycle::HostBusy))
    .context(BUSY)?;
    let provisioning = lifecycle::provision_lock_or_busy(&state.manager, key.host).context(BUSY)?;
    let row = crate::hosts::registry_row(state, key.host).await?;
    if !row.is_session_owned() || !row.kind.removal_deletes_machine() {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            "this session no longer belongs to a disposable environment".into(),
        )));
    }
    // One capture decides both whether the helm can ask and which connection
    // the claim is made on. No session-membership check: after a lost reply
    // the helm's list may already omit the session, and whether it exists is
    // the environment's supervisor's to answer (`NotFound` below).
    let status = state
        .manager
        .status(key.host)
        .ok_or_else(|| anyhow::Error::new(crate::store::HostStoreError::HostNotFound(key.host)))?;
    let Some(client) = status.client.clone() else {
        return Err(anyhow::Error::new(EnvironmentUnasked::nothing_deleted(
            "Farhelm cannot reach this environment's own Farhelm right now, so nothing was \
             deleted",
        )));
    };
    let claim = crate::manager::SessionClaim {
        host: key.host,
        is_session_owned: status.is_session_owned,
        entry_uuid: status.entry_uuid.clone(),
        incarnation: status.incarnation,
        identity: match &status.state {
            crate::manager::HostState::Connected { identity, .. } => identity.clone(),
            _ => None,
        },
    };
    let id = key.session_id.as_str();
    let mut receiver = None;
    let reply = tokio::time::timeout(
        ENVIRONMENT_DELETE_REPLY_DEADLINE,
        client.delete_session_or_seal(id, failed_run, expected_agent_instance, &mut receiver),
    )
    .await;
    match reply {
        Err(_elapsed) => {
            if let Some(receiver) = receiver {
                observe_expired_delete(
                    Arc::clone(state),
                    claim,
                    key.clone(),
                    session_title.to_owned(),
                    receiver,
                );
            }
            Err(anyhow::Error::new(EnvironmentUnasked::unconfirmed(
                "this environment's own Farhelm did not answer in time; Farhelm cannot tell whether \
                 the session was deleted",
            )))
        }
        Ok(Err(error)) => {
            if !crate::error_kind_is_a_supervisor_reply(&error) {
                return Err(anyhow::Error::new(EnvironmentUnasked::after(&error)));
            }
            // Only this route knows the environment belongs to the session.
            // The same supervisor kinds on an ordinary Delete can earn a
            // confirmation. Here only removing the whole environment helps.
            if matches!(
                crate::error_kind(&error),
                ErrorKind::DeleteNeedsForce | ErrorKind::DeleteNeedsUnconditional
            ) {
                return Err(error.context(
                    "Farhelm couldn't delete just this session. Deleting the whole sandbox or container \
                     removes all its sessions, their Farhelm history and all its files. \
                     You can delete it from Hosts instead. Details",
                ));
            }
            if crate::error_kind(&error) == ErrorKind::NotFound {
                // An unsealed supervisor without the session: an earlier
                // attempt, whose reply was lost, deleted only this session.
                forget_deleted_session(state, &claim, id).await;
                return Ok(farhelm_proto::SessionDeleteOutcome::default());
            }
            Err(error)
        }
        Ok(Ok((farhelm_proto::SealOutcome::Deleted { remaining }, notice, notice_paths))) => {
            forget_deleted_session(state, &claim, id).await;
            Ok(farhelm_proto::SessionDeleteOutcome {
                notice,
                notice_paths,
                archived: false,
                notice_id: None,
                environment_remaining: Some(remaining),
            })
        }
        Ok(Ok((farhelm_proto::SealOutcome::Sealed, _notice, _paths))) => {
            // A notice from the supervisor here is about cleanup inside an
            // environment that is now destroyed with everything in it.
            finish_seal_locked(state, key.host, provisioning, OnUnconfirmed::Keep).await?;
            Ok(farhelm_proto::SessionDeleteOutcome::default())
        }
    }
}

/// Finish a non-final Delete whose answer comes after its inner deadline, as a
/// timely one is finished: forget the session, which closes its tunnels (R-05VEM),
/// and keep the checkout location if the answer names one. `claim` is the one the
/// request was made on, so an answer can't touch what a later connection knows.
///
/// The wait ends on reply or connection close, and holds neither the host's Delete
/// turn nor its provisioning lock. An answer that is lost with the connection is
/// settled by the host's next complete list. A late seal belongs to the
/// listing-driven finisher.
fn observe_expired_delete(
    state: Arc<AppState>,
    claim: crate::manager::SessionClaim,
    key: store::SessionKey,
    session_title: String,
    receiver: tokio::sync::oneshot::Receiver<farhelm_proto::ControlMsg>,
) {
    tokio::spawn(async move {
        let Ok(farhelm_proto::ControlMsg::SessionDeletedOrSealed {
            outcome: farhelm_proto::SealOutcome::Deleted { .. },
            notice,
            notice_paths,
            ..
        }) = receiver.await
        else {
            return;
        };
        forget_deleted_session(&state, &claim, &key.session_id).await;
        if let Some(detail) = notice {
            // The reply arrived after the app stopped waiting. Only the bell can
            // still show the paths and the title captured before deletion.
            let paths = crate::notices::clean_notice_paths(notice_paths);
            crate::notices::persist_cleanup_notice(&state, key, detail, session_title, paths).await;
        }
    });
}

/// How often the finisher looks again at sealed hosts it could not start on
/// (their provisioning lock was busy), besides being woken by a new seal.
pub(crate) const SEAL_FINISH_RETRY: std::time::Duration = std::time::Duration::from_secs(10);

/// Finish a queued seal if it still awaits a provider attempt. A busy host stays queued, and a failure
/// that appeared since the queue was read waits for the user's Retry.
async fn finish_pending_seal(state: &AppState, host: store::HostId) -> anyhow::Result<bool> {
    let Some(provisioning) = state.manager.try_host_provision_lock(host) else {
        return Ok(false);
    };
    if !state.manager.seal_is_pending(host) {
        return Ok(false);
    }
    finish_seal_locked(state, host, provisioning, OnUnconfirmed::Keep)
        .await
        .map(|()| true)
}

/// Share the seal attempt across the user's Delete, Retry and the finisher. Keeping the lock through recording
/// the outcome prevents the finisher from taking over the seal between a failed provider call and its Retry state.
///
/// Only **Delete sandbox** in Hosts can pass [`OnUnconfirmed::Forget`]. Retry
/// carries no consent (R-4S0RT).
pub(crate) async fn finish_seal_locked(
    state: &AppState,
    host: store::HostId,
    provisioning: crate::manager::ProvisionLockGuard,
    on_unconfirmed: OnUnconfirmed,
) -> anyhow::Result<()> {
    // Recorded before the attempt: the record is what shows the host as being
    // deleted (and, afterwards, a failure's reason until Retry).
    state.manager.sealed_attempt(host);
    let result =
        crate::hosts::finish_sealed_environment(state, host, &provisioning, on_unconfirmed).await;
    state.manager.sealed_outcome(
        host,
        result.as_ref().err().map(|error| format!("{error:#}")),
    );
    result
}

/// `POST /api/hosts/{id}/retry-delete`: destroy again a sealed environment
/// whose destruction failed, the Retry its host shows in Hosts and the
/// sidebar attention area.
///
/// Refused unless the host currently shows that failure
/// (`HostState::Deleting` with a reason): a seal is what authorizes this
/// destruction without a fresh confirmation, so a stale or forged click must
/// never reach an environment that is not sealed. Answers once the attempt
/// is over, or at the host reply bound (below); a new failure shows on the
/// host either way.
///
/// ## Answering within the host reply bound
///
/// The destruction makes the same provider calls as host removal, so it can
/// outlast the GUI's channel watchdog. Its two refusals (not a failed
/// deletion, a busy host) come from local state and answer as before; an
/// attempt still running at the host reply bound answers
/// [`retry_delete_carries_on`]'s 504 and carries on, on a task of its own,
/// which also keeps a dropped caller from cancelling it partway (the route
/// sits in the router's cancellable group). The seal record shows the host
/// as being deleted during the attempt. On completion, the host leaves the
/// lists or shows the new failure with Retry.
pub(crate) async fn retry_environment_delete(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<store::HostId>,
) -> axum::response::Response {
    within_host_reply_bound_saying(
        async move {
            match retry_failed_seal(&state, host).await {
                Ok(()) => axum::Json(serde_json::json!({})).into_response(),
                Err(error) => http_error(error),
            }
        },
        retry_delete_carries_on(),
    )
    .await
}

/// The body of [`retry_environment_delete`], unbounded: refuse a host whose
/// record holds no failed deletion, or whose provisioning lock is busy, and
/// otherwise destroy the sealed environment again.
async fn retry_failed_seal(state: &AppState, host: store::HostId) -> anyhow::Result<()> {
    let provisioning = state.manager.try_host_provision_lock(host);
    if !state.manager.sealed_failed(host) {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            "this host is not an environment whose deletion failed; nothing was retried".into(),
        )));
    }
    let Some(provisioning) = provisioning else {
        return Err(anyhow::Error::new(lifecycle::HostBusy));
    };
    finish_seal_locked(state, host, provisioning, OnUnconfirmed::Keep).await
}

/// The text of the 504 [`retry_environment_delete`] answers when its attempt
/// is still running at the host reply bound. The seal record makes it true
/// whichever way the attempt ends.
fn retry_delete_carries_on() -> String {
    format!(
        "retrying the deletion did not finish within {} seconds; it carries on, and the host's \
         state in the hosts list will show the result",
        HOST_REPLY_BOUND.as_secs()
    )
}

/// Start destroying remembered seals at once, including when the environment cannot reconnect. Later listings
/// wake the same finisher, and a busy host gets another chance after the retry interval. A failed destruction
/// waits for the user's Retry for the rest of this helm run. Runs one environment at a time.
pub(crate) fn spawn_seal_finisher(state: Arc<AppState>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            for host in state.manager.sealed_pending() {
                match finish_pending_seal(&state, host).await {
                    Ok(true) => tracing::info!(host, "destroyed a sealed environment"),
                    Ok(false) => {}
                    Err(error) => tracing::warn!(host, error = %format!("{error:#}"),
                        "could not destroy a sealed environment; it waits for Retry"),
                }
            }
            tokio::select! {
                () = state.manager.sealed_noted() => {}
                () = tokio::time::sleep(SEAL_FINISH_RETRY) => {}
            }
        }
    })
}

/// Refuse session-only deletion of a resource whose files belong to its user.
/// The same refusal closes the agent helper and a plain Delete without the environment confirmation.
pub(super) fn user_only_delete() -> anyhow::Error {
    anyhow::Error::new(SupervisorError::helm(
        ErrorKind::Conflict,
        "Only the user can delete a session in a disposable environment, from Farhelm's own Delete"
            .to_string(),
    ))
}

/// The text of the 504 the environment Delete of one session
/// ([`delete_environment_session`]) answers when it is still running at the
/// host reply bound.
///
/// It is true whichever way the Delete ends, and wherever it stalled: still
/// waiting for this host's turn among environment Deletes (when the
/// environment's own Farhelm has not even been asked yet, which is why the
/// words name the Delete rather than an unanswered Farhelm), or for that
/// Farhelm to answer. A late `Deleted` takes the session out of the session
/// list, and a late `Sealed` shows the host being deleted and then gone (or
/// its failure, with Retry); a late "unasked", "busy" or other refusal decided
/// nothing, which "may" covers, and leaves the session listed to delete again,
/// with the reason in the notices bell ([`retain_late_report`]).
/// What the bound loses is the count of sessions left and the "unasked"
/// marker, so the warned whole-environment Delete is no longer offered at
/// once; the next Delete offers it from the pushed host state once the host
/// shows as not connected (see `HOST_REPLY_BOUND` for the decision).
pub(super) fn environment_session_delete_carries_on() -> String {
    format!(
        "Deleting this session didn't finish within {} seconds. It may still delete the session, \
         along with its sandbox or container if this was its last session. The session list will \
         show the result, and if Delete fails or can't be confirmed, Notifications will say why.",
        HOST_REPLY_BOUND.as_secs()
    )
}

/// The text of the 504 the warned whole-environment Delete
/// ([`delete_whole_environment`]) answers when it is still running at the
/// host reply bound.
///
/// Hosts supplies the provider for its own timeout wording. The two routes
/// point to the same places for a late failure (R-3575J).
pub(crate) fn whole_environment_delete_carries_on(
    provider: Option<farhelm_proto::ProviderKind>,
) -> String {
    let timeout = crate::environment::removal_timeout(provider, HOST_REPLY_BOUND.as_secs());
    format!("{timeout} If it fails, check Notifications or Hosts for the reason.")
}

/// The user's warned whole-environment Delete, sent from a session of the
/// environment (`?delete_sandbox=true`): end every process and discard every
/// file, including unlisted leftovers. The confirmation it needs is the
/// warned one, so a guard flag beside it, which asks for something that
/// confirmation never promised, is refused.
///
/// Reuses host removal's lock, bounded vendor cleanup and cascading local
/// cleanup. The route runs it under the host reply bound
/// ([`whole_environment_delete_carries_on`]).
pub(super) async fn delete_whole_environment(
    state: &AppState,
    key: &store::SessionKey,
    guard: farhelm_proto::DeleteGuard,
    report: crate::hosts::RemovalReport,
) -> anyhow::Result<farhelm_proto::SessionDeleteOutcome> {
    let row = crate::hosts::registry_row(state, key.host).await?;
    if !row.is_session_owned() {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            "this session no longer belongs to a disposable environment".into(),
        )));
    }
    if guard != farhelm_proto::DeleteGuard::Unconditional {
        return Err(user_only_delete());
    }
    // Resolve the selected session's existing reference, without contacting a
    // suspended supervisor or interpreting cache absence as a membership proof.
    resolve_owner(state, key).await?;
    #[cfg(test)]
    state.approvals.hold_at_host_write_gate(key.host).await;
    crate::hosts::remove_host_for(
        state,
        key.host,
        OnUnconfirmed::Keep,
        |now| {
            if now.is_session_owned() {
                Ok(())
            } else {
                Err(user_only_delete())
            }
        },
        Some(report),
    )
    .await?;
    Ok(farhelm_proto::SessionDeleteOutcome::default())
}

/// `POST /api/sessions/{id}/stop-and-suspend`: the ordinary Stop of an
/// environment session, then its host's Suspend, as one helm-owned user
/// operation. A dropped client must not abandon the second half after the
/// first has already stopped the user's agent, and a Stop that fails or leaves
/// cleanup undone never suspends. Incomplete cleanup and failed Suspend
/// after a clean Stop carry distinct markers (R-8SEYK). A failed Stop
/// carries neither, even if its error text or status matches.
///
/// ## Answering within the host reply bound
///
/// One bound covers the Stop and the Suspend together, counted from the
/// handler's start: the route is one command with one reply, and the GUI
/// needs that reply within its watchdog, which a bound per
/// half (up to 40 seconds) would not keep. Refusals that come first (not an
/// environment session, an unknown session) and quick outcomes answer as
/// before. The helm marks its own deadline reply so the client can show that
/// the outcome is still unknown. Either half can settle while the reply is
/// in flight. The environment suspends only if Stop finishes cleanly, and a
/// late failure reaches the helm's log while the session list continues to
/// show the current session and host state. Decided by the migration's
/// orchestrator on 2026-11-15 together with the host's Suspend and Resume
/// (`crate::tensorlake::lifecycle::suspend`), whose outcome likewise lands in
/// the pushed host state.
pub(crate) async fn stop_and_suspend(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(request): axum::Json<farhelm_proto::SessionStopRequest>,
) -> axum::response::Response {
    within_host_reply_bound_marked(
        async move {
            match stop_then_suspend(&state, &id, request).await {
                Ok(()) => axum::Json(farhelm_proto::SessionStopOutcome::default()).into_response(),
                Err(failure) => {
                    // Keep Suspend's own status and any other markers (e.g.
                    // HostBusy). The stage is independent of both.
                    let mut response = http_error(failure.error);
                    if let Some(marker) = failure.marker {
                        let (name, value) = marker.header();
                        response
                            .headers_mut()
                            .insert(name, HeaderValue::from_static(value));
                    }
                    response
                }
            }
        },
        stop_and_suspend_timeout_message(),
        HelmMarker::StopAndSuspendReplyBound,
    )
    .await
}

/// The reply can reach the user after the operation has already finished.
/// Direct them to the session list for the current state.
fn stop_and_suspend_timeout_message() -> String {
    format!(
        "Stop and suspend did not finish within {} seconds and may or may not still be running. \
         The environment suspends only if Stop finishes cleanly. Check the session list for the result.",
        HOST_REPLY_BOUND.as_secs()
    )
}

/// Only the helm knows which stage failed. A supervisor can send any
/// error text, including the same words the helm uses after Stop.
struct StopAndSuspendFailure {
    error: anyhow::Error,
    marker: Option<HelmMarker>,
}

/// Admission and Stop failures pass through without a recovery marker.
/// Only the two outcomes after a successful Stop reply opt in below.
impl From<anyhow::Error> for StopAndSuspendFailure {
    fn from(error: anyhow::Error) -> Self {
        Self {
            error,
            marker: None,
        }
    }
}

/// The body of [`stop_and_suspend`], unbounded: refuse a session outside a
/// disposable environment, Stop it, and Suspend its host only after a Stop
/// with nothing left over. The failure records which stage the helm
/// reached before replying so the desktop can offer recovery.
async fn stop_then_suspend(
    state: &AppState,
    id: &str,
    request: farhelm_proto::SessionStopRequest,
) -> Result<(), StopAndSuspendFailure> {
    let key = resolve_session_ref(state, id).await?;
    // Stop's guard ends before Suspend takes the provisioning lock.
    let _mutation = state.manager.activity().mutation(key.host);
    if !crate::hosts::registry_row(state, key.host)
        .await?
        .is_session_owned()
    {
        return Err(invalid_request(
            "Stop and suspend is available only for environment sessions".into(),
        )
        .into());
    }
    let outcome = do_stop_session(state, &key, request, None).await?;
    if let Some(notice) = outcome.notice {
        return Err(StopAndSuspendFailure {
            marker: Some(HelmMarker::StopAndSuspendCleanupIncomplete),
            error: anyhow::Error::new(SupervisorError::helm(
                ErrorKind::Conflict,
                format!(
                    "The session stopped. Cleanup was incomplete, so Farhelm skipped suspension: \
                     {notice}"
                ),
            )),
        });
    }
    lifecycle::change(
        state,
        key.host,
        LifecycleOp::Suspend(SuspendCause::StopAndSuspend),
    )
    .await
    .context("The session stopped. Farhelm could not suspend the environment")
    .map_err(|error| StopAndSuspendFailure {
        error,
        marker: Some(HelmMarker::StopAndSuspendSuspendFailed),
    })
}

/// One host's share of a marked Stop and suspend. The deadline covers the
/// entire group. Only the helm's deadline gets the marker, even if a Stop
/// itself timed out and the group went on to stop other sessions.
pub(crate) async fn host_stop_and_suspend(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<store::HostId>,
    axum::Json(request): axum::Json<HostStopAndSuspendRequest>,
) -> axum::response::Response {
    within_host_reply_bound_marked(
        async move {
            match stop_sessions_then_suspend(&state, host, request).await {
                Ok(outcome) => axum::Json(outcome).into_response(),
                Err(error) => http_error(error),
            }
        },
        format!(
            "Stop and suspend may still be running after {} seconds. Farhelm suspends this sandbox or container \
             only if every selected session on it stops cleanly. Check the session list for the result.",
            HOST_REPLY_BOUND.as_secs()
        ),
        HelmMarker::StopAndSuspendReplyBound,
    )
    .await
}

/// Refuse the whole group before the first Stop if any target is invalid.
/// Once admitted, every session gets its own result, even after a sibling
/// fails. Only a clean Stop of every target authorizes freezing the host.
async fn stop_sessions_then_suspend(
    state: &AppState,
    host: store::HostId,
    request: HostStopAndSuspendRequest,
) -> anyhow::Result<HostStopAndSuspendOutcome> {
    // One guard covers validation, the gaps between individual Stops,
    // and the final Suspend even after the client gets its timeout.
    let _mutation = state.manager.activity().mutation(host);
    if request.sessions.is_empty() {
        return Err(invalid_request(
            "Select at least one session to stop.".into(),
        ));
    }
    let row = crate::hosts::registry_row(state, host).await?;
    if !row.is_session_owned() || row.environment_binding().is_none() {
        return Err(invalid_request(
            "Stop and suspend is only available for sandbox and container sessions.".into(),
        ));
    }

    // SessionRef parsing requires the canonical spelling, so exact equality
    // suffices. Check membership and connectivity without keeping a client
    // alive across earlier Stops. Each dispatch routes again on current state.
    let mut seen = std::collections::HashSet::new();
    let mut keys = Vec::with_capacity(request.sessions.len());
    for target in &request.sessions {
        validate_stop_request(&target.request)?;
        if !seen.insert(&target.id) {
            return Err(invalid_request("A session was selected twice.".into()));
        }
        let key = resolve_session_ref(state, &target.id).await?;
        if key.host != host {
            return Err(invalid_request(
                "All selected sessions must belong to this host.".into(),
            ));
        }
        route_active_session(state, &key).await?;
        keys.push(key);
    }

    let mut sessions = Vec::with_capacity(keys.len());
    let mut skipped = None;
    for (key, target) in keys.into_iter().zip(request.sessions) {
        // Preflight describes the group before the first Stop. A later
        // refusal belongs only to this target, alongside its plain fallback.
        let result = do_stop_session(state, &key, target.request, None)
            .await
            .map_err(|error| {
                (
                    super::background_failure(&error),
                    crate::find_cause::<super::DuplicateSessionRefusal>(&error)
                        .map(|dup| dup.0.clone()),
                )
            });

        // The reply-bound helper only logs HTTP errors. Record each reason
        // here since even failures travel in a 200 and may arrive too late
        // for the caller. As with late HTTP errors, bound the logged text.
        match &result {
            Err((error, _)) => {
                skipped = Some(HostSuspendOutcome::SkippedStopFailed);
                tracing::warn!(host, session = ?target.id, reason = ?log_excerpt(error),
                    "Stop failed, skipping Suspend");
            }
            Ok(stop) => {
                if let Some(notice) = &stop.notice {
                    // Keep the stronger failure when a later Stop reports incomplete cleanup.
                    skipped.get_or_insert(HostSuspendOutcome::SkippedCleanupIncomplete);
                    tracing::warn!(host, session = ?target.id, reason = ?log_excerpt(notice),
                        "Stop cleanup incomplete, skipping Suspend");
                }
            }
        }
        sessions.push(HostStopSessionResult {
            id: target.id,
            result: match result {
                Ok(stop) => farhelm_proto::HostStopResult::Stopped {
                    notice: stop.notice,
                },
                Err((error, duplicate_identity)) => farhelm_proto::HostStopResult::Failed {
                    error,
                    duplicate_identity,
                },
            },
        });
    }

    let suspend = if let Some(reason) = skipped {
        reason
    } else {
        match lifecycle::change(
            state,
            host,
            LifecycleOp::Suspend(SuspendCause::StopAndSuspend),
        )
        .await
        {
            Ok(()) => HostSuspendOutcome::Suspended,
            Err(error) => {
                let error = format!("{error:#}");
                tracing::warn!(
                    host,
                    reason = ?log_excerpt(&error),
                    "Suspend failed after all selected sessions stopped"
                );
                HostSuspendOutcome::Failed { error }
            }
        }
    };
    Ok(HostStopAndSuspendOutcome { sessions, suspend })
}
