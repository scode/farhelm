//! `/api/sessions` — the list, the routing every operation on one session
//! goes through, and the handlers themselves.
//!
//! The bulk of what a client does with a helm happens here, and the two
//! halves are worth separating in the reader's head: WHERE a request goes,
//! and what it does once it gets there.
//!
//! ## Routing is the interesting half
//!
//! A helm holds shared viewer metadata (pins and read marks), but process
//! state belongs to the supervisor. Host-backed operations must find the
//! owner and reach its LIVE connection. `resolve_owner` answers the first question from the two
//! places a session can be known (helm.db's cache, and the manager's
//! in-memory list for a connected host with no identity to cache under);
//! `route_session` and `host_client` answer the second, and both take the
//! host's state and its client from ONE borrow of the actor's published
//! status. What that buys is COHERENCE, not freshness: the pair is
//! guaranteed to describe the same incarnation, so an operation is never
//! aimed at a client from one connection while a state from another said it
//! was fine. The connection can still be replaced the instant after the
//! borrow — nothing at this layer can prevent that, and nothing needs to:
//! the operation then fails against a dead client, which is an honest error,
//! rather than succeeding against the wrong machine.
//!
//! Every non-connected state refuses with a conflict in `connected_session`.
//! That uniformity is deliberate: unreachable is only the most common of
//! the ways a host can fail to be connected — skew, identity mismatch, an
//! unverified identity, a duplicate, a retired row, and a first connection
//! still in flight are the others — and a caller that special-cases some of
//! them mis-handles the rest.
//!
//! ## The list never fans out
//!
//! `list_sessions` is served entirely from what the helm has already
//! recorded — helm.db plus the manager's memory — so a slow or flapping
//! host cannot slow a list poll down. The cost is that a session created
//! without going through this helm appears only after its host's next
//! refresh. Sessions created through this helm do not pay it:
//! `record_session` seeds them at create time, which is also what makes
//! them routable immediately.
//!
//! ## Mutations write back what the host just said
//!
//! Create, restart, and rename all record their reply
//! (`record_session`), and delete forgets (`forget_session`). Stop and the
//! tab operations get no `SessionInfo` back, so they edit the recorded row
//! with what their reply proves (`record_change`, R-86HKJ). Without
//! that, the list — which is served from the recording, not from the host —
//! would show the user their own successful action as a no-op for up to a
//! refresh interval.
//!
//! The HTTP router owns these mutations through their recording, cleanup and
//! event tails (R-S6GA7). A handler answering at the host reply bound
//! gives the work its own task so it can outlive the reply (R-448M9).
//! Shared operation helpers also serve the agent relay, whose caller
//! supplies its own ownership.

use crate::approvals::LaunchWaits;
use crate::client::sent_without_answer;
use crate::custom_agents::missing_agent;
use crate::manager;
use crate::workspace_trust::{
    TrustDestination, TrustResolvedLaunch, configured_launch_workspace_trust,
    normalize_launch_workspace_trust, retain_stored_launch_workspace_trust,
};
use crate::{
    AppState, CreateExtras, SupervisorClient, SupervisorError, aggregate, http_error, launches,
    store,
};
use anyhow::Context;
use axum::extract::{Path as AxPath, Query, State};
use axum::http::HeaderValue;
use axum::response::IntoResponse;
use farhelm_proto::notices::{LateAction, LateOutcome, LateProblem};
use farhelm_proto::session_requests::BrowseDirectoryReply;
use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface, HelmMarker};
use farhelm_proto::{
    ErrorKind, LaunchRequest, ResumeGoalConsent, ResumeGoalInspection, SessionLaunch,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::warn;

pub(crate) mod groups;
mod sandbox;
pub(crate) use sandbox::whole_environment_delete_carries_on;
#[cfg(test)]
pub(crate) use sandbox::{ENVIRONMENT_DELETE_REPLY_DEADLINE, ENVIRONMENT_DELETE_TURN_WAIT};
pub(crate) use sandbox::{
    EnvironmentConsent, EnvironmentUnasked, finish_seal_locked, retry_environment_delete,
    spawn_seal_finisher,
};
pub(crate) use sandbox::{create_environment_session, host_stop_and_suspend, stop_and_suspend};

/// Query parameters for `GET /api/sessions`: the filters and order. There is
/// no cursor and no page size, by contract (R-BC26T):
/// the reply is the whole list.
///
/// The filter parameters are the dimensions of `CONTRACT/session-list.md`: host,
/// directory, status, and title, plus `id`, which no control offers:
/// it is the UI channel's read of the open session. Their match semantics live on
/// [`store::SessionFilter`], which is also where both the persisted and the
/// in-memory sources read them from, so there is one definition rather than
/// one per source. A parameter present but EMPTY is treated as absent
/// (`?title=` is what a cleared search box sends, and refusing it would make
/// clearing the box an error).
///
/// Unknown parameters are ignored rather than refused — deliberately, so a
/// client one version behind that still sends the paged design's `limit=`
/// and `cursor=` gets the whole list instead of an error. The cost is that
/// such a client's paging is silently inert rather than loudly rejected.
#[derive(Deserialize)]
pub(crate) struct ListQuery {
    /// Only the session with this full id (a session reference, as rows
    /// serve it). The UI channel reads the GUI's open session this way when
    /// the channel's query leaves it out (`crate::ui_channel`), so the read is
    /// free of every other filter and never cut by the listing cap; its
    /// host's own cap can still leave it out, which `truncated` then says
    /// (scoped to that host, `store::SessionFilter::host_scope`). A
    /// reference that does not parse is a 400, one whose
    /// host entry is gone a 404, and one whose entry exists but holds no such
    /// session an empty list.
    id: Option<String>,
    /// Only sessions on this registered host (a `HostView::id`).
    host: Option<store::HostId>,
    /// Only sessions whose working directory CONTAINS this text, ignoring
    /// case.
    directory: Option<String>,
    /// Only sessions in this status, spelled exactly as the wire spells it
    /// (`running`, `waiting`, `idle`, `exited`, `error`, `interrupted`,
    /// `unknown`). An unrecognized word is a 400 rather than an empty list:
    /// a typo that answers "no sessions" is a lie the user will believe.
    status: Option<String>,
    /// Only sessions whose title CONTAINS this text, ignoring case.
    title: Option<String>,
    /// Which order to serve the list in: `created` (the default when the
    /// parameter is absent), `activity`, or `title`. See
    /// [`store::ListSort`] for what each one is and for the tie-break tail
    /// they share.
    ///
    /// Absent means `created`, which is what every client and test written
    /// before there was a choice keeps getting. An unrecognized word is a
    /// 400 for the same reason an unknown status is: a list silently served
    /// in a different order than the one asked for is one the user reads as
    /// authoritative and has no way to question.
    ///
    /// It is not a filter. It changes the sequence, never the membership, so
    /// neither count in the reply moves with it.
    sort: Option<String>,
}

/// The selected host for composer suggestions. History is never inferred
/// from a registry row alone: this handler reuses the live connection claim
/// so a disconnected or retargeted host cannot silently donate paths from a
/// previous installation.
#[derive(Deserialize)]
pub(crate) struct LaunchHistoryQuery {
    host: store::HostId,
}

/// Shared structured and folder suggestions, scoped to one verified host.
#[derive(Serialize)]
pub(crate) struct LaunchHistoryBody {
    launches: Vec<store::LaunchHistoryEntry>,
    folders: Vec<store::FolderHistoryEntry>,
    /// The composer re-reads this authenticated surface on feed changes.
    /// Carrying the current configuration epoch lets it invalidate an old
    /// checkout preview without exposing roots or hook text in the feed.
    checkout_config_revision: i64,
    needs_checkout_root: bool,
}

/// A client request to inspect one directory on the selected host.
///
/// Automatic folder checks opt out of listing and history refinement; an
/// ordinary Browse request keeps both by omitting `membership_only`.
#[derive(Deserialize)]
pub(crate) struct BrowseDirectoryReq {
    host: store::HostId,
    cwd: String,
    expected_incarnation: Option<u64>,
    #[serde(default)]
    membership_only: bool,
}

/// A client request to preview a fresh GitHub checkout: the repo text and
/// title as typed, scoped to the selected host. This request supplies neither
/// the checkout root nor the hook — the helm resolves its own
/// configuration and the supervisor does the host-side naming.
#[derive(Deserialize)]
pub(crate) struct GithubCheckoutPreviewReq {
    host: store::HostId,
    expected_incarnation: Option<u64>,
    repo: String,
    title: Option<String>,
}

/// The preview answer the composer renders before enabling Launch: the
/// exact proposed path and host. The hook/post-clone command is never part
/// of this payload. Settings reads only the all-hosts command separately.
pub(crate) type GithubCheckoutPreviewBody = farhelm_proto::AcceptedGithubPreview;

/// Resolve the same checkout root for setup, preview and create. A
/// session-owned host can use its own home when the stored root is unset.
/// Keep that fallback here so Settings and the CLI still read stored values.
async fn checkout_config_for(
    state: &AppState,
    host: store::HostId,
) -> anyhow::Result<crate::checkout_config::ResolvedCheckoutConfig> {
    let mut config = state.store.resolve_checkout_config(Some(host)).await?;
    if config.root.is_none()
        && state
            .manager
            .status(host)
            .ok_or_else(|| no_such_host(host))?
            .is_session_owned
    {
        config.root = Some("~".into());
    }
    Ok(config)
}

/// Return recent successful Managed checkout repositories without contacting any host.
pub(crate) async fn github_repositories(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match state.store.global_github_repository_history().await {
        Ok(repositories) => axum::Json(repositories).into_response(),
        Err(error) => http_error(error),
    }
}

/// POST /api/github-checkout-preview resolves the helm's checkout
/// configuration in ONE database snapshot and asks the selected supervisor
/// to expand `~`, canonicalize, and propose the deterministic name.
/// NOTHING is created — the create carries this binding and the supervisor
/// re-verdicts it under directory admission.
pub(crate) async fn github_checkout_preview(
    State(state): State<Arc<AppState>>,
    axum::Json(req): axum::Json<GithubCheckoutPreviewReq>,
) -> impl IntoResponse {
    let (claim, client) = match host_client(&state, req.host).await {
        Ok(target) => target,
        Err(error) => return http_error(error),
    };
    if let Err(error) = crate::precondition::incarnation_holds(&claim, req.expected_incarnation) {
        return http_error(error);
    }
    // Bounded here, on the route, rather than inside the shared preview: agent
    // approvals and sandbox creates call it too and keep their own waits.
    let preview = preview_github_checkout(&state, &claim, &client, req.repo, req.title);
    match within_host_read_bound(preview).await {
        Ok(preview) => axum::Json(preview).into_response(),
        Err(error) => http_error(error),
    }
}

/// Bind a preview to the connection the caller will dispatch on. Agent
/// approvals and the client use the same configuration snapshot and target
/// naming rules; neither may silently retarget an accepted directory.
pub(crate) async fn preview_github_checkout(
    state: &AppState,
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    repo: String,
    title: Option<String>,
) -> anyhow::Result<GithubCheckoutPreviewBody> {
    let Some(installation_identity) = claim.identity.clone().filter(|id| !id.is_empty()) else {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            "managed checkout preview requires a host with a stable installation identity".into(),
        )));
    };
    // One database snapshot: root + revision are resolved together so the
    // binding the create later presents is internally consistent.
    let config = checkout_config_for(state, claim.host).await?;
    let Some(root) = config.root.clone() else {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "no checkout folder is configured; set one in this host's settings or a default in Settings → Checkouts".to_string(),
        )));
    };
    let request = farhelm_proto::GithubPreviewRequest {
        host: Some(claim.host.to_string()),
        expected_incarnation: Some(claim.incarnation),
        repo,
        title,
        root: Some(root),
        config_revision: Some(config.config_revision),
    };
    match client.github_checkout_preview(request).await {
        Ok(mut preview) => {
            // The supervisor cannot know the helm's per-host incarnation;
            // the authoritative claim is stamped here, and the create is
            // bound against exactly this pair.
            preview.claim_context.host = claim.host.to_string();
            preview.claim_context.incarnation = claim.incarnation;
            Ok(GithubCheckoutPreviewBody {
                binding: farhelm_proto::CheckoutPreviewBinding {
                    canonical_root: preview.canonical_root,
                    basename: preview.basename,
                    cwd: preview.cwd,
                    config_revision: preview.config_revision,
                },
                host: preview.claim_context.host,
                incarnation: preview.claim_context.incarnation,
                installation_identity,
            })
        }
        Err(error) => Err(error),
    }
}

/// Resolve a template base name before dispatching any create. Both agent
/// templates and new sandbox launches may search for an unused name, but only
/// a supervisor's explicit Occupied reply permits advancing the sequence.
/// An ambiguous create never comes back through this preview-only search.
pub(crate) async fn preview_named_github_checkout(
    state: &AppState,
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    repo: &str,
    title: &mut Option<String>,
    name_kind: Option<farhelm_proto::launcher::TemplateNameKind>,
) -> anyhow::Result<GithubCheckoutPreviewBody> {
    let base = (name_kind == Some(farhelm_proto::launcher::TemplateNameKind::Base))
        .then(|| title.clone())
        .flatten();
    let mut sequence = farhelm_proto::github_checkout::CheckoutNameSequence::default();
    loop {
        match preview_github_checkout(state, claim, client, repo.to_string(), title.clone()).await {
            Ok(preview) => return Ok(preview),
            Err(error) => {
                // This endpoint uses supervisor Conflict only for Occupied.
                // A helm-side conflict, such as a missing installation identity,
                // cannot authorize silently selecting another directory.
                let occupied = error
                    .downcast_ref::<SupervisorError>()
                    .is_some_and(|error| {
                        error.origin() == crate::client::ErrorOrigin::SupervisorReply
                            && error.kind() == ErrorKind::Conflict
                    });
                if let Some(base) = &base
                    && occupied
                    && sequence.advance(false)
                {
                    *title = Some(sequence.name(base));
                } else {
                    return Err(error);
                }
            }
        }
    }
}

/// POST /api/browse-directory asks the selected supervisor, never the helm,
/// to list an immediate directory level, or only check the destination.
///
/// A check uses the supervisor's existing membership observation, which
/// expands and validates the path without enumerating children. Only
/// explicit Browse can return skipped names or refine folder history.
/// An automatic check doesn't mean the user chose this folder.
pub(crate) async fn browse_directory(
    State(state): State<Arc<AppState>>,
    axum::Json(req): axum::Json<BrowseDirectoryReq>,
) -> impl IntoResponse {
    let (claim, client) = match host_client(&state, req.host).await {
        Ok(target) => target,
        Err(error) => return http_error(error),
    };
    if let Err(error) = crate::precondition::incarnation_holds(&claim, req.expected_incarnation) {
        return http_error(error);
    }
    if req.membership_only {
        return match within_host_read_bound(client.canonical_launch_directory(&req.cwd)).await {
            Ok(cwd) => axum::Json(BrowseDirectoryReply {
                cwd,
                parent: None,
                children: Vec::new(),
                truncated: false,
                invalid_utf8: None,
            })
            .into_response(),
            Err(error) => http_error(error),
        };
    }
    match within_host_read_bound(client.browse_directory(&req.cwd)).await {
        Ok(listing) => {
            if let Some(identity) = claim.identity.as_deref()
                && let Err(error) = state
                    .store
                    .refine_folder_history(claim.host, identity, &req.cwd, &listing.cwd)
                    .await
            {
                // Browsing is still a correct supervisor answer when local
                // suggestion maintenance loses a race with host adoption.
                // The identity-scoped next create/browse will repair it.
                tracing::warn!(host = claim.host, %error, "could not refine browsed folder history");
            }
            axum::Json(listing).into_response()
        }
        Err(error) => http_error(error),
    }
}

/// Host routing and optional incarnation checks reuse the existing mutation
/// precondition. Archive UUIDs already select one supervisor's records; callers
/// supplying the observed incarnation also reject a stale connection before
/// dispatch. The trash dialog supplies that additional fence.
#[derive(Deserialize)]
pub(crate) struct CheckoutTrashReq {
    host: store::HostId,
    expected_incarnation: Option<u64>,
    #[serde(default)]
    measure_sizes: bool,
}

/// An explicit selection is required: a missing or misspelled `ids` field
/// must not make a destructive request look like a successful empty operation.
#[derive(Deserialize)]
pub(crate) struct DeleteCheckoutTrashReq {
    host: store::HostId,
    expected_incarnation: Option<u64>,
    ids: Vec<String>,
}

/// Read one host independently so a slow or unreachable host does not delay
/// answers from the others. The helm keeps no archived-checkout cache, but a
/// capable answer records shared condition notices before returning it.
///
/// The whole wait, for the host's trash gate and then for the host, ends at
/// one deadline [`HOST_REPLY_BOUND`] away. This bounds the wait for each
/// host's listing, including when cleanup holds that host's gate. The two
/// timeouts say different things, because a listing queued
/// behind a cleanup that is stuck on its host never reached the host at all.
/// Recording the notices afterwards is the helm's own database work and is not
/// bounded.
pub(crate) async fn list_checkout_trash(
    State(state): State<Arc<AppState>>,
    axum::Json(req): axum::Json<CheckoutTrashReq>,
) -> impl IntoResponse {
    let deadline = tokio::time::Instant::now() + HOST_REPLY_BOUND;
    let Ok(request_guard) =
        tokio::time::timeout_at(deadline, state.trash_requests.lock(req.host)).await
    else {
        return http_error(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Timeout,
            "a Trash cleanup on this host is still waiting for the host's answer".to_owned(),
        )));
    };
    let read = async {
        let (claim, client) = host_client(&state, req.host).await?;
        crate::precondition::incarnation_holds(&claim, req.expected_incarnation)?;
        let listing =
            within_host_read_bound_until(deadline, client.list_checkout_trash(req.measure_sizes))
                .await?;
        anyhow::Ok((claim, listing))
    }
    .await;
    match read {
        Ok((claim, listing)) => {
            let notice_error =
                crate::notices::observe_trash(&state, claim, listing.clone(), request_guard)
                    .await
                    .err()
                    .map(|_| {
                        "Could not save shared notices. Open Trash again to retry.".to_owned()
                    });
            axum::Json(CheckoutTrashBody {
                listing,
                notice_error,
            })
            .into_response()
        }
        Err(error) => http_error(error),
    }
}

/// A local notice-save failure must remain visible without hiding the host's
/// actual trash answer or making a remote cleanup look like it failed.
#[derive(Serialize)]
struct CheckoutTrashBody {
    #[serde(flatten)]
    listing: farhelm_proto::CheckoutTrashListing,
    #[serde(skip_serializing_if = "Option::is_none")]
    notice_error: Option<String>,
}

/// Empty an explicitly selected set on one observed host. The router owns this
/// action, so a client disconnect cannot cancel its deletion request.
///
/// The wait is bounded by [`HOST_REPLY_BOUND`] like the other host commands
/// ([`within_host_reply_bound_saying`]), not converted to an accepted form: a
/// supervisor of this helm's protocol moves the selected folders aside and
/// answers without waiting for their recursive removal, so its answer is prompt
/// unless the host is hung (holding directory admission, say), and its
/// per-entry results and refusals keep travelling in this reply body. Past the
/// bound the reply says the host timed out while the cleanup runs on its own
/// task, which keeps the host's trash gate until the host answers or the
/// request fails. A late answer that accepted any checkout advances the host's
/// Trash epoch and wakes the fleet feed, so the Trash button and dialog read
/// the host again and show those checkouts removing or gone; the reasons of a
/// late answer's refusals reach nobody (the refused checkouts stay listed, to
/// retry). The migration's orchestrator decided on 2026-11-14 to bound this
/// route rather than give it an accepted form.
///
/// The request also counts as activity on the host, so an idle sandbox is not
/// suspended under it (R-AM9XZ). That lasts until the host answers or the
/// request fails, not until the reply here. A host that keeps its connection
/// but never answers therefore keeps its sandbox awake until the request
/// fails.
pub(crate) async fn delete_checkout_trash(
    State(state): State<Arc<AppState>>,
    axum::Json(req): axum::Json<DeleteCheckoutTrashReq>,
) -> impl IntoResponse {
    within_host_reply_bound_saying(
        async move {
            // Taken inside this block because the block outlives the bounded reply. A guard held by the route itself
            // would drop at the timeout, and the host could be suspended with the cleanup still unanswered. It comes
            // before the gate so that waiting behind a Trash listing, which holds no guard of its own, counts too.
            let _activity = state.manager.activity().mutation(req.host);
            let _request_guard = state.trash_requests.lock(req.host).await;
            let (claim, client) = match host_client(&state, req.host).await {
                Ok(target) => target,
                Err(error) => return http_error(error),
            };
            if let Err(error) =
                crate::precondition::incarnation_holds(&claim, req.expected_incarnation)
            {
                return http_error(error);
            }
            match client.delete_checkout_trash(req.ids).await {
                Ok(deleted) => {
                    // Acceptance is enough to make the window re-read this host;
                    // it is never evidence that the underlying files are gone.
                    if !deleted.removed.is_empty() {
                        state.trash_requests.changed(claim.host);
                        state.manager.events().bump();
                    }
                    axum::Json(deleted).into_response()
                }
                Err(error) => http_error(error),
            }
        },
        format!(
            "the host did not answer within {} seconds; the cleanup may still be carried out, \
             and Trash shows the checkouts it removes",
            HOST_REPLY_BOUND.as_secs()
        ),
    )
    .await
}

/// GET /api/launch-catalog returns the release-owned choices the helm will
/// validate and compile for structured creates.
///
/// It is deliberately independent of host reachability: this is a property
/// of the helm build, while a later create remains guarded against the host
/// connection that the user selected.
pub(crate) async fn launch_catalog() -> impl IntoResponse {
    axum::Json(launches::launcher_catalog())
}

/// GET /api/launch-history returns reusable successful-create history for a
/// currently connected host.
pub(crate) async fn launch_history(
    State(state): State<Arc<AppState>>,
    Query(query): Query<LaunchHistoryQuery>,
) -> impl IntoResponse {
    let (claim, _) = match host_client(&state, query.host).await {
        Ok(target) => target,
        Err(error) => return http_error(error),
    };
    let config = match checkout_config_for(&state, claim.host).await {
        Ok(config) => config,
        Err(error) => return http_error(error),
    };
    let checkout_config_revision = config.config_revision;
    let Some(identity) = claim.identity else {
        return axum::Json(LaunchHistoryBody {
            launches: Vec::new(),
            folders: Vec::new(),
            checkout_config_revision,
            needs_checkout_root: false,
        })
        .into_response();
    };
    match tokio::try_join!(
        state.store.launch_history(claim.host, &identity),
        state.store.folder_history(claim.host, &identity),
    ) {
        Ok((launches, folders)) => axum::Json(LaunchHistoryBody {
            launches,
            folders,
            checkout_config_revision,
            needs_checkout_root: config.root.is_none(),
        })
        .into_response(),
        Err(error) => http_error(error),
    }
}

/// Build the merged view's predicate from one request's query string, or
/// refuse it.
///
/// The one place the wire's spelling meets [`store::SessionFilter`].
///
/// The EXACTLY-EMPTY value is dropped rather than matched against, so a
/// cleared search box widens the list instead of narrowing it to sessions
/// whose title contains the empty string (which is all of them, but by
/// accident rather than by intent — and would count as "filtered" for the
/// two-totals reply).
///
/// Nothing else is dropped, and specifically not surrounding whitespace:
/// a directory or a title may legitimately contain it, and a session in
/// `/srv/my project/` or titled `fix  the  spacing` must stay findable by
/// typing what is actually there. Trimming would also make two different
/// searches — `" "` and `""` — into the same request, which is the one case
/// a user can see: typing a space would silently clear the filter. The cost
/// of not trimming is a search for `"drain "` that finds nothing, which the
/// user can see and fix.
async fn list_filter(state: &AppState, q: &ListQuery) -> anyhow::Result<store::SessionFilter> {
    let present = |value: &Option<String>| -> Option<String> {
        value
            .as_deref()
            .filter(|text| !text.is_empty())
            .map(str::to_string)
    };
    let mut filter = store::SessionFilter::default();
    if let Some(id) = present(&q.id) {
        let key = resolve_session_ref(state, &id).await?;
        filter = filter.session(&key);
    }
    if let Some(host) = q.host {
        filter = filter.host(host);
    }
    if let Some(directory) = present(&q.directory) {
        filter = filter.directory(&directory);
    }
    if let Some(title) = present(&q.title) {
        filter = filter.title(&title);
    }
    if let Some(status) = present(&q.status) {
        let known = store::parse_status_key(&status).ok_or_else(|| {
            anyhow::Error::new(SupervisorError::helm(
                ErrorKind::InvalidRequest,
                format!(
                    "{status:?} is not a session status; this helm knows running, waiting, idle, \
                     exited, error, interrupted, and unknown"
                ),
            ))
        })?;
        filter = filter.status(known);
    }
    Ok(filter)
}

/// Read one request's `?sort=`, or refuse it.
///
/// Absent — and, on the same "an empty value is a cleared control" rule
/// [`list_filter`] applies, exactly-empty — means the default order rather
/// than an error: a client that renders a sort control and clears it is
/// asking for the ordinary list, not making a mistake.
///
/// That an exactly-empty `?sort=` reads as absent is a CONSISTENCY decision,
/// not an accident of parsing. Every other listing parameter this handler
/// takes treats `?x=` as "not narrowing by x" — the convention
/// [`store::SessionFilter`] documents and [`list_filter`] applies — and a
/// query string that clears four controls one way and refuses the fifth would
/// be a rule nobody could hold in their head. The 400 is reserved for a word
/// that means something this build does not serve.
fn list_sort(q: &ListQuery) -> anyhow::Result<store::ListSort> {
    let Some(sort) = q.sort.as_deref().filter(|text| !text.is_empty()) else {
        return Ok(store::ListSort::default());
    };
    store::parse_sort_key(sort).ok_or_else(|| {
        anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            format!(
                "{sort:?} is not a session list order; this helm serves created, activity, and \
                 title"
            ),
        ))
    })
}

/// `GET /api/sessions` — the whole MERGED, multi-host session list, as one
/// array.
///
/// The rows are every registered host's sessions in ONE order across the
/// fleet — creation time by default, recent activity or title on request
/// (`?sort=`) — each tagged with the host it lives on and marked `stale` when
/// that host is not currently connected. R-MYHGM's "Sessions on an
/// unreachable host stay listed from the helm's last-known data" is this
/// handler plus the cache behind it, and nothing else.
///
/// The order is produced in memory from the helm's own cache; no host is
/// asked to sort anything (see [`aggregate`]'s module docs).
///
/// The body is `sessions`/`total`/`matching`/`truncated`
/// ([`aggregate::SessionListBody`]). `matching` is present whenever a
/// predicate is active. `total` counts the merged view before those filters
/// are applied. `truncated` means the
/// client is not looking at the whole view — some host's reply or the
/// merge hit `farhelm_proto::LIST_SESSIONS_CAP` — and is the only thing
/// behind the cut-list notice (R-39S32).
///
/// The filter parameters narrow the list server-side, which is what makes
/// "N matching of M" a claim about the whole view rather than about the
/// rows a client happens to hold.
///
/// Served from what the helm has already RECORDED, never by asking hosts:
/// helm.db for every host that caches, and the manager's in-memory list for
/// a connected host that has no identity to bind a cache write to. Either
/// way nothing here makes a network call, so a slow or flapping host cannot
/// slow a list poll down.
///
/// One consequence is worth stating rather than discovering: a session
/// created without going through this helm appears here only after its
/// host's next refresh, so this list trails such a create by up to one
/// refresh interval. A session created through this helm is recorded by the
/// create itself, and is routable immediately either way — routing does not
/// go through this handler.
pub(crate) async fn list_sessions(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ListQuery>,
) -> impl IntoResponse {
    let filter = match list_filter(&state, &q).await {
        Ok(filter) => filter,
        Err(e) => return http_error(e),
    };
    let sort = match list_sort(&q) {
        Ok(sort) => sort,
        Err(e) => return http_error(e),
    };
    match aggregate::session_list(&state.manager, &state.store, &filter, sort).await {
        Ok(mut list) => {
            for row in &mut list.sessions {
                row.info = match qualify_session_info(&row.entry_uuid, row.info.clone()) {
                    Ok(info) => info,
                    Err(error) => return http_error(error),
                };
            }
            axum::Json(list).into_response()
        }
        Err(e) => http_error(e),
    }
}

/// Resolve a public reference to its durable entry without guessing a fleet owner.
///
/// Syntax and registry membership are separate from session membership. A valid
/// stale reference may name a removed entry; it must never fall back to a host
/// that happens to report the same suffix. Agent callers apply their exact-own-
/// bare-ID exception before this boundary parser.
pub(crate) async fn resolve_session_ref(
    state: &AppState,
    reference: &str,
) -> anyhow::Result<store::SessionKey> {
    let reference: farhelm_proto::SessionRef = reference.parse().map_err(|error| {
        invalid_request(format!(
            "use a full session ID; {error}; reload Farhelm to refresh session references"
        ))
    })?;
    let host = state
        .store
        .host_by_entry_uuid(reference.entry_uuid())
        .await?
        .ok_or_else(no_such_session)?;
    Ok(store::SessionKey::new(host, reference.bare_id()))
}

/// A missing entry and a missing suffix have the same safe public refusal.
/// The raw reference is omitted so ordinary GUI errors do not expose entry UUIDs.
fn no_such_session() -> anyhow::Error {
    anyhow::Error::new(SupervisorError::helm(
        ErrorKind::NotFound,
        "Session not found. The session or its host may have been removed.".to_string(),
    ))
}

/// Qualify only at the client boundary, with the entry that supplied the reply.
///
/// Even a suffix resembling another full reference stays an opaque bare ID.
/// A checkout's origin session is entry-local supervisor metadata and receives
/// that same prefix. Internal records and supervisor requests remain bare.
pub(crate) fn qualify_session_info(
    entry_uuid: &str,
    mut info: farhelm_proto::SessionInfo,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    let qualify = |id: &str| -> anyhow::Result<String> {
        Ok(farhelm_proto::SessionRef::new(entry_uuid, id)?.to_string())
    };
    info.id = qualify(&info.id)?;
    if let Some(copy) = &mut info.working_copy {
        copy.origin_session_id = qualify(&copy.origin_session_id)?;
    }
    Ok(info)
}

/// Project a successful mutation using its captured entry, even after removal.
/// The caller has already accepted and recorded the bare supervisor reply.
fn session_reply(
    (claim, info): (manager::SessionClaim, farhelm_proto::SessionInfo),
) -> anyhow::Result<axum::response::Response> {
    Ok(axum::Json(qualify_session_info(&claim.entry_uuid, info)?).into_response())
}

/// Route a pair only to its own entry and capture the exact connection used.
///
/// The client, installation identity, connection incarnation and entry UUID come
/// from one status capture. A later retarget cannot attribute its reply to the
/// replacement connection, and removal cannot erase the prefix of a successful reply.
/// No refusal waits for the host or queues work for its return.
pub(crate) async fn route_session(
    state: &AppState,
    key: &store::SessionKey,
) -> anyhow::Result<(manager::SessionClaim, Arc<SupervisorClient>)> {
    let (host, status) = resolve_owner(state, key).await?;
    connected_session(&state.store, host, status).await
}

/// Keep the raw fields for the desktop alongside the agent and HTTP
/// explanation. Only the helm can produce this error, so a supervisor
/// returning identical words can't supply a conflicting host name.
#[derive(Debug, thiserror::Error)]
#[error("{}", manager::duplicate_refusal_text(.0))]
pub(crate) struct DuplicateSessionRefusal(pub(crate) DuplicateIdentityRefusal);

/// The holder already has its Hosts label from the store lookup. Preserve
/// both labels verbatim until each client renders them.
fn duplicate_action(
    name: &str,
    kind: store::HostKind,
    identity: &str,
    holder_name: Option<String>,
) -> DuplicateSessionRefusal {
    DuplicateSessionRefusal(DuplicateIdentityRefusal {
        surface: DuplicateIdentitySurface::HostAction {
            host_name: manager::listed_display_name(name, kind),
        },
        identity: identity.to_owned(),
        holder_name,
    })
}

/// Bind the client and claim to the same connection that established membership.
/// The historical twin may have lost the ID since the failed dial. Check
/// the current holder only to explain a refusal, never to reroute the action.
async fn connected_session(
    store: &store::HelmStore,
    host: store::HostId,
    status: manager::HostStatus,
) -> anyhow::Result<(manager::SessionClaim, Arc<SupervisorClient>)> {
    let Some(client) = status.client else {
        if let manager::HostState::Duplicate { identity, .. } = &status.state {
            let holder = manager::duplicate_holder(store, host, identity)
                .await
                .map(|(_, name)| name);
            return Err(duplicate_action(&status.name, status.kind, identity, holder).into());
        }
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            refusal_text(&status.name, status.kind, &status.state, None),
        )));
    };
    let identity = match &status.state {
        manager::HostState::Connected { identity, .. } => identity.clone(),
        _ => None,
    };
    let claim = manager::SessionClaim {
        host,
        is_session_owned: status.is_session_owned,
        entry_uuid: status.entry_uuid.clone(),
        incarnation: status.incarnation,
        identity,
    };
    Ok((claim, client))
}

/// Exercise a session refusal with the failed dial's public state.
/// Only the Hosts snapshot carries the private diagnostic.
#[cfg(test)]
pub(crate) async fn session_refusal_for_test(
    manager: &manager::ConnectionManager,
    host: store::HostId,
) -> String {
    let error = connected_session(manager.store(), host, manager.status(host).unwrap())
        .await
        .err()
        .expect("the host has no connected client");
    // Agent replies include every cause, so a leak anywhere in the chain matters.
    format!("{error:#}")
}

/// Restart needs the saved launch both for endpoint checks and to decide
/// whether to inspect a goal. A peer without an installation identity
/// stores its sessions only in the live list. Read that exact snapshot
/// so a reconnect cannot supply the launch for a different client.
async fn restart_source(
    state: &AppState,
    key: &store::SessionKey,
) -> anyhow::Result<(
    manager::SessionClaim,
    Arc<SupervisorClient>,
    Option<SessionLaunch>,
)> {
    let (host, status) = resolve_owner(state, key).await?;
    let live = status.live_sessions.clone();
    let (claim, client) = connected_session(&state.store, host, status).await?;
    let launch = if let Some(rows) = live {
        let row = rows
            .iter()
            .find(|row| row.id == key.session_id)
            .ok_or_else(no_such_session)?;
        refuse_retired_source(row)?;
        Some(row.launch.clone())
    } else {
        cached_active_launch(state, key).await?
    };
    Ok((claim, client, launch))
}

