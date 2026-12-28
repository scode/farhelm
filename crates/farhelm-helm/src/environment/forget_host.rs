//! **Forget this host** (R-S6JK2): drop a container host whose machine cannot be
//! cleaned up any more, together with every container and recipe image recorded
//! there.
//!
//! Remove refuses a container host while anything recorded there needs it,
//! because removing it would lose the only route to that cleanup. When the
//! machine is gone, cleanup can never work and the refusal would stand for
//! ever. These two routes are the way out:
//!
//! - [`check`] asks the machine whether it is still the recorded one, and offers
//!   to forget it only if it cannot prove that. It changes nothing.
//! - [`forget`] takes the user's answer. It covers what the question listed and
//!   nothing else, so everything is compared again, the machine included, before
//!   one transaction drops it all.
//!
//! Nothing is sent to the machine for cleanup, and nothing here claims that its
//! containers are gone. It may only be switched off, which is why the user is
//! asked and an agent never is.

use std::sync::Arc;

use axum::extract::{Path as AxPath, State};
use axum::response::{IntoResponse as _, Response};
use farhelm_proto::environment::{
    ForgetHostCheck, ForgetHostOffer, ForgetHostRequest, ForgottenContainer, GoneHostFinding,
};
use sha2::{Digest as _, Sha256};

use super::podman_probe::PlaceAnswer;
use crate::store::{HostId, HostRow, HostStoreError, PlaceReferences, PodmanPlaceIdentity};
use crate::{AppState, SupervisorError, http_error};

/// `POST /api/hosts/{id}/forget-check`: whether the host can be forgotten with
/// what is recorded there, and what that would drop ([`ForgetHostCheck`]).
///
/// The app asks after Remove refused. The two are separate requests because
/// Remove must refuse at once (R-09A25), while this one waits for a machine
/// that may never answer, up to [`crate::hosts::ADDRESS_CHECK`]. It never asks
/// the user for a password, so a host that needs one counts as refusing the
/// sign-in.
pub(crate) async fn check(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
) -> Response {
    crate::sessions::within_host_reply_bound_saying(
        async move {
            match offer(&state, host).await {
                Ok(offer) => axum::Json(ForgetHostCheck { offer }).into_response(),
                Err(error) => http_error(error),
            }
        },
        format!(
            "checking the host did not finish within {} seconds; nothing was changed. Choose \
             Remove again to repeat the check",
            crate::sessions::HOST_REPLY_BOUND.as_secs()
        ),
    )
    .await
}

/// `POST /api/hosts/{id}/forget`: the user confirmed the question that
/// [`check`]'s offer became.
///
/// Refuses without waiting when the host or one of its containers is busy, as
/// Remove does (R-09A25). The work belongs to the helm, so it finishes even if
/// the reply bound passes or nobody waits any more; the hosts list shows the
/// result.
pub(crate) async fn forget(
    State(state): State<Arc<AppState>>,
    AxPath(host): AxPath<HostId>,
    axum::extract::Query(query): axum::extract::Query<ForgetQuery>,
    axum::Json(shown): axum::Json<ForgetHostRequest>,
) -> Response {
    let (removal, refusal) = crate::hosts::HostRemoval::new(
        query.request,
        farhelm_proto::ui_channel::RemovalAction::Forget,
    );
    crate::hosts::bounded_removal(
        Arc::clone(&state),
        host,
        move |_| forget_reply(state, host, shown, refusal),
        Some(removal),
    )
    .await
}

/// Preserve the same reason for the timely reply and for the row, even
/// when the first registry read or the attempt to take a lock fails.
async fn forget_reply(
    state: Arc<AppState>,
    host: HostId,
    shown: ForgetHostRequest,
    refusal: tokio::sync::oneshot::Sender<crate::hosts::RemovalFailure>,
) -> Response {
    match forget_shown(&state, host, &shown).await {
        Ok(()) => axum::Json(serde_json::json!({})).into_response(),
        Err(error) => {
            tracing::info!(host, %error, "a container host was not forgotten");
            // A timely refusal still has a Cancel button. By the time the
            // row takes over, both questions have closed.
            let late_reason = match error.downcast_ref::<HostStoreError>() {
                Some(HostStoreError::ForgetChanged) => {
                    "What Farhelm saved for this host changed after it asked for confirmation. \
                     Nothing was forgotten. Choose Remove again."
                        .to_owned()
                }
                _ => crate::refusal(&error).2,
            };
            let _ = refusal.send(crate::hosts::RemovalFailure::Refused(late_reason));
            http_error(error)
        }
    }
}

