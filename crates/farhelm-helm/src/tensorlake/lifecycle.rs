//! Explicit suspend/resume operations. The provisioning lock serializes them
//! with setup, updates and removal; the connection hold prevents a concurrent
//! retry from reopening an ssh channel during an explicit lifecycle request.
//! The held display state records intent until Tensorlake confirms the target;
//! after Resume releases the hold, ordinary connection progress takes over.
//!
//! The two routes answer within the host reply bound (see [`bounded`]), while
//! the change itself runs to its end on a task of its own.

use super::api::{ApiKey, SandboxStatus, StatusPolls, TensorlakeError};
use crate::environment::lifecycle::{Change, Confirmation, HostBusy, LifecycleOp, Transition};
use crate::{
    AppState,
    store::{HelmStore, HostId, TensorlakeBinding},
};
use axum::{
    extract::{Path, State},
    response::{IntoResponse, Response},
};
use farhelm_proto::{
    ErrorKind, SuspendCause,
    text::sentence_gap,
    ui_channel::{ResumeHostBody, WakeOutcome, WakeResult},
};
use std::{sync::Arc, time::Duration};

/// `POST /api/hosts/{id}/suspend`: suspend an environment host, only after
/// every connection owned by this helm has been released. A 200 means the
/// provider confirmed the suspension; past the host reply bound the reply is
/// [`still_changing`]'s 504 instead (see [`bounded`]).
pub(crate) async fn suspend(
    State(state): State<Arc<AppState>>,
    Path(host): Path<HostId>,
) -> Response {
    bounded(state, host, false, None).await
}

/// `POST /api/hosts/{id}/resume`: resume explicitly, then let the actor
/// establish a fresh connection. A 200 means Tensorlake reports running;
/// connection readiness follows separately. Past the host reply bound the
/// reply is [`still_changing`]'s 504 instead (see [`bounded`]).
///
/// The body is optional ([`ResumeHostBody`]): no body and `{}` are the same
/// untagged Resume the hosts panel and session controls send, and a body
/// with a `request` tag also has the Resume's terminal outcome published on
/// the host's entry in the hosts list (see [`bounded`]).
pub(crate) async fn resume(
    State(state): State<Arc<AppState>>,
    Path(host): Path<HostId>,
    body: Option<axum::Json<ResumeHostBody>>,
) -> Response {
    let request = body.and_then(|axum::Json(body)| body.request);
    bounded(state, host, true, request).await
}

/// Run one route's Suspend or Resume on a task of its own, answering by
/// [`crate::sessions::HOST_REPLY_BOUND`].
///
/// The GUI is to send both over its UI channel, which admits one command at a time
/// and treats a command unanswered for 30 seconds as a broken connection,
/// while a Tensorlake Suspend may wait 60 seconds for the sandbox to settle
/// and a Resume 120 ([`transition`]). Tensorlake's refusals that come before
/// anything changes (a busy host, a host that is not an environment, no
/// account key) are local and answer as before, except Resume on a suspending
/// sandbox, which needs one status read first (R-865W8). A container host checks
/// its container over SSH before it changes anything, inside the bound, so a slow
/// container host can meet the bound before that check ends; the 504's words
/// stay true then too. A change still running at the bound answers with
/// [`still_changing`]'s 504 and carries on under its provisioning lock and
/// connection hold, so a second click meanwhile meets the busy refusal. Its
/// outcome lands in the host's pushed state: Suspended once confirmed, a fresh
/// connection after a Resume, or, after a failure, the same reconnect any
/// failed change ends in. A failure's reason then reaches only the helm's log,
/// unless the change is a Resume carrying a `request` tag: that one's
/// terminal outcome, success or failure (busy refusals and panics aside), is
/// published on the host's entry in the hosts list ([`record_wake`]), so the
/// launcher that sent it learns a late failure of its own Resume instead of
/// waiting out its minute.
/// The migration's orchestrator decided on 2026-11-15 that these routes take
/// this bound rather than the accepted form, because that outcome already
/// reaches the client through the pushed host state.
///
/// The routes sit in the router's cancellable group, outside its ownership
/// layer, so this task is also what keeps a dropped caller from cancelling
/// the change partway and stranding its hold. Recording here, on that task,
/// is what makes the outcome independent of whether the caller still waits.
/// `request` is always `None` for a Suspend.
async fn bounded(
    state: Arc<AppState>,
    host: HostId,
    resume: bool,
    request: Option<String>,
) -> Response {
    crate::sessions::within_host_reply_bound_saying(
        async move {
            let result = change(&state, host, resume).await;
            if let Some(request) = request {
                record_wake(&state, host, request, &result);
            }
            answer(result)
        },
        still_changing(if resume { "resuming" } else { "suspending" }),
    )
    .await
}