/// Find this pair's membership and its entry's coherent status, including stale rows.
///
/// Cached membership is read independently of payload decoding: damaged display
/// JSON must not make a live session unreachable. An identity-less host instead
/// proves membership through the live list in this exact status capture. No other
/// entry participates, so a peer cannot redirect routing by reporting the same ID.
/// A second cache read refuses a cache purge across the status capture; a caller
/// retries rather than pairing old membership with a replacement installation.
pub(crate) async fn resolve_owner(
    state: &AppState,
    key: &store::SessionKey,
) -> anyhow::Result<(store::HostId, manager::HostStatus)> {
    let cached = state.store.has_cached_session(key).await?;
    let status = state.manager.status(key.host).ok_or_else(no_such_session)?;
    if cached {
        if !state.store.has_cached_session(key).await? {
            return Err(anyhow::Error::new(SupervisorError::helm(
                ErrorKind::Conflict,
                "the session changed while this request was being routed; retry it".to_string(),
            )));
        }
    } else if !status
        .live_sessions
        .as_ref()
        .is_some_and(|sessions| sessions.iter().any(|info| info.id == key.session_id))
    {
        return Err(no_such_session());
    }
    Ok((key.host, status))
}

/// Give session operations and creates the same actionable refusal (R-85V5V).
/// The name and kind belong to the routing snapshot. Supply a holder label
/// only when the store confirms it still holds the reported ID.
fn refusal_text(
    name: &str,
    kind: store::HostKind,
    state: &manager::HostState,
    duplicate_holder: Option<&str>,
) -> String {
    use farhelm_proto::LifecycleDirection;
    use manager::{HostState, UnreachableCause};

    let host = manager::listed_name(name, kind);
    let address_hint = if kind.destination_is_editable() {
        " If the address is wrong, change the SSH destination in Host settings."
    } else {
        ""
    };
    let detail = match state {
        HostState::SignInNeeded => {
            format!("{host} needs SSH sign-in. Open Hosts and choose Sign in.")
        }
        HostState::Connecting {
            stage: manager::ConnectionStage::WaitingForSignIn,
            ..
        } => format!(
            "{host} is waiting for SSH sign-in. Answer the prompt in Farhelm, then try again."
        ),
        HostState::Connecting { last_error, .. } => match last_error {
            Some(error) => {
                format!("Farhelm is still connecting to {host}. Last error — {error}")
            }
            None => format!("Farhelm is still connecting to {host}. Try again once it connects."),
        },
        HostState::Unreachable { cause, last_error } => match cause {
            UnreachableCause::RemoteSupervisorStopped => format!(
                "Farhelm isn't running on {host}. Choose Update from its menu in Hosts to start it."
            ),
            UnreachableCause::TransportFailure => {
                format!(
                    "{host} is unreachable. Check the connection in Hosts. Last error — {last_error}"
                )
            }
            UnreachableCause::LocalSupervisorNotRunning => format!(
                "The supervisor isn't running on {host}. Quit and reopen Farhelm to start it. Details — {last_error}"
            ),
        },
        HostState::VersionSkew {
            peer_protocol,
            our_protocol,
            remediation,
            ..
        } => format!(
            "{host} uses protocol {peer_protocol}, while this helm uses protocol {our_protocol}. {remediation}"
        ),
        // Leave comparison to Hosts. The bounded refusal could hide the
        // only difference between two installation IDs (R-ZTSHZ).
        HostState::IdentityMismatch { .. } => format!(
            "The identity of {host} changed. Compare the identities in Hosts before choosing Adopt.{address_hint}"
        ),
        HostState::OwnedElsewhere { owner, .. } => format!(
            "Another Farhelm ({}) manages {host}. Choose Take over in Hosts to manage it here.",
            manager::peer_text(&owner.tag)
        ),
        HostState::IdentityUnverified { recorded } => format!(
            "{host} didn't report its identity, so Farhelm can't verify the saved identity {}. Fix or update Farhelm on that host.{address_hint}",
            manager::peer_text(recorded)
        ),
        HostState::Duplicate { identity, .. } => {
            return duplicate_action(name, kind, identity, duplicate_holder.map(str::to_owned))
                .to_string();
        }
        HostState::Stopped { start_failed } => crate::environment::stopped_refusal(
            kind.environment_provider(),
            &host,
            start_failed.as_deref(),
        ),
        HostState::EnvironmentChanging {
            direction,
            starting,
            ..
        } => match direction {
            LifecycleDirection::Suspending => {
                format!("{host} is suspending. Resume it once it finishes, then try again.")
            }
            LifecycleDirection::Resuming => {
                let action = if *starting { "starting" } else { "resuming" };
                format!("{host} is {action}. Try again when it finishes.")
            }
        },
        HostState::Suspended { resume_failed, .. } => crate::environment::suspended_refusal(
            kind.environment_provider(),
            &host,
            resume_failed.as_deref(),
        ),
        HostState::Retired { reason } => {
            format!("{host} disconnected. Choose Retry in Hosts to reconnect. Details — {reason}")
        }
        HostState::Deleting { failure: None } => {
            format!(
                "Farhelm is deleting the {} for {host}.",
                crate::environment::refusal_noun(kind.environment_provider())
            )
        }
        HostState::Deleting {
            failure: Some(reason),
        } => format!(
            "Farhelm couldn't delete the {} for {host}. Choose Retry in Hosts to try deleting it again. Details — {reason}",
            crate::environment::refusal_noun(kind.environment_provider())
        ),
        // A connected host always has a client. If that invariant breaks,
        // refuse the request instead of panicking on the routing path.
        HostState::Connected { .. } => {
            format!("{host} is connected but can't accept the request. Try again.")
        }
    };
    format!("Request refused, so nothing was queued. {detail}")
}

/// The create-body fields launch kinds retired, decoded only to refuse them
/// by name (the compatibility rule R-97ZB5:
/// a retired spelling is refused with its
/// replacement named, never silently ignored).
#[derive(Clone, Deserialize, Default)]
pub(crate) struct RetiredCreateFields {
    #[serde(default)]
    invocation: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    agent_kind: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    resume_template: Option<serde::de::IgnoredAny>,
}

impl RetiredCreateFields {
    /// The refusal for the first retired field present, if any.
    fn refusal(&self) -> Option<&'static str> {
        if self.invocation.is_some() {
            Some(
                "invocation was replaced by command: send command with the command line, yolo \
                 with whether it runs without approval prompts, and optionally agent and resume",
            )
        } else if self.agent_kind.is_some() {
            Some(
                "agent_kind was replaced by command.agent, the command launch's declared agent type",
            )
        } else if self.resume_template.is_some() {
            Some(
                "resume_template was replaced by command.resume, the command launch's resume command",
            )
        } else {
            None
        }
    }
}

#[derive(Clone, Deserialize)]
pub(crate) struct CreateReq {
    /// The optional launcher preview constrains where Claude can start (R-FEC0R).
    expected_cwd: Option<String>,
    /// Returned by the lookup for this named start only. Kept out of
    /// launch history, templates and checkout request identity.
    goal_consent: Option<ResumeGoalInspection>,
    /// Set only by protected environment admission; never accepted from JSON.
    /// It survives fresh-checkout reconciliation as trusted reusable intent.
    #[serde(skip)]
    environment_target: Option<farhelm_proto::LaunchTarget>,
    /// Set only for an agent's environment launch ([`Self::for_agent_environment`]);
    /// never accepted from JSON. The create then runs exactly the launch the
    /// user approved on the agent's card, under the agent origin, rather than
    /// composing one again and recording it as the user's own choice.
    #[serde(skip)]
    agent: Option<AgentEnvironmentCreate>,
    /// The user's compiled launch at environment admission. Provisioning can take
    /// minutes, so catalog edits made while it runs must not change the command
    /// or capabilities this request starts with. Destination trust still applies at create.
    /// The registration it was compiled from rides along for the same reason.
    #[serde(skip)]
    prepared_user_launch: Option<(SessionLaunch, Option<crate::custom_agents::Registration>)>,
    /// Sent only by this create, never retained as a recent setup or launch.
    prompt: Option<String>,
    /// A selector for this start only, never part of history or templates.
    conversation: Option<String>,
    cwd: String,
    /// An agent launch: an agent type and its choices. The helm composes
    /// its start and resume commands before contacting a supervisor, so the
    /// supervisor never needs a vendor catalog. Exactly one of `launch` or
    /// `command` must be present; the helm never guesses which should win.
    launch: Option<farhelm_proto::LaunchSelection>,
    /// A command launch: the user's command, YOLO assertion, optional
    /// declared agent type and resume command, checked by the
    /// command-launch rules of `CONTRACT/session-creation.md` and otherwise sent as written.
    command: Option<farhelm_proto::CommandLaunch>,
    /// Fields retired with launch kinds (protocol 39), accepted by the
    /// decoder only so a body that still sends one (an old script, say)
    /// is refused with a message naming what
    /// replaced it rather than launching something else. See
    /// [`RetiredCreateFields::refusal`].
    #[serde(flatten)]
    retired: RetiredCreateFields,
    /// Start a YOLO launch even though its host asks before YOLO launches. The client sets
    /// it only after the user confirms the refusal it got without it
    /// (`farhelm_proto::http::YOLO_CONFIRMATION_HEADER`).
    #[serde(default)]
    confirm_yolo: bool,
    title: Option<String>,
    /// Which registered host to create on — a `HostView::id` from
    /// `GET /api/hosts` (PLAN_M6.md item 5).
    ///
    /// Optional, defaulting to the reserved LOCAL row. That is the tail of
    /// R-8X97J's own creation default ("the host of the currently open
    /// session, else the helm's own host"): the first half needs to know
    /// what the user is looking at and is therefore the client's to supply,
    /// while the fallback is a server-side fact the helm can state itself.
    /// Keeping it optional is also what leaves every hand-written caller —
    /// a curl, a script, a test — meaning the obvious thing on a
    /// single-machine setup.
    host: Option<store::HostId>,
    #[serde(default = "default_cols")]
    cols: u16,
    #[serde(default = "default_rows")]
    rows: u16,
    /// The caller's idempotency key for this create (PLAN_M3.md item 6),
    /// passed straight through to the supervisor. Optional — like `title`,
    /// an absent field decodes as `None` — so every pre-M3 caller (curl, an
    /// older UI build, the CLI's startup create) keeps working unchanged,
    /// with each request its own create.
    intent_key: Option<String>,
    /// Which CONNECTION the caller prepared this create against — a
    /// `HostView::incarnation` read from `GET /api/hosts`.
    ///
    /// Optional, and absent means no claim is made (see
    /// [`crate::precondition`], which carries the whole reasoning). Present,
    /// and the create is refused with a 409 unless the host is still on that
    /// connection when routing resolves it.
    ///
    /// "Run this on THAT machine" is a claim independent of how the launch
    /// bundle was selected, so a retargeted row must not silently send a
    /// create to a successor installation.
    expected_incarnation: Option<u64>,
    /// A fresh GitHub checkout the caller asks this create to perform.
    ///
    /// Absent decodes as `None` — serde's built-in handling for `Option` —
    /// so every pre-existing caller and older UI build sends and means
    /// exactly what it always did. When PRESENT, the helm parses the
    /// repository text first (an invalid `owner/repo` is reported as the
    /// parse error it is), resolves the checkout configuration for the
    /// claimed host in one database snapshot, and sends the resolved
    /// payload to the supervisor, whose admission allocates the checkout
    /// under directory admission. A checkout root that is not configured
    /// is refused with the exact CLI command that fixes it. The root and
    /// post-clone hook come from helm configuration. Preview exposes the
    /// target-resolved root and destination for acceptance; the effective
    /// hook text is excluded from preview and create replies.
    ///
    /// Restricted session-authenticated callers can never supply this:
    /// they reach the supervisor directly, never this body, and the
    /// supervisor's restricted dispatcher refuses the create outright.
    github_checkout: Option<farhelm_proto::GithubCheckoutRequest>,
}

/// What an agent's environment launch carries into the launcher's create:
/// the launch exactly as its card showed it, including the trust choice,
/// and the agent's wrapper facts. Carried through the wait because the
/// create runs minutes later, after the environment is built, and neither a
/// Settings change in between nor the user-create path's history bookkeeping
/// may change or claim what the user approved.
#[derive(Clone)]
pub(crate) struct AgentEnvironmentCreate {
    launch: TrustResolvedLaunch,
    agent_wrapper_supplied: bool,
    wrapper_approved: bool,
}

impl CreateReq {
    /// Attach placement captured by the helm before resource creation. Ordinary
    /// HTTP callers cannot deserialize this authority or manufacture recents.
    pub(crate) fn with_environment_target(mut self, target: farhelm_proto::LaunchTarget) -> Self {
        self.environment_target = Some(target);
        self
    }

    /// The create a new environment's first session runs when an agent asked
    /// for it (R-VZRF9, R-9BKGJ), in the shape the
    /// launcher's own environment launch sends: the new home as its folder,
    /// or a managed checkout of `repo` there, and no host, which the launch
    /// task supplies once the environment exists. These launches start fresh, as
    /// the new environment has no existing conversation to reopen by ID.
    ///
    /// `launch` is what the agent's templates and flags resolved to, or a
    /// clone source's stored launch, with workspace trust already decided.
    /// It travels in the private agent field and is what validation and the
    /// create use directly: it is never compiled again from its selection
    /// (which could refuse a clone's historical choices) and its trust is
    /// never decided again. The public selection or command fields carry the
    /// same launch's shape for the code that reads the request. A launch from
    /// before launch kinds has neither and is refused, as Clone and Replace
    /// refuse it.
    pub(crate) fn for_agent_environment(
        launch: TrustResolvedLaunch,
        agent_wrapper_supplied: bool,
        prompt: Option<String>,
        title: Option<String>,
        repo: Option<String>,
    ) -> anyhow::Result<CreateReq> {
        refuse_claude_environment(launch.as_launch())?;
        let (selection, command) = match launch.as_launch() {
            farhelm_proto::SessionLaunch::Agent { selection, .. } => {
                (Some(selection.clone()), None)
            }
            farhelm_proto::SessionLaunch::Command(command) => (None, Some(command.clone())),
            farhelm_proto::SessionLaunch::Legacy { .. } => {
                return Err(invalid_request(
                    "this launch predates launch kinds, so it cannot start in a new sandbox or \
                     container; use farhelm agent create --recipe with launch flags instead"
                        .into(),
                ));
            }
        };
        Ok(CreateReq {
            expected_cwd: None,
            goal_consent: None,
            environment_target: None,
            agent: Some(AgentEnvironmentCreate {
                launch,
                // The environment card always needs the user's own Allow and
                // shows the whole launch, so an agent-supplied wrapper on it
                // has had the direct answer the wrapper rule asks for.
                agent_wrapper_supplied,
                wrapper_approved: agent_wrapper_supplied,
            }),
            prepared_user_launch: None,
            prompt,
            conversation: None,
            cwd: "~".into(),
            launch: selection,
            command,
            retired: RetiredCreateFields::default(),
            confirm_yolo: false,
            title: title.clone(),
            host: None,
            cols: default_cols(),
            rows: default_rows(),
            intent_key: None,
            expected_incarnation: None,
            github_checkout: repo.map(|repo| farhelm_proto::GithubCheckoutRequest {
                repo,
                title,
                preview: None,
            }),
        })
    }

    /// The origin this create speaks with: the agent's, for an agent's
    /// environment launch, so it records no GUI selection; otherwise the user's.
    fn origin(&self) -> CreateOrigin {
        match &self.agent {
            Some(agent) => CreateOrigin::Agent {
                agent_wrapper_supplied: agent.agent_wrapper_supplied,
                wrapper_approved: agent.wrapper_approved,
            },
            None => CreateOrigin::User,
        }
    }

    /// Refuse an invalid recipe launch before any sandbox can start billing,
    /// and carry the checked launch into provisioning.
    /// Placement belongs to the recipe route, and Folder means the new home;
    /// accepting an installed host or stale folder here would disguise reuse.
    /// A title must fit before a disposable host exists. For a managed
    /// checkout, the new host still resolves the path and any collisions.
    pub(crate) async fn prepare_sandbox_launch(
        &mut self,
        store: &store::HelmStore,
    ) -> anyhow::Result<Option<farhelm_proto::NamedConversationStart>> {
        if self
            .launch
            .as_ref()
            .is_some_and(|selection| selection.container.is_some())
        {
            return Err(invalid_request(
                "An environment launch cannot use the retired containerized-session choice".into(),
            ));
        }
        if self.host.is_some() || self.expected_incarnation.is_some() {
            return Err(invalid_request(
                "a recipe launch cannot also select an installed host".into(),
            ));
        }
        if let Some(title) = &self.title {
            farhelm_proto::text::check_session_title_printable(title)
                .map_err(|reason| invalid_request(reason.into()))?;
            if title.len() > farhelm_proto::text::MAX_SESSION_TITLE_BYTES {
                return Err(invalid_request(
                    "session title exceeds the 65536-byte limit".into(),
                ));
            }
        }
        let checkout_repo = if let Some(checkout) = &self.github_checkout {
            let repo = farhelm_proto::parse_github_repo(&checkout.repo)
                .map_err(|error| invalid_request(format!("invalid GitHub repository: {error}")))?;
            if checkout.preview.is_some() {
                return Err(invalid_request(
                    "a new sandbox cannot use an existing host's checkout preview".into(),
                ));
            }
            if self.conversation.is_some() {
                return Err(invalid_request(
                    "named conversations cannot start in a new managed checkout; choose an existing folder".into(),
                ));
            }
            if let (Some(outer), Some(inner)) = (&self.title, &checkout.title)
                && outer != inner
            {
                return Err(invalid_request(
                    "managed checkout and session titles must agree".into(),
                ));
            }
            let title = self.title.as_deref().or(checkout.title.as_deref());
            if self.title.is_none()
                && let Some(title) = title
            {
                farhelm_proto::github_checkout::check_checkout_preview_title(title)
                    .map_err(|reason| invalid_request(reason.into()))?;
            }
            farhelm_proto::github_checkout::checkout_basename(&repo, title, &|_| false)
                .map_err(|error| invalid_request(error.to_string()))?;
            Some(repo)
        } else {
            if !self.cwd.is_empty() && self.cwd != "~" {
                return Err(invalid_request(
                    "a new sandbox's Folder must be its home directory".into(),
                ));
            }
            None
        };
        // The public selectors still describe the recipe launch for history.
        // Compile their copy so a catalog edit cannot swap the executable
        // after admission. Agent launches already carry their approved command.
        let (launch, registration) = match &self.agent {
            Some(agent) => (agent.launch.as_launch().clone(), None),
            None => create_mode(store, &mut self.clone()).await?,
        };
        refuse_claude_environment(&launch)?;
        // A new host has never captured a conversation. Refuse before
        // provisioning, even if a caller copied another host's answer.
        if self.goal_consent.is_some()
            || (self.conversation.is_some() && launch.agent_kind().requires_goal_inspection())
        {
            return Err(invalid_request(
                "To resume this conversation, choose the host where Farhelm saved it.".into(),
            ));
        }
        launch
            .validate_initial_prompt(self.prompt.as_deref(), self.conversation.is_some())
            .map_err(invalid_request)?;
        let named_start = self
            .conversation
            .as_ref()
            .map(|id| launches::named_start(&launch, id.clone()).map_err(invalid_request))
            .transpose()?;
        self.check_environment_create_budget(&launch, named_start.as_ref(), checkout_repo)?;
        if self.agent.is_none() {
            self.prepared_user_launch = Some((launch, registration));
        }
        Ok(named_start)
    }

    /// Check the exact command prepared for the new environment. Before
    /// registration there is no host row to consult, only the recipe.
    pub(crate) fn check_environment_endpoint(&self, configured: bool) -> anyhow::Result<()> {
        let launch = self
            .agent
            .as_ref()
            .map(|agent| agent.launch.as_launch())
            .or_else(|| self.prepared_user_launch.as_ref().map(|(launch, _)| launch))
            .ok_or_else(|| invalid_request("missing prepared environment launch".into()))?;
        launch
            .agent_kind()
            .validate_codex_endpoint(configured)
            .map_err(invalid_request)
    }

    /// Refuse an environment launch whose first create would exceed the 64 KiB
    /// combined create bound (R-34SJ0), before anything is registered, billed
    /// or put on an approval card.
    ///
    /// The new host's supervisor enforces the same bound, but only once the
    /// environment exists, so without this check an oversized launch costs a
    /// sandbox or container that is then torn down. The two count through one
    /// helper ([`farhelm_proto::CreateFields`]), and the count here is a lower
    /// bound on the supervisor's (R-D11RG).
    ///
    /// Without a managed checkout the create's folder is the new home (`~`),
    /// which is exact. With one, the folder and the resolved checkout
    /// fields depend on the new machine, which does not exist yet, so the
    /// checkout counts with every host-resolved path empty and the request
    /// identity as it stands now (see [`checkout_bytes_lower_bound`] for why
    /// the real create is never smaller). The title is the one the create
    /// sends, or a prefix of it when the naming policy appends a number.
    ///
    /// `checkout_repo` is the managed checkout's repository, already parsed
    /// by the caller; `None` exactly when there is no managed checkout.
    fn check_environment_create_budget(
        &self,
        launch: &farhelm_proto::SessionLaunch,
        named_start: Option<&farhelm_proto::NamedConversationStart>,
        checkout_repo: Option<farhelm_proto::GithubRepo>,
    ) -> anyhow::Result<()> {
        let (cwd, checkout_bytes) = match checkout_repo {
            Some(repo) => ("", checkout_bytes_lower_bound(self, repo)?),
            None => ("~", 0),
        };
        let title = self.title.as_deref().or(self
            .github_checkout
            .as_ref()
            .and_then(|checkout| checkout.title.as_deref()));
        farhelm_proto::CreateFields {
            cwd,
            launch,
            named_start,
            prompt: self.prompt.as_deref(),
            checkout_bytes,
            title,
        }
        .check()
        .map_err(invalid_request)
    }
}

/// The fewest bytes the resolved managed checkout of an environment launch's
/// first create can serialize to, for [`CreateReq::check_environment_create_budget`].
///
/// The real value is built only after the new host exists
/// ([`github_checkout_resolution`]): its root, preview paths, configuration
/// revision and post-clone command come from that host and the helm's
/// settings. Here every one of them is at its smallest (empty, zero, none),
/// and the request identity is computed with the folder cleared, because the
/// launch replaces the folder with the new host's checkout path before it
/// creates (whatever a caller sent there is not what the supervisor sees).
///
/// The identity the real create carries is not larger field by field: its
/// target host and connection numbers replace `null` and can be a few bytes
/// shorter. It is larger in total, because it also carries the accepted
/// preview (host, installation identity, paths) where this one has `null`,
/// which outweighs those few bytes many times over.
fn checkout_bytes_lower_bound(
    req: &CreateReq,
    repo: farhelm_proto::GithubRepo,
) -> anyhow::Result<usize> {
    let mut identity_source = req.clone();
    identity_source.cwd.clear();
    let resolved = farhelm_proto::ResolvedGithubCheckout {
        client_identity: fresh_create_request_identity(&identity_source),
        agent_wrapper_supplied: false,
        wrapper_approved: false,
        repo,
        root: String::new(),
        post_clone: None,
        claude_trust: false,
        keep_spare: false,
        preview: farhelm_proto::CheckoutPreviewBinding {
            canonical_root: String::new(),
            basename: String::new(),
            cwd: String::new(),
            config_revision: 0,
        },
    };
    Ok(serde_json::to_vec(&resolved)?.len())
}

/// Freeze client-controlled launch fields before mode compilation consumes
/// selectors or normalizes titles. Dimensions and the lookup key do not shape
/// the durable create.
///
/// Version 2 since launch kinds (protocol 39), whose body carries `command`
/// where version 1 carried `invocation`, `agent_kind` and
/// `resume_template`. A fresh-checkout retry crossing that upgrade presents
/// a version 2 identity against its version 1 reservation and is refused as
/// a different request, never launched twice (R-Z29RZ).
fn fresh_create_request_identity(req: &CreateReq) -> String {
    let ordinary = serde_json::to_string(&(
        "github_create_request_v2",
        &req.cwd,
        &req.launch,
        &req.command,
        &req.title,
        &req.host,
        &req.expected_incarnation,
        &req.github_checkout,
    ))
    .expect("create request identity contains only serializable fields");
    match &req.prompt {
        None => ordinary,
        Some(prompt) => {
            serde_json::to_string(&("prompt_github_create_request_v1", ordinary, prompt))
                .expect("prompt request identity serializes")
        }
    }
}

/// Verify the original preview's installation before any intent lookup.
/// An incarnation alone cannot establish this across helm restarts, and using
/// today's identity as the request's expected identity would silently retarget
/// a request prepared for another installation.
fn accepted_checkout_preview<'a>(
    checkout: &'a farhelm_proto::GithubCheckoutRequest,
    claim: &manager::SessionClaim,
) -> anyhow::Result<&'a farhelm_proto::AcceptedGithubPreview> {
    let preview = checkout.preview.as_ref().ok_or_else(|| {
        SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "managed checkout requires an accepted preview; request a preview before launching"
                .into(),
        )
    })?;
    if preview.host != claim.host.to_string()
        || preview.installation_identity.is_empty()
        || claim.identity.as_deref() != Some(preview.installation_identity.as_str())
    {
        return Err(SupervisorError::helm(
            ErrorKind::Conflict,
            "the accepted checkout preview belongs to a different host installation".into(),
        )
        .into());
    }
    Ok(preview)
}

/// The helm's fresh-checkout resolution for a create body carrying
/// `github_checkout`: `None` when the field is absent and the create
/// proceeds unchanged; `Some(Ok(resolved))` when everything resolved; and
/// `Some(Err(error))` for a refusal before a new create frame or history write.
/// A keyed request may already have performed lookup-only reconciliation;
/// only an unknown result reaches this current-settings resolution.
///
/// The failure order answers different questions: a repository string that
/// does not parse is the CALLER's mistake and is reported as the parse
/// error (naming the failure class against what the user actually typed,
/// per the request type's own contract); a checkout root that is not
/// configured is the OPERATOR's gap and is reported with the exact CLI
/// command that fixes it. The resolution itself is one database snapshot —
/// root and revision together — so the binding the create presents to the
/// supervisor is internally consistent. The helm refuses a stale revision;
/// the supervisor independently verifies the recorded root and exact path.
///
/// Restricted session-authenticated callers can never supply this field:
/// they reach the supervisor directly, never this body, and the
/// supervisor's restricted dispatcher refuses the create outright. The
/// root and post-clone hook come from helm configuration. The accepted
/// preview carries the target-resolved paths without the effective hook.
/// Settings reads only the all-hosts command through a separate route.
fn github_checkout_resolution(
    req: &CreateReq,
    client_identity: String,
    config: &crate::checkout_config::ResolvedCheckoutConfig,
) -> Option<anyhow::Result<Option<farhelm_proto::ResolvedGithubCheckout>>> {
    let checkout = req.github_checkout.as_ref()?;
    if let Err(error) = farhelm_proto::parse_github_repo(&checkout.repo) {
        return Some(Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            format!(
                "invalid GitHub repository {:?}: {error}",
                truncate_repo_text(&checkout.repo)
            ),
        ))));
    }
    // Client compositions use this same snapshot for agent trust. An agent
    // launch instead retains the choice already shown on its approval card.
    let Some(root) = config.root.clone() else {
        return Some(Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "no checkout folder is configured; set one in this host's settings or a default in Settings → Checkouts".to_string(),
        ))));
    };
    let repo = farhelm_proto::parse_github_repo(&checkout.repo)
        .expect("the parse above already accepted this identifier");
    let Some(preview) = &checkout.preview else {
        return Some(Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "managed checkout requires an accepted preview; request a preview before launching"
                .into(),
        ))));
    };
    if preview.binding.config_revision != config.config_revision {
        return Some(Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            "checkout settings changed since the accepted preview; request a new preview".into(),
        ))));
    }
    // REST callers may retain the displayed preview path in their request,
    // but it is not a second destination. Reject contradictory folder state
    // before converting this request to the supervisor's fresh-only shape.
    if !req.cwd.is_empty() && req.cwd != preview.binding.cwd {
        return Some(Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "managed checkout cwd must be empty or match the accepted preview".into(),
        ))));
    }
    Some(Ok(Some(farhelm_proto::ResolvedGithubCheckout {
        client_identity,
        agent_wrapper_supplied: false,
        wrapper_approved: false,
        repo,
        root,
        post_clone: config.post_clone.clone(),
        claude_trust: false,
        keep_spare: config.keep_spare,
        preview: preview.binding.clone(),
    })))
}

/// The repository text as typed is user input that an error message will
/// quote; bound it the way other echoed free text on this surface is
/// bounded rather than quoting an arbitrarily long string verbatim.
fn truncate_repo_text(repo: &str) -> &str {
    match repo.char_indices().nth(120) {
        Some((idx, _)) => &repo[..idx],
        None => repo,
    }
}

// Dimensions for a caller that has no terminal yet — the CLI, a script,
// a UI dialog that has not laid out a terminal. 80x24 is a guess and it
// does not have to be a good one: the first attach resizes the terminal to
// the real client size, so these only decide how the agent's first few
// lines wrap before anyone is looking.
pub(crate) fn default_cols() -> u16 {
    80
}
pub(crate) fn default_rows() -> u16 {
    24
}

/// The helm's refusal of a launch to a host it has no entry for: a
/// not-found error saying "no such host". One constructor so every launch
/// path that meets an unknown host (routing here, and the YOLO guard's
/// missing-row case in `yolo_guard`) shows the desktop app, the command line and
/// agents the same text.
pub(crate) fn no_such_host(host: store::HostId) -> anyhow::Error {
    anyhow::Error::new(SupervisorError::helm(
        ErrorKind::NotFound,
        format!("no such host: {host}"),
    ))
}

/// The live connection for one NAMED host, plus the claim that pins WHICH
/// connection it was — or a refusal naming the state that host is in.
///
/// The host-scoped twin of [`route_session`], which answers the same
/// question for a host it first has to derive from a session id. Both exist
/// so that the state and the client are read TOGETHER, from one borrow of
/// the actor's published status ([`manager::ConnectionManager::status`]):
/// two separate reads can straddle a transition and hand back a fresh
/// `Connected` beside a `None` client, or a live-looking client beside a
/// dead state, which is exactly how an operation gets routed onto a corpse.
///
/// An UNREGISTERED host is a 404 and a registered-but-not-connected host is
/// a conflict, because they are different things to the caller: the first
/// is a name that was never valid, the second may need action in Hosts.
///
/// Naming a host outright skips the session owner search. Only a duplicate
/// refusal needs a local store read, to name the current holder.
///
/// Visible to the crate because REST and agent creates both route through
/// it.
pub(crate) async fn host_client(
    state: &AppState,
    host: store::HostId,
) -> anyhow::Result<(manager::SessionClaim, Arc<SupervisorClient>)> {
    let status = state
        .manager
        .status(host)
        .ok_or_else(|| no_such_host(host))?;
    connected_session(&state.store, host, status).await
}

/// A create and its notice must agree on the host even when no routing
/// claim comes back. The only default is the reserved local row (R-FMHRZ).
fn create_host(state: &AppState, host: Option<store::HostId>) -> anyhow::Result<store::HostId> {
    host.or_else(|| {
        state
            .manager
            .snapshots()
            .iter()
            .find(|snapshot| snapshot.kind.is_reserved_local())
            .map(|snapshot| snapshot.id)
    })
    .context("this helm has no local host row, so a create naming no host has no default target")
}

/// The connection to create on: the body's `host`, or the reserved local
/// row when the body named none (see [`CreateReq::host`]).
///
/// A create against a host in ANY non-connected state is a PRECONDITION
/// FAILURE, exactly as R-WN0VK demands — a visible error
/// naming the host's state, and no session anywhere. That refusal is
/// [`host_client`]'s, shared with the lifecycle routes on purpose:
/// "unreachable host" is listed in R-WN0VK beside "nonexistent directory"
/// as one of the preconditions that fail a create, and every other
/// non-connected state is the same failure with a different cause.
///
/// The default is resolved by KIND rather than by a remembered id: the
/// reserved local row is the one host every helm has, and a body that names
/// no host means "here" — see [`CreateReq::host`].
async fn create_target(
    state: &AppState,
    host: Option<store::HostId>,
) -> anyhow::Result<(manager::SessionClaim, Arc<SupervisorClient>)> {
    let host = create_host(state, host)?;
    // A disposable host is not a destination for unrelated ordinary creates.
    // Its initial recipe launch and Replace use their captured host internally.
    if state
        .manager
        .status(host)
        .is_some_and(|status| status.is_session_owned)
    {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "Choose the recipe to create a new sandbox; this sandbox belongs to its existing session"
                .to_string(),
        )));
    }
    host_client(state, host).await
}

/// Record what a host just told us about one session, where the serving
/// path will find it.
///
/// Called by every mutation whose reply carries a fresh `SessionInfo`, and
/// each has its own reason:
///
/// - **Create.** Without this a create is followed by a window — up to one
///   refresh interval — in which every operation on the session it just
///   returned 404s, because routing resolves owners from what the helm has
///   recorded and the helm has recorded nothing yet. Not a theoretical gap:
///   the create dialog's own flow is "create, then open the terminal",
///   which lands in exactly that window.
/// - **Restart and rename.** The list is served from what the helm has
///   recorded, so a mutation whose result was not recorded leaves the row
///   showing the PREVIOUS state for a poll interval. A user who restarts an
///   exited session and watches the list keep saying `exited` has been shown
///   their own successful action as a failure (observed in the old browser
///   suite). Recording the reply the host just sent costs nothing and closes
///   it.
///
/// Goes through the MANAGER rather than straight to the store, and that is
/// not indirection for its own sake. The manager is what knows the two
/// things this write depends on: which storage a host uses (a host with no
/// identity caches nothing and serves from memory, and its created sessions
/// have to land there or they are invisible too), and whether the
/// connection the create used is still the current one. It is also what
/// serializes this write against the host's own refresh, so a drain that
/// predates the create cannot commit its wholesale replacement afterwards
/// and erase it.
///
/// BEST EFFORT for a stale claim, and deliberately not fatal: the session
/// exists and the caller must be told about it, since reporting a create
/// that actually succeeded as a failure is the one outcome the
/// creation contract rules out (R-TD4PH). Every such failure is self-healing within
/// one refresh — the host has the session and will report it.
///
/// References remain bound to the captured entry even if seeding fails.
/// Another entry reporting the same suffix is independent of this operation.
pub(crate) async fn record_session(
    state: &AppState,
    claim: &manager::SessionClaim,
    session: &farhelm_proto::SessionInfo,
) {
    record_sample(state, claim, session, manager::Sample::Create).await;
}

/// Save the title or new run even when a concurrent listing calls the
/// reply's permission evidence into question. Creates have no prior run.
async fn record_sample(
    state: &AppState,
    claim: &manager::SessionClaim,
    session: &farhelm_proto::SessionInfo,
    before: manager::Sample,
) {
    let checked = store::CachedRow::new(claim.host, session.clone());
    let result = match checked {
        Ok(checked) if matches!(before, manager::Sample::Create) => {
            state.manager.remember_session(claim, &checked).await
        }
        Ok(checked) => state.manager.remember_sample(claim, &checked, before).await,
        Err(problem) => Err(anyhow::anyhow!(
            "{problem}; this helm cannot record or address its session references"
        )),
    };
    let Err(error) = result else {
        return;
    };
    // The id is the PEER's text — escaped and bounded before it reaches a
    // log line, like every other peer-supplied value this process writes.
    let session_id = manager::peer_text(&session.id);
    warn!(
        host = claim.host,
        session_id = session_id.as_str(),
        error = %error,
        "could not record the session for routing; it will be picked up at the next refresh"
    );
}