/// Only the confirmation has an outcome. The offer check remains read-only.
#[derive(serde::Deserialize)]
pub(crate) struct ForgetQuery {
    request: Option<String>,
}

/// The offer for `host`, or `None` when Remove's refusal is all there is to
/// say: the machine answered, or nothing needs the host any more.
/// Point to a change of address only with the same evidence that
/// `hosts::confirm_new_address` needs to verify the replacement.
async fn offer(state: &AppState, host: HostId) -> anyhow::Result<Option<ForgetHostOffer>> {
    let row = container_host(state, host).await?;
    if state.store.place_references(host).await?.is_empty() {
        return Ok(None);
    }
    let claim = state.store.podman_place_identity(host).await?;
    let ForgetCheck::Offer(finding) = gone(state, &row, claim.as_ref()).await? else {
        return Ok(None);
    };
    // Read after the wait, so that the question lists what is there now.
    let references = state.store.place_references(host).await?;
    if references.is_empty() {
        return Ok(None);
    }
    Ok(Some(ForgetHostOffer {
        entry: entry_token(&row, claim.as_ref()),
        can_verify_new_address: claim.is_some(),
        destination: row.destination.clone().unwrap_or_default(),
        finding,
        containers: references
            .containers
            .into_iter()
            .map(|container| ForgottenContainer {
                name: container.name,
                label: container.label,
            })
            .collect(),
        recipes: references.recipes,
    }))
}

/// The registry entry behind `host`, which must be an ordinary SSH host. The
/// local host cannot leave the registry (R-FMHRZ), and an environment holds no
/// containers of its own.
async fn container_host(state: &AppState, host: HostId) -> anyhow::Result<HostRow> {
    let row = crate::hosts::registry_row(state, host).await?;
    match crate::access::base_route(&row)? {
        crate::access::BaseRoute::Local => Err(HostStoreError::LocalHostImmutable.into()),
        crate::access::BaseRoute::Ssh { .. } => Ok(row),
    }
}

/// Only the first case permits Forget. The two refusals look alike at
/// offer time, but only a working connection lets the user clean up now.
enum ForgetCheck {
    Offer(GoneHostFinding),
    Answered,
    Interrupted,
}

/// Apply the same test before asking the question and before acting on it.
///
/// Without a recorded machine and account there is nothing to compare an answer
/// with, so any answer rules out Forget. Never quote the command's output
/// in advice about repairing the connection.
async fn gone(
    state: &AppState,
    row: &HostRow,
    claim: Option<&PodmanPlaceIdentity>,
) -> anyhow::Result<ForgetCheck> {
    let answer = state
        .podman_places
        .identify(
            &crate::access::base_route(row)?,
            crate::ssh::SharedConnection::Supervisor,
            claim,
            tokio::time::Instant::now() + crate::hosts::ADDRESS_CHECK,
        )
        .await;
    Ok(match answer {
        PlaceAnswer::Confirmed => ForgetCheck::Answered,
        PlaceAnswer::Unconfirmed | PlaceAnswer::SessionRefused(_) if claim.is_some() => {
            ForgetCheck::Offer(GoneHostFinding::Unconfirmed)
        }
        PlaceAnswer::Unconfirmed => ForgetCheck::Answered,
        PlaceAnswer::SessionRefused(_) => ForgetCheck::Interrupted,
        PlaceAnswer::SignInRefused(reason) => {
            ForgetCheck::Offer(GoneHostFinding::SignInRefused { reason })
        }
        PlaceAnswer::NoAnswer(reason) => ForgetCheck::Offer(GoneHostFinding::NoAnswer { reason }),
    })
}