/// Publish a tagged Resume's terminal outcome on `host`'s hosts-list entry:
/// `Ready` on success, `Failed` with the text [`answer`] would put in the
/// error reply otherwise.
///
/// A busy refusal ([`HostBusy`]) is the one outcome left unrecorded. It is
/// not terminal for the sender: it arrives at once, in the reply, before
/// this Resume changed anything, and the launcher answers it by retrying
/// within its own minute. Recording it as `Failed` would make a sender
/// that reads the hosts list give up on a host that only needed waiting
/// for.
///
/// A Resume that ends abnormally (its task panics before `change` returns)
/// records nothing: the sender's own deadline is then its only answer, as it
/// was before tagged Resumes existed.
fn record_wake(state: &AppState, host: HostId, request: String, result: &anyhow::Result<()>) {
    let outcome = match result {
        Ok(()) => WakeResult::Ready,
        Err(error) if crate::find_cause::<HostBusy>(error).is_some() => return,
        // The same spelling `http_error` gives the reply's body, so a sender
        // that reads either sees one sentence.
        Err(error) => WakeResult::Failed {
            reason: format!("{error:#}"),
        },
    };
    state
        .manager
        .record_wake_outcome(host, WakeOutcome { request, outcome });
}

/// The text of the 504 a host's Suspend or Resume answers when it is still
/// running at the host reply bound (see [`bounded`]); `doing` names the
/// change ("suspending" or "resuming").
///
/// It promises only what is true whichever way the change ends: that it goes
/// on, and where its result shows.
fn still_changing(doing: &str) -> String {
    format!(
        "{doing} the host did not finish within {} seconds; it carries on, and the host's state \
         in the hosts list and the session list will show the result",
        crate::sessions::HOST_REPLY_BOUND.as_secs()
    )
}

/// Preserve the standard REST error classification and body for both verbs.
fn answer(result: anyhow::Result<()>) -> Response {
    match result {
        Ok(()) => axum::Json(serde_json::json!({})).into_response(),
        Err(error) => crate::http_error(error),
    }
}

/// Interactive Suspend is distinct from either Stop and suspend route.
pub(crate) async fn change(state: &AppState, host: HostId, resume: bool) -> anyhow::Result<()> {
    let op = if resume {
        LifecycleOp::Resume
    } else {
        LifecycleOp::Suspend(SuspendCause::User)
    };
    crate::environment::lifecycle::change(state, host, op).await
}

/// Validate sandbox ownership and account access before withdrawing the connection.
/// The shared lifecycle path holds the lock through identifier recovery.
pub(super) async fn change_tensorlake(
    service: &super::Tensorlake,
    change: Change<'_>,
) -> anyhow::Result<()> {
    let (manager, row, resume) = (change.manager, change.row, change.is_resume());
    let host = row.id;
    let binding = row.tensorlake.as_ref().ok_or_else(|| {
        refusal(
            ErrorKind::Conflict,
            "Suspend and Resume are available only for Tensorlake hosts",
        )
    })?;
    if binding.sandbox_id.is_none() && binding.pending_create_at.is_none() {
        return Err(refusal(
            ErrorKind::Conflict,
            "This host has no confirmed Tensorlake sandbox yet; finish setup or delete the host entry",
        ));
    }
    let key = service
        .api_key()
        .await
        .map_err(|reason| refusal(ErrorKind::Conflict, &reason))?;
    change
        .perform(
            false,
            transition(service, &key, manager.store(), host, binding, resume),
        )
        .await
}