/// [`record_session`] for a mutation whose reply carries no `SessionInfo`: a
/// Stop, or a tab opened or closed.
///
/// `edit` changes only what the reply proves about the recorded row
/// (R-86HKJ). Without this the list kept a stopped session running, or a
/// closed tab in its strip, after the action had answered, and a second press
/// on that tab was then refused.
///
/// Best effort like its sibling, and for the same reason: the mutation
/// succeeded, so a write that fails is logged and the host's next listing
/// catches up (R-TD4PH).
async fn record_change(
    state: &AppState,
    claim: &manager::SessionClaim,
    session_id: &str,
    edit: impl FnOnce(&mut farhelm_proto::SessionInfo),
) {
    if let Err(error) = state.manager.edit_session(claim, session_id, edit).await {
        let session_id = manager::peer_text(session_id);
        warn!(
            host = claim.host,
            session_id = session_id.as_str(),
            error = %error,
            "could not record a change to the session; it will be picked up at the next refresh"
        );
    }
}

/// Forget a deleted session everywhere the serving path looks for it.
///
/// The delete's half of [`record_session`]'s principle, and the quadrant
/// that was missing: a reply with no `SessionInfo` still carries the fact
/// that a session is gone, and the merged list is served from what the helm
/// has recorded. Leaving the row behind means the list shows a deleted
/// session until the owning host's next refresh — and a client that deletes
/// and immediately re-creates then sees BOTH, which is indistinguishable
/// from a duplicate. That is precisely how the old browser suite found it, in
/// its own shared-session reset.
///
/// Best effort on the same terms as a seed: the delete SUCCEEDED and the
/// caller must be told so. Everything here is self-healing within one
/// refresh.
async fn forget_session(state: &AppState, claim: &manager::SessionClaim, session_id: &str) {
    if let Err(error) = state.manager.forget_session(claim, session_id).await {
        warn!(
            host = claim.host,
            session_id = manager::peer_text(session_id).as_str(),
            error = %error,
            "could not forget the deleted session; it will disappear at the next refresh"
        );
    }
}

/// `POST /api/sessions` — the creation API, the one true path. The UI's
/// create dialog and any script land on the same supervisor call this
/// reaches; there is no side door, and as of PLAN_M6.md item 5 there is no
/// argv path either.
///
/// The body's `host` selects which registered host to create on, defaulting
/// to the local row; a host that is not connected fails the create as a
/// precondition (see [`create_target`]).
///
/// A body carrying `intent_key` gets server-enforced idempotency
/// (PLAN_M3.md item 6): a retry of the same request under the same key
/// yields the same session rather than a second one, and a key reused for
/// a DIFFERENT request comes back 409 through `http_error`. A body carrying
/// `agent_kind` and/or `resume_template` (PLAN_M3.md item 7) reaches the
/// supervisor's create validation unchanged, including its refusal of an
/// integrated kind paired with a placeholder-free template — that refusal
/// surfaces as `ErrorKind::InvalidRequest` and comes back 400 through the
/// same `http_error` mapping every other create precondition failure uses.
///
/// The reply is the created `SessionInfo`, unchanged. It carries no host
/// fields (contrast the list's rows): the caller already knows which host
/// it asked for, and inventing a second place where a session's host is
/// reported would be a second thing to keep true.
///
/// The new session is recorded in its host's cache before this answers
/// ([`record_session`]), so it is routable — stop, rename, terminal — and
/// listed the moment the caller has its id, rather than after the owning
/// host's next refresh. That recording is best effort (see its docs for
/// what declines it and which of those cases heal on the host's next
/// refresh); a declined recording still reports the create as a success.
///
/// ## Naming the install this create was written for
///
/// An optional `expected_incarnation` says which connection the caller
/// prepared this body against, and the create is refused (409, with
/// `crate::precondition`'s marker) unless the host is still on it. Absent
/// means no claim, which is every pre-existing caller.
///
/// The guard protects the chosen TARGET: a retarget or adoption after the
/// caller built this body would otherwise launch the right bundle on the wrong
/// installation. See [`crate::precondition`].
///
/// ## The reply is bounded, the create is not
///
/// The wait for the host runs under [`HOST_REPLY_BOUND`], as Rename, Delete,
/// Stop, Restart and Replace do, so the GUI's ordered channel never holds a
/// later click behind a host that does not answer (R-FECK4). Past the bound
/// the session list shows a successful launch. The bell reports a failure
/// or lost answer (R-RY0KN). A fresh GitHub checkout's clone runs in the new
/// session's terminal after the create, so it is not part of this wait.
pub(crate) async fn create_session(
    State(state): State<Arc<AppState>>,
    axum::Json(req): axum::Json<CreateReq>,
) -> impl IntoResponse {
    // Leave req.host as submitted. The distinction between a missing host
    // and an explicit one is part of fresh_create_request_identity.
    let host = match create_host(&state, req.host) {
        Ok(host) => host,
        Err(error) => return http_error(error),
    };
    await_session_action(Arc::clone(&state), LateAction::Create, false, async move {
        let title = create_notice_title(&req);
        match create_session_request(&state, req, None)
            .await
            .and_then(session_reply)
        {
            Ok(response) => (response, None, None),
            Err(error) => {
                // This advice belongs to ordinary creates. A new environment's
                // launch reports what happened to its environment (R-0NTQR).
                let error = if crate::find_cause::<CreateUnanswered>(&error).is_some() {
                    advise_unanswered(
                        error,
                        "The session may still start. Check the session list before launching again"
                            .into(),
                    )
                } else {
                    error
                };
                // No bare ID exists yet. The store gives each attempt its own key.
                action_failure(
                    store::SessionKey::new(host, ""),
                    None,
                    title,
                    LateAction::Create,
                    error,
                )
            }
        }
    })
    .await
}

/// Name the intended launch even when the host never returns a session
/// (R-RY0KN). A checkout's folder can be generated, so prefer its repository.
fn create_notice_title(req: &CreateReq) -> String {
    let checkout = req.github_checkout.as_ref();
    let cwd = req.cwd.trim_end_matches('/');
    let folder = if cwd.is_empty() && req.cwd.starts_with('/') {
        "/"
    } else {
        cwd.rsplit('/').next().unwrap_or_default()
    };
    [
        req.title.as_deref(),
        checkout.and_then(|c| c.title.as_deref()),
        checkout.map(|c| c.repo.as_str()),
        Some(folder),
    ]
    .into_iter()
    .flatten()
    .find(|name| !name.is_empty())
    .unwrap_or("New session")
    .to_owned()
}

/// Create the first session on the resource this launch just registered.
/// Normal creation refuses disposable destinations. This narrow entry point
/// uses the already captured new host and shares all ordinary launch validation,
/// workspace trust, checkout admission and cache publication.
pub(crate) async fn create_in_session_sandbox(
    state: &AppState,
    host: store::HostId,
    mut req: CreateReq,
    name_kind: Option<farhelm_proto::launcher::TemplateNameKind>,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    anyhow::ensure!(
        crate::hosts::registry_row(state, host)
            .await?
            .is_session_owned(),
        "the launch host is not a session-owned sandbox"
    );
    req.host = Some(host);
    if let Some(checkout) = &mut req.github_checkout {
        let (claim, client) = host_client(state, host).await?;
        let mut title = req.title.clone().or_else(|| checkout.title.clone());
        // The machine did not exist at confirmation time. Resolve the accepted
        // repository and naming policy on this new installation, then retain
        // the same exact-preview admission used by an ordinary managed launch.
        let preview = preview_named_github_checkout(
            state,
            &claim,
            &client,
            &checkout.repo,
            &mut title,
            name_kind,
        )
        .await?;
        req.cwd = preview.binding.cwd.clone();
        req.expected_incarnation = Some(preview.incarnation);
        req.title = title.clone();
        checkout.title = title;
        checkout.preview = Some(preview);
    } else {
        req.cwd = "~".to_string();
        req.expected_incarnation = None;
    }
    let (claim, session) = create_session_request(state, req, Some(host)).await?;
    qualify_session_info(&claim.entry_uuid, session)
}

/// Resolve and create one user launch, retaining its captured host for the reply.
/// The optional owned target is supplied only by initial sandbox provisioning;
/// it does not turn a public host selector into permission to reuse that host.
/// The router owns this through cache/history publication: disconnecting the
/// client loses only its reply, never the accepted session's bookkeeping.
async fn create_session_request(
    state: &AppState,
    mut req: CreateReq,
    owned_target: Option<store::HostId>,
) -> anyhow::Result<(manager::SessionClaim, farhelm_proto::SessionInfo)> {
    // FIRST, before mode resolution or target routing: a fresh-checkout
    // request's repository-text parse error must win over any
    // selector-shape error a body might also carry (the user should hear
    // about the repo they typed, not an unrelated field). The parse is
    // sync; the config resolution needs the claim, so it re-runs below
    // after routing — a fresh create resolves against the host it will
    // actually land on.
    if let Some(checkout) = req.github_checkout.as_ref()
        && let Err(error) = farhelm_proto::parse_github_repo(&checkout.repo)
    {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            format!(
                "invalid GitHub repository {:?}: {error}",
                truncate_repo_text(&checkout.repo)
            ),
        )));
    }
    if req
        .launch
        .as_ref()
        .is_some_and(|selection| selection.container.is_some())
    {
        return Err(invalid_request(
            farhelm_proto::RETIRED_CONTAINER_REASON.into(),
        ));
    }
    // Mode compilation consumes selector fields. Retain the original request
    // first so later reconciliation does not depend on mutable catalogs.
    let client_identity = fresh_create_request_identity(&req);
    // An agent's environment launch arrives composed and approved; compiling
    // its selection again could refuse a clone's historical choices.
    let ordinary_mode = if req.github_checkout.is_none() && req.agent.is_none() {
        Some(create_mode(&state.store, &mut req).await?)
    } else {
        None
    };
    let (claim, client) = match owned_target {
        Some(host) => host_client(state, host).await?,
        None => create_target(state, req.host).await?,
    };
    // Include checkout reconciliation and launch preparation. The agent
    // relay and Replace enter the create paths separately below.
    let _mutation = state.manager.activity().mutation(claim.host);
    let origin = req.origin();
    let approved = req.agent.take().map(|agent| agent.launch);
    if req.github_checkout.is_some() {
        let intent_key = req.intent_key.clone();
        let session = create_fresh_session_resolved(
            state,
            &claim,
            &client,
            req,
            FreshCreateContext {
                intent_key,
                client_identity,
                origin,
                approved,
            },
        )
        .await?;
        return Ok((claim, session));
    }
    // Checked HERE, and once, because routing and claim-taking are one read
    // for a create: `create_target` resolves the host, takes the connection,
    // and mints the claim from the same borrow of the actor's status, so there
    // is no interval between "which install" and "which connection" for
    // anything to land in. Cache seeding and history recording revalidate
    // that claim under the host's write lock. Each write skips a claim
    // that is stale when it checks.
    crate::precondition::incarnation_holds(&claim, req.expected_incarnation)?;
    // An agent's approved launch keeps the trust its card showed; a user's
    // create decides trust now, for the folder it lands in.
    let (mode, custom_registration) = match approved {
        Some(approved) => (approved, None),
        None => {
            let (mode, registration) = ordinary_mode
                .expect("fresh and agent requests returned or took their own launch above");
            let mode = normalize_launch_workspace_trust(
                state,
                mode,
                TrustDestination::for_host(claim.is_session_owned),
            )
            .await?;
            (mode, registration)
        }
    };
    let named_start = req
        .conversation
        .take()
        .map(|value| launches::named_start(mode.as_launch(), value))
        .transpose()
        .map_err(invalid_request)?;
    let environment_target = req.environment_target.clone();
    let session = do_create_session_with_environment(
        state,
        &claim,
        &client,
        CreateSpec {
            expected_cwd: req.expected_cwd,
            goal_consent: req.goal_consent,
            bulk_replace: None,
            agent_replace: None,
            prompt: req.prompt,
            named_start,
            cwd: req.cwd,
            mode,
            title: req.title,
            cols: req.cols,
            rows: req.rows,
            intent_key: req.intent_key,
            origin,
            // A REST create takes whatever session the target answers with,
            // replays included: the client asked for a session on that host
            // and the reply names one. Only the relay's clone and Replace
            // have a result they must refuse.
            accept_result: None,
            github_checkout: None,
            confirm_yolo: req.confirm_yolo,
            settings_from_source: false,
            custom_registration,
            spawned: false,
            request_fingerprint: None,
        },
        environment_target,
    )
    .await?;
    Ok((claim, session))
}

/// One create, with its host and its mode already resolved — everything
/// [`create_session`] does after routing, and nothing it does before.
///
/// Shared VERBATIM with the agent relay's `Create`/`Clone` verbs
/// (`agent_requests::HelmAgentRequests::handle`), which is the whole reason
/// it exists as a function. Both callers need the same three things to
/// happen in the same order — the supervisor call, then the cache seed and
/// the launch-history write — and a create is exactly
/// the operation where a second implementation would be most expensive to
/// get subtly wrong: an agent-initiated create that skipped
/// [`record_session`] would leave a real session running that the UI could
/// not route to for a refresh interval. The deliberate difference is that
/// an agent's structured create does not speak for the user, so it records
/// no explicit selection (see [`CreateOrigin`]).
///
/// What is deliberately NOT here is routing. Naming the target host is where
/// the two callers genuinely differ — the REST edge takes a registry id from
/// a client that read `GET /api/hosts`, the agent takes a display NAME — and
/// folding that in would mean one function with two mutually exclusive
/// halves. The `claim` a caller passes must come from the SAME
/// [`host_client`] read that produced `client`, which is what lets the cache
/// seed below revalidate against the connection the create was actually sent
/// on.
///
/// The launch arrives with its workspace policy already chosen. Guards borrow
/// that fixed value; only the final client call consumes it. This does not
/// replace any prompt validation, approval check or connection observation.
///
/// ## Two phases, and why the seam is where it is
///
/// The supervisor call comes first, then [`CreateSpec::accept_result`]'s
/// veto, and only then the bookkeeping. A caller that rejects the session
/// the target answered with is saying the create it asked for did not
/// happen — so the row must not be seeded into the cache or recorded in the
/// launch history on the way out. That is not hypothetical tidiness: the
/// clone verb's veto fires on a legitimate idempotency REPLAY, where the
/// target answers with a session that already existed, and letting the
/// bookkeeping run first would leave durable effects of a create the caller
/// is simultaneously being told did not occur.
///
/// A hook rather than a split into two public halves because the ORDER is
/// the contract this function exists to enforce; a caller holding two
/// functions is a caller that can call one of them.
pub(crate) async fn do_create_session(
    state: &AppState,
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    spec: CreateSpec,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    let _mutation = state.manager.activity().mutation(claim.host);
    do_create_session_with_environment(state, claim, client, spec, None).await
}

/// The launch Create or Replace will send, with workspace trust already
/// chosen. Recompiling here could change the launch on an approval card
/// or discard a plain Replace's saved choice (R-JRBR8, R-6CE4M).
struct LaunchForDispatch<'a> {
    mode: &'a TrustResolvedLaunch,
    prompt: Option<&'a str>,
    named_start: Option<&'a farhelm_proto::NamedConversationStart>,
    goal_consent: Option<ResumeGoalInspection>,
    /// None only for a fresh checkout, whose binding supplies the folder.
    cwd: Option<&'a str>,
    /// The folder the app showed, if known. An agent's approved path
    /// already occupies `cwd`.
    expected_cwd: Option<&'a str>,
    origin: CreateOrigin,
    /// An agent's refusal must give advice specific to Replace (R-KWDGS).
    agent_replace: bool,
    confirm_yolo: bool,
    settings_from_source: bool,
    custom_registration: Option<crate::custom_agents::Registration>,
}

/// Dispatch uses the checked folder and consent on the same connection.
/// The selection and registration are for bookkeeping only after success.
struct CheckedLaunch {
    /// Only an agent's Replace or an interactive Claude (Farhelm) launch
    /// needs a separate canonical path. Other creates use the original
    /// spelling, which for an agent can itself be an approved path.
    approved_cwd: Option<String>,
    goal_consent: Option<ResumeGoalConsent>,
    setup_persistent_hooks: bool,
    extra_instructions: Option<String>,
    synthetic_prompt: bool,
    explicit_selection: Option<farhelm_proto::LaunchSelection>,
    custom_registration: Option<crate::custom_agents::Registration>,
}

/// Check the resolved launch immediately before sending it. In particular,
/// reject an invalid prompt or stale goal answer before asking about YOLO.
/// Only the folder check can contact the supervisor. Its failure leaves
/// no mutation in doubt.
async fn check_launch_for_dispatch(
    state: &AppState,
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    request: LaunchForDispatch<'_>,
) -> anyhow::Result<CheckedLaunch> {
    let launch = request.mode.as_launch();
    launch
        .validate_initial_prompt(request.prompt, request.named_start.is_some())
        .map_err(invalid_request)?;
    check_launch_endpoint(state, claim.host, launch).await?;
    let goal_consent = check_goal_consent(
        claim,
        request.goal_consent,
        None,
        Some(launch),
        request.named_start,
        false,
    )?;
    // The host setting may have changed since approval. An agent's
    // wrapper approval can never stand in for a user's YOLO answer.
    match request.origin {
        CreateOrigin::Agent {
            agent_wrapper_supplied,
            wrapper_approved,
        } => {
            crate::yolo_guard::check_agent_approved(
                state,
                claim.host,
                launch,
                agent_wrapper_supplied,
                wrapper_approved,
                request.agent_replace,
            )
            .await?;
        }
        CreateOrigin::User => {
            let is_yolo = crate::yolo_guard::create_is_yolo(launch);
            crate::yolo_guard::check(state, claim.host, is_yolo, request.confirm_yolo).await?;
        }
    }
    let requires_claude_consent = launch
        .agent_selection()
        .is_some_and(|s| s.harness.requires_claude_consent());
    // Agent approvals already bound the folder before Allow. Looking it
    // up again could follow a new symlink at the approved path (R-FEC0R).
    let approved_cwd = if request.origin == CreateOrigin::User
        && requires_claude_consent
        && let Some(cwd) = request.cwd
    {
        let mut supervisor_cwd = cwd.to_owned();
        // Replace and late notices need to distinguish a lost browse
        // reply from a lost answer to the mutation.
        request
            .mode
            .pin_trusted_approval_cwd(client, &mut supervisor_cwd)
            .await
            .context(crate::agent_requests::ReadOnlyPhase(
                "Could not verify the folder",
            ))?;
        if request
            .expected_cwd
            .is_some_and(|shown| shown != supervisor_cwd)
        {
            return Err(invalid_request(
                "The folder changed. Check the folder before launching Claude (Farhelm) again."
                    .into(),
            ));
        }
        Some(supervisor_cwd)
    } else if request.agent_replace {
        request.cwd.map(str::to_owned)
    } else {
        None
    };
    // Even a user's request can copy settings from a remote host. Only
    // an explicit selection can teach the launcher defaults (R-0S4WZ).
    let explicit_selection =
        if request.origin == CreateOrigin::User && !request.settings_from_source {
            launch.agent_selection().cloned()
        } else {
            None
        };
    let custom_registration = request
        .custom_registration
        .filter(|_| explicit_selection.is_some());
    let setup_persistent_hooks = state
        .store
        .agent_hook_setup_enabled(launch.agent_kind())
        .await?;
    let extra_instructions = launch_instructions(state).await;
    check_claude_dispatch(state, claim.host, launch).await?;
    // Use the submitting side even for a template. A person's approval
    // authorizes the launch without changing who supplied the message.
    let synthetic_prompt = request.prompt.is_some()
        && matches!(request.origin, CreateOrigin::Agent { .. })
        && requires_claude_consent;
    Ok(CheckedLaunch {
        approved_cwd,
        goal_consent,
        setup_persistent_hooks,
        extra_instructions,
        synthetic_prompt,
        explicit_selection,
        custom_registration,
    })
}

/// Preserve helm-captured placement through ordinary create without teaching
/// agent or Replace callers to manufacture new environment history.
async fn do_create_session_with_environment(
    state: &AppState,
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    spec: CreateSpec,
    environment_target: Option<farhelm_proto::LaunchTarget>,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    let CreateSpec {
        expected_cwd,
        goal_consent,
        bulk_replace,
        agent_replace,
        prompt,
        named_start,
        cwd,
        mode,
        confirm_yolo,
        title,
        cols,
        rows,
        intent_key,
        origin,
        accept_result,
        mut github_checkout,
        settings_from_source,
        custom_registration,
        spawned,
        request_fingerprint,
    } = spec;
    let CheckedLaunch {
        approved_cwd,
        goal_consent,
        setup_persistent_hooks,
        extra_instructions,
        synthetic_prompt,
        explicit_selection,
        custom_registration,
    } = check_launch_for_dispatch(
        state,
        claim,
        client,
        LaunchForDispatch {
            mode: &mode,
            prompt: prompt.as_deref(),
            named_start: named_start.as_ref(),
            goal_consent,
            // A fresh checkout keeps the preview spelling for history.
            // Only its resolved binding may supply the destination.
            cwd: github_checkout.is_none().then_some(cwd.as_str()),
            expected_cwd: expected_cwd.as_deref(),
            origin,
            agent_replace: agent_replace.is_some(),
            confirm_yolo,
            settings_from_source,
            custom_registration,
        },
    )
    .await?;
    if let (
        Some(checkout),
        CreateOrigin::Agent {
            agent_wrapper_supplied,
            wrapper_approved,
        },
    ) = (&mut github_checkout, origin)
    {
        // Recovery reads these admission facts from the durable checkout
        // snapshot. Today's template and host policy cannot prove whether
        // the original wrapper was agent-supplied or received an Allow.
        checkout.agent_wrapper_supplied = agent_wrapper_supplied;
        checkout.wrapper_approved = wrapper_approved;
    }
    // A create matched by its request can come back as an EARLIER attempt's
    // session, created from what the request resolved to then: a template it
    // names, or a clone's source, may have moved the folder since. The
    // folder this attempt sent is then not the one the session has, so its
    // history takes the reply's spelling instead (the cwd as that attempt
    // sent it, `~` expanded). Every other create's reply is this request's.
    let matched_by_request = request_fingerprint.is_some();
    let supervisor_cwd = if github_checkout.is_some() {
        ""
    } else {
        approved_cwd.as_deref().unwrap_or(&cwd)
    };
    let session = client
        .create_session_with_extras(
            supervisor_cwd,
            mode.into_launch(),
            title,
            cols,
            rows,
            CreateExtras {
                goal_consent,
                bulk_replace,
                agent_replace,
                setup_persistent_hooks,
                extra_instructions,
                synthetic_prompt,
                prompt,
                named_start,
                intent_key,
                github_checkout: github_checkout.clone(),
                key_lives_with_session: spawned,
                request_fingerprint,
            },
        )
        .await
        .map_err(mark_unanswered_create)?;
    // The reply spells a `~` folder expanded, so a reply ending in what
    // follows the `~` is taken as this attempt's own folder and keeps the
    // spelling the person recognizes; a bare `~` cannot be told apart that
    // way and takes the reply's.
    let reply_is_this_folder = session.cwd == cwd
        || cwd
            .strip_prefix('~')
            .is_some_and(|rest| !rest.is_empty() && session.cwd.ends_with(rest));
    let requested_cwd = if matched_by_request && !reply_is_this_folder {
        session.cwd.clone()
    } else {
        cwd
    };
    accept_created_session(
        state,
        claim,
        session,
        CreateAcceptance {
            environment_target,
            origin,
            github_repo: github_checkout.map(|checkout| checkout.repo),
            requested_cwd,
            accept_result,
            explicit_selection,
            custom_registration,
        },
    )
    .await
}

/// An ordinary create reached its host's connection, and no usable answer came
/// back: the connection ended, or the answer could not be read as one. The
/// session may exist, may still start, or may never come.
///
/// Context around the transport error, so agents keep their own reading of that
/// error (`agent_requests::transport_outcome`). By itself its text claims
/// nothing about what happens next, because that differs by caller:
/// [`create_session`] and [`do_replace_session`] each add what may exist, and a
/// new environment's launch removes the environment or says that it could not.
///
/// Its text is a whole sentence, so a caller with more to say uses
/// [`advise_unanswered`] or [`Self::name_host`]. Context around it would end in
/// a colon and run into that sentence.
#[derive(Debug, Default, thiserror::Error)]
#[error("{advice}The host{host} didn't confirm the launch")]
pub(crate) struct CreateUnanswered {
    /// What may exist and what to do first: whole sentences, each followed by a
    /// space, or nothing.
    advice: String,
    /// The host's quoted name after a space, or nothing where the reader knows
    /// which host it is.
    host: String,
}

impl CreateUnanswered {
    /// Say which host, for an agent, which may have several in view.
    pub(crate) fn name_host(&mut self, name: &str) {
        self.host = format!(" {name:?}");
    }
}

/// Put `advice` before the words of `error`. A provider's cleanup advice
/// can already end in punctuation (R-0NTQR).
///
/// On a [`CreateUnanswered`] it becomes sentences of their own, ahead of any
/// advice already there. Any other error takes it as ordinary context.
pub(crate) fn advise_unanswered(mut error: anyhow::Error, advice: String) -> anyhow::Error {
    if let Some(unanswered) = error.downcast_mut::<CreateUnanswered>() {
        let gap = farhelm_proto::text::sentence_gap(&advice);
        unanswered.advice.insert_str(0, &format!("{advice}{gap}"));
        return error;
    }
    error.context(advice)
}

/// Mark `error`, from sending an ordinary create, as [`CreateUnanswered`] when
/// the create was sent and got no usable answer. Only the create itself may be
/// marked: a read made before it can lose its answer the same way, and then
/// nothing was launched.
fn mark_unanswered_create(error: anyhow::Error) -> anyhow::Error {
    if sent_without_answer(&error) {
        error.context(CreateUnanswered::default())
    } else {
        error
    }
}

/// Bookkeeping intent for an accepted create, independent of launch compilation.
/// Reconciliation uses the original request's provenance without recompiling a
/// structured selection whose catalog may have changed since acceptance.
struct CreateAcceptance {
    /// Only protected launch admission supplies this; SessionInfo cannot.
    environment_target: Option<farhelm_proto::LaunchTarget>,
    /// An agent-created environment can be cached, but cannot teach GUI launch defaults.
    origin: CreateOrigin,
    /// Trusted request intent, retained across lookup-only reconciliation.
    /// SessionInfo's descriptive repo field cannot establish this authority.
    github_repo: Option<farhelm_proto::GithubRepo>,
    requested_cwd: String,
    accept_result: Option<CreatedSessionCheck>,
    /// The launch the user explicitly selected in the GUI for this create,
    /// or `None`. Remembered permission/trust defaults and the recent-setups
    /// history come from this and never from the supervisor's reply, which
    /// a remote host controls (R-0S4WZ: only explicit GUI selections shape
    /// GUI defaults and suggestions).
    explicit_selection: Option<farhelm_proto::LaunchSelection>,
    /// The registration `explicit_selection` was compiled from, for a custom
    /// agent; see [`CreateSpec::custom_registration`].
    custom_registration: Option<crate::custom_agents::Registration>,
}

/// Apply the same source veto, cache, history and default effects to first
/// replies and reconciled replies. The veto precedes every durable side effect;
/// best-effort suggestion writes (history, remembered launch settings) never turn an
/// accepted create into a failure. Cache writes are best effort too: every
/// accepted reply remains bound to the operation's captured entry.
/// A reconnect or adoption may revoke convenience bookkeeping while this
/// successful reply still belongs to its original captured entry.
async fn accept_created_session(
    state: &AppState,
    claim: &manager::SessionClaim,
    session: farhelm_proto::SessionInfo,
    acceptance: CreateAcceptance,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    // The caller's veto, BEFORE anything durable is written for this row —
    // see this function's own "Two phases" note for why the seam is here and
    // not after the seed.
    if let Some(accept_result) = &acceptance.accept_result {
        accept_result(&session)?;
    }
    record_session(state, claim, &session).await;
    match record_created_history(state, claim, &session, acceptance).await {
        Ok(true) => state.manager.events().bump(),
        Ok(false) => {}
        Err(error) => warn!(
            host = claim.host,
            session = %manager::peer_text(&session.id),
            error = %error,
            "could not record post-create launch history"
        ),
    }
    Ok(session)
}

/// Publish convenience data only while this successful create's claim is current.
/// Cache seeding is independent: its failure cannot revoke create success or
/// decide whether history has authority. A normal reconnect revokes an older
/// claim too, so its late completion skips history without failing the create.
/// The initial environment launch can hold its separate provisioning lock;
/// cache seeding has returned before this acquires the cache/registry writer.
/// Consume the acceptance after its veto ran: borrowing its Send-only callback
/// across this await would require Sync and make ordinary create futures unsendable.
async fn record_created_history(
    state: &AppState,
    claim: &manager::SessionClaim,
    session: &farhelm_proto::SessionInfo,
    acceptance: CreateAcceptance,
) -> anyhow::Result<bool> {
    let CreateAcceptance {
        environment_target,
        origin,
        github_repo,
        requested_cwd,
        explicit_selection,
        custom_registration,
        ..
    } = acceptance;
    let user_launch = origin == CreateOrigin::User;
    if environment_target.is_some() && !user_launch {
        return Ok(false);
    }
    // A fresh request's cwd is not its accepted destination: the target
    // allocated that path. Keep the actual path for diagnostics while repo
    // intent, independently captured from the request, controls reuse.
    // Suggestions are a convenience written only after the session exists.
    // A database failure here must not turn a successful supervisor create
    // into an HTTP error that tempts the caller to submit it again.
    if let Some(identity) = claim.identity.as_deref() {
        let Some(registry_guard) = state.manager.host_write_lock(claim.host).await else {
            return Ok(false);
        };
        let manager = Arc::clone(&state.manager);
        let captured = claim.clone();
        let environment = environment_target.is_some();
        let ordinary_scope = if user_launch {
            store::HistoryScope::All
        } else {
            store::HistoryScope::WithoutRepositorySuggestion
        };
        match store::CachedRow::new(claim.host, session.clone()) {
            Ok(checked) => {
                state
                    .store
                    .record_create_history_with_environment_if_current(
                        claim.host,
                        identity,
                        &checked,
                        crate::store::HistoryPaths {
                            canonical_cwd: session.canonical_cwd.as_deref().unwrap_or(&session.cwd),
                            display_cwd: if github_repo.is_some() {
                                &session.cwd
                            } else {
                                requested_cwd.as_str()
                            },
                        },
                        github_repo.as_ref(),
                        explicit_selection.as_ref(),
                        custom_registration,
                        environment_target.as_ref(),
                        move || {
                            // Db::call owns SQLite before this check. Adoption
                            // cannot commit between it and the transaction;
                            // SQL identity still catches commit before publication.
                            let status = manager.status(captured.host).filter(|status| {
                                status.entry_uuid == captured.entry_uuid
                                    && status.incarnation == captured.incarnation
                                    && status.client.is_some()
                                    && matches!(&status.state,
                                        manager::HostState::Connected { identity, .. }
                                            if identity == &captured.identity)
                            })?;
                            // A session-owned host takes history only from
                            // the launch that created its environment. Every
                            // later create there (a Replace, an agent's
                            // create) records none, which keeps the
                            // environment's original setup and folder
                            // suggestions intact.
                            let scope = if environment || !status.is_session_owned {
                                ordinary_scope
                            } else {
                                return None;
                            };
                            Some((registry_guard, scope))
                        },
                    )
                    .await
            }
            Err(problem) => Err(anyhow::anyhow!(
                "{problem}; this helm cannot record or address its session references"
            )),
        }
    } else {
        Ok(false)
    }
}

/// Everything one create carries once its host is chosen and its launch is
/// resolved.
///
/// A struct rather than nine positional parameters because two of the
/// fields are `Option<String>` and two more are `u16`: a call site that
/// transposed `title` and `intent_key`, or `cols` and `rows`, would compile
/// and be wrong in a way no type could catch.
///
/// The dimensions are carried even though the agent relay normally passes
/// the defaults for them. Giving the agent path a narrower struct of its own
/// would be a second shape to keep in step with the supervisor's create
/// message, which is the drift this function exists to prevent.
pub(crate) struct CreateSpec {
    /// The folder shown by the launcher or already bound to the source
    /// session. Agent requests carry their approved path in `cwd` itself.
    pub(crate) expected_cwd: Option<String>,
    /// The host and launch the user saw when asked about autonomous work.
    /// A goal known to be inactive also travels here for the final recheck.
    pub(crate) goal_consent: Option<ResumeGoalInspection>,
    /// Keep a marked session's Replace conditional on what its owner
    /// finds after draining pending conversation reports.
    pub(crate) bulk_replace: Option<farhelm_proto::BulkReplace>,
    /// An agent must not start a second session beside a source the
    /// supervisor already knows the approved removal can't touch.
    pub(crate) agent_replace: Option<farhelm_proto::AgentReplace>,
    /// One-time literal message, transported beside the reusable launch.
    pub(crate) prompt: Option<String>,
    /// Resolved transient argv; the mode remains the ordinary stored launch.
    pub(crate) named_start: Option<farhelm_proto::NamedConversationStart>,
    pub(crate) cwd: String,
    /// The workspace policy is fixed before this spec reaches prompt/YOLO guards.
    pub(crate) mode: TrustResolvedLaunch,
    pub(crate) title: Option<String>,
    pub(crate) cols: u16,
    pub(crate) rows: u16,
    pub(crate) intent_key: Option<String>,
    /// Identifies whether this create expresses the user's dialog choice or
    /// an agent's request. Only the former may update the helm-wide default:
    /// an agent creating work must not silently move the user's next-dialog
    /// suggestion.
    pub(crate) origin: CreateOrigin,
    /// The helm-resolved fresh-checkout payload for a create whose body
    /// carried `github_checkout`: `Some` reaches the supervisor's
    /// allocation path; `None` is every existing create. Resolved against
    /// the claimed host AFTER routing, one database snapshot.
    pub(crate) github_checkout: Option<farhelm_proto::ResolvedGithubCheckout>,
    /// A veto on the session the target answered with, run before any of
    /// [`do_create_session`]'s bookkeeping. `None` accepts whatever the
    /// target says it created, which is the REST edge's position: it asked
    /// for a session and any session is the answer.
    ///
    /// The producers are the agent relay's `Clone`, whose result must not
    /// be the ASKING session, and Replace, whose result must not be its
    /// SOURCE (`replacement_result_check`); see [`do_create_session`]'s "Two
    /// phases" note for why the check cannot simply run at the call site
    /// afterwards.
    pub(crate) accept_result: Option<CreatedSessionCheck>,
    /// Start a YOLO launch even though its host asks before YOLO launches: the caller
    /// confirmed it explicitly (the desktop app's confirmation, the command line's flag). See
    /// `yolo_guard`.
    pub(crate) confirm_yolo: bool,
    /// The mode and settings were copied from a listed session row (a plain
    /// Replace, or the guarded answer to its YOLO question) rather than chosen
    /// in the GUI for this create.
    ///
    /// Such a create is user-initiated but expresses no choice of launch
    /// settings: they came from what the owning host listed, which a remote
    /// host controls. It therefore records no explicit selection, and so no
    /// remembered defaults or recent setup (R-0S4WZ: only explicit GUI
    /// selections shape GUI defaults and suggestions).
    pub(crate) settings_from_source: bool,
    /// The custom agent registration `mode` was compiled from, when this
    /// create compiled a custom selection. Only then may it remember a wrapper
    /// for that agent, and only on that registration: by the time the create
    /// succeeds the agent may have been deleted, or deleted and registered
    /// again under the same ID. `None` for every other create, agent-originated
    /// ones included.
    pub(crate) custom_registration: Option<crate::custom_agents::Registration>,
    /// The create is a `farhelm spawn` on the asking session's own host: its
    /// key is spent only while the child exists, as a spawn's key is when the
    /// session's own supervisor answers it (R-76B1T).
    pub(crate) spawned: bool,
    /// The digest of an agent's request that a keyed retry is compared by on
    /// the target, instead of the resolved launch; see
    /// `ControlMsg::CreateSession::request_fingerprint`. `None` for every
    /// create the user makes, which keeps the resolved-launch fingerprint.
    pub(crate) request_fingerprint: Option<String>,
}