/// Names the registry entry a question was about, so that an answer given after
/// the host was edited, adopted, or removed and added again finds a different
/// one. A digest, because the recorded machine ID stays in the helm.
fn entry_token(row: &HostRow, claim: Option<&PodmanPlaceIdentity>) -> String {
    let mut digest = Sha256::new();
    let claim = claim.map(|claim| format!("{}:{}", claim.machine_id, claim.uid));
    for part in [
        row.entry_uuid.as_str(),
        row.destination.as_deref().unwrap_or_default(),
        if row.tailscale { "tailscale" } else { "ssh" },
        claim.as_deref().unwrap_or_default(),
    ] {
        digest.update(part.as_bytes());
        digest.update([0]);
    }
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Whether `references` are what the user was shown. Labels are left out: a
/// renamed container is still the one the question named by its resource name.
fn as_shown(references: &PlaceReferences, shown: &ForgetHostRequest) -> bool {
    !references.is_empty()
        && references.recipes == shown.recipes
        && references
            .containers
            .iter()
            .map(|container| &container.name)
            .eq(&shown.containers)
}

/// Forget exactly what was `shown`, or change nothing and say why.
///
/// Locks are taken in R-DRTZS's order, in two steps. The provisioning locks of
/// the host and its containers come first and without waiting; they already keep
/// the address and the machine's claim still, so the machine is asked again under
/// them alone. Only then come the locks other hosts share, and from there on
/// nothing remote runs: a machine that does not answer must not hold up work on
/// another host (R-AHFM9).
async fn forget_shown(
    state: &AppState,
    host: HostId,
    shown: &ForgetHostRequest,
) -> anyhow::Result<()> {
    container_host(state, host).await?;
    let provisioning = crate::hosts::provision_lock_or_busy(state, host)?;
    let row = container_host(state, host).await?;
    let claim = state.store.podman_place_identity(host).await?;
    let references = state.store.place_references(host).await?;
    if entry_token(&row, claim.as_ref()) != shown.entry || !as_shown(&references, shown) {
        return Err(HostStoreError::ForgetChanged.into());
    }
    let mut containers = Vec::with_capacity(references.containers.len());
    for container in &references.containers {
        let lock = state.manager.try_host_provision_lock(container.host);
        containers.push(lock.ok_or_else(|| {
            refused(format!(
                "{} is busy with another operation, such as being created, started or deleted",
                container.label
            ))
        })?);
    }
    refuse_recipe_work(state, host, &references)?;
    let refusal = match gone(state, &row, claim.as_ref()).await? {
        ForgetCheck::Offer(_) => None,
        ForgetCheck::Answered => Some("You can delete its containers and recipe images as usual."),
        ForgetCheck::Interrupted => Some(
            "The check did not finish. Fix the SSH connection or remote shell, then delete \
             the containers or recipe images.",
        ),
    };
    if let Some(advice) = refusal {
        return Err(SupervisorError::helm(
            farhelm_proto::ErrorKind::Conflict,
            format!("This host answered, so nothing was forgotten. {advice}"),
        )
        .into());
    }

    let destination = state.provisioning.lock_tailscale_destination(&row).await?;
    let tunnels = state.tunnels.mutation.lock().await;
    let mut removed: Vec<HostId> = references
        .containers
        .iter()
        .map(|container| container.host)
        .chain([host])
        .collect();
    removed.sort_unstable();
    let mut host_writes = Vec::with_capacity(removed.len());
    for &id in &removed {
        host_writes.extend(state.manager.host_write_lock(id).await);
    }
    let publication = state.podman_places.lock_claim_publication().await;
    refuse_recipe_work(state, host, &references)?;
    let (sessions_on, recipes) = (references.containers.len(), references.recipes.len());
    state
        .store
        .forget_container_host(&row, claim, references)
        .await?;

    // Committed. Everything below only makes the running helm agree, by the IDs
    // that were deleted, and cannot fail (R-74XK6).
    for &id in &removed {
        state
            .provisioning
            .forget_deleted_host_locked(id, crate::provisioning::RunTask::Abort)
            .await;
        state.podman_places.invalidate_check(id);
        crate::hosts::close_removed_host_locked(&state.tunnels, &state.manager, id).await;
    }
    drop(publication);
    drop(host_writes);
    drop(tunnels);
    // Retiring a Tailscale route waits for ssh processes to exit, so the shared
    // locks are gone by now.
    if let Some(files) = destination {
        state
            .provisioning
            .cleanup_tailscale_route(&row, files, true)
            .await;
    }
    drop(containers);
    drop(provisioning);
    state.manager.events().bump();
    tracing::info!(
        host,
        containers = sessions_on,
        recipes,
        "container host forgotten with everything recorded there"
    );
    Ok(())
}

/// Refuse while a recipe job runs at the place or a recipe listed there is being
/// deleted, since either may still be recording what it did on the machine.
fn refuse_recipe_work(
    state: &AppState,
    host: HostId,
    references: &PlaceReferences,
) -> anyhow::Result<()> {
    match state
        .recipe_builds()
        .recipe_busy_at(host, &references.recipes)
    {
        Some(recipe) => Err(refused(format!("Work on recipe {recipe} is still running"))),
        None => Ok(()),
    }
}

/// A refusal that waiting can clear. Nothing was changed.
fn refused(what: String) -> anyhow::Error {
    SupervisorError::helm(
        farhelm_proto::ErrorKind::Conflict,
        format!("{what}, so nothing was forgotten. Try again after it finishes."),
    )
    .into()
}

#[cfg(test)]
mod tests;