/// A name lookup may settle an outstanding create. Save its ID under the caller's provisioning lock
/// before mutating or returning an already-at-target result, so all later calls and retries use that ID.
/// One deadline bounds provider requests. The local write must finish even if that deadline passes,
/// because timing out its waiter would allow SQLite to keep writing after the provisioning lock is released.
/// Only the first status read can establish that this is a repeat.
///
/// Once Tensorlake has accepted the request, a status read that fails in passing ([`StatusPolls`]) does not end the wait:
/// the change is under way, and calling it failed would be wrong moments later. The first read and the request itself are
/// still sent once.
async fn transition(
    service: &super::Tensorlake,
    key: &ApiKey,
    store: &HelmStore,
    host: HostId,
    binding: &TensorlakeBinding,
    resume: bool,
) -> anyhow::Result<Confirmation> {
    let wait = Duration::from_secs(if resume { 120 } else { 60 });
    let deadline = tokio::time::Instant::now() + wait;
    let provider_failure = |error: TensorlakeError| {
        refusal(
            ErrorKind::Unavailable,
            &format!(
                "Tensorlake could not {} this host: {error}",
                if resume { "resume" } else { "suspend" }
            ),
        )
    };
    let expired = |failed_check: Option<&TensorlakeError>| {
        let failed_check = failed_check
            .map(|error| format!(" The last status check failed: {error}"))
            .unwrap_or_default();
        let what = format!(
            "Tensorlake did not finish {} this host within {} seconds.{failed_check}",
            if resume { "resuming" } else { "suspending" },
            wait.as_secs()
        );
        refusal(
            ErrorKind::Unavailable,
            &format!("{what}{}Try again.", sentence_gap(&what)),
        )
    };
    let api = service.api();
    let saved_id = binding.sandbox_id.as_deref();
    let lookup = saved_id.unwrap_or(&binding.sandbox);
    let initial = tokio::time::timeout_at(deadline, api.get_sandbox(key, lookup))
        .await
        .map_err(|_| expired(None))?
        .map_err(provider_failure)?;
    let sandbox = if let Some(id) = saved_id {
        id
    } else {
        // The key that found it is the one now known to reach it.
        if !store
            .set_tensorlake_sandbox_id(host, &initial.id, &key.fingerprint())
            .await?
        {
            return Err(refusal(
                ErrorKind::Conflict,
                "This Tensorlake host is no longer registered",
            ));
        }
        &initial.id
    };
    // Use the actor's mapping for both the initial check and reconciliation.
    // A failed resume leaves the sandbox suspended, with a diagnosis.
    let confirmation = |status, details, transition| {
        use crate::environment::EnvironmentStatus;
        let resume_failed = match super::hosts::environment_status(sandbox, status, details) {
            EnvironmentStatus::Running if resume => None,
            EnvironmentStatus::Suspended { resume_failed } if !resume => resume_failed,
            _ => return None,
        };
        Some(Confirmation {
            transition,
            resume_failed,
        })
    };
    if let Some(confirmed) = confirmation(
        initial.status,
        initial.error_details,
        Transition::AlreadyAtTarget,
    ) {
        return Ok(confirmed);
    }
    // Sent now, a Resume could wait out its whole limit while the sandbox settles as suspended, and hold the host
    // meanwhile. A plain conflict, not the busy refusal: a launch would answer that one by retrying (R-A4G88), and the
    // user should learn at once why it cannot start. Suspend goes on, because it only waits for the same end.
    if resume && initial.status == SandboxStatus::Suspending {
        return Err(refusal(
            ErrorKind::Conflict,
            "The sandbox is still suspending. Try again once the suspension finishes.",
        ));
    }
    // Tokio may poll a new timeout's inner future once at an expired deadline.
    if tokio::time::Instant::now() >= deadline {
        return Err(expired(None));
    }
    // Outside the timed block, which its deadline drops, so that the time-out can still name the last failed read.
    let mut polls = StatusPolls::default();
    let changed = tokio::time::timeout_at(deadline, async {
        let request = if resume {
            api.resume_sandbox(key, sandbox).await
        } else {
            api.suspend_sandbox(key, sandbox).await
        };
        // The actor is parked, so only this check can see a resume and
        // re-pause between probes. A conflict or a suspension already in
        // progress earns neither the old cause nor this request's cause.
        let transition = match request {
            Ok(()) if !resume && initial.status == SandboxStatus::Suspending => {
                Transition::ChangedElsewhere
            }
            Ok(()) => Transition::Changed,
            Err(TensorlakeError::Conflict { .. }) => Transition::ChangedElsewhere,
            Err(error) => return Err(error),
        };
        loop {
            if let Some(info) = polls.settle(api.get_sandbox(key, sandbox).await)? {
                // Tensorlake answered, and the answer is a failure. It is worded as a transport error for its text
                // alone, and must not pass through `settle`, which would take it for a failed read and wait on.
                if info.status == SandboxStatus::Terminated
                    || (resume && info.status == SandboxStatus::ResumeFailed)
                {
                    return Err(TensorlakeError::Transport(
                        info.error_details.unwrap_or_else(|| {
                            "The sandbox could not complete the requested operation".into()
                        }),
                    ));
                }
                if let Some(confirmed) = confirmation(info.status, info.error_details, transition) {
                    return Ok(confirmed);
                }
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    })
    .await;
    changed
        .map_err(|_| expired(polls.last_failure()))?
        .map_err(provider_failure)
}

/// Keep actionable lifecycle refusals distinct from internal storage errors.
fn refusal(kind: ErrorKind, message: &str) -> anyhow::Error {
    anyhow::Error::new(crate::SupervisorError::helm(kind, message.to_owned()))
}