/// Whose successful create may shape the user's launch suggestions.
///
/// The shared creation pipeline serves both client REST requests and agent
/// relay requests. Helm-wide repository suggestions require a user launch.
/// Recent setups and remembered launch settings require an explicit GUI selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CreateOrigin {
    User,
    /// The direct wrapper answer is bound to this resolved agent request,
    /// never stored with the reusable launch or treated as host permission.
    Agent {
        agent_wrapper_supplied: bool,
        wrapper_approved: bool,
    },
}

/// [`CreateSpec::accept_result`]'s hook: judge the session a create came
/// back with, and fail the create by returning an error.
///
/// The error is the caller's whole answer — it travels out of
/// [`do_create_session`] unchanged, so it must carry its own
/// [`SupervisorError`] kind if the caller wants anything but `Internal`.
///
/// Boxed and `Send` rather than borrowed, because a [`CreateSpec`] is held
/// across the await that sends the create; a lifetime here would put one on
/// the struct and on every future that carries it.
pub(crate) type CreatedSessionCheck =
    Box<dyn Fn(&farhelm_proto::SessionInfo) -> anyhow::Result<()> + Send>;

const CLAUDE_HOST_REQUIRED: &str =
    "Choose a local or SSH host for Claude (Farhelm). Sandboxes and containers are unsupported.";

/// A recipe has no host row yet. Refuse before either the user's launch
/// or an agent's approval can start provisioning.
pub(crate) fn refuse_claude_environment(launch: &SessionLaunch) -> anyhow::Result<()> {
    if launch
        .agent_selection()
        .is_some_and(|s| s.harness.requires_claude_consent())
    {
        return Err(invalid_request(CLAUDE_HOST_REQUIRED.into()));
    }
    Ok(())
}

/// Only the current destination and switches can authorize a start.
/// In particular, Add host sandboxes are persistent but still use a recipe.
async fn check_claude_policy(state: &AppState, host: store::HostId) -> anyhow::Result<()> {
    if crate::hosts::registry_row(state, host)
        .await?
        .kind
        .environment_provider()
        .is_some()
    {
        return Err(invalid_request(CLAUDE_HOST_REQUIRED.into()));
    }
    // Check the destination first. Asking for broader trust cannot make
    // an unsupported SSH host capable of running the adapter.
    if !host_client(state, host)
        .await?
        .1
        .peer_hello()
        .claude_direct_supported
    {
        return Err(invalid_request(
            farhelm_proto::launch::CLAUDE_PLATFORM_REQUIRED.into(),
        ));
    }
    let (enabled, trusted) = state.store.claude_launch_policy().await.map_err(|_| {
        invalid_request("Couldn't read Allow Claude (Farhelm) and folder trust in Settings → Agents → Claude Code. Try again.".into())
    })?;
    if !enabled {
        return Err(invalid_request("Turn on Allow Claude (Farhelm) in Settings → Agents → Claude Code before starting or restarting this session.".into()));
    }
    if !trusted {
        return Err(invalid_request("Claude (Farhelm) needs folder trust. Turn on Answer Claude's \"trust this folder?\" in Settings → Agents → Claude Code.".into()));
    }
    Ok(())
}

/// A later save can revoke permission but cannot add trust to a launch
/// that went through approval without it.
pub(crate) async fn check_claude_dispatch(
    state: &AppState,
    host: store::HostId,
    launch: &SessionLaunch,
) -> anyhow::Result<()> {
    if let Some(selection) = launch.agent_selection()
        && selection.harness.requires_claude_consent()
    {
        check_claude_policy(state, host).await?;
        if selection.workspace_trust != Some(true) {
            return Err(invalid_request("This launch didn't include folder trust. Check Settings → Agents → Claude Code and start a new Claude (Farhelm) session.".into()));
        }
    }
    Ok(())
}

/// Check before an approval and again at dispatch, since the host or
/// recipe can change while the user is deciding. Other agents can run
/// regardless of the Codex endpoint, even if its settings are unreadable.
pub(crate) async fn check_launch_endpoint(
    state: &AppState,
    host: store::HostId,
    launch: &SessionLaunch,
) -> anyhow::Result<()> {
    if launch
        .agent_selection()
        .is_some_and(|s| s.harness.requires_claude_consent())
    {
        check_claude_policy(state, host).await?;
    }
    let kind = launch.agent_kind();
    if kind.refuses_codex_endpoint() {
        kind.validate_codex_endpoint(crate::hosts::codex_endpoint_configured(state, host).await?)
            .map_err(invalid_request)?;
    }
    Ok(())
}

/// Explain an old Grok session's Restart offer before showing a card or
/// dispatching an edit. A missing command takes precedence over compatibility,
/// including for a legacy row with no declaration for the retirement check.
/// The supervisor enforces the same restriction under the lifecycle claim.
/// Supply compatibility advice only for the agent. The app handles its own remedy (R-FYFY9).
pub(crate) fn require_restartable_launch(
    launch: &SessionLaunch,
    remedy: &str,
    compatibility_advice: Option<&str>,
) -> anyhow::Result<()> {
    if let Some(reason) = launch.restart_compatibility_refusal() {
        let message = match compatibility_advice {
            Some(advice) => format!("{reason} {advice}"),
            None => reason.to_owned(),
        };
        return Err(SupervisorError::helm(ErrorKind::Conflict, message).into());
    }
    require_reusable_launch(launch, remedy)
}

/// Copies and restarts bypass the launcher. Check the recorded agent type
/// before offering to run it again, including a command's declaration.
/// Callers still own their separate rules for legacy launches. Reading a
/// session or recovering an accepted checkout needs no such check.
pub(crate) fn require_reusable_launch(launch: &SessionLaunch, remedy: &str) -> anyhow::Result<()> {
    if let Some(harness) = launch.agent_type()
        && let Some(reason) = harness.unoffered_reason()
    {
        return Err(invalid_request(format!("{reason}. Instead, {remedy}.")));
    }
    Ok(())
}

/// Snapshot the stored launch before the copying paths diverge.
/// Plain Replace in the app keeps this exact value. Agent clone and agent
/// replace check it against the original-source YOLO guard before replacing
/// only its workspace-trust segment. No path recompiles historical words
/// through today's catalog, which could change an older choice nobody has
/// reviewed again. A legacy session or retired choice gets the caller's remedy.
///
/// `source` must come from a LIVE read of the owning host's session list
/// (`manager::drain_sessions`), never from the helm's cache: a cached row
/// can describe a launch the session no longer has.
pub(crate) fn mode_from_source(
    source: &farhelm_proto::SessionInfo,
    remedy: &str,
) -> anyhow::Result<SessionLaunch> {
    refuse_retired_source(source)?;
    require_reusable_launch(&source.launch, remedy)?;
    match &source.launch {
        SessionLaunch::Agent { .. } | SessionLaunch::Command(_) => Ok(source.launch.clone()),
        SessionLaunch::Legacy { .. } => Err(invalid_request(format!(
            "this session was created before launch kinds, so its launch cannot be copied as \
             it is; {remedy}"
        ))),
    }
}

/// Authority and retry inputs beside a fresh request. A pre-resolved mode
/// belongs to the agent path and retains the trust choice shown on its card;
/// a client's choice must compile only after lookup.
///
/// It has no result veto ([`CreateSpec::accept_result`]): the creates that
/// carry one, Replace and agent clone, never start a new managed checkout.
struct FreshCreateContext {
    intent_key: Option<String>,
    client_identity: String,
    origin: CreateOrigin,
    approved: Option<TrustResolvedLaunch>,
}

/// Fresh admission after either a client choice or an approved agent
/// request. Lookup precedes launch compilation; agents supply their already
/// resolved launch and cannot record a GUI selection or override YOLO.
///
/// Authority and reply enrichment precede any recovery that could launch a
/// pending request. Original identity/provenance is captured before selector
/// consumption or title normalization. A local resolution failure may race
/// another create, so only a supervisor-settled refusal permits resubmission;
/// a concurrent winner instead receives ordinary acceptance bookkeeping.
///
/// The refusal branch ends before dispatch. Transport errors, rejected
/// returned sessions and history writes cannot enter it.
async fn create_fresh_session_resolved(
    state: &AppState,
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    mut req: CreateReq,
    context: FreshCreateContext,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    if req.conversation.is_some() {
        return Err(invalid_request(
            "named conversations cannot start in a new managed checkout; choose an existing folder"
                .into(),
        ));
    }
    let FreshCreateContext {
        intent_key,
        client_identity,
        origin,
        approved,
    } = context;
    let checkout = req
        .github_checkout
        .as_ref()
        .expect("fresh request has checkout intent");
    let preview_incarnation = accepted_checkout_preview(checkout, claim)?.incarnation;
    let acceptance = CreateAcceptance {
        environment_target: req.environment_target.clone(),
        origin,
        github_repo: Some(farhelm_proto::parse_github_repo(&checkout.repo)?),
        requested_cwd: req.cwd.clone(),
        accept_result: None,
        // The request's own structured choice, as the user submitted it, in
        // the same durable form an uninterrupted create records (this path
        // may accept a lost-reply retry without compiling anything).
        explicit_selection: if origin == CreateOrigin::User {
            req.launch.clone().map(|mut selection| {
                // Retained old-client trust is not an explicit user choice
                // anymore, including on a lost-reply acceptance path.
                selection.workspace_trust = None;
                crate::launches::normalize_selection(selection)
            })
        } else {
            None
        },
        // A lost-reply acceptance compiles nothing, so it cannot tell which
        // registration the original attempt ran: it remembers no custom
        // agent wrapper rather than guess.
        custom_registration: None,
    };
    // Both reconciliation calls below can resume an unfinished checkout.
    // The request identity includes the selection, so this check applies
    // to the retained attempt without recompiling its launch.
    let needs_consent = req
        .launch
        .as_ref()
        .is_some_and(|s| s.harness.requires_claude_consent());
    if needs_consent {
        check_claude_policy(state, claim.host).await?;
    }
    // Agent checkout requests inspect the retained attempt and gate its
    // original launch before reaching this pipeline. A second reconciliation
    // here could race with another accepted request and launch a different
    // snapshot after the card. The keyed create below compares the complete
    // fingerprint under supervisor admission instead.
    //
    // A user's accepted checkout must reconcile before reading current
    // settings (R-58387), even if the host's endpoint changed. If either
    // reconciliation here resumes a pending launch, the supervisor checks
    // the credentials on the host before starting Codex (Farhelm).
    if origin == CreateOrigin::User
        && let Some(key) = &intent_key
        && let Some(session) = client
            .reconcile_github_checkout(key.clone(), client_identity.clone(), req.cols, req.rows)
            .await?
    {
        return accept_fresh_reconciled(state, claim, session, acceptance, origin).await;
    }

    // The complete locally fallible preparation phase sits before dispatch.
    let prepared = async {
        crate::precondition::incarnation_holds(claim, Some(preview_incarnation))?;
        crate::precondition::incarnation_holds(claim, req.expected_incarnation)?;
        let checkout = req.github_checkout.as_ref().expect("fresh intent retained");
        if let (Some(outer), Some(inner)) = (&req.title, &checkout.title)
            && outer != inner
        {
            return Err(anyhow::Error::new(SupervisorError::helm(
                ErrorKind::InvalidRequest,
                "managed checkout and session titles must agree".into(),
            )));
        }
        if req.title.is_none() {
            req.title = checkout.title.clone();
        }
        let config = checkout_config_for(state, claim.host).await?;
        let github_checkout = github_checkout_resolution(&req, client_identity.clone(), &config)
            .expect("fresh request requires resolution")?;
        let (mode, registration) = match approved {
            // An agent's approval already fixed this trust choice. Reading
            // Settings again here must not change the approved launch.
            Some(approved) => (approved, None),
            None => {
                let (launch, registration) = create_mode(&state.store, &mut req).await?;
                let mode = configured_launch_workspace_trust(
                    launch,
                    &config,
                    TrustDestination::for_host(claim.is_session_owned),
                )?;
                (mode, registration)
            }
        };
        Ok((github_checkout, mode, registration))
    }
    .await;
    let (github_checkout, mode, custom_registration) = match prepared {
        Ok(prepared) => prepared,
        Err(local_error) => {
            let Some(key) = intent_key else {
                return Err(local_error.context(crate::FreshCreateUnaccepted));
            };
            if matches!(origin, CreateOrigin::Agent { .. }) {
                // The agent's earlier read-only inspection cannot prove
                // durable non-acceptance after a concurrent writer wins. A
                // refusal lookup is launch-capable for that winner, so leave
                // the key available for an exact guarded retry instead.
                return Err(local_error.context(
                    "checkout acceptance is unknown; retain this request and key for retry",
                ));
            }
            if needs_consent {
                check_claude_policy(state, claim.host).await?;
            }
            return match client.reconcile_github_checkout_with_refusal(
                key, client_identity, req.cols, req.rows, true,
            ).await {
                Ok(Some(session)) => accept_fresh_reconciled(state, claim, session, acceptance, origin).await,
                // Older peers may ignore the flag. Unknown is still only an
                // observation and must never authorize a fresh-key allocation.
                Ok(None) => Err(local_error.context("the supervisor did not establish a durable refusal; retain this request for retry")),
                // Preserve the recorded supervisor outcome, including its
                // kind, rather than replacing it with today's local failure.
                // Only CheckoutConflict carries durable non-acceptance proof.
                Err(error) => Err(error.context(crate::precondition::AlsoFailedValidation::of(&local_error))),
            };
        }
    };
    do_create_session_with_environment(
        state,
        claim,
        client,
        CreateSpec {
            expected_cwd: None,
            goal_consent: None,
            bulk_replace: None,
            agent_replace: None,
            prompt: req.prompt,
            named_start: None,
            cwd: req.cwd,
            mode,
            title: req.title,
            cols: req.cols,
            rows: req.rows,
            intent_key,
            github_checkout,
            origin,
            accept_result: acceptance.accept_result,
            confirm_yolo: req.confirm_yolo,
            settings_from_source: false,
            custom_registration,
            spawned: false,
            request_fingerprint: None,
        },
        acceptance.environment_target,
    )
    .await
}

/// Recover the inspected agent checkout only under its retained fingerprint.
/// The original request identity proves which agent request owns the key;
/// the fingerprint proves this is the launch and destination inspected before
/// a possible wrapper card. Neither is rebuilt from today's template.
pub(crate) async fn reconcile_agent_checkout(
    state: &AppState,
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    key: &str,
    identity: &str,
    expected_fingerprint: String,
    approve_wrapper_recovery: bool,
) -> anyhow::Result<Option<farhelm_proto::SessionInfo>> {
    // Recovery can finish an interrupted launch without going through create
    // again. Keep the target host awake until the result is recorded.
    let _mutation = state.manager.activity().mutation(claim.host);
    let Some(session) = client
        .reconcile_github_checkout_exact(
            key.to_string(),
            identity.to_string(),
            default_cols(),
            default_rows(),
            expected_fingerprint,
            approve_wrapper_recovery,
        )
        .await?
    else {
        return Ok(None);
    };
    record_session(state, claim, &session).await;
    Ok(Some(session))
}

/// Cache an agent replay without inventing original repository intent from
/// today's mutable template. The digest identifies the raw request, whose
/// resolved repository may since have changed; neither that new destination
/// nor descriptive peer metadata may rewrite the first create's suggestions.
/// Client requests retain their original preview and keep full bookkeeping.
async fn accept_fresh_reconciled(
    state: &AppState,
    claim: &manager::SessionClaim,
    session: farhelm_proto::SessionInfo,
    acceptance: CreateAcceptance,
    origin: CreateOrigin,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    if matches!(origin, CreateOrigin::Agent { .. }) {
        record_session(state, claim, &session).await;
        Ok(session)
    } else {
        accept_created_session(state, claim, session, acceptance).await
    }
}

/// Dispatch an agent's approved preview through fresh admission with agent
/// authority. Configuration and incarnation are rechecked after the card;
/// a keyed local failure leaves acceptance unknown until an exact guarded retry.
/// The caller keeps the card verdict and the request's retry identity beside
/// the trust-resolved launch so this boundary cannot silently infer either one
/// or choose trust again after approval.
#[expect(
    clippy::too_many_arguments,
    reason = "admission inputs stay explicit at dispatch"
)]
pub(crate) async fn create_agent_checkout(
    state: &AppState,
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    checkout: farhelm_proto::GithubCheckoutRequest,
    resolution: crate::agent_launch::Resolution<TrustResolvedLaunch>,
    wrapper_approved: bool,
    intent_key: Option<String>,
    client_identity: String,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    let _mutation = state.manager.activity().mutation(claim.host);
    let req = CreateReq {
        expected_cwd: None,
        goal_consent: None,
        environment_target: None,
        agent: None,
        prepared_user_launch: None,
        prompt: resolution.prompt,
        conversation: None,
        cwd: String::new(),
        launch: None,
        command: None,
        retired: RetiredCreateFields::default(),
        confirm_yolo: false,
        title: checkout.title.clone(),
        host: Some(claim.host),
        cols: default_cols(),
        rows: default_rows(),
        intent_key: None,
        expected_incarnation: Some(claim.incarnation),
        github_checkout: Some(checkout),
    };
    create_fresh_session_resolved(
        state,
        claim,
        client,
        req,
        FreshCreateContext {
            intent_key,
            client_identity,
            origin: CreateOrigin::Agent {
                agent_wrapper_supplied: resolution.agent_wrapper_supplied,
                wrapper_approved,
            },
            approved: Some(resolution.launch),
        },
    )
    .await
}

/// Resolve a create body into the launch it runs.
///
/// Both refusals of the selector's shape are `InvalidRequest` — a 400 — and
/// both are worth making loudly rather than picking a winner. A body naming
/// BOTH an agent launch and a command launch has no honest reading; a body
/// naming NEITHER says nothing about what to run at all.
///
/// The second half of the result is the custom agent registration the launch
/// was compiled from, if any; it travels with the launch to the history write
/// so remembered settings land on that registration only.
async fn create_mode(
    store: &store::HelmStore,
    req: &mut CreateReq,
) -> anyhow::Result<(SessionLaunch, Option<crate::custom_agents::Registration>)> {
    if let Some(message) = req.retired.refusal() {
        return Err(invalid_request(message.to_string()));
    }
    let selectors = (req.launch.take(), req.command.take());
    if let Some(launch) = req.prepared_user_launch.take() {
        return Ok(launch);
    }
    match selectors {
        (Some(_), Some(_)) => Err(invalid_request(
            "a create names exactly one of launch or command: each is a complete launch and \
             there is no honest way to merge the two"
                .to_string(),
        )),
        (None, None) => Err(invalid_request(
            "a create must name a launch (an agent type and its choices) or a command; this \
             body names neither, so there is nothing to launch"
                .to_string(),
        )),
        (Some(selection), None) => {
            resolve_registered_launch(store, LaunchRequest::Agent { selection }, missing_agent)
                .await
        }
        (None, Some(command)) => {
            resolve_registered_launch(store, LaunchRequest::Command(command), missing_agent).await
        }
    }
}

/// Resolve what a caller asked to launch into the launch a supervisor
/// runs: an agent type and its choices composed by this helm's catalog
/// (`launches::compile`), or a command launch checked by the
/// command-launch rules of `CONTRACT/session-creation.md`. Invalid choices and malformed commands give
/// `InvalidRequest`. A missing custom agent gives `NotFound`. Incoming workspace trust is retained on the wire only
/// for compatibility; the destination-aware composition phase supplies it
/// from Settings after this local validation succeeds.
pub(crate) fn resolve_launch_request(
    request: LaunchRequest,
    custom: Option<&farhelm_proto::custom_agents::CustomAgent>,
) -> anyhow::Result<SessionLaunch> {
    resolve_launch_or(request, custom, missing_agent)
}

/// Only the checks that need a registration may report its absence. In
/// particular a malformed command still gets its own validation error even
/// if its registration is gone. Restart with… needs to tell these apart.
fn resolve_launch_or(
    request: LaunchRequest,
    custom: Option<&farhelm_proto::custom_agents::CustomAgent>,
    missing: fn() -> anyhow::Error,
) -> anyhow::Result<SessionLaunch> {
    match request {
        LaunchRequest::Agent { mut selection } => {
            if selection.container.is_some() {
                return Err(invalid_request(
                    farhelm_proto::RETIRED_CONTAINER_REASON.into(),
                ));
            }
            // Keep the strict wire field for stored data and old clients,
            // but only Settings may supply it for a newly composed launch.
            selection.workspace_trust = None;
            if selection.harness.uses_custom_catalog() {
                if selection.custom_agent.is_none() {
                    return Err(invalid_request("select a registered custom agent".into()));
                }
                crate::launches::compile_custom(selection, custom.ok_or_else(missing)?)
                    .map_err(invalid_request)
            } else {
                crate::launches::compile(selection).map_err(invalid_request)
            }
        }
        LaunchRequest::Command(command) => {
            // Older helms can still send this declaration to a current
            // supervisor. Keep the admission rule out of wire validation.
            if let Some(harness) = command.agent {
                harness.require_offered().map_err(invalid_request)?;
            }
            command.validate().map_err(invalid_request)?;
            if let Some(id) = &command.custom_agent
                && !custom.is_some_and(|agent| &agent.id == id)
            {
                return Err(missing());
            }
            Ok(SessionLaunch::Command(command))
        }
    }
}

/// Read the one registration a fresh selection uses. A plain Restart or clone keeps its compiled launch and never
/// crosses this boundary, so later catalog edits cannot rewrite those commands.
///
/// Also returns which registration that was, when there was one, so that a successful create remembers its wrapper
/// on that registration and no other (see `crate::custom_agents::Registration`).
async fn resolve_registered_launch(
    store: &store::HelmStore,
    request: LaunchRequest,
    missing: fn() -> anyhow::Error,
) -> anyhow::Result<(SessionLaunch, Option<crate::custom_agents::Registration>)> {
    let id = match &request {
        LaunchRequest::Agent { selection } => selection.custom_agent.as_deref(),
        LaunchRequest::Command(command) => command.custom_agent.as_deref(),
    };
    let registered = match id {
        Some(id) => store.custom_agent(id).await?,
        None => None,
    };
    let launch = resolve_launch_or(
        request,
        registered.as_ref().map(|found| &found.agent),
        missing,
    )?;
    Ok((launch, registered.map(|found| found.registration)))
}

#[cfg(test)]
mod workspace_trust_tests {
    use super::*;
    use farhelm_proto::{LaunchHarness, LaunchSelection};

    /// Spec: an agent's environment launch request carries the launch its card
    /// showed, including its trust choice, and speaks with the agent's origin,
    /// its direct-Allow answering any wrapper the agent supplied; a request
    /// decoded from a client body carries neither
    /// (`CONTRACT/agent-cli-environments.md`).
    ///
    /// Why: the create runs minutes after the Allow, through the launcher's
    /// user path. Recomposing there would let a Settings change alter the
    /// approved command, and the user origin would record the agent's choices
    /// as the user's remembered launcher defaults.
    #[farhelm_testtrace::test]
    fn agent_environment_requests_carry_the_approved_launch_and_agent_origin() {
        let selection = LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: None,
            effort: None,
            permissions: None,
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let launch = launches::compile(selection).unwrap();
        let settings = crate::checkout_config::ResolvedCheckoutConfig {
            keep_spare: false,
            claude_trust: true,
            codex_trust: false,
            muse_trust: false,
            pi_trust: false,
            antigravity_trust: false,
            root: Some("~/checkouts".into()),
            post_clone: None,
            config_revision: 1,
        };
        let approved = crate::workspace_trust::configured_launch_workspace_trust(
            launch,
            &settings,
            TrustDestination::HostSettings,
        )
        .unwrap();
        let shown = approved.as_launch().clone();
        assert_eq!(
            shown.agent_selection().unwrap().workspace_trust,
            None,
            "enabling Claude trust leaves the approved Codex launch's trust unset"
        );
        let req =
            CreateReq::for_agent_environment(approved, true, None, None, Some("acme/web".into()))
                .unwrap();
        assert!(matches!(
            req.origin(),
            CreateOrigin::Agent {
                agent_wrapper_supplied: true,
                wrapper_approved: true,
            }
        ));
        assert_eq!(
            req.agent.as_ref().map(|agent| agent.launch.as_launch()),
            Some(&shown),
            "the approved launch, trust included, is what the create will run"
        );
        let browser: CreateReq = serde_json::from_value(serde_json::json!({
            "cwd": "~",
            "agent": { "launch": "ignored" },
        }))
        .unwrap();
        assert!(
            browser.agent.is_none(),
            "no JSON body can claim agent origin"
        );
        assert!(matches!(browser.origin(), CreateOrigin::User));
    }

    /// Fresh resolution reads the saved global spare choice once, alongside
    /// root and hook. Later saves cannot mutate the already resolved payload.
    /// The checkout request leaves workspace trust to the selected launch.
    #[farhelm_testtrace::test]
    async fn fresh_checkout_resolution_freezes_the_saved_spare_choice() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::store::HelmStore::open(&dir.path().join("helm.db"))
            .await
            .unwrap();
        store.set_checkout_root(None, "/checkouts").await.unwrap();
        store.set_claude_trust(true).await.unwrap();
        let req: CreateReq = serde_json::from_value(serde_json::json!({
            "cwd":"", "github_checkout":{"repo":"acme/bar", "preview":{
                "canonical_root":"/checkouts", "basename":"bar-1", "cwd":"/checkouts/bar-1",
                "config_revision":1, "host":"1", "incarnation":1, "installation_identity":"fixture"
            }}
        }))
        .unwrap();
        let config = store.resolve_checkout_config(None).await.unwrap();
        assert!(config.claude_trust, "premise: Claude trust is on");
        let enabled = github_checkout_resolution(&req, "same-client".into(), &config)
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(enabled.keep_spare);
        let wire = serde_json::to_value(&enabled).unwrap();
        assert!(
            wire.get("claude_trust").is_none(),
            "checkout carries no Claude opt-in"
        );
        store.set_keep_spare(false).await.unwrap();
        let disabled = github_checkout_resolution(
            &req,
            "same-client".into(),
            &store.resolve_checkout_config(None).await.unwrap(),
        )
        .unwrap()
        .unwrap()
        .unwrap();
        assert!(!disabled.keep_spare);
        let mut expected = enabled.clone();
        expected.keep_spare = false;
        assert_eq!(
            disabled, expected,
            "only a new resolution sees the new global choice"
        );
        assert!(enabled.keep_spare, "retained resolution remains frozen");
    }

    /// Old clients still send this strict wire member. Its value cannot
    /// bypass Settings or make an unrelated harness's request invalid.
    #[test]
    fn incoming_workspace_trust_is_ignored_before_request_validation() {
        for harness in LaunchHarness::BUILT_INS.iter().copied() {
            for trust in [None, Some(false), Some(true)] {
                let selection = LaunchSelection {
                    custom_agent: None,
                    harness,
                    model: None,
                    effort: None,
                    permissions: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: trust,
                };
                let resolved =
                    resolve_launch_request(LaunchRequest::Agent { selection }, None).unwrap();
                assert_eq!(
                    resolved.agent_selection().unwrap().workspace_trust,
                    None,
                    "{harness:?}"
                );
            }
        }
    }

    /// The agent's switch decides each new launch. An inherited or obsolete
    /// trust bit cannot override today's setting, and the compiled launch
    /// still carries the evidence the YOLO guard verifies.
    #[test]
    fn settings_supply_workspace_trust_for_new_launches() {
        for enabled in [false, true] {
            let config = crate::checkout_config::ResolvedCheckoutConfig {
                keep_spare: true,
                claude_trust: enabled,
                codex_trust: enabled,
                muse_trust: enabled,
                pi_trust: enabled,
                antigravity_trust: enabled,
                root: None,
                post_clone: None,
                config_revision: 0,
            };
            for harness in LaunchHarness::BUILT_INS.iter().copied() {
                let selection = LaunchSelection {
                    custom_agent: None,
                    harness,
                    model: None,
                    effort: None,
                    permissions: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: harness.offers_workspace_trust().then_some(true),
                };
                let launch = launches::compile(selection).unwrap();
                let normalized = configured_launch_workspace_trust(
                    launch,
                    &config,
                    TrustDestination::HostSettings,
                )
                .unwrap();
                assert_eq!(
                    normalized
                        .as_launch()
                        .agent_selection()
                        .unwrap()
                        .workspace_trust,
                    (enabled && harness.offers_workspace_trust()).then_some(true),
                    "{harness:?}, setting {enabled}",
                );
                assert_eq!(
                    launches::compile(normalized.as_launch().agent_selection().unwrap().clone())
                        .unwrap(),
                    *normalized.as_launch(),
                    "the selection must still prove the exact launch to the YOLO guard",
                );
            }
        }
    }

    /// Claude and Codex each share a trust switch with their direct variant.
    /// Enabling either switch must leave every other agent's trust unchanged.
    #[test]
    fn workspace_trust_settings_remain_independent() {
        for enabled_harness in [
            LaunchHarness::Claude,
            LaunchHarness::Codex,
            LaunchHarness::Muse,
            LaunchHarness::Pi,
            LaunchHarness::Antigravity,
        ] {
            let config = crate::checkout_config::ResolvedCheckoutConfig {
                keep_spare: true,
                claude_trust: enabled_harness == LaunchHarness::Claude,
                codex_trust: enabled_harness == LaunchHarness::Codex,
                muse_trust: enabled_harness == LaunchHarness::Muse,
                pi_trust: enabled_harness == LaunchHarness::Pi,
                antigravity_trust: enabled_harness == LaunchHarness::Antigravity,
                root: None,
                post_clone: None,
                config_revision: 0,
            };
            for harness in LaunchHarness::ALL.iter().copied() {
                assert_eq!(
                    launches::workspace_trust_enabled(harness, &config),
                    harness == enabled_harness
                        || (harness, enabled_harness)
                            == (LaunchHarness::CodexDirect, LaunchHarness::Codex)
                        || (harness, enabled_harness)
                            == (LaunchHarness::ClaudeDirect, LaunchHarness::Claude),
                    "{enabled_harness:?} enabled, composing {harness:?}",
                );
            }
        }
    }
}

/// A helm-originated `InvalidRequest`, the 400 every create-body refusal is.
pub(crate) fn invalid_request(message: String) -> anyhow::Error {
    anyhow::Error::new(SupervisorError::helm(ErrorKind::InvalidRequest, message))
}

/// A failed run and an ended agent require mutually exclusive guards. Every Stop checks
/// this at dispatch. Grouped Stop also checks all targets up front so one bad request stops nothing.
fn validate_stop_request(request: &farhelm_proto::SessionStopRequest) -> anyhow::Result<()> {
    if request.failed_run.is_some() && request.refuse_if_agent_running {
        return Err(invalid_request(
            "Stop cannot ask for both a failed run and an ended agent".into(),
        ));
    }
    Ok(())
}

/// Route Stop to the owning host, leaving the agent terminal viewable and
/// closing the session's terminal tabs. For an agent request, R-1K60C
/// determines which conditions the answer supplies.
///
/// Shared verbatim between [`stop_session`] below and the agent relay's
/// `Stop` verb (`agent_requests::HelmAgentRequests::handle`): both need
/// exactly "route, then ask the owning supervisor to stop it". The outcome
/// carries any unresolved tab cleanup for the caller to present.
/// An agent's approval binds the dispatch to the connection that described
/// the target and to the agent shown there, if it could be read (R-CPAAY).
///
/// Record only what the reply proves about the agent the supervisor
/// stopped (R-86HKJ). With no cleanup notice its tabs closed too. An
/// unchecked Stop can land on either side of a Replace, so only the
/// reply tells us which agent that was.
pub(crate) async fn do_stop_session(
    state: &AppState,
    key: &store::SessionKey,
    request: farhelm_proto::SessionStopRequest,
    approval: Option<(u64, farhelm_proto::AgentTarget)>,
) -> anyhow::Result<farhelm_proto::SessionStopOutcome> {
    use farhelm_proto::AgentTarget;
    let _mutation = state.manager.activity().mutation(key.host);
    validate_stop_request(&request)?;
    let (claim, client) = route_active_session(state, key).await?;
    if approval
        .as_ref()
        .is_some_and(|(expected, _)| *expected != client.connection_id())
    {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            "the target host's connection changed while this Stop waited for approval. Nothing was stopped. Ask again to approve its current state.".into(),
        )));
    }
    // Only a card without target details can authorize an unchecked Stop.
    // An omitted app field still identifies the first agent.
    let target = match approval {
        Some((_, target)) => target,
        None => AgentTarget::Exact(request.expected_agent_instance.clone()),
    };
    let (stopped_agent, outcome) = client
        .stop_session_targeted(&key.session_id, request, target)
        .await?;
    let tabs_closed = outcome.notice.is_none();
    record_change(state, &claim, &key.session_id, |session| {
        // A listing of the replacement can beat the Stop reply. The
        // reply then tells us nothing about that agent or its open tabs.
        if session.agent_instance != stopped_agent {
            return;
        }
        // Only a status that claims a running agent is contradicted by the
        // reply. An `Error` carries `agent_ended` and an `Unknown` says that
        // nobody has classified the session, and replacing either with an
        // ended status would weaken Delete's question (R-CF6Z6, R-PR742).
        if session.status.is_live() {
            session.status = farhelm_proto::SessionStatus::Exited { exit_code: None };
            session.restart_settling = false;
        }
        session.has_background_work = false;
        session.background_work_unknown = false;
        // A notice means tabs may remain (R-R9KTJ). Only the next listing
        // can tell which tabs are still open.
        if tabs_closed {
            session.tabs.clear();
        }
    })
    .await;
    // Even an unchecked Stop has a definite result. A replacement's
    // report can get here before its listing, so check the mark separately.
    crate::attention::clear_stopped_agent(state, key, stopped_agent.as_deref()).await;
    Ok(outcome)
}

/// The attachment relay never decodes offers. This authenticated command
/// checks the viewer's binding against the owner instead. Keep the activity
/// guard and cache update inside the task so a late answer still changes
/// the shield and the host cannot suspend in the middle of a write.
pub(crate) async fn change_permission(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(change): axum::Json<farhelm_proto::direct_agent::permissions::PermissionChange>,
) -> axum::response::Response {
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    within_host_reply_bound_marked(
        async move {
            let _mutation = state.manager.activity().mutation(key.host);
            let result = async {
                let (claim, client) = route_active_session(&state, &key).await?;
                let request = change.request;
                // This is how `/clear` arrives when it also restores permissions, so it counts like any other
                // `/clear`. A permission choice doesn't act on what the agent is waiting for (R-X79PX).
                if matches!(
                    change.target,
                    farhelm_proto::direct_agent::permissions::PermissionTarget::RestoreOnClear
                ) {
                    crate::attention::user_input(&state, &key);
                }
                let session = client.change_permission(&key.session_id, change).await?;
                record_change(&state, &claim, &key.session_id, |cached| {
                    crate::session_cache::record_permission_warning(cached, &session);
                })
                .await;
                // A fresh list settles transient warnings and can establish
                // a safer state. A delayed mutation reply cannot do either.
                state.manager.refresh_now(claim.host);
                Ok(axum::Json(request).into_response())
            }
            .await;
            result.unwrap_or_else(http_error)
        },
        "The host hasn't confirmed the permission change. Check Permissions before trying again."
            .into(),
        HelmMarker::HostReplyBound,
    )
    .await
}

/// `POST /api/sessions/{id}/stop` — return Stop's partial-cleanup notice,
/// or an empty object when every terminal tab closed. An empty request body
/// remains accepted, including with a JSON content type, for older callers.
/// Routing still refuses an unknown session with 404 and a disconnected
/// host with 409 naming that state. On a routable session, a host requiring
/// Stop and suspend gets a 409 before the supervisor hears about the Stop.
///
/// A late Stop can succeed and still owe the user a notice about tabs it
/// couldn't close or check (R-PHXYW). Of the Stop routes only plain Stop sends
/// that notice or a late failure to the bell (R-068V0).
pub(crate) async fn stop_session(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    body: axum::body::Bytes,
) -> impl IntoResponse {
    let request = if body.is_empty() {
        farhelm_proto::SessionStopRequest::default()
    } else {
        match serde_json::from_slice::<farhelm_proto::SessionStopRequest>(&body) {
            Ok(request) => request,
            Err(error) => {
                return http_error(invalid_request(format!("invalid Stop request: {error}")));
            }
        }
    };
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    await_session_action(Arc::clone(&state), LateAction::Stop, false, async move {
        let session_title = listed_title(&state, &key).await;
        let stop = async {
            // Only plain UI Stop needs this check. Stop and suspend and an
            // approved agent Stop both use do_stop_session directly.
            let row = crate::hosts::registry_row(&state, key.host).await?;
            if let Some(reason) = crate::environment::plain_stop_refusal(&row) {
                // The policy's remedy only makes sense for a routable session.
                // In particular, never suggest suspending an already suspended
                // host. Routing alone sends nothing to the supervisor.
                route_active_session(&state, &key).await?;
                return Err(anyhow::Error::new(SupervisorError::helm(
                    ErrorKind::Conflict,
                    reason.into(),
                )));
            }
            do_stop_session(&state, &key, request, None).await
        };
        match stop.await {
            Ok(outcome) => {
                let report = outcome
                    .notice
                    .clone()
                    .map(|notice| LateReport::tabs_left(key.clone(), id, session_title, notice));
                (axum::Json(outcome).into_response(), report, Some(key))
            }
            Err(error) => action_failure(key, Some(id), session_title, LateAction::Stop, error),
        }
    })
    .await
}

/// `GET /api/sessions/{id}` — one session's current state, as a merged-list
/// row (`SessionInfo` fields plus `host`, `host_name`, `stale`).
///
/// Exists for the recovery paths rather than for browsing: after a restart
/// (or after a restart whose reply was lost) a client needs THIS session's
/// current status and offer, and finding it must not depend on where it
/// happens to sit in its host's list.
///
/// ## Read, not operation — which is why it is not refused
///
/// This is the ONE `/api/sessions/{id}` route that a non-connected host
/// does not refuse, and the exception is R-08DR0's own: a session on an
/// unreachable host shows one calm card naming the cause, and "Its metadata
/// (title, directory, last-known status) remains available". Refusing here
/// would leave the UI nothing to draw beside that card. Every route that
/// CHANGES something still refuses (see [`route_session`]).
///
/// The two answers are deliberately different data, from one status read so
/// they cannot disagree:
///
/// - **Connected host: live, and the WHOLE list.** The owner's session list
///   is read in one reply (the same `drain_sessions` the cache refresh
///   uses), which is the only list the wire serves. PLAN_M6.md is explicit that the cache is for the stale
///   list and is not a general serving layer, so a reachable host's detail
///   must never come from it: a detail poll lagging the refresh cadence
///   would show a restart offer that no longer exists.
/// - **Non-connected host: last-known, `stale: true`.** The cached row,
///   which is exactly what the notice is drawn around.
///
/// ## Owner lookup does not depend on the cached row decoding
///
/// The owner is resolved from the cache's COLUMNS (and the manager's
/// in-memory lists), never from the stored metadata — so a row whose
/// `info_json` no longer decodes still routes, and a live session is served
/// from its host regardless of what its cached copy looks like. The
/// undecodable case only costs something for a host that is DOWN, where
/// there is genuinely nothing left to show and 404 is the honest answer.
///
/// Honest limitation, stated because it is not fixed here: the supervisor's
/// protocol has no per-session query, so the live path walks a list. What
/// this route buys is ONE place for every client's recovery lookup to live,
/// so the fix — a `GetSession` message — lands behind it rather than in each
/// caller.
pub(crate) async fn get_session(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
) -> impl IntoResponse {
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    let id = &key.session_id;
    // The registry-identity join, same terms as the merged listing's (see
    // `aggregate::row_of`): helm.db is the identity authority, and the
    // snapshot cannot carry a fresh copy. Read BEFORE the owner/status
    // capture below for the same ordering reason the listing documents at
    // its identity join: a retarget straddling the two reads must produce
    // a stale identity on fresh session content (mismatch → the create
    // default falls back locally) rather than a fresh identity on stale
    // content (a false match onto the wrong machine). The whole registry
    // is read because the owner is not known yet — one indexed lookup
    // against a list this small is cheaper than being wrong.
    let identities: Vec<store::HostRow> = match state.store.list_hosts().await {
        Ok(rows) => rows,
        Err(e) => return http_error(e),
    };
    let (host, status) = match resolve_owner(&state, &key).await {
        Ok(owner) => owner,
        Err(e) => return http_error(e),
    };
    let Some(snapshot) = state
        .manager
        .snapshots()
        .into_iter()
        .find(|snapshot| snapshot.id == host)
    else {
        return http_error(no_such_session());
    };
    let host_name = snapshot.display_name();
    let host_identity = identities
        .into_iter()
        .find(|row| row.id == host)
        .and_then(|row| row.host_identity);
    // Read mute before seen, as in the list. If an unmute commits between
    // these reads, a row that was already unmuted cannot carry the old stamp.
    let mute = match state.store.session_mutes(std::slice::from_ref(&key)).await {
        Ok(mutes) => mutes.get(&key).copied().and_then(store::MuteEntry::active),
        Err(e) => return http_error(e),
    };
    // One-id seen-state read, same table and same reason as the listing's
    // own join (`aggregate::session_list_staged`): this route answers with
    // exactly the shape a listing row has, so it must carry the same field.
    let seen = match state.store.seen_records(std::slice::from_ref(&key)).await {
        Ok(map) => map.get(&key).copied(),
        Err(e) => return http_error(e),
    };
    let seen_activity_at = seen.map(|seen| seen.activity_at);
    let seen_marked_at = seen.and_then(|seen| seen.marked_at);
    let placement = match state
        .store
        .session_placements(std::slice::from_ref(&key))
        .await
    {
        Ok(placements) => placements.get(&key).copied().unwrap_or_default(),
        Err(e) => return http_error(e),
    };
    // And the notification marks, for the same reason.
    let marks = match state
        .store
        .notification_marks(std::slice::from_ref(&key))
        .await
    {
        Ok(map) => map.get(&key).copied().unwrap_or_default(),
        Err(e) => return http_error(e),
    };
    // The detail read can span a replacement. Match the mark against the agent in whichever row we serve.
    let blocked_agents = match state.store.blocked_agents(std::slice::from_ref(&key)).await {
        Ok(blocked) => blocked,
        Err(e) => return http_error(e),
    };

    // Sample before reading the session, as in the list. A concurrent
    // Rename must not put its new number beside the previous title.
    let late_successes = state.manager.late_successes.get(&key);
    // The client comes from the SAME status read that resolved the owner,
    // so "ask the host" and "say this row is live" cannot disagree.
    let Some(client) = status.client else {
        let cached = match state.store.cached_session(host, id).await {
            Ok(cached) => cached,
            Err(e) => return http_error(e),
        };
        return match cached {
            Some(mut info) => {
                let blocked = blocked_agents.get(&key) == Some(&info.agent_instance);
                let notifications_read_through =
                    aggregate::apply_notification_marks(&mut info, marks);
                let info = match qualify_session_info(&status.entry_uuid, info) {
                    Ok(info) => info,
                    Err(error) => return http_error(error),
                };
                axum::Json(aggregate::SessionRow {
                    info,
                    late_successes,
                    host,
                    entry_uuid: status.entry_uuid.clone(),
                    host_identity,
                    host_name,
                    seen_activity_at,
                    seen_marked_at,
                    pinned: placement.pin_position.is_some(),
                    pin_position: placement.pin_position,
                    group: placement.group,
                    mute,
                    activity_order_hold: None,
                    notifications_read_through,
                    stale: true,
                    blocked,
                })
                .into_response()
            }
            // The host is down and its cached copy is unreadable (or gone).
            // There is nothing to put behind the notice, and inventing a
            // placeholder would be worse than saying so.
            None => http_error(no_such_session()),
        };
    };
    match manager::drain_sessions(&client, host).await {
        Ok(drained) => {
            match drained
                .sessions
                .into_iter()
                .map(store::CachedRow::into_info)
                .find(|s| s.id == *id)
            {
                Some(mut info) => {
                    let blocked = blocked_agents.get(&key) == Some(&info.agent_instance);
                    let notifications_read_through =
                        aggregate::apply_notification_marks(&mut info, marks);
                    let info = match qualify_session_info(&status.entry_uuid, info) {
                        Ok(info) => info,
                        Err(error) => return http_error(error),
                    };
                    axum::Json(aggregate::SessionRow {
                        info,
                        late_successes,
                        host,
                        entry_uuid: status.entry_uuid.clone(),
                        host_identity,
                        host_name,
                        seen_activity_at,
                        seen_marked_at,
                        pinned: placement.pin_position.is_some(),
                        pin_position: placement.pin_position,
                        group: placement.group,
                        mute,
                        activity_order_hold: None,
                        notifications_read_through,
                        stale: false,
                        blocked,
                    })
                    .into_response()
                }
                // The host is up and says this session is gone: it was deleted
                // between the last cache refresh and now, so 404 is the truth
                // rather than the stale row.
                None => http_error(no_such_session()),
            }
        }
        Err(e) => http_error(e),
    }
}

/// The body of `POST /api/sessions/{id}/restart`.
///
/// There is no mode: a restart always resumes the session's own
/// conversation, and the supervisor refuses one whose CURRENT offer is not
/// Resume. A `mode` field, which old browser pages sent, is ignored like any other
/// unknown field, which is harmless because the only mode that could still
/// succeed was `resume`.
///
/// `stop_if_running` defaults to false, the safe direction: an old-shaped
/// or hand-written body never kills a live agent by omission.
#[derive(Deserialize)]
pub(crate) struct RestartReq {
    /// The agent shown when the user chose Restart, even for an unedited launch.
    expected_agent_instance: Option<String>,
    /// The matching inspection travels even if there was no active goal.
    goal_consent: Option<ResumeGoalInspection>,
    /// A row the marked bar queued must still be eligible at its turn.
    #[serde(default)]
    bulk: bool,
    /// The connection the edited launch was sent for. It also fences the request that asks for approval, so the
    /// refusal can witness which connection asked.
    #[serde(default)]
    expected_incarnation: Option<u64>,
    /// A one-time named target, offered only with an agent launch edit.
    conversation: Option<String>,
    #[serde(default)]
    stop_if_running: bool,
    /// Restart with an agent launch's changed choices; the helm composes
    /// the new commands. Exclusive with `with_command`.
    #[serde(default)]
    with: Option<farhelm_proto::LaunchSelection>,
    /// Restart with a command launch's changed command, resume command,
    /// and YOLO assertion. Exclusive with `with`.
    #[serde(default)]
    with_command: Option<farhelm_proto::CommandLaunch>,
    /// Restart with a YOLO selection even though the host asks before YOLO launches; see
    /// [`CreateReq`]'s field of the same name.
    #[serde(default)]
    confirm_yolo: bool,
}

/// Mirror the two launcher bodies so inspection applies their normal
/// decoding and cannot accept a precompiled command from a client.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum InspectResumeGoalReq {
    Create {
        request: Box<CreateReq>,
    },
    Restart {
        session_id: String,
        request: Box<RestartReq>,
    },
}

/// The lookup is a cancellable read. Each mutation compiles again and
/// checks that this is still the destination and launch the user saw.
pub(crate) async fn inspect_resume_goal(
    State(state): State<Arc<AppState>>,
    axum::Json(req): axum::Json<InspectResumeGoalReq>,
) -> impl IntoResponse {
    match resolve_resume_goal(&state, req).await {
        Ok(result) => axum::Json(result).into_response(),
        Err(error) => http_error(error),
    }
}

/// Resolve a named create (including the create half of Replace with)
/// or route a Restart by its full session reference. A session-owned
/// host can be inspected here because Replace with keeps its destination.
/// Launch admission, including the YOLO question, still runs at dispatch.
async fn resolve_resume_goal(
    state: &AppState,
    req: InspectResumeGoalReq,
) -> anyhow::Result<ResumeGoalInspection> {
    let (claim, client, session_id, cwd, launch, conversation) = match req {
        InspectResumeGoalReq::Create { mut request } => {
            if request.github_checkout.is_some() || request.conversation.is_none() {
                return Err(invalid_request(
                    "Choose a saved conversation in an existing folder.".into(),
                ));
            }
            let (launch, _) = create_mode(&state.store, &mut request).await?;
            let (claim, client) = host_client(state, create_host(state, request.host)?).await?;
            crate::precondition::incarnation_holds(&claim, request.expected_incarnation)?;
            (
                claim,
                client,
                None,
                Some(request.cwd),
                Some(launch),
                request.conversation,
            )
        }
        InspectResumeGoalReq::Restart {
            session_id,
            request,
        } => {
            let key = resolve_session_ref(state, &session_id).await?;
            let edit = restart_edit(request.with, request.with_command)?;
            let launch = resolve_restart_edit(state, edit, request.conversation.as_deref()).await?;
            let (claim, client, source) = restart_source(state, &key).await?;
            crate::precondition::incarnation_holds(&claim, request.expected_incarnation)?;
            if let Some(source) = source.as_ref() {
                require_restartable_launch(
                    source,
                    "use Replace with to choose another agent or command",
                    None,
                )?;
                check_launch_endpoint(state, claim.host, source).await?;
            }
            (
                claim,
                client,
                Some(key.session_id),
                None,
                launch,
                request.conversation,
            )
        }
    };
    if let Some(launch) = &launch {
        check_launch_endpoint(state, claim.host, launch).await?;
    }
    let (with, named_start) = resolve_resume_target(state, &claim, launch, conversation).await?;
    inspect_resume_goal_on_host(
        &claim,
        &client,
        session_id,
        cwd,
        named_start,
        with.map(TrustResolvedLaunch::into_launch),
    )
    .await
}

/// Leave the inspection flag clear for launcher edits that may still
/// need confirmation (R-6HNVR).
async fn inspect_resume_goal_on_host(
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    session_id: Option<String>,
    cwd: Option<String>,
    named_start: Option<farhelm_proto::NamedConversationStart>,
    with: Option<SessionLaunch>,
) -> anyhow::Result<ResumeGoalInspection> {
    inspect_goal(claim, client, session_id, cwd, named_start, with, false).await
}

/// Pass the authorized launch in `with`, even on plain Restart (R-6HNVR).
/// A different session that captured the same thread may use a different wrapper.
pub(crate) async fn inspect_authorized_resume_goal_on_host(
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    session_id: Option<String>,
    cwd: Option<String>,
    named_start: Option<farhelm_proto::NamedConversationStart>,
    with: Option<SessionLaunch>,
) -> anyhow::Result<ResumeGoalInspection> {
    inspect_goal(claim, client, session_id, cwd, named_start, with, true).await
}

/// Bind the supervisor's answer to the connection that supplied it.
/// A failed goal probe yields Unknown on that host. Without a reply we
/// have no verified thread or launch to ask about, so refuse the attempt.
async fn inspect_goal(
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    session_id: Option<String>,
    cwd: Option<String>,
    named_start: Option<farhelm_proto::NamedConversationStart>,
    with: Option<SessionLaunch>,
    use_authorized_launch: bool,
) -> anyhow::Result<ResumeGoalInspection> {
    let inspection = within_host_read_bound(client.inspect_resume_goal(
        session_id,
        cwd,
        named_start,
        with,
        use_authorized_launch,
    ))
    .await
    .context(crate::agent_requests::ReadOnlyPhase(
        "checking the conversation's goal",
    ))?;
    Ok(ResumeGoalInspection {
        host: claim.host,
        incarnation: claim.incarnation,
        entry_uuid: claim.entry_uuid.clone(),
        identity: claim.identity.clone(),
        inspection,
    })
}

/// Check the facts the helm owns before forwarding a goal decision. The
/// supervisor checks the stored launch, capture and goal under its own
/// lifecycle claim. The inspection never supplies a command to run.
fn check_goal_consent(
    claim: &manager::SessionClaim,
    answer: Option<ResumeGoalInspection>,
    expected_launch: Option<&SessionLaunch>,
    proposed: Option<&SessionLaunch>,
    named: Option<&farhelm_proto::NamedConversationStart>,
    restart: bool,
) -> anyhow::Result<Option<ResumeGoalConsent>> {
    let changed = || {
        SupervisorError::helm(
            ErrorKind::Conflict,
            "The host, launch or conversation changed. Check the goal again before resuming."
                .into(),
        )
    };
    let Some(answer) = answer else {
        if (restart || named.is_some())
            && proposed
                .or(expected_launch)
                .is_some_and(|launch| launch.agent_kind().requires_goal_inspection())
        {
            return Err(changed().into());
        }
        return Ok(None);
    };
    let inspected = answer.inspection;
    if answer.host != claim.host
        || answer.incarnation != claim.incarnation
        || answer.entry_uuid != claim.entry_uuid
        || answer.identity != claim.identity
        || !inspected.launch.agent_kind().requires_goal_inspection()
        || restart != inspected.expected_launch.is_some()
        || (!restart && named.is_none())
        || expected_launch
            .is_some_and(|expected| Some(expected) != inspected.expected_launch.as_ref())
        || proposed.or(inspected.expected_launch.as_ref()) != Some(&inspected.launch)
        || named.is_some_and(|target| target.conversation != inspected.thread_id)
    {
        return Err(changed().into());
    }
    Ok(Some(inspected))
}

/// Both inspection and dispatch must reject ambiguous edits before contacting the host.
fn restart_edit(
    with: Option<farhelm_proto::LaunchSelection>,
    command: Option<farhelm_proto::CommandLaunch>,
) -> anyhow::Result<Option<LaunchRequest>> {
    match (with, command) {
        (None, None) => Ok(None),
        (Some(selection), None) => Ok(Some(LaunchRequest::Agent { selection })),
        (None, Some(command)) => Ok(Some(LaunchRequest::Command(command))),
        (Some(_), Some(_)) => Err(invalid_request(
            "a restart names at most one of with or with_command".into(),
        )),
    }
}

/// `POST /api/sessions/{id}/restart` — relaunch the session's agent
/// (R-8NVQA's restart; the resume offered when opening an interrupted
/// session is this same operation, not a separate one).
///
/// The restart fields pass through unchanged, including the refusals that
/// carry this endpoint's real contract: a session that cannot currently resume
/// its conversation and a working agent without `stop_if_running` both come back
/// as 409s through `http_error`, and a vanished working directory as a 400
/// naming the directory. The resulting `SessionInfo` is the same shape
/// `POST /api/sessions` answers with, allowing a caller to re-render the row
/// without listing again. Routed by owner like every other lifecycle
/// operation, so a session on a non-connected host is refused with that
/// host's state named rather than reaching a supervisor at all.
///
/// A lost or unusable answer after dispatch gives a 500 marked
/// [`HelmMarker::RestartUnconfirmed`]. The app can then distinguish a
/// completed wait from the helm's deadline, when work continues (R-JEEEJ).
pub(crate) async fn restart_session(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(req): axum::Json<RestartReq>,
) -> impl IntoResponse {
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    let with = match restart_edit(req.with, req.with_command) {
        Ok(edit) => edit,
        Err(error) => return http_error(error),
    };
    await_session_action(Arc::clone(&state), LateAction::Restart, false, async move {
        let title = listed_title(&state, &key).await;
        match resolve_and_restart_session(
            &state,
            RestartTarget {
                key: &key,
                expected_agent_instance: req.expected_agent_instance,
                goal_consent: req.goal_consent,
                bulk: req.bulk,
                expected_incarnation: req.expected_incarnation,
            },
            req.stop_if_running,
            with,
            req.confirm_yolo,
            None,
            req.conversation,
        )
        .await
        .and_then(session_reply)
        {
            Ok(response) => (response, None, Some(key)),
            Err(e) if e.is::<RestartRegistrationMissing>() => {
                let (mut response, report, success) =
                    action_failure(key, Some(id), title, LateAction::Restart, missing_agent());
                let (name, value) = HelmMarker::RestartRegistrationMissing.header();
                response
                    .headers_mut()
                    .insert(name, HeaderValue::from_static(value));
                (response, report, success)
            }
            Err(error) => action_failure(key, Some(id), title, LateAction::Restart, error),
        }
    })
    .await
}

/// Keep an agent's approval tied to the connection, agent and launch it described.
///
/// Owner resolution can see a reconnect even after the relay's last
/// check. Compare the connection again on the dispatch path (R-VRPSF).
/// `stop_if_running` deliberately reaches the supervisor unchanged:
/// it alone can revalidate the current offer and liveness immediately before
/// destructive work. So does `expected_launch`, the stored launch an agent's
/// approval card showed. The GUI sends its own launch precondition inside
/// `goal_consent` when resuming can start autonomous work. Only the
/// supervisor can compare either one with the stored launch under the
/// claim that keeps a Restart with from landing in between.
pub(crate) async fn do_restart_session(
    state: &AppState,
    key: &store::SessionKey,
    stop_if_running: bool,
    approved_incarnation: u64,
    expected_launch: farhelm_proto::SessionLaunch,
    goal_consent: Option<ResumeGoalInspection>,
    expected_agent_instance: Option<String>,
) -> anyhow::Result<(manager::SessionClaim, farhelm_proto::SessionInfo)> {
    resolve_and_restart_session(
        state,
        RestartTarget {
            key,
            expected_agent_instance,
            goal_consent,
            bulk: false,
            expected_incarnation: Some(approved_incarnation),
        },
        stop_if_running,
        None,
        false,
        Some(expected_launch),
        None,
    )
    .await
}

/// A session key survives both reconnects and agent changes. A decision
/// about an agent survives only the former, and only without an incarnation.
struct RestartTarget<'a> {
    expected_agent_instance: Option<String>,
    goal_consent: Option<ResumeGoalInspection>,
    key: &'a store::SessionKey,
    bulk: bool,
    expected_incarnation: Option<u64>,
}

/// Only a local catalog miss on the edit warrants the Add custom agent
/// offer. A supervisor can send the same status and words (R-YFS7C).
#[derive(Debug, thiserror::Error)]
#[error("missing custom agent registration for Restart with…")]
struct RestartRegistrationMissing;

/// Only a Restart handed to the writer can leave the agent's fate open
/// (R-JEEEJ). Keep the transport error underneath so late notices and
/// the agent relay can still classify it independently (R-MBTTZ).
#[derive(Debug, thiserror::Error)]
#[error("The host didn't confirm the restart")]
pub(crate) struct RestartUnconfirmed;

/// Apply at the mutating call alone. A lost preliminary read would
/// otherwise look just like a lost Restart.
fn mark_unanswered_restart(error: anyhow::Error) -> anyhow::Error {
    if sent_without_answer(&error) {
        error.context(RestartUnconfirmed)
    } else {
        error
    }
}

/// Resolve a restart's optional edit and selector before the typed dispatch tail.
///
/// Only the client supplies the selector. Agent and plain restarts continue
/// through the value-less wrapper, with their existing identity proof gates.
/// Local validation precedes routing; destination trust precedes the final
/// selector construction. Keeping those phases here preserves their distinct
/// refusal precedence without making dispatch accept an unresolved launch.
async fn resolve_and_restart_session(
    state: &AppState,
    target: RestartTarget<'_>,
    stop_if_running: bool,
    with: Option<LaunchRequest>,
    confirm_yolo: bool,
    expected_launch: Option<farhelm_proto::SessionLaunch>,
    conversation: Option<String>,
) -> anyhow::Result<(manager::SessionClaim, farhelm_proto::SessionInfo)> {
    let RestartTarget {
        key,
        expected_agent_instance,
        goal_consent,
        bulk,
        expected_incarnation,
    } = target;
    // Both the GUI's edited restart and the agent's plain one enter here.
    let _mutation = state.manager.activity().mutation(key.host);
    let id = key.session_id.as_str();
    let with = resolve_restart_edit(state, with, conversation.as_deref()).await?;
    let (claim, client, source) = restart_source(state, key).await?;
    crate::precondition::incarnation_holds(&claim, expected_incarnation)?;
    if let Some(launch) = with
        .as_ref()
        .or(expected_launch.as_ref())
        .or(source.as_ref())
    {
        check_launch_endpoint(state, claim.host, launch).await?;
    }
    // Even a valid edit cannot change the agent type on Restart with.
    // If the cache lacks the row, the supervisor still enforces that rule
    // and requires a resumable launch for plain Restart.
    if let Some(source) = source.as_ref() {
        require_restartable_launch(
            source,
            "use Replace with to choose another agent or command",
            None,
        )?;
    }
    let (with, named_start) = resolve_resume_target(state, &claim, with, conversation).await?;
    let needs_check = source
        .as_ref()
        .is_some_and(|launch| launch.agent_kind().requires_goal_inspection());
    // A batch has no per-session answer. Inspect each marked row only
    // when its turn arrives and forward only an inactive observation.
    let goal_consent = if bulk && needs_check {
        Some(inspect_bulk_restart(&claim, &client, id).await?)
    } else {
        goal_consent
    };
    let goal_consent = check_goal_consent(
        &claim,
        goal_consent,
        expected_launch.as_ref().or(source.as_ref()),
        with.as_ref().map(TrustResolvedLaunch::as_launch),
        named_start.as_ref(),
        true,
    )?;
    let session = do_restart_session_named(
        state,
        &claim,
        &client,
        id,
        RestartSpec {
            expected_agent_instance,
            source,
            bulk,
            stop_if_running,
            with,
            confirm_yolo,
            expected_launch,
            named_start,
            goal_consent,
        },
    )
    .await?;
    Ok((claim, session))
}

/// An inconclusive probe and a lost reply both leave the session out of
/// the batch. Only restarting this row individually can ask for consent.
async fn inspect_bulk_restart(
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    id: &str,
) -> anyhow::Result<ResumeGoalInspection> {
    let skipped = || {
        SupervisorError::helm(
            ErrorKind::Conflict,
            "The conversation may have an active goal. Use Restart on this session alone.".into(),
        )
    };
    let answer = inspect_resume_goal_on_host(claim, client, Some(id.to_owned()), None, None, None)
        .await
        .map_err(|_| skipped())?;
    if answer.inspection.goal.requires_consent() {
        return Err(skipped().into());
    }
    Ok(answer)
}

/// A malformed edit is the caller's to fix wherever the session lives.
/// Validate before routing and build the final argv once trust is known.
async fn resolve_restart_edit(
    state: &AppState,
    with: Option<LaunchRequest>,
    conversation: Option<&str>,
) -> anyhow::Result<Option<SessionLaunch>> {
    let with = match with {
        Some(request) => Some(
            resolve_registered_launch(&state.store, request, || RestartRegistrationMissing.into())
                .await?
                .0,
        ),
        None => None,
    };
    if let Some(value) = conversation {
        let launch = with.as_ref().ok_or_else(|| {
            invalid_request("a named restart requires Restart with an agent launch".into())
        })?;
        launches::named_start(launch, value.to_owned()).map_err(invalid_request)?;
    }
    Ok(with)
}

/// Use the same destination trust for the inspection and the eventual
/// launch. Plain Restart has no edit and retains its stored trust.
async fn resolve_resume_target(
    state: &AppState,
    claim: &manager::SessionClaim,
    with: Option<SessionLaunch>,
    conversation: Option<String>,
) -> anyhow::Result<(
    Option<TrustResolvedLaunch>,
    Option<farhelm_proto::NamedConversationStart>,
)> {
    let with = match with {
        Some(launch) => Some(
            normalize_launch_workspace_trust(
                state,
                launch,
                TrustDestination::for_host(claim.is_session_owned),
            )
            .await?,
        ),
        None => None,
    };
    let named_start = conversation
        .map(|value| {
            let launch = with.as_ref().ok_or_else(|| {
                invalid_request("a named restart requires Restart with an agent launch".into())
            })?;
            launches::named_start(launch.as_launch(), value).map_err(invalid_request)
        })
        .transpose()?;
    Ok((with, named_start))
}

/// Inputs whose local validation and workspace policy are fixed for dispatch.
///
/// `with = None` is plain Restart and carries no new launch. `expected_launch`
/// is instead the stored launch shown on an agent's approval card: it remains
/// raw because the supervisor compares it, rather than starting it as an edit.
struct RestartSpec {
    expected_agent_instance: Option<String>,
    /// Plain Restart has no edit. Keep the original selection for the
    /// policy check after any intervening goal inspection.
    source: Option<SessionLaunch>,
    goal_consent: Option<ResumeGoalConsent>,
    bulk: bool,
    stop_if_running: bool,
    with: Option<TrustResolvedLaunch>,
    confirm_yolo: bool,
    expected_launch: Option<SessionLaunch>,
    named_start: Option<farhelm_proto::NamedConversationStart>,
}

/// Guard and send a restart on the same connection that supplied its host claim.
///
/// Replacement launches arrive only after an explicit workspace policy; this
/// boundary still owns the existing YOLO check and reply publication. Borrowing
/// the captured claim/client adds no routing read or host-removal lock. The
/// supervisor remains responsible for revalidating consent and live state.
async fn do_restart_session_named(
    state: &AppState,
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    id: &str,
    spec: RestartSpec,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    let RestartSpec {
        expected_agent_instance,
        source,
        goal_consent,
        bulk,
        stop_if_running,
        with,
        confirm_yolo,
        expected_launch,
        named_start,
    } = spec;
    // Restart WITH a new launch is a new launch choice, so it gets the
    // same YOLO check a create does; a plain restart relaunches a choice
    // already made and does not (see `yolo_guard`).
    let is_yolo = with
        .as_ref()
        .is_some_and(|launch| crate::yolo_guard::create_is_yolo(launch.as_launch()));
    crate::yolo_guard::check(state, claim.host, is_yolo, confirm_yolo).await?;
    let setup_persistent_hooks = state.store.agent_hook_setup_opt_ins().await?;
    let extra_instructions = launch_instructions(state).await;
    if let Some(launch) = with
        .as_ref()
        .map(TrustResolvedLaunch::as_launch)
        .or(expected_launch.as_ref())
        .or(source.as_ref())
    {
        check_claude_dispatch(state, claim.host, launch).await?;
    }
    // The supervisor compares this under its lifecycle claim. A missing
    // cache row or a changed launch must never let a plain Restart skip
    // the SDK opt-in. Keep an agent card's stronger original expectation.
    let expected_launch = expected_launch.or_else(|| {
        source.filter(|launch| {
            launch
                .agent_selection()
                .is_some_and(|s| s.harness.requires_claude_consent())
        })
    });
    let before = state.manager.cache_epoch(claim);
    let session = client
        .restart_session_with_hook_setup(
            id,
            bulk,
            stop_if_running,
            with.map(TrustResolvedLaunch::into_launch),
            expected_launch,
            named_start,
            goal_consent,
            setup_persistent_hooks,
            extra_instructions,
            expected_agent_instance.clone(),
        )
        .await
        .map_err(mark_unanswered_restart)?;
    // A restarted agent starts over, so whatever it said it was blocked on is
    // gone with the run that said it (R-KAMR0).
    crate::attention::clear_stopped_agent(
        state,
        &store::SessionKey::new(claim.host, id),
        expected_agent_instance.as_deref(),
    )
    .await;
    // Cache publication is best effort; the supervisor's successful reply stands.
    record_sample(state, claim, &session, manager::Sample::Restart(before)).await;
    Ok(session)
}

/// The extra instructions a create or Restart sends its agent now: the blocked-agent instruction while Settings asks
/// agents to notify when blocked (`farhelm_proto::ntfy::blocked_instructions`), with or without ntfy, read at the
/// moment of the launch, so a session started or restarted after a save gets the saved choice and earlier sessions keep
/// what they started with. A settings read that fails sends none rather than failing the launch: the instruction is a
/// nicety, the launch is not.
pub(crate) async fn launch_instructions(state: &AppState) -> Option<String> {
    match state.store.ntfy_config().await {
        Ok(config) => farhelm_proto::ntfy::blocked_instructions(&config.settings),
        Err(error) => {
            tracing::warn!(%error, "could not read ntfy alert settings; starting the agent without blocked instructions");
            None
        }
    }
}

/// The body of `POST /api/sessions/{id}/rename`: the verb-POST convention
/// `/stop` and `/restart` already use (PLAN_M5.md item 4), rather than a
/// PATCH with a partial `SessionInfo` — there is exactly one field to
/// change, and a verb route says so without inventing a partial-update
/// shape this API has nowhere else.
///
/// `title` has no default and no client-side shape check: an absent field
/// is a 422 from axum's `Json` extractor (a body that parses as JSON but
/// fails to deserialize into this struct — axum 0.8's
/// `JsonRejection::JsonDataError` status, distinct from the 400 a body
/// that is not even valid JSON gets) before this handler ever runs, and
/// every value that DOES parse — including control characters and the
/// empty string — is forwarded as-is (see `rename_session`'s docs for why
/// this handler does not pre-filter what only the supervisor is
/// authoritative over).
#[derive(Deserialize)]
pub(crate) struct RenameReq {
    title: String,
}

/// Route to `id`'s owning host, ask it to change the title, and record the
/// fresh reply — the sequence [`rename_session`] below and the agent relay's
/// `Rename` verb (`agent_requests::HelmAgentRequests::handle`) both need.
/// `title` reaches `SupervisorClient::rename_session` VERBATIM, with no trimming or
/// validation on this side (see [`rename_session`]'s own docs for why).
///
/// Returns the [`manager::SessionClaim`] alongside the fresh
/// `SessionInfo` so a caller that must name the OWNING HOST — the agent
/// relay's reply needs it for `AgentSession::host` — is not forced to
/// re-route just to learn what this call already knew. The REST handler
/// likewise uses its captured entry prefix when projecting the reply.
pub(crate) async fn do_rename_session(
    state: &AppState,
    key: &store::SessionKey,
    title: &str,
    expected_title: Option<&str>,
) -> anyhow::Result<(manager::SessionClaim, farhelm_proto::SessionInfo)> {
    let _mutation = state.manager.activity().mutation(key.host);
    let (claim, client) = route_active_session(state, key).await?;
    let before = state.manager.cache_epoch(&claim);
    let session = client
        .rename_session(&key.session_id, title, expected_title)
        .await?;
    // Cache publication is best effort; the supervisor's successful reply stands.
    record_sample(state, &claim, &session, manager::Sample::Rename(before)).await;
    Ok((claim, session))
}

/// `POST /api/sessions/{id}/rename` — R-6YE9T's rename verb (PLAN_M5.md
/// item 4).
///
/// The title is passed through deliberately: the supervisor is the sole
/// authority on what title is acceptable — control characters are refused,
/// and a title over the 64 KiB field cap is refused, but every value that
/// clears both (including an explicit empty title) is accepted. A helm-side
/// title check would only be a second copy of that rule with its own chance
/// to drift. Refusals retain the ordinary `ErrorKind`→status mapping,
/// and the fresh reply matches `get_session`'s and `restart_session`'s shape
/// so a caller can re-render the row without listing again.
pub(crate) async fn rename_session(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    reply: Option<axum::Extension<crate::ui_channel::RenameReply>>,
    axum::Json(req): axum::Json<RenameReq>,
) -> axum::response::Response {
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    await_session_action_with_reply(
        Arc::clone(&state),
        LateAction::Rename,
        false,
        reply.map(|axum::Extension(reply)| reply),
        async move {
            let title = listed_title(&state, &key).await;
            match do_rename_session(&state, &key, &req.title, None)
                .await
                .and_then(session_reply)
            {
                Ok(response) => (response, None, Some(key)),
                Err(error) => action_failure(key, Some(id), title, LateAction::Rename, error),
            }
        },
    )
    .await
}

/// How long the GUI's session and terminal tab actions wait for the host
/// before answering that it did not answer in time (R-JEEEJ).
/// The launcher's host reads wait as long (see
/// [`within_host_read_bound`]). The host management routes that can wait as
/// long use the same bound: a host probe, an Update's plan, an uninstall's
/// plan, and a destination or alias change (see
/// [`within_host_reply_bound_saying`]). Cache clears use this bound too
/// (R-A8EQ9). A credential replacement waits as long for delivery to
/// hosts, and reports the hosts
/// it has not reached by then as not delivered rather than refusing, since the
/// value is already saved (`crate::credentials::save`).
///
/// A command on the GUI's ordered lane can hold the next one up to this bound.
/// The others (a session's Delete or Stop, a host probe and the plans of an
/// Update and an Uninstall, among them) hold only their own control. Twenty
/// seconds is several times what a responsive host takes for each of these,
/// even over SSH (a Restart or Replace launches an agent and a Replace then
/// deletes the source, which normally ends well inside it), and still well
/// under the GUI's own watchdog, which treats a command left unanswered for
/// longer as a broken channel and resets the window. For the changes (every
/// route but the reads), the host request itself is not cancelled: it carries
/// on. The pushed session list shows changes to sessions when they land.
/// A read is dropped at the bound, since nothing is left to finish.
///
/// What a caller must not assume from the timeout reply: that the work
/// finished, failed, or did not start. The next command the channel admits
/// can therefore run while the timed-out one is still going. The desktop app,
/// these routes' only client, sends no intent keys (a settled decision: the
/// GUI writes no retry keys), so a Replace the user sends again after a
/// timed-out one may leave a duplicate replacement. That risk is accepted
/// rather than guarded here. The task for a Replace or the Delete of one
/// session saves any cleanup notice whenever it ends ([`crate::notices::persist_cleanup_notice`]).
/// [`await_session_action`] handles the late outcomes covered by R-068V0,
/// including failures and a plain Stop's notice about tabs it could not close or check.
///
/// The trash routes are bounded too: a listing drops its read, and a cleanup
/// runs on past the bound, the checkouts a late answer accepts showing in
/// Trash rather than the session list, while a late answer's refusal reasons
/// reach nobody (`list_checkout_trash`, `delete_checkout_trash`).
///
/// So are Settings → Containers' routes and host removal (decided by the
/// migration's orchestrator on 2026-11-15, under its rule that every
/// host-waiting route the GUI sends is bounded): the leftover listing asks
/// the container hosts concurrently and drops its read at the bound, a
/// leftover's cleanup runs on past the bound and shows in the list's next
/// read, and removing a host whose removal deletes its machine carries on,
/// the host leaving the hosts list once it succeeds and staying listed if
/// it fails (R-3575J). See `environment::podman::list_leftovers`,
/// `delete_leftover` and `hosts::remove_host`. The Tensorlake settings
/// routes that wait on Tensorlake's API use the same bound (R-E34X2).
///
/// So is a recipe's Delete, whose cleanup waits on Tensorlake and on container
/// hosts: once its cleanup has started, it replies that the deletion carries
/// on, and the recipe leaves the recipe list once it is deleted
/// (`crate::environment::recipes::delete_recipe`).
///
/// So is Settings' Create SSH key, which waits on a local `ssh-keygen` rather
/// than on a host: a generation still running at the bound carries on, and
/// the settings read shows the key once it is in place
/// (`crate::tensorlake::create_ssh_key`).
///
/// So is turning lingering on for a container host, which carries on past the
/// bound: a late success starts the check that clears the warning, and a late
/// refusal reaches only the log (`crate::hosts::enable_lingering`).
///
/// So are Suspend, Resume and both forms of Stop and suspend
/// (`crate::tensorlake::lifecycle::suspend` and `resume`,
/// `sandbox::stop_and_suspend` and `sandbox::host_stop_and_suspend`). A
/// Tensorlake Resume can wait two minutes, a container waits on commands
/// on its host, and Stop and suspend can spend the whole bound on Stop
/// (decided by the migration's orchestrator on 2026-11-15, in place of the
/// accepted form, since their outcome already lands in the pushed host
/// state). The host's state in the hosts and session lists shows the result
/// of the lifecycle change. Stop and suspend has one bound over both steps and
/// marks the deadline reply so the client can distinguish it from a Stop
/// timeout reported by the supervisor.
///
/// So are both of the user's environment Deletes and the Retry of a failed
/// destruction (`DELETE /api/sessions/{id}` with `delete_environment_session`
/// or `delete_sandbox`, `sandbox::retry_environment_delete`; decided by the
/// GPUI migration's orchestrator on 2026-11-16, under the maintainer's
/// preference for bounded replies). The environment Delete of one session
/// can wait a minute for its host's turn and four for the environment's own
/// Farhelm, and the other two make host removal's provider calls. Each
/// carries on past the bound: the session list shows a late `Deleted`, and
/// the host's state a late seal, destruction or Retry. The notices bell gives
/// the reason when the Delete of one session fails late or cannot be
/// confirmed. See R-3575J for a whole-environment Delete. What the bound
/// gives up is a late reply's own content, such as the count of sessions
/// an environment keeps or a late "nothing decided" marker.
///
/// Only the HTTP routes are bounded. Every other caller of the shared work
/// (`do_delete_session`, `do_rename_session`, `do_stop_session`,
/// `do_replace_session`, the restart's, `create_session_request`,
/// `preview_github_checkout` and `environment::lifecycle::change_with_manager`),
/// such as the supervisor relay agents use, an environment's first session or
/// the automatic start of a stopped container, keeps its own waiting behavior
/// unchanged.
pub(crate) const HOST_REPLY_BOUND: std::time::Duration = std::time::Duration::from_secs(20);

/// The reply and the two optional pieces the helm publishes only if late
/// (R-CN3XF). A partial Stop supplies both a report and a success key.
/// A successful removal, tab close or create supplies neither, since
/// the list itself shows the change.
pub(crate) type ActionReply = (
    axum::response::Response,
    Option<LateReport>,
    Option<store::SessionKey>,
);

/// Answer at the helm's deadline even if the action is still pending (R-JEEEJ).
/// Router ownership keeps this wait alive across disconnects. The task
/// started here keeps the work alive even after the route has answered.
///
/// Only expiry commits us to publishing the late outcome. The work can't
/// tell whether its reply won that race, even when it returned a 504.
pub(crate) async fn await_session_action(
    state: Arc<AppState>,
    action: LateAction,
    environment_delete: bool,
    work: impl std::future::Future<Output = ActionReply> + Send + 'static,
) -> axum::response::Response {
    await_session_action_with_reply(state, action, environment_delete, None, work).await
}

/// The Rename editor also needs the outcome of its particular Save.
/// Plain HTTP requests have no channel to report it on.
async fn await_session_action_with_reply(
    state: Arc<AppState>,
    action: LateAction,
    environment_delete: bool,
    rename: Option<crate::ui_channel::RenameReply>,
    work: impl std::future::Future<Output = ActionReply> + Send + 'static,
) -> axum::response::Response {
    let (send, late) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        let (response, report, success) = work.await;
        let _ = send.send((report, success));
        response
    });
    let (mut response, expired) = await_reply_or_expiry(task, || {
        if environment_delete {
            sandbox::environment_session_delete_carries_on()
        } else {
            still_running_text(action)
        }
    })
    .await;
    if expired {
        // Environment Delete keeps its own waiting line (R-1CJK0).
        if !environment_delete {
            let (name, value) = HelmMarker::HostReplyBound.header();
            response
                .headers_mut()
                .insert(name, HeaderValue::from_static(value));
        }
        // Reserve before answering. The next Save can start as soon as
        // we reply, while the late tasks can finish in either order.
        if let Some(reply) = &rename {
            reply.reserve();
            state.manager.events().bump();
        }
        tokio::spawn(async move {
            if let Ok((report, success)) = late.await {
                // Saving a notice can wake the feed. Publish a failure
                // first, even if the notice itself can't be saved.
                if let (Some(reply), Some(report)) = (&rename, &report) {
                    reply.finish(Some(crate::notices::bounded_late_text(&report.detail)));
                }
                if let Some(report) = report {
                    retain_late_report(&state, report).await;
                }
                // The operation already updated the cache (R-86HKJ). Only
                // success advances the row, even if a failure notice was lost.
                if let Some(key) = success {
                    record_late_success(&state, &key, action).await;
                    if let Some(reply) = rename {
                        reply.finish(None);
                    }
                }
                state.manager.events().bump();
            }
        });
    }
    response
}

/// Bound the reply for work whose caller supplies its own timeout text.
///
/// The host management routes the GUI sends (a host probe, an Update's plan,
/// an uninstall's plan, a destination or alias change waiting for a setup or
/// Update to finish) can wait on a host for longer than the UI channel
/// tolerates, and each one's eventual outcome shows in a different place: the
/// hosts list, or nowhere, when the user simply has to try again; the other
/// routes that use it, such as a recipe's Delete, are listed under
/// [`HOST_REPLY_BOUND`]. `timed_out` is the whole message the 504 carries, and
/// it is the caller's because only the caller knows which.
///
/// A failure the work produces after the 504 went out reaches nobody through
/// the reply, so it is logged with its status and the start of its text; the
/// caller's pushed state (the session or hosts list) shows whatever actually
/// happened. Work that has to tell its sender why it failed records that
/// itself before it returns, as a Resume carrying a request tag does on its
/// host's entry in the hosts list (`crate::tensorlake::lifecycle::bounded`).
/// Session actions use [`await_session_action`] to report only late problems.
pub(crate) async fn within_host_reply_bound_saying(
    work: impl std::future::Future<Output = axum::response::Response> + Send + 'static,
    timed_out: String,
) -> axum::response::Response {
    await_host_reply(tokio::spawn(work), timed_out, None).await
}

/// Stop and suspend needs to distinguish the helm's expired wait from a 504
/// returned by the Stop itself. Only the reply owned by this wait gets the
/// marker.
async fn within_host_reply_bound_marked(
    work: impl std::future::Future<Output = axum::response::Response> + Send + 'static,
    timed_out: String,
    marker: HelmMarker,
) -> axum::response::Response {
    await_host_reply(tokio::spawn(work), timed_out, Some(marker)).await
}

/// Only the deadline reply gets the caller's marker. Session and tab actions
/// need the expiry decision for late notices too, so they use
/// [`await_session_action`] instead.
async fn await_host_reply(
    task: tokio::task::JoinHandle<axum::response::Response>,
    timed_out: String,
    timeout_marker: Option<HelmMarker>,
) -> axum::response::Response {
    let (mut response, expired) = await_reply_or_expiry(task, || timed_out).await;
    if expired && let Some(marker) = timeout_marker {
        let (name, value) = marker.header();
        response
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    response
}

/// The wait under every bounded route, answering with the reply and whether
/// [`HOST_REPLY_BOUND`] expired, in which case the reply is the helm's own 504
/// and the work goes on.
///
/// The status alone cannot tell a caller which it got, since the work can
/// answer in time with a 504 of its own (a supervisor's `Timeout` refusal).
/// Choose the text only at expiry so host removal can use what it learned
/// about the host under the provisioning lock.
pub(crate) async fn await_reply_or_expiry(
    mut task: tokio::task::JoinHandle<axum::response::Response>,
    timed_out: impl FnOnce() -> String,
) -> (axum::response::Response, bool) {
    match tokio::time::timeout(HOST_REPLY_BOUND, &mut task).await {
        Ok(Ok(response)) => (response, false),
        Ok(Err(join)) if join.is_panic() => std::panic::resume_unwind(join.into_panic()),
        Ok(Err(join)) => (
            http_error(anyhow::anyhow!("the request's task was cancelled: {join}")),
            false,
        ),
        Err(_elapsed) => {
            tokio::spawn(log_late_failure(task));
            let response = http_error(anyhow::Error::new(SupervisorError::helm(
                ErrorKind::Timeout,
                timed_out(),
            )));
            (response, true)
        }
    }
}

/// Include enough of a late failure to diagnose it without logging an
/// arbitrarily large response from a supervisor. This does not escape the
/// text: a caller logs it with Debug formatting or through
/// [`manager::peer_text`].
fn log_excerpt(text: &str) -> String {
    text.chars().take(400).collect()
}

/// Log the eventual failure of work that outlasted the helm's reply bound.
/// The caller already has its reply, so for most work the helm's log is the
/// only place that gets the reason. See R-3575J for whole environments
/// and [`await_session_action`] for session actions (R-068V0).
async fn log_late_failure(task: tokio::task::JoinHandle<axum::response::Response>) {
    let response = match task.await {
        Ok(response) => response,
        Err(join) => {
            tracing::warn!(%join, "a request ended abnormally after the helm's deadline reply");
            return;
        }
    };
    let status = response.status();
    if status.is_success() {
        return;
    }
    let text = match axum::body::to_bytes(response.into_body(), 64 * 1024).await {
        // The reply can carry the supervisor's own words, and the log's formatter prints a field's text as it is, line
        // breaks and terminal escapes included (R-BN9KY). `log_excerpt` only shortens.
        Ok(bytes) => manager::peer_text(&log_excerpt(&String::from_utf8_lossy(&bytes))),
        Err(error) => format!("(its text could not be read: {error})"),
    };
    tracing::warn!(
        %status,
        reply = %text,
        "a request ended without success after the helm's deadline reply"
    );
}

/// Bound a read's wait on its host by [`HOST_REPLY_BOUND`], failing with a
/// timeout (a 504 through [`http_error`]) once it passes.
///
/// The read counterpart of [`await_session_action`], for the launcher's
/// host lookups (browse and the folder check, and the checkout preview) and
/// Settings → Containers' leftover listing. A read
/// leaves nothing to finish, so it is dropped rather than moved to a task of
/// its own: the routes that use this sit in the router's cancellable group,
/// where dropping the handler is already the contract, or are GETs, which the
/// owned group runs inline, so dropping one abandons nothing it owns.
/// Bounding it answers before the GUI's watchdog when a host never does, and
/// for the launcher's reads, which are ordered, keeps that host from holding
/// every later command behind it (R-FECK4).
pub(crate) async fn within_host_read_bound<T>(
    read: impl std::future::Future<Output = anyhow::Result<T>>,
) -> anyhow::Result<T> {
    within_host_read_bound_until(tokio::time::Instant::now() + HOST_REPLY_BOUND, read).await
}

/// [`within_host_read_bound`] ending at `deadline` instead of a bound from
/// now, for a route that spent part of its bound before asking the host (the
/// trash listing's wait for its host's trash gate).
pub(crate) async fn within_host_read_bound_until<T>(
    deadline: tokio::time::Instant,
    read: impl std::future::Future<Output = anyhow::Result<T>>,
) -> anyhow::Result<T> {
    match tokio::time::timeout_at(deadline, read).await {
        Ok(result) => result,
        Err(_elapsed) => Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Timeout,
            format!(
                "the host did not answer within {} seconds",
                HOST_REPLY_BOUND.as_secs()
            ),
        ))),
    }
}

/// The query string of `DELETE /api/sessions/{id}`.
///
/// The desktop app takes the preconditions from the row it showed
/// (R-9BG71), even with confirmations skipped. Forward every requested
/// check as one [`farhelm_proto::DeleteGuard`]. Omitting them all asks
/// for unconditional deletion. Environment deletion separately requires
/// one of the explicit confirmations below.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct DeleteQuery {
    /// Even a force-delete names the agent the confirmation described.
    expected_agent_instance: Option<String>,
    // Keep presence distinct from false. A confirmed force-delete has its
    // own query and must never silently discard another field of consent.
    only_if_nothing_alive: Option<bool>,
    only_if_agent_ended: Option<bool>,
    refuse_if_tabs_open: Option<bool>,
    /// Only the warning about a damaged record covers a surviving shell.
    #[serde(default)]
    force_damaged_records: bool,
    /// Required for a direct Error even on a connected environment's
    /// session Delete, where the warning covers every tab.
    failed_run: Option<farhelm_proto::FailedRun>,
    /// The caller showed the warned whole-environment confirmation (offered
    /// when the environment's own Farhelm cannot be asked). Omission must not
    /// let an ordinary session Delete destroy a machine.
    delete_sandbox: Option<bool>,
    /// The caller showed the environment Delete's confirmation, which states
    /// both outcomes (only this session, or this session and the whole
    /// environment if it is the last): ask the environment's own supervisor
    /// (`sandbox::delete_environment_session`). Only clients that show that
    /// confirmation send it; a plain DELETE of an environment session is
    /// still refused, so a client cannot reach a Delete it never warned
    /// about.
    delete_environment_session: Option<bool>,
}

impl DeleteQuery {
    /// Reject mixed consent before resolving the session or denying any
    /// of its pending approvals. Replace shares only the ordinary guards.
    fn guard(&self) -> anyhow::Result<farhelm_proto::DeleteGuard> {
        if self.force_damaged_records
            && (self.only_if_nothing_alive.is_some()
                || self.only_if_agent_ended.is_some()
                || self.refuse_if_tabs_open.is_some()
                || self.failed_run.is_some()
                || self.delete_sandbox.is_some()
                || self.delete_environment_session.is_some())
        {
            return Err(invalid_request(
                "Force-delete can't be combined with a running-state check or a sandbox or container delete.".into(),
            ));
        }
        delete_guard(
            self.only_if_nothing_alive.unwrap_or_default(),
            self.only_if_agent_ended.unwrap_or_default(),
            self.refuse_if_tabs_open.unwrap_or_default(),
            self.failed_run,
        )
    }

    /// Only the ordinary Delete handler may turn a supervisor refusal into
    /// an offer. Even there, a peer cannot ask again for consent the request
    /// already carries. The reason in the body is for display only (R-YFS7C).
    fn confirmation(
        &self,
        guard: farhelm_proto::DeleteGuard,
        error: &anyhow::Error,
    ) -> Option<HelmMarker> {
        if self.delete_environment_session == Some(true)
            || self.force_damaged_records
            || !crate::error_kind_is_a_supervisor_reply(error)
        {
            return None;
        }
        match crate::error_kind(error) {
            ErrorKind::DeleteNeedsUnconditional
                if guard != farhelm_proto::DeleteGuard::Unconditional =>
            {
                Some(HelmMarker::DeleteConfirmUnconditional)
            }
            ErrorKind::DeleteNeedsForce => Some(HelmMarker::DeleteConfirmForce),
            _ => None,
        }
    }
}

/// Delete and Replace share the ordinary guards. A displayed direct Error
/// authorizes stopping that run even if live. Reject a request also
/// claiming the agent must have ended instead of dropping either check.
fn delete_guard(
    only_if_nothing_alive: bool,
    only_if_agent_ended: bool,
    refuse_if_tabs_open: bool,
    failed_run: Option<farhelm_proto::FailedRun>,
) -> anyhow::Result<farhelm_proto::DeleteGuard> {
    use farhelm_proto::DeleteGuard;
    if let Some(run) = failed_run {
        if only_if_nothing_alive || only_if_agent_ended {
            return Err(invalid_request(
                "A request cannot ask for both a failed run and an ended agent".into(),
            ));
        }
        return Ok(DeleteGuard::FailedRun {
            run,
            refuse_if_tabs_open,
        });
    }
    Ok(DeleteGuard::from_flags(
        only_if_nothing_alive,
        only_if_agent_ended,
        refuse_if_tabs_open,
    ))
}

/// `DELETE /api/sessions/{id}` — remove a session and all its stored state
/// (R-K3WPG's "delete"). The helm itself enforces nothing about liveness.
/// The client asks for confirmation under R-PAD9D. The supervisor checks
/// the resulting precondition ([`DeleteQuery`]) at deletion so a stale
/// listing cannot authorize more than the client asked to stop.
/// Only this handler can offer stronger consent on a timely refusal.
/// The markers distinguish the two warnings (R-HHW48).
/// A bare success is an empty object. A Delete that left a checkout behind
/// or could not confirm a container stop answers with `notice` and, when
/// saved in the bell, `notice_id` for Dismiss (R-CJASV). An unknown `id` maps to 404.
///
/// A successful delete FORGETS the session from the helm's own records
/// before it answers ([`forget_session`]), so the merged list stops showing
/// it at once rather than at the owning host's next refresh. Without that,
/// a delete followed immediately by a create shows both rows — which is
/// what the removed browser suite's shared-session reset did on every test.
///
/// It also clears the session's `session_seen` and
/// `session_notification_marks` rows (R-FT2PX and R-C0QKK).
/// These tables reference the host entry rather than its refreshable cache:
/// cache replacement, retarget and adoption preserve them. A genuine session
/// delete clears them explicitly on its captured entry. Best-effort like
/// the manager-side forget below: the session is already gone on the host by
/// this point, and refusing the whole delete over a local bookkeeping table
/// would contradict R-TD4PH (recording a result never fails the mutation)
/// for the one fact — deletion — that matters most
/// here.
pub(crate) async fn delete_session(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    Query(query): Query<DeleteQuery>,
) -> axum::response::Response {
    // The router retains this action through the local cleanup after deletion:
    // a dropped reply must not leave the session's seen state or cached row.
    let guard = match query.guard() {
        Ok(guard) => guard,
        Err(error) => return http_error(error),
    };
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    let environment = query.delete_environment_session == Some(true);
    if environment {
        if query.delete_sandbox == Some(true) {
            return http_error(invalid_request(
                "ask either for the environment Delete or for the whole-environment Delete, not both"
                    .into(),
            ));
        }
        // The environment warning covers the program and every tab.
        // Only the displayed failed run can qualify that consent. Refuse
        // ordinary liveness flags before denying a card or asking the host.
        if query.only_if_nothing_alive == Some(true)
            || query.only_if_agent_ended == Some(true)
            || query.refuse_if_tabs_open == Some(true)
        {
            return http_error(sandbox::user_only_delete());
        }
    }
    if query.delete_sandbox == Some(true) {
        return crate::hosts::bounded_removal(
            Arc::clone(&state),
            key.host,
            move |report| async move {
                match sandbox::delete_whole_environment(&state, &key, guard, report).await {
                    Ok(outcome) => axum::Json(outcome).into_response(),
                    Err(error) => http_error(error),
                }
            },
            None,
        )
        .await;
    }
    // The host reply bound keeps a slow Delete from holding up the UI channel.
    // A timely environment reply still carries its count or "unasked" marker.
    // A retained environment can also leave its removed session's checkout on disk.
    await_session_action(
        Arc::clone(&state),
        LateAction::Delete,
        environment,
        async move {
            let session_title = listed_title(&state, &key).await;
            let result = if environment {
                sandbox::delete_environment_session(
                    &state,
                    &key,
                    &session_title,
                    query.failed_run,
                    query.expected_agent_instance.clone(),
                )
                .await
            } else {
                do_delete_session(
                    &state,
                    &key,
                    guard,
                    DeleteCaller::User {
                        force_damaged_records: query.force_damaged_records,
                    },
                    query.expected_agent_instance.clone(),
                )
                .await
            };
            match result {
                Ok(mut outcome) => {
                    // Keep the app's copy even if saving to the bell fails.
                    outcome.notice_paths = crate::notices::clean_notice_paths(outcome.notice_paths);
                    if let Some(notice) = outcome.notice.clone() {
                        outcome.notice_id = crate::notices::persist_cleanup_notice(
                            &state,
                            key,
                            notice,
                            session_title,
                            outcome.notice_paths.clone(),
                        )
                        .await;
                    }
                    (axum::Json(outcome).into_response(), None, None)
                }
                Err(error) => {
                    let confirmation = query.confirmation(guard, &error);
                    let mut failure =
                        action_failure(key, Some(id), session_title, LateAction::Delete, error);
                    // Only the response can carry a marker. If the reply
                    // deadline won, the bell gets just the report.
                    if let Some(marker) = confirmation {
                        let (name, value) = marker.header();
                        failure
                            .0
                            .headers_mut()
                            .insert(name, HeaderValue::from_static(value));
                    }
                    failure
                }
            }
        },
    )
    .await
}

/// At the reply bound the helm knows it's waiting. It can't know whether
/// the host is still working or the answer was lost (R-JEEEJ).
fn still_running_text(action: LateAction) -> String {
    let checkout = " If the checkout is left behind, look for its location there.";
    let list = "The session list";
    let tabs = "The session's tabs";
    let (action, where_to_look, extra) = match action {
        LateAction::Delete => ("Delete", list, checkout),
        LateAction::Replace => ("Replace", list, checkout),
        LateAction::Stop => (
            "Stop",
            list,
            " Check there for any terminal tabs that couldn't be closed.",
        ),
        LateAction::Restart => ("Restart", list, ""),
        LateAction::Rename => ("Rename", list, ""),
        LateAction::Create => ("the launch", list, ""),
        LateAction::OpenTab => ("opening the new terminal tab", tabs, ""),
        LateAction::CloseTab => ("closing the tab", tabs, ""),
    };
    format!(
        "The host didn't answer within {} seconds. Farhelm is still waiting for a reply. \
         {where_to_look} will show the result. If {action} fails or can't be confirmed, \
         Notifications will say why.{extra}",
        HOST_REPLY_BOUND.as_secs()
    )
}

/// The title the helm lists for a session, or its ID where it lists none. For
/// text that has to name the session after it is gone or renamed, so read it
/// before the operation that text is about.
async fn listed_title(state: &AppState, key: &store::SessionKey) -> String {
    listed_names(state, key, None).await.0
}

/// Capture both names from the same listing before dispatch. A tab can
/// disappear or its number can change before a late failure reaches the
/// bell. Its ID still identifies the close that the notice settles.
async fn listed_names(
    state: &AppState,
    key: &store::SessionKey,
    tab_id: Option<&str>,
) -> (String, Option<u32>) {
    let names = |info: &farhelm_proto::SessionInfo| {
        let number = tab_id.and_then(|id| {
            let index = info.tabs.iter().position(|tab| tab.id == id)?;
            Some(farhelm_proto::tab_numbers(&info.tabs)[index])
        });
        (info.title.clone(), number)
    };
    let cached = state
        .store
        .cached_session(key.host, &key.session_id)
        .await
        .ok()
        .flatten()
        .as_ref()
        .map(names);
    // A host without an identity has no cache, only its live list.
    let live = || {
        state
            .manager
            .status(key.host)?
            .live_sessions?
            .iter()
            .find(|info| info.id == key.session_id)
            .map(names)
    };
    let (title, number) = cached.or_else(live).unwrap_or_default();
    if title.is_empty() {
        (key.session_id.clone(), number)
    } else {
        (title, number)
    }
}

/// A problem reported after the app's deadline or when an agent's Replace
/// may have left both sessions.
/// The task itself saves cleanup notices regardless of who is still
/// waiting (R-068V0).
pub(crate) struct LateReport {
    /// The session the user acted on, which for Replace is the original.
    /// For a create only the host is known.
    key: store::SessionKey,
    detail: String,
    problem: LateProblem,
}

impl LateReport {
    /// A finished Stop's `notice` about tabs it could not close or check. Unlike a
    /// removal's cleanup it is saved as a problem, because the session is still
    /// there and the notice has to say which one it is.
    fn tabs_left(
        key: store::SessionKey,
        id: String,
        session_title: String,
        notice: String,
    ) -> Self {
        Self {
            key,
            detail: notice,
            problem: LateProblem {
                agent_replace: false,
                action: LateAction::Stop,
                outcome: LateOutcome::Partial,
                session_id: Some(id),
                tab_id: None,
                session_title,
            },
        }
    }

    /// Why `action` did not succeed, in the words a timely reply would have
    /// used, or `None` where the user has nothing to learn. Delete and tab
    /// close have nothing left to remove on NotFound (R-068V0, R-W9PAV). A
    /// Replace that no longer finds its original when it reads the host, before
    /// the create, started nothing, so it reports that like any other failure. An
    /// original gone by the time of its removal never gets here, since that
    /// Replace succeeded (R-WBB7X).
    fn problem(
        key: store::SessionKey,
        session_id: Option<String>,
        tab_id: Option<String>,
        session_title: String,
        action: LateAction,
        error: &anyhow::Error,
    ) -> Option<Self> {
        if matches!(action, LateAction::Delete | LateAction::CloseTab)
            && crate::error_kind(error) == ErrorKind::NotFound
        {
            return None;
        }
        let outcome = if outcome_is_unconfirmed(error) {
            LateOutcome::Unconfirmed
        } else {
            LateOutcome::Failed
        };
        Some(Self {
            key,
            detail: background_failure(error),
            problem: LateProblem {
                agent_replace: false,
                action,
                outcome,
                session_id,
                tab_id,
                session_title,
            },
        })
    }
}

/// Keep the typed cause until the notice has distinguished a refusal from
/// a lost answer. The HTTP status alone can't tell them apart (R-068V0).
/// `id` is the full reference validated by [`resolve_session_ref`], which
/// survives removal of the entry. A create has no such reference. A tab
/// close also needs its tab ID and calls [`LateReport::problem`] directly.
fn action_failure(
    key: store::SessionKey,
    id: Option<String>,
    title: String,
    action: LateAction,
    error: anyhow::Error,
) -> ActionReply {
    let report = LateReport::problem(key, id, None, title, action, &error);
    (http_error(error), report, None)
}

/// Whether an action that ended in `error` may have taken effect
/// after all: its request was sent, or may have been, and no usable answer
/// came. A refusal, a request that never left, and a failure before any
/// request that changes something are all known not to have completed the
/// operation, though a refused Delete may have done part of it (R-QV14R).
///
/// Where the operation itself judged that, its own type decides, because the
/// text it carries was written for that judgment. Create and Restart retain
/// their transport errors under [`CreateUnanswered`] and [`RestartUnconfirmed`].
fn outcome_is_unconfirmed(error: &anyhow::Error) -> bool {
    if let Some(replacement) = crate::find_cause::<ReplacementExists>(error) {
        return replacement.original_unknown;
    }
    if let Some(unasked) = crate::find_cause::<EnvironmentUnasked>(error) {
        return unasked.may_have_deleted();
    }
    if crate::find_cause::<crate::agent_requests::ReadOnlyPhase>(error).is_some() {
        return false;
    }
    sent_without_answer(error)
}

/// A late problem is best effort, independent of any cleanup notice the
/// operation already saved before answering (R-068V0).
async fn retain_late_report(
    state: &AppState,
    LateReport {
        key,
        detail,
        problem,
    }: LateReport,
) {
    let events = Arc::clone(state.manager.events());
    let recorded = state
        .store
        .record_late_problem(key, detail, problem, events)
        .await;
    if let Err(error) = recorded {
        warn!(%error, "could not record a late operation's notice");
    }
}

/// A user can confirm a force-delete. An agent can only use the guard
/// shown on its approval card, on the connection that card described.
pub(crate) enum DeleteCaller {
    User { force_damaged_records: bool },
    Agent(u64),
}

/// Delete through the same approval denial, teardown and local cleanup for
/// client and agent requests. Only agent requests refuse a busy target fence:
/// their own retained request fence makes waiting vulnerable to crossing deletes.
/// The agent's connection is also the one whose snapshot its approval showed;
/// rerouting after approval must not carry consent onto a replacement host.
pub(crate) async fn do_delete_session(
    state: &AppState,
    key: &store::SessionKey,
    guard: farhelm_proto::DeleteGuard,
    caller: DeleteCaller,
    expected_agent_instance: Option<String>,
) -> anyhow::Result<farhelm_proto::SessionDeleteOutcome> {
    // This helper also serves agents. Resource deletion has its own explicit
    // user consent above; Replace removes its source directly on the supervisor.
    if crate::hosts::registry_row(state, key.host)
        .await?
        .is_session_owned()
    {
        return Err(sandbox::user_only_delete());
    }
    delete_session_teardown(state, key, guard, caller, expected_agent_instance).await
}

/// Session-only deletion inside a disposable environment, for an agent that
/// runs in that same environment (R-G6MD5).
///
/// The caller is responsible for that pairing: the asking session lives on
/// `key.host`, so the environment keeps at least one session and destroying
/// it would end the asker. This therefore never reaches the user's
/// environment Deletes (`sandbox::delete_environment_session`, which can seal
/// the environment, and `sandbox::delete_whole_environment`); it is the ordinary
/// supervisor teardown, the same one Replace uses for its source, with every
/// guard and connection check [`do_delete_session`] applies.
pub(crate) async fn delete_session_within_environment(
    state: &AppState,
    key: &store::SessionKey,
    guard: farhelm_proto::DeleteGuard,
    agent_connection: u64,
    expected_agent_instance: Option<String>,
) -> anyhow::Result<farhelm_proto::SessionDeleteOutcome> {
    delete_session_teardown(
        state,
        key,
        guard,
        DeleteCaller::Agent(agent_connection),
        expected_agent_instance,
    )
    .await
}

/// Don't deny cards or end launch waits for a Delete we already know is stale.
/// A missing or undecodable row says nothing about the agent (R-9J13N).
/// The host still gets the original expectation, even on a cache hit.
async fn check_delete_target(
    state: &AppState,
    key: &store::SessionKey,
    expected: Option<&str>,
) -> anyhow::Result<()> {
    if let Some(live) = state
        .manager
        .status(key.host)
        .and_then(|status| status.live_sessions)
    {
        if let Some(info) = live.iter().find(|info| info.id == key.session_id) {
            return check_agent_instance(info, expected);
        }
    } else if let Some(info) = state
        .store
        .cached_session(key.host, &key.session_id)
        .await?
    {
        return check_agent_instance(&info, expected);
    }
    Ok(())
}

/// Two agents can have identical launch settings and still need separate consent.
pub(crate) fn check_agent_instance(
    info: &farhelm_proto::SessionInfo,
    expected: Option<&str>,
) -> anyhow::Result<()> {
    if info.agent_instance.as_deref() != expected {
        return Err(SupervisorError::helm(
            ErrorKind::Conflict,
            "This session has a different agent now. Check the session before trying again.".into(),
        )
        .into());
    }
    Ok(())
}

/// The teardown both deletion entry points share once they have decided the
/// target's host may lose this session without losing the host itself.
async fn delete_session_teardown(
    state: &AppState,
    key: &store::SessionKey,
    guard: farhelm_proto::DeleteGuard,
    caller: DeleteCaller,
    expected_agent_instance: Option<String>,
) -> anyhow::Result<farhelm_proto::SessionDeleteOutcome> {
    let _mutation = state.manager.activity().mutation(key.host);
    let id = key.session_id.as_str();
    let (claim, client) = route_session(state, key).await?;
    let (agent_connection, force_damaged_records) = match caller {
        DeleteCaller::User {
            force_damaged_records,
        } => (None, force_damaged_records),
        DeleteCaller::Agent(connection) => (Some(connection), false),
    };
    if agent_connection.is_some_and(|expected| expected != client.connection_id()) {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            "the target host's connection changed while this delete waited for approval; nothing was deleted, retry to approve its current state".to_string(),
        )));
    }
    // The user's Delete waits in the supervisor for a command the session's
    // agent has in flight, so it must not leave the helm holding one open for
    // an environment launch. An agent's Delete never waits there.
    let launch_waits = if agent_connection.is_none() {
        LaunchWaits::End
    } else {
        LaunchWaits::Keep
    };
    check_delete_target(state, key, expected_agent_instance.as_deref()).await?;
    let _deleting =
        state
            .approvals
            .deny_session(key, expected_agent_instance.as_deref(), launch_waits);
    let outcome = client
        .delete_session_fenced(
            id,
            guard,
            agent_connection.is_some(),
            false,
            force_damaged_records,
            expected_agent_instance,
        )
        .await?;
    // An archived checkout is new Trash content. Windows whose listing cannot
    // prove the session vanished (a filter, a truncated fleet) learn of it only
    // through the host's Trash epoch. Wake the fleet even when its cache has
    // already forgotten the deleted session.
    if outcome.archived {
        state.trash_requests.changed(claim.host);
        state.manager.events().bump();
    }
    forget_deleted_session(state, &claim, id).await;
    Ok(outcome)
}

/// Record a late success after the cache update and before waking the feed (R-CN3XF).
/// Advancing on failure could make the window mistake it for success.
async fn record_late_success(state: &AppState, key: &store::SessionKey, action: LateAction) {
    let successes = &state.manager.late_successes;
    let number = successes.record(key, action);

    // Another client can remove a session without going through our Delete.
    // Prune against the same source the list serves. An identity-less host
    // has no cache, and while disconnected has no listing to prune against.
    let Some(status) = state.manager.status(key.host) else {
        return;
    };
    if let Some(live) = status.live_sessions {
        // Reconnecting publishes an empty vector before the first list.
        // A capped list still bounds the entries we need to keep, but its
        // cap flag can outlive the connection that set it.
        if status.list_complete || (status.list_truncated && !live.is_empty()) {
            successes.prune(key.host, &live, number);
        }
    } else if let Ok(cached) = state.store.cached_sessions(key.host).await
        && (status.list_complete || !cached.is_empty())
    {
        successes.prune(key.host, &cached, number);
    }
}

/// Finish local bookkeeping only after the supervisor confirms teardown.
/// These tables are best effort: a stale row must not hide a real deletion
/// from the window. Replace uses the same tail after inheriting its pin.
/// Tunnel cancellation is awaited before cache forgetting, under the creation
/// gate, so successful teardown cannot leave a newly published listener behind.
/// Closing a tunnel wakes the feed by itself: a late answer can find the session
/// already dropped from the cache, and forgetting it then wakes nobody.
async fn forget_deleted_session(state: &AppState, claim: &manager::SessionClaim, id: &str) {
    // Creation and cache forgetting are one local transaction: a create cannot
    // publish after deletion closed the old listener but before ownership vanishes.
    let _tunnel_mutation = state.tunnels.mutation.lock().await;
    if state
        .tunnels
        .close_session_locked(&store::SessionKey::new(claim.host, id))
        .await
    {
        state.manager.events().bump();
    }
    // The completed delete's claim owns this cleanup even if another host
    // now reports the same bare ID. Never resolve fleet ownership again here.
    let key = store::SessionKey::new(claim.host, id);
    if let Err(error) = state.store.set_pinned(&key, false).await {
        warn!(session_id = manager::peer_text(id).as_str(), error = %error,
            "could not clear the deleted session's pin; a stray row may remain");
    }
    if let Err(error) = state.store.forget_session_group(key.clone()).await {
        warn!(session_id = manager::peer_text(id).as_str(), error = %error,
            "could not clear the deleted session's group membership; a stray row may remain");
    }
    // Remove the mute before clearing the stamp. A timed unmute in flight
    // then either commits first or finds no mute to mark seen.
    if let Err(error) = state.store.forget_muted_session(&key).await {
        warn!(session_id = manager::peer_text(id).as_str(), error = %error,
            "could not clear the deleted session's mute; a stray row may remain");
    }
    if let Err(error) = state.store.clear_seen(&key).await {
        warn!(session_id = manager::peer_text(id).as_str(), error = %error,
            "could not clear the deleted session's seen state; a stray row may remain");
    }
    if let Err(error) = state.store.clear_notification_marks(&key).await {
        warn!(session_id = manager::peer_text(id).as_str(), error = %error,
            "could not clear the deleted session's notification marks; a stray row may remain");
    }
    // Delete and Replace's removal of its source both end here.
    state.manager.late_successes.forget(&key);
    crate::attention::clear_blocked(state, &key).await;
    forget_session(state, claim, id).await;
}

/// `PUT /api/sessions/{id}/seen` — record or clear this session's "last
/// seen" activity stamp (R-S6QD9), the state behind the idle dot's
/// grey/blue split and the row's read/unread toggle.
///
/// Deliberately NOT routed through [`route_session`], unlike every
/// lifecycle verb above: marking a session seen is a helm-local write to
/// `store::HelmStore::mark_seen`/`clear_seen`, with no host to ask and
/// nothing for a down host to refuse. A session on an unreachable host is
/// still listed and clearly marked stale (R-MYHGM), and its dot still has a
/// colour — so it must still be markable. The existence check is the SAME
/// "no host has ever reported this id" lookup [`get_session`] uses
/// ([`resolve_owner`]) rather than a bespoke one. The resolved host scopes the
/// viewer state; its connection status does not gate the write, only whether
/// it records a mark time (`session_mute::seen_mark_time`).
///
/// Bumps the fleet-events revision only when the store reports the write
/// actually changed something. Without that check, the same stamp being
/// resent — a manual "mark read" repeated on an already-seen session, the
/// session view's auto-mark effect re-firing after a staleness or
/// capability transition with no new activity behind it
/// (`session_view.rs`'s `mark_key`), or a client retrying a PUT whose
/// response it missed — would each re-bump the revision for nothing,
/// pinging every other connected client to re-read a list that has not
/// moved. The store's `mark_seen`/`clear_seen` own docs carry the SQL half
/// of that guarantee; `sessions_tests.rs`'s seen-route tests pin the
/// bump/no-bump split from this end.
///
/// Same bare `{}` success body as `stop_session`/`delete_session`: nothing
/// about the write needs echoing back, since the events bump this handler
/// issues on a real change is what brings the window's next list read up to
/// date — no optimistic client-side state is needed here.
///
/// The body is [`farhelm_proto::SessionSeenRequest`], the type the GUI sends
/// too; its key is required, so `{}` is refused (a 422) rather than read as a
/// "mark unread".
pub(crate) async fn mark_seen(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(req): axum::Json<farhelm_proto::SessionSeenRequest>,
) -> impl IntoResponse {
    // Router ownership keeps the store write and its event together, so a
    // cancelled caller cannot hide the change from the window.
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    if let Err(error) = cached_active_launch(&state, &key).await {
        return http_error(error);
    }
    let status = match resolve_owner(&state, &key).await {
        Ok((_, status)) => status,
        Err(e) => return http_error(e),
    };
    let changed = match req.seen_activity_at {
        Some(activity_at) => {
            state
                .store
                .mark_seen_at(
                    &key,
                    activity_at,
                    crate::session_mute::seen_mark_time(&status, store::helm_now_secs()),
                )
                .await
        }
        None => state.store.clear_seen(&key).await,
    };
    match changed {
        Ok(changed) => {
            if changed {
                state.manager.events().bump();
            }
            axum::Json(serde_json::json!({})).into_response()
        }
        Err(e) => http_error(e),
    }
}

/// Required pin value: a missing key is a malformed request, never an
/// implicit unpin that could erase a user's choice.
#[derive(Deserialize)]
pub(crate) struct SetPinReq {
    pinned: bool,
}

/// Set helm-owned pin metadata even while the owning host is unreachable.
/// The revision only advances on a real change, as for read/unread marks.
/// Router ownership keeps the write and its event together after a disconnect.
pub(crate) async fn set_pin(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(req): axum::Json<SetPinReq>,
) -> impl IntoResponse {
    let _session_mutation = state.tunnels.mutation.lock().await;
    let (key, _) = match viewer_session(&state, &id).await {
        Ok(session) => session,
        Err(error) => return http_error(error),
    };
    match state.store.set_pinned(&key, req.pinned).await {
        Ok(changed) => {
            if changed {
                state.manager.events().bump();
            }
            axum::Json(serde_json::json!({})).into_response()
        }
        Err(e) => http_error(e),
    }
}

/// Resolve the session for a helm-owned viewer write. A stale listing can
/// still carry a valid session, so this checks membership and the retired
/// session refusal without requiring a connected supervisor.
async fn viewer_session(
    state: &AppState,
    id: &str,
) -> anyhow::Result<(store::SessionKey, manager::HostStatus)> {
    let key = resolve_session_ref(state, id).await?;
    if state.approvals.session_is_being_deleted(&key) {
        return Err(SupervisorError::helm(
            ErrorKind::Conflict,
            "this session is being removed".into(),
        )
        .into());
    }
    cached_active_launch(state, &key).await?;
    let (_, status) = resolve_owner(state, &key).await?;
    Ok((key, status))
}

/// Freeze the last observed work-start key for a mute. Unmute uses the
/// same store transaction as timer expiry so the seen stamp is published
/// with the change to mute state.
pub(crate) async fn set_mute(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(req): axum::Json<farhelm_proto::SessionMuteRequest>,
) -> impl IntoResponse {
    use farhelm_proto::SessionMuteRequest;

    // Delete uses the same local gate while clearing viewer state and
    // removing membership. A late Mute cannot recreate a row after cleanup.
    let _session_mutation = state.tunnels.mutation.lock().await;
    let (key, status) = match viewer_session(&state, &id).await {
        Ok(session) => session,
        Err(error) => return http_error(error),
    };
    let live = crate::session_mute::live_observation(&key, Some(&status));
    let changed = match req {
        SessionMuteRequest::Mute { until } => {
            if until.is_some_and(|until| until <= crate::session_mute::now_ms()) {
                return http_error(invalid_request(
                    "the mute deadline has already passed".into(),
                ));
            }
            state.store.mute_session(&key, until, live).await
        }
        SessionMuteRequest::Unmute => state
            .store
            .unmute_session(
                &key,
                None,
                live,
                crate::session_mute::seen_mark_time(&status, store::helm_now_secs()),
            )
            .await
            .map(Some),
    };
    match changed {
        Ok(Some(changed)) => {
            if changed {
                state.manager.events().bump();
            }
            axum::Json(serde_json::json!({})).into_response()
        }
        Ok(None) => http_error(no_such_session()),
        Err(error) => http_error(error),
    }
}

/// Relative placement avoids interpreting a filtered or held display index
/// as an index into the full stored order, which can include invisible pins.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum PinPlacement {
    Before,
    After,
}

/// Neighbor and side are required for both pin and group order. Pin drags
/// also name the visible areas so a stale drop cannot switch groups by
/// following a neighbor that moved elsewhere.
#[derive(Deserialize)]
pub(crate) struct MovePinReq<Neighbor = String> {
    neighbor: Neighbor,
    placement: PinPlacement,
    areas: Option<farhelm_proto::session_requests::PinMoveAreas>,
}

/// Reorder helm-owned pins without contacting either session's supervisor.
/// The store serializes and commits the whole move; router ownership keeps
/// its fleet notification attached even if the requesting client disconnects.
pub(crate) async fn move_pin(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(req): axum::Json<MovePinReq>,
) -> impl IntoResponse {
    let _session_mutation = state.tunnels.mutation.lock().await;
    let moved = match viewer_session(&state, &id).await {
        Ok((key, _)) => key,
        Err(error) => return http_error(error),
    };
    let neighbor = match resolve_session_ref(&state, &req.neighbor).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    if let Err(error) = resolve_owner(&state, &neighbor).await {
        return http_error(error);
    }
    let result = state
        .store
        .move_pin_in_areas(
            &moved,
            &neighbor,
            matches!(req.placement, PinPlacement::Before),
            req.areas,
        )
        .await;
    order_move_reply(&state, result)
}

/// Pin and group ordering both publish a fleet change only after a real
/// write. A missing item or changed area is a stale relative move.
fn order_move_reply(state: &AppState, result: anyhow::Result<bool>) -> axum::response::Response {
    match result {
        Ok(changed) => {
            if changed {
                state.manager.events().bump();
            }
            axum::Json(serde_json::json!({})).into_response()
        }
        Err(error) => {
            let conflict = match error.downcast_ref::<store::PinMoveError>() {
                Some(store::PinMoveError::NotPinned(_)) => {
                    Some("session or neighbor is no longer pinned")
                }
                Some(store::PinMoveError::AreaChanged) => {
                    Some("a pin has moved to a different area")
                }
                None if matches!(
                    error.downcast_ref::<store::session_groups::GroupError>(),
                    Some(store::session_groups::GroupError::Missing)
                ) =>
                {
                    Some("group or neighbor no longer exists")
                }
                None => None,
            };
            if let Some(reason) = conflict {
                return http_error(
                    SupervisorError::helm(ErrorKind::Conflict, reason.into()).into(),
                );
            }
            http_error(error)
        }
    }
}

/// The body of both notification-mark routes: "every notification up to
/// and including sequence number `through`". A missing field is a 422 rather
/// than a default of 0, so a truncated body cannot pass as a no-op that
/// looked like success.
#[derive(Deserialize)]
pub(crate) struct NotificationMarkReq {
    through: u64,
}

/// `PUT /api/sessions/{id}/notifications/read` — mark this session's
/// notifications read through `through`, the write the UI issues when the
/// bell's list closes (R-ACM8Z).
pub(crate) async fn mark_notifications_read(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(req): axum::Json<NotificationMarkReq>,
) -> impl IntoResponse {
    raise_notification_marks(state, id, req.through, store::NotificationMark::Read).await
}

/// `PUT /api/sessions/{id}/notifications/cleared` — clear this session's
/// notifications through `through` (the list's clear button), which also
/// marks them read: a cleared notification is never shown again, so it
/// cannot stay unread.
pub(crate) async fn clear_notifications(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(req): axum::Json<NotificationMarkReq>,
) -> impl IntoResponse {
    raise_notification_marks(state, id, req.through, store::NotificationMark::Cleared).await
}

/// The shared half of the two notification-mark routes: a helm-local write,
/// shaped like [`mark_seen`] and for its reasons. It is not routed through a
/// host, so a session on a down host can still have its bell read or
/// cleared; the 404 comes from the same owner lookup; and the fleet-events
/// revision is bumped only when a mark moved.
///
/// The mark is clamped to the newest sequence number in the helm's own copy
/// of the session (the in-memory list for a host that serves from memory,
/// the cache otherwise). A client can only mean entries it was shown, and a
/// mark raised past them would silently swallow a notification the
/// supervisor records later, before anyone saw it.
///
/// That copy is the one the listing is built from, which is where the UI's
/// bell takes its entries. The single-session read (`get_session`) can
/// answer a connected host with a fresher list it does not cache, so a
/// client that marked through an entry only that read had shown would be
/// clamped below it; no client does, since the open session's view never
/// feeds the bell. A client that starts to must either read the listing or
/// make that read publish what it drained.
async fn raise_notification_marks(
    state: Arc<AppState>,
    id: String,
    through: u64,
    mark: store::NotificationMark,
) -> axum::response::Response {
    // Both callers are HTTP handlers covered by router ownership, which keeps
    // this write and the event announcing it together after a disconnect.
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    let id = &key.session_id;
    let (host, status) = match resolve_owner(&state, &key).await {
        Ok(owner) => owner,
        Err(e) => return http_error(e),
    };
    let live = status
        .live_sessions
        .as_ref()
        .and_then(|live| live.iter().find(|info| info.id == *id).cloned());
    let known = match live {
        Some(info) => Some(info),
        None => match state.store.cached_session(host, id).await {
            Ok(cached) => cached,
            Err(e) => return http_error(e),
        },
    };
    if let Some(info) = known.as_ref()
        && let Err(error) = refuse_retired_source(info)
    {
        return http_error(error);
    }
    let newest = known
        .iter()
        .flat_map(|info| info.notifications.iter().map(|n| n.seq))
        .max()
        .unwrap_or(0);
    let through = through.min(newest);
    match state
        .store
        .raise_notification_marks(&key, through, mark)
        .await
    {
        Ok(changed) => {
            if changed {
                state.manager.events().bump();
            }
            axum::Json(serde_json::json!({})).into_response()
        }
        Err(e) => http_error(e),
    }
}

/// The body of `POST /api/sessions/{id}/replace`: an optional idempotency
/// key, forwarded to the CREATE half of the operation (see
/// [`do_replace_session`]), and an optional override of what that create
/// launches — R-VXX1F's "replace with".
///
/// The delete half deliberately gets no key of its own: the desktop app fires one
/// request per confirmation and never retries a replace on its own, so the
/// one place a retry can land is the create — see `do_replace_session`'s own
/// doc for what a retry after a fully successful replace answers instead.
#[derive(Deserialize)]
pub(crate) struct ReplaceReq {
    expected_agent_instance: Option<String>,
    /// Marks a batch request independently of the launch override a
    /// guarded YOLO answer can supply (R-M429Y).
    #[serde(default)]
    bulk: bool,
    intent_key: Option<String>,
    /// Start a YOLO replacement even though its host asks before YOLO launches; see
    /// [`CreateReq`]'s field of the same name.
    #[serde(default)]
    confirm_yolo: bool,
    /// "Replace with"'s editable form, reusing [`CreateReq`] verbatim rather
    /// than inventing a parallel override type: a replace-with body IS an
    /// ordinary create body in every field that matters to a create, and a
    /// second type would only be one more place for the two to drift apart.
    /// `None` means plain replace — the source's own cwd, title, and
    /// launch, read live and carried forward unchanged (see
    /// [`do_replace_session`]'s doc for that path; a legacy source is
    /// refused there).
    ///
    /// Present, this field's `title`/`cols`/`rows` and launch selector
    /// (`command`/`launch`) are resolved exactly as an ordinary
    /// `POST /api/sessions` body's are —
    /// including its own mutual-exclusivity and compatibility refusals
    /// (`create_mode`) — and used in place of the source's live row. Four
    /// fields on it mean something DIFFERENT here than on an ordinary
    /// create, because replace-with is deliberately not an ordinary create:
    /// it keeps the source's destination (R-8885F), so none
    /// of the first three may point anywhere the source is not.
    ///
    /// - `cwd`: required as on any create body, but it must be exactly the
    ///   source's own `cwd` as the owning host lists it now (byte-for-byte,
    ///   no path normalization); anything else is refused with `Conflict`
    ///   before anything is created. Clone is the way to start a session in
    ///   another folder.
    /// - `github_checkout`: a replacement never starts in a new managed
    ///   checkout, so any value is refused with `InvalidRequest` (400) before
    ///   routing, ahead of every other check on the body.
    /// - `host`: replace never changes machine (R-8885F's contrast with
    ///   clone, which is the one way to start a session elsewhere). A
    ///   `with.host` naming anything other than the SOURCE's own host (the
    ///   `claim` [`route_session`] resolved for `id`, not a live re-read of
    ///   any registry state) is refused with `Conflict` before anything is
    ///   created; `None` means "the source's host", which is what makes an
    ///   ordinary REST caller's replace-with body able to omit it entirely,
    ///   exactly as a plain create can.
    /// - `intent_key`: this create's real idempotency key is always the
    ///   TOP-LEVEL `intent_key` on this struct, never this field — the wire
    ///   body would otherwise carry two candidate keys for one create, and
    ///   callers that build `with` from the same body-building code path an
    ///   ordinary create uses naturally send the same value in both places
    ///   (as the old browser client's `create_body` did; the desktop app
    ///   sends no key). A `with.intent_key` that is `Some` and DIFFERS from
    ///   the top-level key is refused with `InvalidRequest` (400): a caller
    ///   sending two different keys for what is supposed to be one intended
    ///   create is describing an ambiguity this route will not silently
    ///   resolve by picking one.
    with: Option<CreateReq>,
    /// The app copied `with`'s settings from the source's listed row instead
    /// of taking them from a form the user reviewed; see
    /// [`ReplaceWith::settings_from_source`]. Means nothing without `with`.
    #[serde(default)]
    settings_from_source: bool,
    /// The same preconditions as [`DeleteQuery`]'s, applied to the source
    /// delete that ends a successful replace. The desktop app sends the guard
    /// of the row its Replace question (or, with session confirmations
    /// skipped, its click) was drawn from; for the launcher's Replace with,
    /// the guard of the warning it showed about the source at the press
    /// (`only_if_nothing_alive` if the source is no longer listed). A refusal
    /// lands in the existing "the replacement was created, the source could
    /// not be deleted, both sessions exist" reply. Nothing is rolled back.
    /// A batch also checks the drawn guard before creating. Every Replace
    /// checks a failed run on that read, including a single Replace with.
    #[serde(default)]
    only_if_nothing_alive: bool,
    /// An agent restart invalidates consent that covered only tabs.
    #[serde(default)]
    only_if_agent_ended: bool,
    /// The displayed warning covered only the agent. A tab opening
    /// during creation must still prevent deletion of the source.
    #[serde(default)]
    refuse_if_tabs_open: bool,
    /// Keep the displayed failure through both the live source check
    /// and the later Delete. The run can change during creation (R-QT4W7).
    failed_run: Option<farhelm_proto::FailedRun>,
    /// The launch the user approved for this Replace; see
    /// [`ReplaceConsent::expected_launch`].
    expected_launch: Option<SessionLaunch>,
}

/// An approval binds the live source read to one agent and, for a copy
/// or a YOLO answer, to one particular launch.
/// Only a user initiating Replace in the app can also confirm YOLO.
#[derive(Default)]
pub(crate) struct ReplaceConsent {
    pub(crate) expected_agent_instance: Option<String>,
    /// Start a YOLO replacement although the host asks first.
    pub(crate) confirm_yolo: bool,
    /// The source launch behind the app's YOLO answer or an agent's copy.
    /// An agent's copy depends on that launch even under a standing grant,
    /// and its card can show a different trust choice (R-NSDWM).
    pub(crate) expected_launch: Option<SessionLaunch>,
}

/// The launch that overrides a plain Replace's copy of the source, with where
/// its settings came from.
///
/// The two travel together because the create body cannot say it: the
/// launcher's Replace with and the guarded answer to a plain Replace's YOLO
/// question send the same shape, but only the first is the user's own choice.
pub(crate) struct ReplaceWith {
    pub(crate) body: CreateReq,
    /// The app filled `body` from the source's listed row (the guarded answer).
    /// The launch still compiles like any Replace with, but teaches no defaults
    /// and no recent setup: its wrapper and other settings are what the owning
    /// host listed (R-2ET33, R-0S4WZ).
    pub(crate) settings_from_source: bool,
}

/// One replace: a fresh session with the source's cwd, title, and agent
/// (R-FHFW5's "replace", contrasted with restart), then the source's
/// removal.
///
/// ## Why create comes before delete, and the two failures are asymmetric
///
/// A failed create leaves the source untouched. A lost answer does too,
/// but the replacement may have started, so retrying risks a duplicate.
///
/// Once the new session exists, rolling back would kill an agent the user
/// just asked for. Report the partial result and say whether the user needs
/// to check for the original before deleting it. The same words can appear
/// away from the original's row, in the launcher or the bell (R-WBB7X).
/// Keep the full references in the log for troubleshooting.
///
/// The supervisor's own not-found answer to the delete is no failure. The
/// source went by another route while the replacement started, so nothing is
/// left to remove (R-WBB7X). The replacement still gets the group, pin and mute
/// that the source had when Replace began, although the other Delete cleared
/// them (R-GBQAC). A source that the host no longer lists when Replace reads it,
/// before the create, is a failure: that Replace creates nothing and says why.
///
/// ## One connection for the whole operation
///
/// The `(claim, client)` pair [`route_session`] resolves for the source id
/// is reused for BOTH the create and the delete — no second owner lookup
/// before the delete. That keeps the operation's two mutations coherent
/// with each other (same connection, not "whichever install answers by the
/// time the delete goes out"), the same coherence-over-freshness argument
/// `route_session`'s own doc makes for a single call, extended across the
/// two calls this route composes.
///
/// ## Idempotency, and why only the create half needs it
///
/// `intent_key` reaches [`do_create_session`] exactly as an ordinary create
/// would, so a retried request cannot double-create. The delete half has no
/// such protection and needs none in practice — the desktop app fires one request
/// per confirmation and does not retry on its own. A retry sent AFTER a
/// fully successful replace answers 404 for the (now-deleted) source,
/// through the ordinary `route_session` refusal that precedes everything
/// else here; this route makes no attempt to look idempotent past that
/// point, and none is needed.
///
/// ## "Replace with", and what stays true either way
///
/// `with` (see [`ReplaceReq::with`]) overrides WHAT the create half
/// launches — title, agent or command, prompt, dimensions — never WHERE
/// (R-8885F): the source's own host and connection (`claim`
/// below) are used for both the create and the delete regardless of `with`,
/// and the replacement starts in the source's own folder. Each way of asking
/// for somewhere else is refused before either mutation runs: a
/// `with.github_checkout` before routing, a `with.host` naming a different
/// host against the claim, and a `with.cwd` differing from the source's live
/// row once that row is read. Everything from the create call onward in this
/// function's doc above — the idempotency-replay veto, the delete, its two
/// failure shapes, `forget_session` — is unchanged by `with`'s presence; only
/// the `CreateSpec` fields feeding that create differ.
pub(crate) async fn do_replace_session(
    state: &AppState,
    key: &store::SessionKey,
    intent_key: Option<String>,
    with: Option<ReplaceWith>,
    guard: farhelm_proto::DeleteGuard,
    consent: ReplaceConsent,
    bulk: bool,
) -> anyhow::Result<Replaced> {
    // Cover the live source read and the gap between create and teardown.
    let _mutation = state.manager.activity().mutation(key.host);
    let result = replace_session_inner(
        state,
        key,
        intent_key,
        Replacement::App(with.map(Box::new)),
        guard,
        consent,
        bulk,
    )
    .await;
    match result {
        Err(error) => {
            let row = crate::hosts::registry_row(state, key.host).await.ok();
            let environment = row
                .as_ref()
                .filter(|row| row.is_session_owned())
                .and_then(|row| row.environment_binding());
            Err(with_environment_context(
                environment.as_ref().map(|binding| binding.handle.name()),
                error,
            ))
        }
        success => success,
    }
}

/// A sealed environment is the one case where Replace can't promise that
/// the files were kept. A competing Delete got there first (R-SQ92G).
fn with_environment_context(name: Option<&str>, error: anyhow::Error) -> anyhow::Error {
    match name {
        None => error,
        Some(name) if crate::error_kind(&error) == ErrorKind::Sealed => error.context(format!(
            "Replace did not start: environment {name} is being deleted, so it takes no new session"
        )),
        Some(name) => environment_retained(name, error),
    }
}

/// `error`, which ended a Replace in the environment `name`, with words before
/// its own that say that the environment is still there. They must not say that
/// Replace did not finish when that is unknown, since they can stand in a
/// notice that says so (R-WBB7X).
fn environment_retained(name: &str, mut error: anyhow::Error) -> anyhow::Error {
    let ended = if outcome_is_unconfirmed(&error) {
        "Farhelm could not confirm that Replace finished"
    } else {
        "Replace did not finish"
    };
    let advice = format!("{ended}. Environment {name} and its files were kept");
    // Like CreateUnanswered, a partial Replace starts a sentence of its own.
    // Keep any typed refusal behind it intact for the HTTP response.
    if let Some(partial) = error.downcast_mut::<ReplacementExists>() {
        partial.message.insert_str(0, &format!("{advice}. "));
        return error;
    }
    advise_unanswered(error, advice)
}

/// What the helm showed before waiting for the agent's Allow. Even on a
/// standing grant, use the same connection and the same resolved launch.
pub(crate) struct AgentReplacement {
    pub(crate) expected_agent_instance: Option<String>,
    pub(crate) target_incarnation: u64,
    pub(crate) entry_uuid: String,
    pub(crate) source_title: String,
    pub(crate) launch: TrustResolvedLaunch,
    /// Only a copy depends on the source launch remaining unchanged.
    /// Compare the original words, before applying destination trust.
    pub(crate) expected_launch: Option<SessionLaunch>,
    pub(crate) title: Option<String>,
    pub(crate) cwd: String,
    pub(crate) prompt: Option<String>,
    pub(crate) agent_wrapper_supplied: bool,
    pub(crate) wrapper_approved: bool,
}

/// An app override still needs compilation. An agent's launch has already
/// been compiled, even when it describes a completely different session.
enum Replacement {
    App(Option<Box<ReplaceWith>>),
    Agent(Box<AgentReplacement>),
}

/// Run both halves on behalf of the agent. The bell gets the app's own
/// explanation before we translate it into an actionable agent reply.
/// Only the latter may contain session IDs (R-WBB7X).
pub(crate) async fn replace_for_agent(
    state: &AppState,
    key: &store::SessionKey,
    guard: farhelm_proto::DeleteGuard,
    mut request: AgentReplacement,
) -> anyhow::Result<Replaced> {
    let _mutation = state.manager.activity().mutation(key.host);
    // Capture names before dispatch. A lost answer can also cost us the
    // live listing, and the new session can have a different name.
    let row = crate::hosts::registry_row(state, key.host).await?;
    let environment = row
        .is_session_owned()
        .then(|| row.environment_binding())
        .flatten()
        .map(|binding| binding.handle.name().to_owned());
    let source = farhelm_proto::SessionRef::new(&request.entry_uuid, &key.session_id)?;
    // A title may be empty. Identify that session in the bell by its
    // approved folder without exposing an ID or renaming the replacement.
    let title = if request.source_title.is_empty() {
        request.cwd.clone()
    } else {
        std::mem::take(&mut request.source_title)
    };
    let consent = ReplaceConsent {
        expected_agent_instance: request.expected_agent_instance.take(),
        confirm_yolo: false,
        expected_launch: request.expected_launch.take(),
    };
    match replace_session_inner(
        state,
        key,
        None,
        Replacement::Agent(Box::new(request)),
        guard,
        consent,
        false,
    )
    .await
    {
        Ok(mut replaced) => {
            let paths = std::mem::take(&mut replaced.outcome.notice_paths);
            if let Some(detail) = replaced.outcome.notice.clone() {
                crate::notices::persist_cleanup_notice(state, key.clone(), detail, title, paths)
                    .await;
            }
            Ok(replaced)
        }
        Err(error) => {
            let original = source.to_string();
            let partial = crate::find_cause::<ReplacementExists>(&error);
            let answer = if let Some(partial) = partial {
                partial.agent_error(&original, environment.as_deref())
            } else if let Some(retained) =
                error.downcast_ref::<crate::client::RetainedReplacement>()
            {
                retained_agent_create(&source, retained, environment.as_deref())
            } else if error.is::<CreateUnanswered>() {
                unconfirmed_agent_create(&original, environment.as_deref())
            } else {
                // In particular, a lost source read leaves nothing in doubt.
                return Err(with_environment_context(environment.as_deref(), error));
            };
            let error = with_environment_context(environment.as_deref(), error);
            if let Some(mut report) = LateReport::problem(
                key.clone(),
                Some(original),
                None,
                title,
                LateAction::Replace,
                &error,
            ) {
                report.problem.agent_replace = true;
                retain_late_report(state, report).await;
            }
            Err(answer.into())
        }
    }
}

/// Ordinary create-then-remove replacement. Its internal source deletion is
/// deliberately session-only even on a disposable host; failure never authorizes
/// whole-resource cleanup of a sandbox containing the user's existing files.
async fn replace_session_inner(
    state: &AppState,
    key: &store::SessionKey,
    intent_key: Option<String>,
    replacement: Replacement,
    guard: farhelm_proto::DeleteGuard,
    ReplaceConsent {
        expected_agent_instance,
        confirm_yolo,
        expected_launch,
    }: ReplaceConsent,
    bulk: bool,
) -> anyhow::Result<Replaced> {
    let id = key.session_id.as_str();
    let (with, agent) = match replacement {
        Replacement::App(with) => (with.map(|with| *with), None),
        Replacement::Agent(agent) => (None, Some(agent)),
    };
    // A plain Replace always copies the listed row; a body says for itself.
    let settings_from_source = with.as_ref().is_none_or(|with| with.settings_from_source);
    let with = with.map(|with| with.body);
    // A replace-with body may carry the confirmation itself (it is an
    // ordinary create body); either place counts.
    let confirm_yolo = confirm_yolo || with.as_ref().is_some_and(|with| with.confirm_yolo);
    let with = with.map(|mut with| {
        with.confirm_yolo = confirm_yolo;
        with
    });
    // Ordinary body-shape refusals, checked before anything touches the network —
    // the same precedence an ordinary create's own mutual-exclusivity
    // refusals (`create_mode`) get ahead of routing in `create_session`.
    // Resolving the override's MODE here, and not down where the source's
    // live row is read, is what makes that true for `with`: a body naming
    // both or neither of command/launch is a 400 whether or not
    // the source's host is reachable or the source id even exists, exactly
    // as an ordinary create answers, and it never pays for a supervisor
    // round trip first. Two keys naming one intended create is the other
    // shape refused here: an ambiguity this route resolves by refusing
    // rather than silently picking one; see `ReplaceReq::with`'s own doc
    // for why the wire even has two fields that could disagree.
    let mut with = with;
    let with_mode = match with.as_mut() {
        Some(with) => {
            // Replace with keeps the source's destination (R-8885F,
            // R-J31VM), so a body asking for a
            // new managed checkout is not a replace at all. Refused first and
            // without routing: the field alone decides it, whatever else the
            // body says, and silently dropping it would launch in a folder the
            // caller did not ask for.
            if with.github_checkout.is_some() {
                return Err(invalid_request(
                    "replace with keeps the source session's own folder and cannot start the \
                     replacement in a new managed checkout; clone is the way to start a \
                     session in a new managed checkout"
                        .to_string(),
                ));
            }
            Some(create_mode(&state.store, with).await?)
        }
        None => None,
    };
    if let Some(with) = &with
        && let Some(with_key) = &with.intent_key
        && Some(with_key) != intent_key.as_ref()
    {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::InvalidRequest,
            "the replace's own idempotency key and its \"with\" body's key disagree; \
                      send the same key in both places, or omit it from \"with\" entirely"
                .to_string(),
        )));
    }
    let (claim, client) = route_session(state, key).await?;
    // "Replace with" keeps the source's own host — R-8885F draws this line
    // explicitly, since clone already exists for "start this elsewhere".
    // Checked against the CLAIM (the connection this whole operation is
    // pinned to), not any live-read row, and BEFORE the live read below:
    // this refusal needs nothing from the source's own fields, so there is
    // no reason to pay for that read before a refusal that does not depend
    // on it.
    if let Some(with) = &with
        && let Some(wanted_host) = with.host
        && wanted_host != claim.host
    {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            format!(
                "replace with keeps the source session's own host ({}); it cannot move a \
                 session to another host ({wanted_host}) — clone is the way to start one \
                 elsewhere",
                claim.host
            ),
        )));
    }
    crate::precondition::incarnation_holds(
        &claim,
        agent
            .as_ref()
            .map(|request| request.target_incarnation)
            .or_else(|| with.as_ref().and_then(|with| with.expected_incarnation)),
    )?;
    // Before the live read, which then proves that no Delete had cleared any of
    // it yet. A Delete that is still running on the host is common enough here:
    // the create below waits for it, and then finds the group, pin and mute gone.
    let viewer_state = state
        .store
        .original_state(key)
        .await
        .context("could not read the original's group, pin and mute, so nothing was started")?;
    // Read LIVE from the owning host, exactly as `clone_for_agent` does and
    // for the same reason: the helm's cache is for the stale list, not a
    // serving layer, and a replace built from a cached row could copy a
    // title or working directory the session no longer has. This read (and
    // its existence check) runs unconditionally — `with` or not — so a
    // source that has vanished from its own host's list is refused the same
    // way regardless of which form of replace was asked for; only the
    // FIELDS the create half launches with, resolved right below, differ.
    // Losing this read's answer leaves nothing in doubt, unlike losing the
    // create's or the removal's, so its failure is marked as a read's.
    let source = manager::drain_sessions(&client, claim.host)
        .await
        .context(crate::agent_requests::ReadOnlyPhase(
            "could not read the session to replace",
        ))?
        .sessions
        .into_iter()
        .map(store::CachedRow::into_info)
        .find(|session| session.id == id)
        .ok_or_else(|| {
            anyhow::Error::new(SupervisorError::helm(
                ErrorKind::NotFound,
                "this session's own host no longer lists it, so there is nothing to \
                          replace"
                    .to_string(),
            ))
        })?;
    check_agent_instance(&source, expected_agent_instance.as_deref())?;
    refuse_retired_source(&source)?;
    // Avoid asking about YOLO if the original host's list already rules
    // out Replace, even for a filtered-out row. The list can lag the
    // agent's final conversation report (see R-M429Y for the supervisor checks).
    let refusal = if bulk {
        source.bulk_replace_refusal(Some(guard))
    } else {
        guard.failed_run_refusal(&source)
    };
    if let Some(reason) = refusal {
        return Err(SupervisorError::helm(ErrorKind::Conflict, reason.to_owned()).into());
    }
    // The app's YOLO answer and an agent's approved copy both depend on
    // the stored launch. Check before applying any change to workspace trust.
    if expected_launch
        .as_ref()
        .is_some_and(|expected| expected != &source.launch)
    {
        return Err(SupervisorError::helm(
            ErrorKind::Conflict,
            if agent.is_some() {
                "The old session's launch changed. Nothing started. Check its settings before running `farhelm agent replace` again."
            } else {
                "This session's settings changed, so nothing was replaced. Try Replace again."
            }.to_owned(),
        )
        .into());
    }
    // "Replace with" keeps the source's folder as well as its host, so the
    // body's cwd must name the folder this live row says the source is in.
    // Compared as exact text, with no path normalization: both desktop
    // callers send the listed `cwd` verbatim, so an honest Replace with
    // always matches, and anything else is a request to move the session.
    // A 409 like the host refusal above, since both say the request
    // contradicts where the source actually is.
    if let Some(with) = &with
        && with.cwd != source.cwd
    {
        return Err(anyhow::Error::new(SupervisorError::helm(
            ErrorKind::Conflict,
            format!(
                "replace with keeps the source session's own folder ({:?}); it cannot move a \
                 session to another folder ({:?}) — clone is the way to start one elsewhere",
                source.cwd, with.cwd
            ),
        )));
    }
    // In the app, plain Replace retains the stored trust choice. Replace
    // with uses the ordinary create body's validation and destination policy.
    // The Guarded answer takes that arm even though it copied the settings.
    // For an agent both choices arrive with trust already settled.
    let conversation = with.as_mut().and_then(|body| body.conversation.take());
    // Plain Replace and its Guarded answer keep the original binding
    // even when there was no launcher to check the folder.
    let expected_cwd = if agent.is_some() {
        // The canonical path itself is the approved destination (R-FEC0R).
        None
    } else if settings_from_source {
        Some(
            source
                .canonical_cwd
                .clone()
                .unwrap_or_else(|| source.cwd.clone()),
        )
    } else {
        with.as_mut().and_then(|body| body.expected_cwd.take())
    };
    let goal_consent = with.as_mut().and_then(|body| body.goal_consent.take());
    // Only a newly supplied message goes along, even for an agent
    // copying the stored launch (R-P62NG).
    let mut prompt = with.as_mut().and_then(|body| body.prompt.take());
    let mut origin = CreateOrigin::User;
    let for_agent = agent.is_some();
    let (mode, custom_registration, cwd, title, cols, rows) = match (agent, with, with_mode) {
        (Some(approved), _, _) => {
            // Recheck the original words when trust normalization changed
            // them. Checking only the normalized launch in do_create_session
            // could hide a mismatch if the host now asks before YOLO (R-6HYAQ).
            if let Some(original) = &expected_launch
                && original != approved.launch.as_launch()
            {
                crate::yolo_guard::check_agent_approved(
                    state,
                    claim.host,
                    original,
                    approved.agent_wrapper_supplied,
                    approved.wrapper_approved,
                    true,
                )
                .await?;
            }
            origin = CreateOrigin::Agent {
                agent_wrapper_supplied: approved.agent_wrapper_supplied,
                wrapper_approved: approved.wrapper_approved,
            };
            prompt = approved.prompt;
            (
                approved.launch,
                None,
                approved.cwd,
                approved.title,
                default_cols(),
                default_rows(),
            )
        }
        (None, Some(with), Some((mode, registration))) => {
            let mode = normalize_launch_workspace_trust(
                state,
                mode,
                TrustDestination::for_host(claim.is_session_owned),
            )
            .await?;
            (
                mode,
                registration,
                with.cwd,
                with.title,
                with.cols,
                with.rows,
            )
        }
        // The two halves travel together: `with_mode` is `Some` exactly
        // when `with` is, since both come from the same `Option` above.
        (None, _, _) => {
            let mode = retain_stored_launch_workspace_trust(&source)?;
            (
                mode,
                // A plain Replace compiles nothing and remembers nothing.
                None,
                source.cwd,
                // Copied verbatim, empty string included — the same rule
                // `clone_for_agent` follows and for the same reason: deriving
                // a title from the directory instead would silently rename
                // the replacement, the one difference between the two rows a
                // user reading them side by side would notice first.
                Some(source.title),
                default_cols(),
                default_rows(),
            )
        }
    };
    let named_start = conversation
        .map(|value| launches::named_start(mode.as_launch(), value).map_err(invalid_request))
        .transpose()?;
    // Restart with can change the source after our live read or during
    // creation. Keep the same comparison for both requests (R-2TJWS).
    let agent_replace = for_agent.then(|| farhelm_proto::AgentReplace {
        session_id: id.to_owned(),
        guard,
        expected_launch: expected_launch.map(Box::new),
    });
    let created = do_create_session(
        state,
        &claim,
        &client,
        CreateSpec {
            expected_cwd,
            goal_consent,
            bulk_replace: bulk.then(|| farhelm_proto::BulkReplace {
                session_id: id.to_owned(),
                guard,
            }),
            agent_replace: agent_replace.clone(),
            prompt,
            named_start,
            cwd,
            mode,
            title,
            cols,
            rows,
            intent_key,
            github_checkout: None,
            origin,
            // Unlike an ordinary REST create, replace DOES have a session an
            // idempotency replay can collide with: the SOURCE itself. A
            // same-host replace with no field overrides reconstructs the
            // exact fingerprint that created the source in the first place
            // (same cwd, title, launch, default
            // dimensions), so a caller that reuses the source's
            // own creation key hits a legitimate reservation REPLAY at the
            // target, which answers with the SOURCE row rather than a new
            // one. Accepting that reply would go on to send `DeleteSession`
            // for the very id just "created", forget it, and report success
            // with a `SessionInfo` describing the session it just deleted —
            // violating every promise replace makes (new id, fresh
            // conversation, a replacement left alive). See
            // `clone_for_agent`'s identical veto, which this mirrors for the
            // identical reason.
            accept_result: Some(replacement_result_check(id)),
            confirm_yolo,
            settings_from_source,
            custom_registration,
            spawned: false,
            request_fingerprint: None,
        },
    )
    .await
    // An unanswered create gives us no replacement ID to log. A retained
    // replacement is an explicit refusal handled by replace_for_agent.
    .map_err(|error| {
        if !outcome_is_unconfirmed(&error) {
            return error;
        }
        warn!(
            original = %manager::peer_text(&format!("{}:{id}", claim.entry_uuid)),
            "could not confirm replacement creation"
        );
        advise_unanswered(error, REPLACE_CREATE_UNCONFIRMED.into())
    })?;
    let original = Original {
        id,
        expected_agent_instance,
        viewer_state,
        guard,
        bulk,
        agent_replace,
    };
    finish_replacement(state, &claim, &client, original, created).await
}

/// CreateUnanswered supplies the next sentence and the transport reason.
const REPLACE_CREATE_UNCONFIRMED: &str = "The original (older) session wasn't removed, but its replacement may have started. \
     Check the session list before replacing it again";

/// A replacement must leave a different session alive. Run this check through
/// shared create acceptance, before cache/history/default writes as well as
/// before deletion; a replay of the source is not a successful replacement.
fn replacement_result_check(id: &str) -> CreatedSessionCheck {
    let source_id = id.to_string();
    Box::new(move |created| {
        if created.id != source_id {
            return Ok(());
        }
        Err(SupervisorError::helm(
            ErrorKind::Conflict,
            "the idempotency key replayed the create that made the source \
                      session, so no replacement was made; retry the replace with a \
                      key that has not been used on this host, or with none at all"
                .into(),
        )
        .into())
    })
}

/// A Replace that failed after the host confirmed creation. A retained
/// session after launch failure goes through [`retained_agent_create`].
///
/// Every failure past the create carries this type. `http_error` turns it into
/// the marker that keeps the launcher from saying that nothing was launched
/// (R-WBB7X). The status stays that of an ordinary internal error, or of the
/// cause it is attached to.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub(crate) struct ReplacementExists {
    /// Kept separate from the app text so the CLI can put both IDs
    /// before even a very long host refusal.
    replacement: String,
    reason: String,
    /// Identifies the original even off its row. When used as context, the
    /// cause follows after a colon, so the instructions have to come first.
    message: String,
    /// The original's removal was sent and got no usable answer, so whether it
    /// still exists is unknown. A notice about it then says that the outcome is
    /// unconfirmed rather than failed ([`outcome_is_unconfirmed`]).
    original_unknown: bool,
}

impl ReplacementExists {
    /// Do not expose the inner error kind. Even an unsent Delete is
    /// unsafe to retry as a Replace once the new agent exists (R-R73TB).
    fn agent_error(&self, original: &str, environment: Option<&str>) -> SupervisorError {
        let (kind, advice) = if self.original_unknown {
            (
                ErrorKind::Timeout,
                "Removal of the old session is unconfirmed. Check `farhelm agent sessions` once the host is connected and use `farhelm agent delete` only if the old session is still listed. Farhelm couldn't confirm removal",
            )
        } else {
            (
                ErrorKind::Conflict,
                "The old session remains. Use `farhelm agent delete` to remove it. Reason for keeping it",
            )
        };
        // Keep the end as well as the start of the reason. Podman cleanup
        // warnings follow the host's refusal (R-WJ1HG).
        SupervisorError::helm(
            kind,
            format!(
                "New session {} started. Old session {original}. {}Do not run replace again. {advice}: {}",
                self.replacement,
                retained_files(environment),
                agent_removal_reason(&self.reason),
            ),
        )
    }

    /// A failed copy leaves the original untouched. Keep the store's reason
    /// as the cause so it follows the recovery instructions.
    fn copy_failed(replacement: String, error: &anyhow::Error) -> Self {
        Self {
            replacement,
            reason: format!("Farhelm couldn't copy the group, pin or mute settings: {error:#}"),
            message:
                "The new session started. Delete the original (older) session when you're ready. \
                 Farhelm couldn't copy its group, pin or mute settings"
                    .into(),
            original_unknown: false,
        }
    }

    /// Only a refusal or a request that never left proves the original wasn't
    /// removed. A reply of the wrong kind leaves the outcome just as uncertain
    /// as a dropped connection, even though the connection can still be up.
    fn removal_error(replacement: String, error: anyhow::Error) -> anyhow::Error {
        let reason = format!("{error:#}");
        // Keep the typed conflict for the 409. Only ordinary Delete can
        // offer another confirmation (R-SBZ3E).
        if matches!(
            crate::error_kind(&error),
            ErrorKind::DeleteNeedsForce | ErrorKind::DeleteNeedsUnconditional
        ) {
            return error.context(Self {
                replacement,
                reason,
                message: "The new session started. Delete the original (older) session when you're ready. \
                          Farhelm couldn't remove it".into(),
                original_unknown: false,
            });
        }
        let definite = crate::find_cause::<SupervisorError>(&error).is_some()
            || matches!(
                crate::find_cause::<crate::SupervisorTransportError>(&error),
                Some(crate::SupervisorTransportError::NotSent)
            );
        let message = if definite {
            let gap = farhelm_proto::text::sentence_gap(&reason);
            format!(
                "The new session started, but the original (older) session couldn't be removed: \
                 {reason}{gap}Delete the original when you're ready."
            )
        } else {
            format!(
                "The new session started, but Farhelm couldn't confirm that the original (older) \
                 session was removed ({error:#}). If the original is still listed once the host \
                 is connected, delete it."
            )
        };
        Self {
            replacement,
            reason,
            message,
            original_unknown: !definite,
        }
        .into()
    }
}

/// Leave room for IDs and recovery advice within the CLI's 4096 displayed
/// characters (R-6DFVM). Charge the full length of a possible `\u{10ffff}`
/// escape even for shorter escapes. Keep the tail for Podman warnings.
fn agent_removal_reason(reason: &str) -> String {
    let edge = |chars: &mut dyn Iterator<Item = char>| {
        let mut remaining = 1250usize;
        chars
            .take_while(|&ch| {
                let cost = if farhelm_proto::text::can_be_spelled_out(ch) {
                    10
                } else {
                    1
                };
                if remaining < cost {
                    return false;
                }
                remaining -= cost;
                true
            })
            .map(char::len_utf8)
            .sum::<usize>()
    };
    let head = edge(&mut reason.chars());
    let tail = reason.len() - edge(&mut reason.chars().rev());
    if head >= tail {
        return reason.to_owned();
    }
    format!("{} … {}", &reason[..head], &reason[tail..])
}

/// This advice goes after the IDs, even when the environment has a long name.
fn retained_files(environment: Option<&str>) -> String {
    environment.map_or_else(String::new, |name| {
        format!("Farhelm kept {name} and its files. ")
    })
}

/// This refusal gives us two IDs but no evidence the replacement works.
/// A retry could start a third session, and deleting the original could
/// lose the only working one.
fn retained_agent_create(
    original: &farhelm_proto::SessionRef,
    retained: &crate::client::RetainedReplacement,
    environment: Option<&str>,
) -> SupervisorError {
    let replacement = farhelm_proto::SessionRef::new(original.entry_uuid(), &retained.session_id)
        .expect("the original entry and retained session ID passed admission");
    warn!(
        original = %manager::peer_text(&original.to_string()),
        replacement = %manager::peer_text(&replacement.to_string()),
        "host kept a replacement after launch failed"
    );
    SupervisorError::helm(
        ErrorKind::Conflict,
        format!(
            "New session {replacement}. Old session {original}. {}The old session was left alone. \
             Do not run replace again. {retained}",
            retained_files(environment),
        ),
    )
}

/// We never reached the removal. The old session being present therefore
/// says nothing about whether the unanswered create succeeded.
fn unconfirmed_agent_create(original: &str, environment: Option<&str>) -> SupervisorError {
    SupervisorError::helm(
        ErrorKind::Timeout,
        format!(
            "Old session {original}. {}The old session wasn't removed. The host did not confirm the launch, so a replacement may have started — {}",
            retained_files(environment),
            farhelm_proto::AGENT_REPLACE_UNKNOWN_REMEDY,
        ),
    )
}

/// The session that Replace removes once its replacement runs.
struct Original<'a> {
    id: &'a str,
    expected_agent_instance: Option<String>,
    /// Read before the host confirmed that it had the session, for the case that
    /// another Delete takes the session before the copy.
    viewer_state: store::OriginalState,
    /// Guard for the app's removal. An agent's travels in `agent_replace`.
    guard: farhelm_proto::DeleteGuard,
    /// The removal belongs to a bulk Replace.
    bulk: bool,
    /// Reuse the source checked at creation, including the original launch
    /// before any change to workspace trust when copying (R-NSDWM).
    agent_replace: Option<farhelm_proto::AgentReplace>,
}

/// Replace's delete half: remove the source only after its replacement has
/// passed acceptance, carrying the source's viewer state over first, and
/// leave the user a recovery instruction on either failure. A source the
/// supervisor no longer has counts as removed.
async fn finish_replacement(
    state: &AppState,
    claim: &manager::SessionClaim,
    client: &SupervisorClient,
    Original {
        id,
        expected_agent_instance,
        viewer_state,
        guard,
        bulk,
        agent_replace,
    }: Original<'_>,
    created: farhelm_proto::SessionInfo,
) -> anyhow::Result<Replaced> {
    // Both references belong to the captured entry even after a disconnect.
    let replacement_id = || {
        farhelm_proto::SessionRef::new(&claim.entry_uuid, &created.id)
            .expect("CreateSession admitted the ID and the claim owns a canonical entry")
            .to_string()
    };
    let log_partial = |step: &'static str| {
        let entry = &claim.entry_uuid;
        warn!(
            original = %manager::peer_text(&format!("{entry}:{id}")),
            replacement = %manager::peer_text(&replacement_id()),
            step,
            "replacement created but Replace did not finish cleanly"
        );
    };
    // As for Delete, refuse the old agent's approvals until teardown answers. An
    // agent tries the target's fence without waiting, so it doesn't need
    // to interrupt an environment launch wait to release that fence.
    let _deleting = {
        // Fence viewer writes before copying their state. The per-session
        // deletion mark keeps the fence through the supervisor call without
        // holding the shared mutation gate across that call.
        let _session_mutation = state.tunnels.mutation.lock().await;
        let source = store::SessionKey::new(claim.host, id);
        let waits = if agent_replace.is_some() {
            LaunchWaits::Keep
        } else {
            LaunchWaits::End
        };
        let deleting =
            state
                .approvals
                .deny_session(&source, expected_agent_instance.as_deref(), waits);
        // The store judges by its own list whether the original is gone. The
        // sessions of a host without an identity are only in memory.
        let live = state
            .manager
            .status(claim.host)
            .and_then(|status| status.live_sessions);
        let before = if live.is_some_and(|live| live.iter().any(|info| info.id == id)) {
            store::OriginalState::default()
        } else {
            viewer_state
        };
        if state
            .store
            .inherit_viewer_state(
                &source,
                &store::SessionKey::new(claim.host, &created.id),
                before,
            )
            .await
            .map_err(|error| {
                log_partial("copy viewer state");
                let partial = ReplacementExists::copy_failed(replacement_id(), &error);
                error.context(partial)
            })?
        {
            state.manager.events().bump();
        }
        deleting
    };
    // Replace keeps the source's folder, so the replacement normally keeps
    // the source's checkout referenced and this delete releases nothing. Its
    // notice is still the host's answer to a Delete, and R-74JV4
    // shows a checkout notice wherever a Delete's result is
    // shown, so whatever the host reports is passed on rather than assumed
    // away.
    let removal = match agent_replace {
        Some(source) => client.delete_replaced_session(source).await,
        None => {
            client
                .delete_session_fenced(id, guard, false, bulk, false, expected_agent_instance)
                .await
        }
    };
    let outcome = match removal {
        Ok(outcome) => {
            // As for Delete: an archived source checkout is new Trash content.
            if outcome.archived {
                state.trash_requests.changed(claim.host);
                state.manager.events().bump();
            }
            farhelm_proto::SessionDeleteOutcome {
                notice_paths: crate::notices::clean_notice_paths(outcome.notice_paths),
                ..outcome
            }
        }
        // Something else, such as a Delete that an agent asked for, can remove the
        // source between Replace's create and this removal. The source is gone
        // and the replacement lives, which is what Replace set out to do. In a
        // disposable environment such a Delete leaves the replacement alone,
        // because the environment already counted it (R-SQ92G).
        //
        // The supervisor's word is enough here (R-R73TB): it answers an ordinary
        // Delete with not-found only when it has no such session (R-YNYEV). A
        // not-found that the helm made up itself would say nothing about the
        // host, so only the supervisor's own reply counts.
        Err(delete_error)
            if crate::error_kind_is_a_supervisor_reply(&delete_error)
                && crate::error_kind(&delete_error) == ErrorKind::NotFound =>
        {
            farhelm_proto::SessionDeleteOutcome::default()
        }
        Err(delete_error) => {
            log_partial("remove original");
            return Err(ReplacementExists::removal_error(
                replacement_id(),
                delete_error,
            ));
        }
    };
    forget_deleted_session(state, claim, id).await;
    Ok(Replaced {
        entry_uuid: claim.entry_uuid.clone(),
        session: created,
        outcome,
    })
}

/// A finished Replace retains the new session and the outcome of deleting
/// the source. Partial results travel as [`ReplacementExists`].
pub(crate) struct Replaced {
    /// Successful replies retain the entry that performed both halves.
    pub(crate) entry_uuid: String,
    pub(crate) session: farhelm_proto::SessionInfo,
    /// The app and bell share the paths. Agents receive only the cleanup
    /// text and the archive result.
    pub(crate) outcome: farhelm_proto::SessionDeleteOutcome,
}

/// `POST /api/sessions/{id}/replace` — recreate `id` under a brand-new id on
/// the same host, then remove `id` (R-FHFW5's "replace"). Absent `with`,
/// the replacement carries the same directory, title, and agent as `id`; a
/// present `with` overrides the title and launch instead, while the host and
/// directory stay `id`'s own (R-8885F's "replace with").
/// See [`do_replace_session`] for the operation and its failure rule.
pub(crate) async fn replace_session(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(req): axum::Json<ReplaceReq>,
) -> impl IntoResponse {
    // The router owns both halves: creating the replacement and deleting the
    // source. A disconnect between them must not leave the old session behind,
    // and neither may the reply bound (see `HOST_REPLY_BOUND`), which ends
    // only the wait: both halves still run, and the pushed list shows them.
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    let guard = match delete_guard(
        req.only_if_nothing_alive,
        req.only_if_agent_ended,
        req.refuse_if_tabs_open,
        req.failed_run,
    ) {
        Ok(guard) => guard,
        Err(error) => return http_error(error),
    };
    await_session_action(Arc::clone(&state), LateAction::Replace, false, async move {
        let session_title = listed_title(&state, &key).await;
        match do_replace_session(
            &state,
            &key,
            req.intent_key,
            req.with.map(|body| ReplaceWith {
                body,
                settings_from_source: req.settings_from_source,
            }),
            guard,
            ReplaceConsent {
                expected_agent_instance: req.expected_agent_instance,
                confirm_yolo: req.confirm_yolo,
                expected_launch: req.expected_launch,
            },
            req.bulk,
        )
        .await
        {
            Ok(Replaced {
                entry_uuid,
                session,
                outcome:
                    farhelm_proto::SessionDeleteOutcome {
                        notice: delete_notice,
                        notice_paths: delete_notice_paths,
                        ..
                    },
            }) => {
                let delete_notice_id = match delete_notice.clone() {
                    Some(notice) => {
                        crate::notices::persist_cleanup_notice(
                            &state,
                            key.clone(),
                            notice,
                            session_title.clone(),
                            delete_notice_paths.clone(),
                        )
                        .await
                    }
                    None => None,
                };
                match qualify_session_info(&entry_uuid, session) {
                    Ok(session) => (
                        replace_reply(
                            session,
                            delete_notice,
                            delete_notice_id,
                            delete_notice_paths,
                        ),
                        None,
                        None,
                    ),
                    Err(error) => {
                        action_failure(key, Some(id), session_title, LateAction::Replace, error)
                    }
                }
            }
            Err(error) => action_failure(key, Some(id), session_title, LateAction::Replace, error),
        }
    })
    .await
}

/// The replace endpoint's success body ([`farhelm_proto::SessionReplaceReply`]): the new session's own JSON, plus a
/// `delete_notice` field only when the source's Delete carried one. The notice is the host's text, passed through
/// verbatim like the delete endpoint's, with its bell ID when saved.
fn replace_reply(
    session: farhelm_proto::SessionInfo,
    delete_notice: Option<String>,
    delete_notice_id: Option<i64>,
    delete_notice_paths: Vec<String>,
) -> axum::response::Response {
    axum::Json(farhelm_proto::SessionReplaceReply {
        session,
        delete_notice,
        delete_notice_id,
        delete_notice_paths,
    })
    .into_response()
}

/// `POST /api/sessions/{id}/tabs` — open a terminal tab: a plain shell in
/// the session's working directory (PLAN_M4.md item 2, plumbed through by
/// item 5). No request body: unlike `create_session`, a tab has nothing
/// for a caller to specify.
///
/// The success body is `{"tab": TabInfo}` rather than the bare object
/// `stop`/`delete` use, because there is something to hand back — the
/// minted tab id a client needs before it can attach
/// (`?tab=<id>` on `term_ws`). Every refusal the supervisor can give
/// (vanished working directory, an agent terminal that is gone or cannot
/// be read, a shell dead by reply time) reaches the client through the
/// usual error mapping before the host reply bound.
///
/// Record the tab before returning it (R-86HKJ). If the deadline reply
/// already went out, the session row carries the late success and the
/// bell carries a failure or lost answer (R-Z6GFB).
pub(crate) async fn open_tab(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
) -> impl IntoResponse {
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    let (claim, client) = match route_active_session(&state, &key).await {
        Ok(routed) => routed,
        Err(e) => return http_error(e),
    };
    await_session_action(Arc::clone(&state), LateAction::OpenTab, false, async move {
        let _mutation = state.manager.activity().mutation(key.host);
        let title = listed_title(&state, &key).await;
        match client.open_tab(&key.session_id).await {
            Ok(tab) => {
                record_change(&state, &claim, &key.session_id, |session| {
                    // A listing that started after the tab opened may
                    // already have brought it.
                    if !session.tabs.iter().any(|known| known.id == tab.id) {
                        session.tabs.push(tab.clone());
                    }
                })
                .await;
                (
                    axum::Json(serde_json::json!({ "tab": tab })).into_response(),
                    None,
                    Some(key),
                )
            }
            Err(error) => action_failure(key, Some(id), title, LateAction::OpenTab, error),
        }
    })
    .await
}

/// `DELETE /api/sessions/{id}/tabs/{tab_id}` — close a terminal tab: kill
/// its shell and everything it left behind, then drop the window
/// (PLAN_M4.md item 2). Same empty-object success body as `stop_session`/
/// `delete_session`; an unknown `tab_id` maps to 404 like any other
/// unknown identifier, and a tab whose shell had already exited still
/// closes successfully — `close_tab`'s own idempotency, passed straight
/// through.
///
/// A confirmed close removes the tab from the recorded session (R-86HKJ).
/// That's also how the app sees a late success. On error leave the list
/// alone, since the tab may still be there (R-W9PAV). A late failure
/// names it as the helm saw it before sending Close, even if the
/// session list has changed by the time the answer arrives.
pub(crate) async fn close_tab(
    State(state): State<Arc<AppState>>,
    AxPath((id, tab_id)): AxPath<(String, String)>,
) -> impl IntoResponse {
    let key = match resolve_session_ref(&state, &id).await {
        Ok(key) => key,
        Err(error) => return http_error(error),
    };
    let (claim, client) = match route_active_session(&state, &key).await {
        Ok(routed) => routed,
        Err(e) => return http_error(e),
    };
    await_session_action(
        Arc::clone(&state),
        LateAction::CloseTab,
        false,
        async move {
            let _mutation = state.manager.activity().mutation(key.host);
            let (title, number) = listed_names(&state, &key, Some(&tab_id)).await;
            match client.close_tab(&key.session_id, &tab_id).await {
                Ok(()) => {
                    record_change(&state, &claim, &key.session_id, |session| {
                        session.tabs.retain(|known| known.id != tab_id);
                    })
                    .await;
                    (
                        axum::Json(serde_json::json!({})).into_response(),
                        None,
                        None,
                    )
                }
                Err(error) => {
                    // Two closes on the same session can be waiting at once.
                    // Only this tab's waiting line should go when its notice lands.
                    let mut report = LateReport::problem(
                        key,
                        Some(id),
                        Some(tab_id),
                        title,
                        LateAction::CloseTab,
                        &error,
                    );
                    // The window names the tab on a timely refusal. Only
                    // the bell needs the helm to supply the name (R-W9SPS).
                    if let Some(report) = &mut report {
                        let name = number
                            .map_or_else(|| "a terminal tab".into(), |n| format!("Terminal {n}"));
                        report.detail = format!("Problem closing {name}: {}", report.detail);
                    }
                    (http_error(error), report, None)
                }
            }
        },
    )
    .await
}

// Tests occupy three quarters of this module, so they live in a sibling file. `#[path]`
// keeps them under `sessions` with private-item access and no visibility changes.
#[cfg(test)]
#[path = "sessions_tests.rs"]
mod tests;

/// Reusable environment intent survives deletion of its disposable host.
/// Listing it reads only helm-owned history and requires no supervisor dial.
pub(crate) async fn environment_launch_history(
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    match state.store.environment_launch_history().await {
        Ok(entries) => axum::Json(entries).into_response(),
        Err(error) => http_error(error),
    }
}

/// Historical container choices remain readable but cannot authorize new work
/// or metadata writes. Read this from the source before Clone or either Replace
/// path can dispatch a create, including a fresh checkout's recovery lookup.
pub(crate) fn refuse_retired_source(source: &farhelm_proto::SessionInfo) -> anyhow::Result<()> {
    if source
        .launch
        .agent_selection()
        .is_some_and(|selection| selection.container.is_some())
    {
        return Err(invalid_request(
            farhelm_proto::RETIRED_CONTAINER_REASON.into(),
        ));
    }
    Ok(())
}

/// Withdraw conveniences for a known retired row without adding supervisor
/// requests to terminal, file and tunnel admission. The supervisor checks its
/// own session record at dispatch even when the helm cannot read a cached row.
pub(crate) async fn route_active_session(
    state: &AppState,
    key: &store::SessionKey,
) -> anyhow::Result<(manager::SessionClaim, Arc<SupervisorClient>)> {
    let routed = route_session(state, key).await?;
    cached_active_launch(state, key).await?;
    Ok(routed)
}

/// A delayed result may outlive its request. These messages travel as plain
/// host text, without the typed ID that accompanies an immediate refusal.
pub(crate) fn background_failure(error: &anyhow::Error) -> String {
    if crate::find_cause::<DuplicateSessionRefusal>(error).is_some() {
        manager::DUPLICATE_NOTICE.to_owned()
    } else {
        format!("{error:#}")
    }
}

/// File transfers and terminal attachments bypass the UI channel. Their
/// clients escape the whole error as host text, which would escape an ID
/// a second time. Leave the comparison to Hosts on these routes.
pub(crate) async fn route_stream(
    state: &AppState,
    key: &store::SessionKey,
) -> anyhow::Result<(manager::SessionClaim, Arc<SupervisorClient>)> {
    route_active_session(state, key).await.map_err(|error| {
        if crate::find_cause::<DuplicateSessionRefusal>(&error).is_some() {
            anyhow::Error::new(SupervisorError::helm(
                ErrorKind::Conflict,
                "Request refused, so nothing was queued. The session's host reported a Farhelm ID \
                 that matched another entry's ID. Resolve the conflict in the Hosts panel in the main window."
                    .to_owned(),
            ))
        } else {
            error
        }
    })
}

/// Enforce the retired container's Delete-only rule, including on local
/// metadata writes. Restart also needs the launch to check its agent type.
/// Cached absence grants no lifecycle authority. The owning host checks remain.
async fn cached_active_launch(
    state: &AppState,
    key: &store::SessionKey,
) -> anyhow::Result<Option<SessionLaunch>> {
    if let Some(source) = state
        .store
        .cached_session(key.host, &key.session_id)
        .await?
    {
        refuse_retired_source(&source)?;
        return Ok(Some(source.launch));
    }
    Ok(None)
}
