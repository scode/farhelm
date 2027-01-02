//! Named per-message handlers for `handle_control`'s dispatch.
//!
//! One `async fn handle_<message>` per substantial `ControlMsg` variant
//! (M4.5's structural pass — functional no-op, see PLAN.md's milestone
//! ladder); `handle_control` itself is just the dispatch match. Each
//! handler owns exactly the connection-local state its message can
//! mutate and otherwise leans on `Supervisor` methods (`service::core`)
//! and the other `service` submodules for everything else.
//!
//! `handle_control` receives that connection-local state as one
//! [`ConnectionCtx`] and hands each arm only the fields its message may
//! touch — the bundle stops here deliberately, so a handler's signature
//! still says what it is allowed to reach. The heavier arms delegate
//! their substance too: `ListSessions` to `listing::list_all` and
//! `DeleteSession` to `Supervisor::prepare_teardown` and `finish_teardown`.
//! The handler checks the preconditions and shapes the reply.

use super::channels::ConnectionChannels;
use super::connection::{
    ConnectionCtx, admit_or_refuse, notify_detached, reply_frame, send_reply,
    set_attachment_paused, spawn_admitted,
};
use super::core::{
    CreateInputs, RequestError, SessionEntry, Supervisor, create_fingerprint,
    ensure_title_printable, error_kind, require_active_launch, terminal_less_launch_may_be_live,
    truncate_for_error,
};
use super::launch_artifacts::{
    append_launch_excerpt, cleanup_error_once, read_launch_sentinel, sentinel_could_still_apply,
    stopped_before_start, wrapper_failure_detail,
};
use super::listing::list_all;
use super::status::entry_info;
use super::sweep::{CleanupAction, cleanup_failure};
use super::sweep::{
    Reaped, ScopeUnits, StopFailure, SweepTarget, reap_process_tree, stop_live_agent,
};
use super::teardown::TeardownError;
use super::terminals::{
    ActiveAttach, AttachInput, AttachmentKey, DETACH_REASON_REPLACED, DETACH_REASON_TAKEOVER,
    InputRoute, MAX_LEASE_BYTES, SUPERVISOR_STOPPING, TerminalId, displaced_by_attach,
    join_forwarder, missing_agent_host, resolve_terminal,
};
use super::uploads::{
    MAX_UPLOADS_PER_CONNECTION, UPLOAD_COMMIT_QUEUE, UPLOAD_SIGNAL_QUEUE, UploadHandle,
    UploadIntake, UploadOutcome, UploadRequest, UploadRoute, UploadSignal, commit_without_upload,
    run_upload,
};
use crate::store::{DedupScope, IntentClaim, LastOutcome, Transition};
use crate::terminal_process::TerminalProbe;

use farhelm_proto::tcp_relay::TcpRelayState;
use farhelm_proto::{
    AgentVerb, ControlMsg, DetachCode, ErrorKind, Frame, MAX_SESSION_ID_BYTES,
    ResolvedGithubCheckout, SessionInfo, SessionLaunch, TerminalSelector,
    github_checkout::GithubPreviewRequest,
};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};

/// A directory browse may block in a filesystem implementation, but it must
/// not occupy one of the shared request-admission permits indefinitely.
///
/// This is deliberately generous: normal local and remote mounts should
/// finish much sooner, while expiry replies without waiting for the worker.
/// The worker keeps its separate supervisor-wide permit until the filesystem
/// call returns, so repeated timeouts cannot multiply stuck blocking work.
const DIRECTORY_BROWSE_TIMEOUT: Duration = Duration::from_secs(30);
use tracing::{debug, warn};

/// Combined byte cap on every caller-supplied field a `CreateSession` can
/// persist or return, enforced before `create_session` does anything.
///
/// Without this, a request whose fields nearly fill `MAX_FRAME_LEN` can
/// succeed at creating the session, and only then discover that its
/// `SessionCreated` reply — the same fields again, plus the generated id
/// and the frame wrapper — exceeds the cap and gets degraded to an
/// `Error` by `reply_frame`. That leaves the session alive while the
/// caller is told the request failed, with no way to learn the id needed
/// to attach to (or tear down) the very session it just created. 64 KiB
/// is orders of magnitude beyond any real cwd, launch selector,
/// title, or resume template. Capping the inputs this far below the frame
/// limit makes an oversized `SessionCreated` reply structurally
/// impossible and bounds the stored fingerprint copy, before
/// `create_session` has touched storage, a terminal, or the filesystem.
///
/// The value and the sum it bounds live in `farhelm-proto`, which the helm
/// also counts environment creates with before it starts a billed host
/// (R-D11RG).
pub(crate) use farhelm_proto::CREATE_FIELD_CAP;

/// An agent's Replace needs Delete's checks even for resumable sessions.
/// Only the marked bar also checks whether a conversation can be resumed.
pub(crate) enum ReplaceSource {
    Bulk(farhelm_proto::BulkReplace),
    Agent(farhelm_proto::AgentReplace),
}

impl ReplaceSource {
    /// Recheck under the source's lifecycle claim after create admission.
    /// A wait for directory admission can outlast a command on the source.
    /// Only try its fence here, and never wait on a possible reciprocal request.
    pub(super) async fn check(self, sup: &Supervisor) -> anyhow::Result<()> {
        // Both the lifecycle claim and any agent fence end before
        // launch. Delete takes them again just before teardown.
        let (id, _fence) = match &self {
            Self::Bulk(source) => (&source.session_id, None),
            Self::Agent(source) => {
                let fence = sup.agent_request_locks.try_claim(&source.session_id).ok_or_else(|| {
                    RequestError::new(ErrorKind::Conflict,
                        "No replacement was started. The target session has a Farhelm command in flight. Try again after it finishes.")
                })?;
                (&source.session_id, Some(fence))
            }
        };
        let _source = sup.lifecycle_locks.claim(id).await;
        let entry = sup.sessions.lock().await.get(id).cloned().ok_or_else(|| {
            RequestError::new(
                ErrorKind::Conflict,
                match &self {
                    Self::Bulk(_) => {
                        "The original session is no longer available. Check the session list."
                    }
                    // The agent can't see whether a replacement opened.
                    Self::Agent(_) => {
                        "No replacement was started. The original session is no longer available. \
                         Check `farhelm agent sessions`."
                    }
                },
            )
        })?;
        match &self {
            ReplaceSource::Bulk(source) => {
                sup.check_bulk_replace(&entry, Some(source.guard)).await?
            }
            ReplaceSource::Agent(source) => {
                let before_launch = |mut refusal: RequestError| {
                    // Delete can supply a sentence fragment. It follows a full stop here.
                    if let Some(first) = refusal.message.get_mut(..1) {
                        first.make_ascii_uppercase();
                    }
                    refusal
                        .message
                        .insert_str(0, "No replacement was started. ");
                    refusal
                };
                check_copied_launch(&entry, source.expected_launch.as_deref())
                    .map_err(before_launch)?;
                // Discard the findings. Even unconditional Delete can
                // refuse late, e.g. on a failed scope listing.
                prepare_session_delete(
                    sup,
                    &entry,
                    id,
                    source.guard,
                    super::core::DeleteMode::AgentReplace,
                )
                .await
                .map_err(before_launch)?;
            }
        }
        Ok(())
    }
}

/// Restart with can change the launch while the helm waits for either
/// request. Compare under the source's lifecycle claim, before Delete can
/// settle any launch records. Compare the original words even if the new
/// launch uses a different workspace trust setting (R-0RPAD).
fn check_copied_launch(
    entry: &SessionEntry,
    expected: Option<&SessionLaunch>,
) -> Result<(), RequestError> {
    if expected.is_some_and(|launch| launch != &entry.info.launch) {
        return Err(RequestError::new(
            ErrorKind::Conflict,
            "The original session's launch changed after it was copied. Check its current settings.",
        ));
    }
    Ok(())
}

/// Reply to `req_id` with a refusal of `kind`.
///
/// Ordinary refusals have no bearing on recovery. Only [`unavailable_attach`]
/// can report a lasting problem to a viewer.
async fn reply_error(
    tx: &mpsc::Sender<Frame>,
    req_id: u64,
    kind: ErrorKind,
    message: impl Into<String>,
) {
    send_reply(
        tx,
        &ControlMsg::Error {
            lasting_refusal: false,
            create_unaccepted: false,
            req_id,
            kind,
            message: message.into(),
        },
    )
    .await;
}

/// Reply to `req_id` with a failure, classified by [`error_kind`] and
/// rendered with its whole context chain (`{:#}`), the one rendering every
/// handler uses for an internal error.
async fn reply_failure(tx: &mpsc::Sender<Frame>, req_id: u64, error: &anyhow::Error) {
    reply_error(tx, req_id, error_kind(error), format!("{error:#}")).await;
}

/// The error reply frame, for the attach path, which sends through the
/// admission permit it reserved rather than awaiting `tx`.
fn error_frame(req_id: u64, kind: ErrorKind, message: impl Into<String>) -> Frame {
    reply_frame(&ControlMsg::Error {
        lasting_refusal: false,
        create_unaccepted: false,
        req_id,
        kind,
        message: message.into(),
    })
}

/// Validate the fresh destination before resolution can contact a peer or
/// reserve an intent. The returned encoded size belongs to the same total
/// create allowance as the launch fields: the original client identity and
/// accepted preview are durable input too, not free routing metadata.
///
/// Per-path and hook limits are independent of that total. Error messages
/// identify only fields and sizes, since hook bodies may contain credentials.
fn validate_checkout_fields(checkout: &ResolvedGithubCheckout) -> Result<usize, String> {
    if checkout.client_identity.is_empty() {
        return Err("managed checkout requires a nonempty client request identity".into());
    }
    for (field, value) in [
        ("root", checkout.root.as_str()),
        ("preview root", checkout.preview.canonical_root.as_str()),
        ("preview basename", checkout.preview.basename.as_str()),
        ("preview cwd", checkout.preview.cwd.as_str()),
    ] {
        if value.len() > 4096 {
            return Err(format!(
                "managed checkout {field} exceeds the 4096-byte limit"
            ));
        }
    }
    if checkout
        .post_clone
        .as_ref()
        .is_some_and(|hook| hook.len() > 16 * 1024)
    {
        return Err("managed checkout post-clone command exceeds the 16384-byte limit".into());
    }
    let bytes = serde_json::to_vec(checkout)
        .expect("resolved checkout is always serializable")
        .len();
    if bytes > CREATE_FIELD_CAP {
        return Err(format!(
            "serialized checkout fields are {bytes} bytes, exceeding the {CREATE_FIELD_CAP}-byte limit"
        ));
    }
    Ok(bytes)
}

/// Byte cap on `CreateSession`'s `intent_key` (PLAN_M3.md item 6),
/// enforced alongside `CREATE_FIELD_CAP` before any lookup or write.
///
/// Separate from that cap rather than folded into it, because what the two
/// protect is different in kind: the field cap bounds a REPLY that would
/// otherwise be undeliverable, while this one bounds each durable reservation's
/// primary key (see `store::Reservation`). Session lifetime and refusal expiry
/// bound retention, but cannot make one arbitrarily large key cheap. 512 bytes
/// is two orders of magnitude beyond a UUID — the shape the UI actually sends — while
/// still leaving room for a caller that prefers structured keys.
const INTENT_KEY_CAP: usize = 512;

/// The launch a `CreateSession` runs, or why it has none, before any
/// reservation work begins.
///
/// Every create that reaches this point comes from the helm with a resolved
/// launch. The inheritance selector on the wire is a session-authenticated
/// spawn's, and those are now relayed to the helm instead of answered here
/// (protocol 41; see `handle_restricted_control`), so a create carrying it is
/// refused. Retired container choices are also refused before a reservation can
/// grant them recovery authority. A launch is held to its shape rules here
/// ([`SessionLaunch::validate_new`]), so a malformed one is refused before a
/// reservation exists and stays correctable under the same key. Every refusal
/// is `ErrorKind::InvalidRequest`, and the `Err` is the user-facing message
/// verbatim (R-0GZCQ's concrete, actionable errors).
fn create_launch(
    launch: Option<SessionLaunch>,
    inherit_agent: bool,
) -> Result<SessionLaunch, String> {
    match (launch, inherit_agent) {
        (Some(launch), false) => {
            require_active_launch(&launch).map_err(|error| error.message)?;
            launch.validate_new()?;
            Ok(launch)
        }
        (_, true) => Err(
            "a create cannot inherit a launch here; `farhelm spawn --inherit-agent` goes through \
             the helm"
                .to_string(),
        ),
        (None, false) => Err("a create must carry a launch".to_string()),
    }
}

/// One `CreateSession` request's fields as the wire carried them.
///
/// Only the full-authority dispatcher builds one, and hands it to
/// [`handle_create_session`] beside the facts only the dispatcher knows
/// (admission, a resolved mode) instead of passing twenty positional
/// arguments. A session-authenticated create is refused before any of its
/// fields is read (protocol 41), which is what lets `request_fingerprint`,
/// a field that widens what replays, be honored here without an authority
/// check of its own.
struct CreateRequest {
    agent_replace: Option<farhelm_proto::AgentReplace>,
    /// Only the marked bar chooses Replace from a missing Resume offer.
    bulk_replace: Option<farhelm_proto::BulkReplace>,
    setup_persistent_hooks: bool,
    prompt: Option<String>,
    synthetic_prompt: bool,
    /// This start's extra instructions from the helm; see `ControlMsg::CreateSession::extra_instructions`.
    extra_instructions: Option<String>,
    named_start: Option<farhelm_proto::NamedConversationStart>,
    goal_consent: Option<farhelm_proto::ResumeGoalConsent>,
    cwd: String,
    /// What the new session runs. `None`, or `inherit_agent`, is refused
    /// (see [`create_launch`]).
    launch: Option<SessionLaunch>,
    inherit_agent: bool,
    title: Option<String>,
    cols: u16,
    rows: u16,
    intent_key: Option<String>,
    /// The helm's digest of an agent's request, compared on a retry in place
    /// of the resolved fields (protocol 43); see
    /// `ControlMsg::CreateSession::request_fingerprint`.
    request_fingerprint: Option<String>,
    /// The helm-resolved fresh-checkout intent (protocol 24). Passed through
    /// to the create path untouched: validation, fingerprinting, and
    /// allocation all happen in the create path (Design C), never in the
    /// dispatcher.
    github_checkout: Option<ResolvedGithubCheckout>,
}

/// Whether `digest` has the shape of the helm's request fingerprint: a
/// SHA-256 written as 64 lowercase hexadecimal characters. Shape is the whole
/// check: the supervisor cannot recompute the digest, and only bounds what a
/// reservation stores for it.
fn is_request_digest(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Admit a shaped create, then let the supervisor own every shared wait and
/// durable step. Shape refusals remain inline and precede a busy refusal;
/// intent and directory admission still precede the combined field cap.
/// Keeping the permit and the existing reply tail on the owned task means
/// disconnect cleanup can abandon its waiter without interrupting a launch.
async fn handle_create_session(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    panics: &mpsc::Sender<Box<dyn std::any::Any + Send + 'static>>,
    req_id: u64,
    request: CreateRequest,
) {
    let CreateRequest {
        agent_replace,
        bulk_replace,
        setup_persistent_hooks,
        synthetic_prompt,
        prompt,
        extra_instructions,
        named_start,
        goal_consent,
        cwd,
        launch,
        inherit_agent,
        title,
        cols,
        rows,
        intent_key,
        request_fingerprint,
        github_checkout,
    } = request;
    let checkout_bytes = match github_checkout
        .as_ref()
        .map(validate_checkout_fields)
        .transpose()
    {
        Ok(bytes) => bytes.unwrap_or(0),
        Err(message) => {
            reply_error(tx, req_id, ErrorKind::InvalidRequest, message).await;
            return;
        }
    };
    let mode = match create_launch(launch, inherit_agent) {
        Ok(mode) => mode,
        Err(message) => {
            reply_error(tx, req_id, ErrorKind::InvalidRequest, message).await;
            return;
        }
    };
    if let Err(message) = mode.validate_initial_prompt(prompt.as_deref(), named_start.is_some()) {
        reply_error(tx, req_id, ErrorKind::InvalidRequest, message).await;
        return;
    }
    // Reject a launch we couldn't adopt again. The checkpoint binds
    // this source to the initial Claude prompt (R-AE47K).
    if synthetic_prompt
        && (prompt.is_none()
            || !mode
                .agent_selection()
                .is_some_and(|selection| selection.harness.requires_claude_consent()))
    {
        reply_error(
            tx,
            req_id,
            ErrorKind::InvalidRequest,
            "Agent attribution requires an initial Claude (Farhelm) prompt.",
        )
        .await;
        return;
    }
    if agent_replace.is_some()
        && (bulk_replace.is_some()
            || intent_key.is_some()
            || github_checkout.is_some()
            || named_start.is_some())
    {
        reply_error(
            tx,
            req_id,
            ErrorKind::InvalidRequest,
            "An agent's Replace cannot also request bulk replacement, a retry key, \
             a new checkout or a named conversation.",
        )
        .await;
        return;
    }
    if let Some(named) = &named_start {
        let refusal = if bulk_replace.is_some() {
            Some("Bulk Replace cannot resume a named conversation".to_string())
        } else if github_checkout.is_some() {
            Some(
                "named conversations require an existing folder, not a new managed checkout"
                    .to_string(),
            )
        } else {
            super::core::validate_named_start(&mode, named).err()
        };
        if let Some(message) = refusal {
            reply_error(tx, req_id, ErrorKind::InvalidRequest, message).await;
            return;
        }
    }
    if let Some(message) = match intent_key.as_deref() {
        Some("") => Some("intent key must not be empty".to_string()),
        Some(key) if key.len() > INTENT_KEY_CAP => Some(format!(
            "intent key is {} bytes, exceeding the {INTENT_KEY_CAP}-byte limit",
            key.len()
        )),
        _ => None,
    }
    .or_else(|| match request_fingerprint.as_deref() {
        // Checked by shape rather than counted into the create-field cap
        // below: the helm sends a SHA-256 in hex, and anything else is not
        // one, so a fixed length bounds what the reservation stores.
        Some(digest) if !is_request_digest(digest) => {
            Some("request fingerprint must be 64 lowercase hexadecimal characters".to_string())
        }
        Some(_) if github_checkout.is_some() => Some(
            "a create cannot carry both a request fingerprint and a managed checkout".to_string(),
        ),
        // Without a key there is nothing to compare it with, and a helm that
        // sent one had meant the create to be keyed: refusing says so,
        // where ignoring it would quietly make the create unkeyed.
        Some(_) if intent_key.is_none() => {
            Some("a request fingerprint needs an intent key".to_string())
        }
        _ => None,
    }) {
        reply_error(tx, req_id, ErrorKind::InvalidRequest, message).await;
        return;
    }
    let replace = agent_replace
        .map(ReplaceSource::Agent)
        .or_else(|| bulk_replace.map(ReplaceSource::Bulk));
    let Some(permit) = admit_or_refuse(&sup.admission, tx, req_id).await else {
        return;
    };
    let owned_sup = Arc::clone(sup);
    let owned_tx = tx.clone();
    let mutation = tokio::spawn(async move {
        let _permit = permit;
        let sup = &owned_sup;
        let tx = &owned_tx;
        let mut guards = match sup.admit_create(intent_key.as_deref()).await {
            Ok(guards) => guards,
            Err(error) => {
                reply_failure(tx, req_id, &error).await;
                return;
            }
        };
        // Every refusal from here on releases `guards` before replying:
        // `send_reply` may wait on a full writer queue, and the guards include
        // the host-wide create mutex. A client that stops reading must not freeze
        // every other create.
        // One accounting for every caller-supplied field the supervisor can
        // copy into a durable fingerprint. Retention bounds a row's lifetime,
        // not its size: omitting any part of the launch would leave
        // an unbounded write path through a cap the other fields cannot dodge.
        // R-34SJ0's 64 KiB create bound counts the whole launch (command,
        // resume command, and the rest), using its stored shape and the
        // same byte budget as before the permission migration. The resume
        // command's element count is bounded separately: ten thousand EMPTY
        // elements cost almost no bytes and are still nothing a resume
        // command could legitimately be. The helm counts environment creates
        // through the same helper before it starts a billed host for one
        // (R-D11RG).
        let refusal = farhelm_proto::CreateFields {
            cwd: &cwd,
            launch: &mode,
            named_start: named_start.as_ref(),
            prompt: prompt.as_deref(),
            checkout_bytes,
            title: title.as_deref(),
        }
        .check()
        .err();
        if let Some(message) = refusal {
            drop(guards);
            reply_error(tx, req_id, ErrorKind::InvalidRequest, message).await;
            return;
        }
        // The fingerprint binds the resolved bundle, so a retry that would
        // launch something different changes the fingerprint instead of
        // replaying a launch shaped by stale data. A fresh-checkout create binds
        // the helm's resolved checkout intent beside it (R1.4's versioned
        // discriminant, now `github_checkout_v4`). An agent's create binds the
        // request the agent sent instead (`agent_request_fingerprint`), including
        // its conversation ID, so a retry replays even when a template was edited.
        let idempotency = intent_key.map(|intent_key| IntentClaim {
            intent_key,
            fingerprint: match request_fingerprint.as_deref() {
                Some(digest) => super::core::agent_create_fingerprint(digest, prompt.as_deref()),
                None if named_start.is_some() => super::core::named_create_fingerprint(
                    &cwd,
                    &mode,
                    title.as_deref(),
                    named_start.as_ref().expect("named branch"),
                    prompt.as_deref(),
                ),
                None => create_fingerprint(
                    github_checkout.as_ref(),
                    &cwd,
                    &mode,
                    title.as_deref(),
                    prompt.as_deref().map(|text| (text, synthetic_prompt)),
                ),
            },
            dedup_scope: DedupScope::SessionLifetime,
        });
        guards.goal_consent = goal_consent;
        let refusal_claim = idempotency.clone();
        match sup
            .create_session_admitted(
                CreateInputs {
                    setup_persistent_hooks,
                    synthetic_prompt,
                    prompt,
                    extra_instructions,
                    named_start,
                    cwd: &cwd,
                    github_checkout,
                    launch: mode,
                    title,
                    cols,
                    rows,
                },
                idempotency,
                guards,
                replace,
            )
            .await
        {
            Ok(session) => {
                send_reply(tx, &ControlMsg::SessionCreated { req_id, session }).await;
            }
            Err(e) => {
                if let Some(kept) = e.downcast_ref::<super::core::RetainedReplacement>() {
                    // The helm needs the ID even if the diagnostic is too
                    // large to send. Keep the cause here for investigation.
                    warn!(error = %format!("{e:#}"), "agent replacement launch failed");
                    send_reply(
                        tx,
                        &ControlMsg::AgentReplacementRetained {
                            req_id,
                            session_id: kept.0.clone(),
                        },
                    )
                    .await;
                    return;
                }
                // Missing proof remains an ordinary error. A failed lookup must
                // not turn an ambiguous create into permission to mint another key.
                let create_unaccepted = match refusal_claim {
                    Some(claim) => sup
                        .ordinary_create_was_refused(&claim)
                        .await
                        .unwrap_or(false),
                    None => false,
                };
                send_reply(
                    tx,
                    &ControlMsg::Error {
                        req_id,
                        kind: error_kind(&e),
                        message: format!("{e:#}"),
                        lasting_refusal: false,
                        create_unaccepted,
                    },
                )
                .await;
            }
        }
    });
    tasks.spawn(forward_owned_request_panic(mutation, panics.clone()));
}

/// Preserve an inline request's original panic on its connection reader.
/// Normal results and replies belong to the owned work. A full handoff already
/// holds the panic that will end the reader; a closed one has no reader left.
/// Neither case warrants awaiting capacity or fabricating a second outcome.
async fn forward_owned_request_panic(
    mutation: tokio::task::JoinHandle<()>,
    panics: mpsc::Sender<Box<dyn std::any::Any + Send + 'static>>,
) {
    if let Err(join) = mutation.await {
        if join.is_panic() {
            let _ = panics.try_send(join.into_panic());
        } else {
            warn!(error = %join, "supervisor-owned request task was cancelled");
        }
    }
}

/// Describe a renamed session with the same freshness contract as a list.
///
/// The timer supplies launch errors, Resume readiness and notifications;
/// this reply reads the terminal's liveness and the session's tabs as they
/// are now.
async fn session_info_now(
    sup: &Arc<Supervisor>,
    entry: &Arc<SessionEntry>,
) -> anyhow::Result<SessionInfo> {
    sup.with_checkout_metadata(entry_info(entry)).await
}

/// Spawned onto its own task rather than awaited inline: this
/// handler is reached from `handle_connection`'s single serial read
/// loop, and a listing waits for a list permit and reads the
/// checkout registry, either of which can take a while under
/// load. Awaiting it inline would stall every OTHER request on this
/// connection — attach, input, another session's list/stop/
/// delete — behind this one `ListSessions`. Spawning is safe:
/// this handler only reads `sup.sessions` under its own lock hold
/// and never touches channel routes (connection-local state,
/// never shared with a spawned task), the map-wide mutex
/// already tolerates concurrent requests interleaving (see the
/// `Supervisor` struct's lock-discipline docs), and replies are
/// correlated by `req_id` rather than by arrival or completion
/// order (already true of every request on this connection).
///
/// Tracked in `tasks` (a `JoinSet`) rather than a bare `tokio::spawn`, so
/// the connection's shutdown tail drains or reaps it; see
/// `HANDLER_SHUTDOWN_TIMEOUT`'s docs.
///
/// ## Its own limit, waited for inside the task
///
/// A listing is not a management operation and does not take one of the
/// management slots (`HANDLER_ADMISSION_PERMITS`): with eight Stops,
/// Restarts or Deletes sitting out their kill grace periods, waiting for a
/// slot here froze this connection's read loop, and with it every
/// keystroke to every session on the host, until one of them finished.
/// R-1QVQG forbids the list from
/// waiting on those operations at all. It takes a permit from
/// `Supervisor::list_admission` instead, and waits for it INSIDE the
/// spawned task, the way Delete waits for its management slot, so the read
/// loop moves on at once whatever the limit's state.
///
/// Waiting inside the task means a list request queued behind a busy
/// limit is a tracked task that already exists. Nothing caps how many of
/// those there can be except how many list requests the peer has
/// outstanding on this connection, and that is small but more than one:
/// the helm's periodic refresh, its session-detail reads, replace-with and
/// an agent's clone each send their own. The peer is an authenticated
/// helm with that fixed set of callers, so that is not a number worth a
/// second cap.
///
/// ## The reply is the whole list
///
/// There is nothing to validate on the way in: `ListSessions` carries
/// only its `req_id` (`PROTOCOL_VERSION` 14), and `list_all` answers with
/// every session up to `LIST_SESSIONS_CAP`, flagging a cut. A reply too
/// large for one frame is not budgeted for here — `reply_frame`'s
/// oversize defusal turns it into an `Internal` error, and the helm keeps
/// its previous cache; see the cap's own docs in `farhelm-proto` for why
/// that is an accepted failure rather than a case worth a byte budget.
async fn handle_list_sessions(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
) {
    let sup2 = Arc::clone(sup);
    let tx = tx.clone();
    tasks.spawn(async move {
        let sup = sup2;
        let permit = Arc::clone(&sup.list_admission)
            .acquire_owned()
            .await
            .expect("list admission semaphore is never closed");
        let sealed = sup.sealed.load(std::sync::atomic::Ordering::SeqCst);
        let mut reply = list_reply(req_id, list_all(&sup).await, sealed);
        // The send would replace a listing too large for one frame with an
        // error, and with it the seal; a sealed supervisor sends the minimal
        // sealed listing instead (see `list_reply`).
        if sealed && Frame::control(&reply).exceeds_max_len() {
            reply = list_reply(
                req_id,
                Err(anyhow::anyhow!("the listing exceeds a frame")),
                true,
            );
        }
        // The limit bounds what building a list costs, not delivering it.
        // Sending awaits this connection's bounded writer queue, and a peer
        // that has stopped reading would otherwise hold every list permit
        // in the supervisor behind its own full queue, so that lists on
        // every other connection waited too.
        drop(permit);
        send_reply(&tx, &reply).await;
    });
}

/// The reply to `ListSessions`: the listing, or the error that ended it,
/// except that a sealed supervisor always reports its seal (see the arm).
/// Separate from the handler so tests can exercise the reply rule without
/// making the listing's checkout projection fail.
fn list_reply(
    req_id: u64,
    listed: anyhow::Result<super::listing::ListReply>,
    sealed: bool,
) -> ControlMsg {
    match listed {
        Ok(list) => ControlMsg::SessionList {
            req_id,
            sessions: list.sessions,
            truncated: list.truncated,
            // A snapshot is enough: the seal only ever turns on, and the
            // seal itself hints a listing change, so a helm that read
            // "unsealed" here lists again and sees it.
            sealed,
        },
        // A sealed supervisor's environment is about to be destroyed,
        // and the seal is what tells the helm to do it, so it must not
        // depend on describing the sessions: one whose teardown failed
        // after the seal may no longer be describable. No sessions, cut
        // short (so the helm infers no removals from it), and sealed.
        Err(e) if sealed => {
            warn!(error = %format!("{e:#}"),
                "a sealed supervisor could not describe its sessions; listing only the seal");
            ControlMsg::SessionList {
                req_id,
                sessions: Vec::new(),
                truncated: true,
                sealed: true,
            }
        }
        // A listing failure, such as an unreadable checkout registry, is an
        // `Internal` carrying the original error. The ticker reads launch
        // artifacts independently of listing (see `list_all`).
        Err(e) => ControlMsg::Error {
            lasting_refusal: false,
            create_unaccepted: false,
            req_id,
            message: format!("{e:#}"),
            kind: ErrorKind::Internal,
        },
    }
}

/// Run host-directory browsing outside the connection loop. The supervisor
/// owns path expansion and disk access, so the helm never accidentally lists
/// its own filesystem for a remote destination.
async fn handle_browse_directory(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
    cwd: String,
    membership_only: bool,
) {
    let sup2 = Arc::clone(sup);
    spawn_admitted(&sup.admission, tasks, tx, req_id, |tx| async move {
        let reply = directory_browse_reply(
            req_id,
            DIRECTORY_BROWSE_TIMEOUT,
            sup2.inspect_directory(&cwd, membership_only),
        )
        .await;
        send_reply(&tx, &reply).await;
    })
    .await;
}

/// Turn one directory-browse result into the protocol reply while enforcing
/// the request's finite lifetime.
///
/// The future is passed in rather than constructing it here so this policy
/// can be tested with a deliberately stalled operation. Expiry drops the
/// caller's awaiter and releases the handler admission permit. Production
/// browse work owns a distinct filesystem-worker permit until its blocking
/// operation returns; dropping this future never claims to cancel that work.
async fn directory_browse_reply<F>(req_id: u64, timeout: Duration, browse: F) -> ControlMsg
where
    F: std::future::Future<Output = anyhow::Result<super::core::DirectoryBrowse>>,
{
    match tokio::time::timeout(timeout, browse).await {
        Ok(Ok(list)) => ControlMsg::DirectoryListing {
            req_id,
            cwd: list.cwd,
            parent: list.parent,
            children: list.children,
            truncated: list.truncated,
            managed_checkout: list.managed_checkout,
            invalid_utf8: list.invalid_utf8,
        },
        Ok(Err(error)) => ControlMsg::Error {
            lasting_refusal: false,
            create_unaccepted: false,
            req_id,
            message: format!("{error:#}"),
            kind: ErrorKind::InvalidRequest,
        },
        Err(_) => ControlMsg::Error {
            lasting_refusal: false,
            create_unaccepted: false,
            req_id,
            message: format!("directory browse did not finish within {timeout:?}"),
            kind: ErrorKind::Internal,
        },
    }
}

/// Names the lifecycle mutation whose reply waiter is being observed.
///
/// Keeping the operation-specific wording in one value avoids an opaque
/// boolean at the call site and keeps the user-facing failure contract beside
/// the operation it describes.
#[derive(Clone, Copy)]
enum LifecycleMutation {
    Stop,
    Restart,
    InspectResumeGoal,
    ChangePermission,
    Prompt,
}

impl LifecycleMutation {
    /// Explain the failure without pretending to know a restarted agent's
    /// final state.
    fn panic_message(self, join: &tokio::task::JoinError) -> String {
        match self {
            Self::Stop => format!("the session stop task failed: {join}"),
            Self::InspectResumeGoal => format!("the resume goal inspection task failed: {join}"),
            Self::Restart => format!(
                "the session restart task failed, so it is unknown whether the old agent was stopped or a new one started: {join}"
            ),
            Self::ChangePermission => {
                format!("the permission change could not be confirmed: {join}")
            }
            Self::Prompt => {
                format!("the prompt delivery task failed, so delivery may be partial: {join}")
            }
        }
    }
}

/// Turn a supervisor-owned mutation panic into the request's terminal reply.
///
/// The mutation sends its own reply on every path it completes. If it panics,
/// this waiter is the only code left that can answer the request id. Without
/// that answer a caller with no deadline waits until the connection drops.
/// Delete's waiter follows the same rule inline,
/// because it also delivers the mutation's returned outcome.
async fn wait_for_mutation_reply(
    mutation: tokio::task::JoinHandle<()>,
    tx: mpsc::Sender<Frame>,
    req_id: u64,
    operation: LifecycleMutation,
) {
    if let Err(join) = mutation.await {
        reply_error(
            &tx,
            req_id,
            ErrorKind::Internal,
            operation.panic_message(&join),
        )
        .await;
    }
}

/// Stop's refusal of a session whose latest launch was never confirmed and that has no main terminal
/// ([`terminal_less_launch_may_be_live`]): a create that was interrupted or whose host reported an error, or a Restart
/// that failed without knowing whether its agent started. It says "latest launch" because the Restart case has a
/// confirmed start behind it. It does not claim there is nothing to stop (an agent may be starting with no terminal
/// to reach it), and it says the session's open terminal tabs were left alone too, since an ordinary Stop closes them
/// and this one returns before touching anything. It names what settles such a launch, so the user is not left
/// retrying a Stop that can never succeed. Suggest Restart conditionally (R-3XDE5, R-Y0HXW).
/// Even an available Restart can refuse here (R-6BT3F).
const UNCONFIRMED_LAUNCH_STOP_REFUSAL: &str = "This session's latest launch was never confirmed. \
    Farhelm can't tell what's running, so nothing was stopped, including open terminal tabs. \
    The program may still be starting or running. Try Restart if available. Delete removes the session and its Farhelm history. \
    To end any remaining processes, you can try deleting the session.";

/// Unlike the app's Stop request, the supervisor can receive a Stop
/// approved without a description of the target. Only that request
/// skips the agent comparison. The other guards still apply.
struct StopGuard {
    expected_agent: farhelm_proto::AgentTarget,
    refuse_if_tabs_open: bool,
    refuse_if_agent_running: bool,
    refuse_if_working: bool,
    failed_run: Option<farhelm_proto::FailedRun>,
}

/// Start a stop without making its process sweep connection-cancellable.
/// The supervisor-owned mutation keeps the lifecycle claim and admission
/// permit until intent, sweep, and outcome are complete; the connection's
/// `JoinSet` tracks only a reply waiter, so disconnect cleanup cannot strand a
/// SIGSTOPped tree.
///
/// When every management slot is taken the stop is refused with a "try
/// again" before anything happens to the session, rather than waiting for a
/// slot in the connection's read loop (see `admit_or_refuse`).
async fn handle_stop_session(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
    session_id: String,
    guard: StopGuard,
) {
    // Refused rather than waited for when every management slot is taken:
    // this runs in the connection's read loop, which must keep delivering
    // input. See `admit_or_refuse`.
    let Some(permit) = admit_or_refuse(&sup.admission, tx, req_id).await else {
        return;
    };
    let mutation_sup = Arc::clone(sup);
    let mutation_id = session_id.clone();
    let tx = tx.clone();
    let waiter_tx = tx.clone();
    let mutation = tokio::spawn(async move {
        let _permit = permit;
        let sup = mutation_sup;
        if let Some(panic) = sup.seams.faults.lifecycle_mutation_panic() {
            panic();
        }
        let session_id = mutation_id;
        // This session's lifecycle claim, held for the whole stop —
        // the intent, the sweep, and the outcome. Without it a
        // restart running concurrently would have this sweep reap
        // the agent IT just launched: the sweep is keyed on the
        // session's environment marker, which the new run carries
        // too. See `Supervisor::lifecycle_locks`.
        let lifecycle = sup.lifecycle_locks.claim(&session_id).await;
        let entry = sup.sessions.lock().await.get(&session_id).cloned();
        let Some(entry) = entry else {
            reply_error(
                &tx,
                req_id,
                ErrorKind::NotFound,
                format!("no such session: {}", truncate_for_error(&session_id)),
            )
            .await;
            return;
        };
        if let farhelm_proto::AgentTarget::Exact(expected) = &guard.expected_agent
            && let Err(error) = entry.require_agent(expected.as_deref())
        {
            reply_error(&tx, req_id, error.kind, error.message).await;
            return;
        }
        if let Err(error) = require_active_launch(&entry.info.launch) {
            reply_error(&tx, req_id, error.kind, error.message).await;
            return;
        }
        // A session whose latest launch was never confirmed and that has no
        // main terminal recorded may have started a program: a create that
        // was interrupted or whose host reported an error, or a Restart that
        // failed without knowing whether its agent started. With no recorded
        // terminal to probe, Stop cannot tell what it would be stopping. It
        // refuses for every caller, guarded or not, rather than record an
        // exit it never observed and report success: Delete settles the
        // launch record and fences or ends whatever the launch left.
        // Restart, where offered, can settle it too, but refuses while
        // another agent's host may remain in the session (R-Y0HXW). Leave
        // the launch record and the open tabs alone, even though an
        // ordinary Stop would close those tabs.
        if terminal_less_launch_may_be_live(&entry) {
            reply_error(
                &tx,
                req_id,
                ErrorKind::Conflict,
                UNCONFIRMED_LAUNCH_STOP_REFUSAL.to_string(),
            )
            .await;
            return;
        }
        // A no-tabs click authorizes stopping the agent only. Check before
        // recording intent or signalling anything, under the same claim
        // that every tab open takes; no new tab can slip past this boundary.
        if guard.refuse_if_tabs_open
            && entry
                .session
                .unread_tabs
                .load(std::sync::atomic::Ordering::Acquire)
        {
            let message = "Farhelm couldn't read this host's folder of past launches, so it can't \
                tell yet whether this session has open terminal tabs. Nothing in this session \
                was stopped. Once the folder can be read, check its tabs before trying again.";
            reply_error(&tx, req_id, ErrorKind::Conflict, message).await;
            return;
        }
        if guard.refuse_if_tabs_open && sup.has_open_tabs_for_stop(&entry) {
            // A missing socket can leave a tab's state uncertain. Keep the remedy
            // usable without a window (R-1QASV).
            let message = "This request didn't allow closing tabs. This session has terminal tabs open \
                or Farhelm can't confirm they've closed. Nothing in this session was stopped. \
                Check its tabs before trying again.";
            reply_error(&tx, req_id, ErrorKind::Conflict, message.to_string()).await;
            return;
        }
        // A dead or absent terminal, or a terminal-less (restart-gap)
        // entry, all mean there is no live pid worth walking
        // ancestry from (`root_identity: None`). R-KSHJ6 assigns
        // reaping any leftover descendants of a PAST run to the
        // session's next stop or delete: a confirmed scope covers
        // them where the launch had one, and otherwise the
        // environment-marker sweep is the only mechanism that can
        // still find such a survivor. `service::sweep`'s
        // `reap_process_tree` docs say when the sweep is kept.
        let probe = match entry.terminal.as_ref() {
            Some(terminal) => match terminal.probe() {
                Ok(probe) => probe,
                Err(e) => {
                    reply_failure(&tx, req_id, &e).await;
                    return;
                }
            },
            None => TerminalProbe::Gone,
        };
        // The one "alive" check that decides which lifecycle this
        // stop runs (kill a live tree, or classify a dead terminal).
        let alive_pid = probe.live_pid();
        // A directly integrated agent has no terminal to probe: its
        // runtime says whether the agent runs, and one that cannot tell
        // (still connecting, or a host it cannot read) refuses as an
        // unreadable terminal does. A running one is stopped like a live
        // terminal agent, by the process sweep rooted at its pinned child
        // (`direct_identity` below) and its scope; its agent host stays, so
        // the final transcript remains viewable (R-0HQSX).
        // A runtime that stopped retrying its host will not recover by
        // waiting, so its refusal names the cause's way out instead of
        // "try again".
        // Checking a failed run takes the runtime lock itself. Resolve it
        // before begin_stop, but still report an unreadable host first.
        let failed_run_err = guard
            .failed_run
            .and_then(|run| super::core::check_failed_run(&entry, run).err());
        let (direct_running, needs_consent, stop_guard) = match entry.direct.as_ref() {
            Some(direct) => {
                // A child may be working while the parent reads Waiting.
                // Use the same reading for admission and refusal, even on
                // a retry that cannot acquire a second reservation.
                let needs_consent = |status: &crate::direct_agent::DirectStatus| {
                    super::core::stop_needs_consent(
                        status.agent_running() == Some(true),
                        !guard.refuse_if_working,
                        &status.session_status(),
                        status.has_background_work(),
                    )
                };
                let (status, reservation) = direct.begin_stop(|status| {
                    !needs_consent(status)
                        && !guard.refuse_if_agent_running
                        && failed_run_err.is_none()
                });
                match status.agent_running() {
                    Some(running) => (running, needs_consent(&status), reservation),
                    None => {
                        let message =
                            super::core::unreadable_direct_stop_refusal(&status, direct.socket());
                        reply_error(&tx, req_id, ErrorKind::Conflict, message).await;
                        return;
                    }
                }
            }
            // Terminal activity is meaningful only while the probed program is alive.
            None => (
                false,
                alive_pid.is_some()
                    && super::core::stop_needs_consent(
                        true,
                        !guard.refuse_if_working,
                        &super::status::live_status(&entry),
                        false,
                    ),
                None,
            ),
        };
        // An unreadable host can leave the failed run unidentified.
        // Give its specific refusal above priority over a generic one.
        if let Some(reason) = failed_run_err {
            reply_error(
                &tx,
                req_id,
                ErrorKind::Conflict,
                format!("{reason}. Nothing was stopped. Check the session and try again."),
            )
            .await;
            return;
        }
        // The authoritative probe above already refuses unreadable
        // terminals. Reuse that same liveness boundary for
        // ended-agent consent before intent, classification, or signals.
        if guard.refuse_if_agent_running && (alive_pid.is_some() || direct_running) {
            let message = format!(
                "This session's {} is running again. This window still showed it as ended, so nothing was stopped. Check the session and try again.",
                entry.program_name()
            );
            reply_error(&tx, req_id, ErrorKind::Conflict, message).await;
            return;
        }
        // A chat agent with no runtime read as "not running" above only
        // because there is nothing to ask. That is no evidence that it ended,
        // which is what this guard asks for (R-JGQCF). A Stop without the
        // guard still goes on and sweeps for what the launch left.
        if guard.refuse_if_agent_running
            && let Some(message) = super::core::unproven_end_stop_refusal(&entry)
        {
            reply_error(&tx, req_id, ErrorKind::Conflict, message).await;
            return;
        }
        // Consent to close tabs never authorizes interrupting work that started after the
        // click. Preserve the more specific refusals above and leave every tab untouched.
        if needs_consent {
            let message = if entry.info.launch.is_shell() {
                "Work is running in the shell. Nothing was stopped. Check the session and try again."
            } else {
                "The agent is working. Nothing was stopped. Check the session and try again."
            };
            reply_error(&tx, req_id, ErrorKind::Conflict, message).await;
            return;
        }
        // Bind the identity at the same liveness boundary as the stop
        // decision. The stop intent and sweep may wait on durable I/O; a
        // bare pid carried through that work could name a replacement.
        //
        // The root comes from the terminal (`HostTerminal::sweep_root`): the
        // host child's pid with the start identity pinned when its host was
        // adopted. The sweep below starts from the child; a host itself
        // carries no session marker and sits outside the launch's scope, so
        // the stop leaves it running, showing the final screen (the plan's
        // D-17).
        let alive_identity = match (alive_pid, entry.terminal.as_ref()) {
            (Some(pid), Some(terminal)) => match terminal.sweep_root(pid) {
                Ok(identity) => identity,
                // Unreadable is unconfirmed, never gone: refuse the stop
                // rather than sweep without its root (see
                // `capture_process_identity`).
                Err(error) => {
                    drop(stop_guard);
                    reply_error(&tx, req_id, ErrorKind::Internal, format!("{error:#}")).await;
                    return;
                }
            },
            (None, _) | (_, None) => None,
        };
        // With no live agent, the host's pinned child may still be running:
        // a host killed outright leaves a child that ignored the hangup
        // running on, which only a root reaches on a launch with no
        // confirmed scope (`HostTerminal::leftover_child_root`). Read before
        // anything is recorded, so a process table that cannot be read
        // refuses the stop with nothing changed.
        let leftover_identity = match (alive_pid, entry.terminal.as_ref()) {
            (None, Some(terminal)) => match terminal.leftover_child_root() {
                Ok(identity) => identity,
                Err(error) => {
                    drop(stop_guard);
                    let message = format!("nothing was stopped: {error:#}");
                    reply_error(&tx, req_id, ErrorKind::Internal, message).await;
                    return;
                }
            },
            (Some(_), _) | (_, None) => None,
        };
        // A directly integrated agent's root is its agent host's child as
        // the runtime pinned it at adoption, checked against the process
        // table again here (`DirectAgentHandle::pinned_child_root`, R-KQHJK),
        // read right after the runtime's status decided which branch this
        // stop takes. Both branches root at it: a running agent's tree is
        // stopped from it, and with no running agent it is the leftover a
        // host killed outright leaves when its child ignored the hangup
        // (R-SB991). The child carries no session marker of its own until
        // the launch shim runs, and what it starts may scrub or hide one, so
        // on a launch with no confirmed scope nothing else reaches its
        // foreground tree (R-VWAAM). Its agent host is never contacted for
        // this, so nothing takes the host over from the runtime (R-K6QFQ).
        let direct_identity = match entry
            .direct
            .as_ref()
            .map(|direct| direct.pinned_child_root())
        {
            Some(Ok(root)) => root.map(|root| (root.pid, root.start)),
            Some(Err(why)) => {
                // The connection writer can block. Restore input before
                // awaiting any refusal after reserving it (R-JGQCF).
                drop(stop_guard);
                let message = format!(
                    "Nothing was stopped. Farhelm couldn't check whether the agent is still \
                     running ({why}), so it can't confirm that all the agent's processes stopped. \
                     Try again."
                );
                reply_error(&tx, req_id, ErrorKind::Internal, message).await;
                return;
            }
            None => None,
        };
        // A session a failed create kept has neither a terminal nor a
        // runtime, but may remember the agent process that create could not
        // confirm gone (`RunCells::leftover_child`). It lists as ended, so it
        // is a root for the leftover reap only.
        let kept_identity = match entry.run.leftover_child_root() {
            Ok(root) => root.map(|root| (root.pid, root.start)),
            Err(why) => {
                drop(stop_guard);
                let message = format!("Nothing was stopped. Farhelm {why}. Try again.");
                reply_error(&tx, req_id, ErrorKind::Internal, message).await;
                return;
            }
        };

        // What this stop records, and why the two branches differ.
        //
        // Only a terminal observed ALIVE starts the stop lifecycle and
        // its annotation: an agent that had already exited on its
        // own is not something the user
        // stopped, and claiming otherwise would credit them with
        // an ending they had nothing to do with. That case records
        // the plain exit instead — unless an earlier Stop's intent is
        // still pending, in which case this completes that Stop. Keep whatever code the dead
        // terminal still retains — because a stop is also the moment
        // this supervisor witnesses an exit nobody had listed yet.
        //
        // The sentinel is checked FIRST, though (item 3a of the
        // review-swarm fix batch): a dead-or-absent terminal at stop
        // time can just as easily mean the launch never execed at
        // all, and this is exactly the commit boundary PLAN_M3.md
        // item 3 warns about — a stop (or any other first
        // observer) committing a plain `ObservedExit` before
        // anything ever reads the sentinel locks in "exited"
        // behind terminal-stickiness, permanently outrunning a
        // classification the file already had evidence for.
        // Checking here, before the write, is what keeps a stop
        // from being the race that loses.
        //
        // The alive path below is the stop lifecycle proper —
        // durable intent, sweep, outcome — and it is shared
        // verbatim with PLAN_M3.md item 9's restart, which stops a
        // still-running agent before relaunching it
        // (`stop_live_agent`). The dead-or-absent path is this
        // handler's alone: it records a CLASSIFICATION rather than a new
        // intent. The store adds an annotation only for an existing intent.
        let stop_error = if alive_pid.is_some() || direct_running {
            // The original terminal stays viewable as long as its host
            // keeps it. A program killed in full-screen mode can leave
            // that frame showing there (R-7BF1B).
            let result = stop_live_agent(
                &sup,
                &session_id,
                &entry,
                alive_identity.into_iter().chain(direct_identity),
            )
            .await;
            // Only a confirmed reap makes the reservation permanent.
            // Recording its outcome can fail after the tree is gone.
            match &result {
                Ok(()) | Err(StopFailure::UnrecordedOutcome(_)) => {
                    if let Some(reservation) = stop_guard {
                        reservation.commit();
                    }
                }
                Err(StopFailure::Unrecorded(_) | StopFailure::Sweep(_)) => drop(stop_guard),
            }
            result
                .err()
                .map(|failure| failure.message(CleanupAction::Stop))
        } else {
            let current = entry
                .run
                .outcome
                .lock()
                .expect("outcome mutex poisoned")
                .clone();
            // The shim's sentinel is read first, and needs no wait for the
            // terminal: the shim writes it before the child ends, and it
            // quotes no screen. (Waiting first would also lose it for good
            // if the host became unreadable meanwhile, since nothing is
            // observed from an unreadable host.)
            let sentinel = if sentinel_could_still_apply(&current) {
                read_launch_sentinel(&sup.state_dir, &session_id, entry.generation).await
            } else {
                Ok(None)
            };
            let classification = match sentinel {
                Ok(Some(detail)) => Transition::SentinelError {
                    inferred: false,
                    detail,
                    address: entry.recorded_address(),
                },
                // The wrapper-failure shape outranks the plain exit
                // for the same reason a sentinel does: an agent that
                // never started did not "run and finish".
                Ok(None) if current == LastOutcome::StopRequested => {
                    // A prior Stop may have recorded intent and then failed its
                    // sweep. Its dead terminal is evidence of that Stop, not a
                    // shell or wrapper that failed on its own.
                    let exit_code = entry.exit_code();
                    Transition::ObservedExit {
                        exit_code,
                        stopped_before_start: stopped_before_start(
                            &sup.state_dir,
                            &session_id,
                            entry.generation,
                        )
                        .await,
                    }
                }
                Ok(None) => {
                    // The never-started classification reads the dead
                    // terminal (its exit code, and the excerpt quoted from
                    // its screen), is durable, and is never revised, so it
                    // is made only from a terminal that holds the process's
                    // final state. The probe can say dead before the host's
                    // exit record (and the output before it) has arrived;
                    // that is waited for, briefly. If it
                    // does not come, the stop records a plain exit, which
                    // the observer may still turn into the launch's error
                    // once the record is in (a launch failure outranks an
                    // unannotated exit), rather than an error with a partial
                    // screen and no exit code.
                    // A directly integrated agent has no terminal to probe:
                    // its runtime's processed exit record is what says dead,
                    // and holding it is already the final state, so the
                    // wait below applies only to a terminal.
                    let dead = probe == TerminalProbe::Dead || entry.agent_exit_processed();
                    let final_state = match entry.terminal.as_ref() {
                        Some(terminal) if dead => {
                            terminal.holds_final_state(HOST_EXIT_RECORD_WAIT).await
                        }
                        Some(_) | None => true,
                    };
                    if !final_state {
                        warn!(
                            session = %session_id,
                            "the terminal host had not reported its child's exit; not \
                             classifying a launch that never started from it, and leaving that \
                             to the observer"
                        );
                    }
                    // The probe supplies only liveness; the exit code is the
                    // runtime's processed exit record.
                    let exit_code = entry.exit_code();
                    match wrapper_failure_detail(
                        &sup.state_dir,
                        &session_id,
                        entry.generation,
                        entry.scope.is_some(),
                        final_state && dead,
                        exit_code,
                    )
                    .await
                    {
                        Ok(Some(detail)) => Transition::SentinelError {
                            inferred: true,
                            detail: append_launch_excerpt(&entry, detail),
                            address: entry.recorded_address(),
                        },
                        Ok(None) | Err(_) => Transition::ObservedExit {
                            stopped_before_start: stopped_before_start(
                                &sup.state_dir,
                                &session_id,
                                entry.generation,
                            )
                            .await,
                            exit_code,
                        },
                    }
                }
                Err(e) => {
                    // Loud propagation (item 1's discipline,
                    // extended to this call site): refuse the
                    // whole stop rather than durably committing a
                    // plain exit this sentinel might contradict.
                    // Nothing was alive to signal anyway
                    // (`alive_pid` is already `None` in this
                    // branch), so nothing beyond the classification
                    // write itself is lost — the caller can retry
                    // once the sentinel is readable again.
                    reply_error(
                        &tx,
                        req_id,
                        ErrorKind::Internal,
                        format!(
                            "could not read this session's launch sentinel, so \
                                 nothing was recorded: {e:#}"
                        ),
                    )
                    .await;
                    return;
                }
            };
            if let Err(e) = sup.record(&session_id, &entry, classification).await {
                // Recording what this stop witnessed is part of its
                // contract, not bookkeeping around it, and R-0GZCQ
                // requires the failure to surface rather than be
                // logged past. Nothing has been killed at this
                // point either way.
                reply_error(
                    &tx,
                    req_id,
                    ErrorKind::Internal,
                    format!("recording the stop failed, so nothing was killed: {e:#}"),
                )
                .await;
                return;
            }
            // A durable Error can finish cleanup now, including residue
            // from an earlier failed settlement. Share the ticker's success
            // latch so repeated Stops do not redo evidence preservation
            // after successful removal. `record` returns Ok without writing
            // when recording is disabled, so its result alone cannot
            // authorize cleanup's reservation write or unlink.
            if sup.may_record()
                && matches!(
                    &*entry.run.outcome.lock().expect("outcome mutex poisoned"),
                    LastOutcome::Error { .. }
                )
            {
                cleanup_error_once(&sup, &entry).await;
            }
            // The reap still runs with no live pid to walk from:
            // R-KSHJ6 assigns reaping a PAST run's leftover
            // descendants to the session's next stop or delete, and
            // once there is no live terminal the environment-marker
            // scan and this launch's cgroup are the only mechanisms
            // that can still find one. The scope in particular
            // outlives the agent for exactly as long as something
            // it spawned does, which is the case at hand.
            //
            // A pinned child that outlived its host is rooted into the same
            // sweep (`leftover_identity` above, a direct agent's
            // `direct_identity`, or a kept failed create's `kept_identity`).
            //
            // Agent cleanup stays separate from tab closes below. The live
            // agent helper is shared with Restart, which must keep tabs.
            let reaped = reap_process_tree(
                &sup.seams.scopes,
                ScopeUnits::recorded(entry.scope.clone()).with_main_launch(&entry.info.launch),
                leftover_identity
                    .into_iter()
                    .chain(direct_identity)
                    .chain(kept_identity),
                &session_id,
                &SweepTarget::AgentOnly,
            )
            .await;
            sup.notify_podman_cleanup(&entry, Reaped::from_result(&reaped))
                .await;
            if let Err(e) = reaped {
                // The sweep itself failed (not just "nothing was
                // found to kill") — this is not a false success.
                // See `ControlMsg::StopSession`'s docs: a caller
                // must be able to tell "nothing was running" from
                // "the sweep could not confirm nothing is running".
                reply_error(
                    &tx,
                    req_id,
                    ErrorKind::Internal,
                    cleanup_failure(&e, CleanupAction::Stop),
                )
                .await;
                return;
            }
            None
        };

        // Deliberately untouched: the DB row, the sessions map, and
        // the agent's live attachment. The terminal host keeps its final
        // screen after the child exits, so an attached client's stream
        // simply goes quiet after the
        // agent's death output — there is nothing here for it to be
        // notified of, unlike delete below.
        match stop_error {
            Some(message) => reply_error(&tx, req_id, ErrorKind::Internal, message).await,
            None => {
                let notice = sup.close_tabs_for_stop(&lifecycle, &entry).await;
                // The agent's status changes; see `hints`.
                sup.hint_sessions_changed();
                send_reply(
                    &tx,
                    &ControlMsg::SessionStopped {
                        req_id,
                        agent_instance: entry.agent_instance.clone(),
                        notice,
                    },
                )
                .await
            }
        }
    });
    tasks.spawn(wait_for_mutation_reply(
        mutation,
        waiter_tx,
        req_id,
        LifecycleMutation::Stop,
    ));
}

/// The answer to a Delete whose liveness check returned `error`. A refusal
/// that is already a whole message (`Supervisor::still_alive_for_delete`'s:
/// a direct agent's retrying runtime, a host the runtime found foreign or
/// cannot read, or a standing refusal over an unreadable host) passes
/// through without adding retry advice. Any other error means the check
/// itself failed, and nothing was deleted.
///
/// Only a bare `RequestError`, with no context around it, is such a
/// refusal. `anyhow`'s `downcast` would also find one under context layers,
/// so a future `.context(..)` over a `RequestError` deep in the check
/// (`session_hosts`, say) would replace the full cause and drop the
/// context that says what failed. The chain length tells the two apart.
fn delete_check_error(error: anyhow::Error) -> RequestError {
    let error = if error.chain().count() == 1 {
        match error.downcast::<RequestError>() {
            Ok(refused) => return refused,
            Err(error) => error,
        }
    } else {
        error
    };
    RequestError::new(
        ErrorKind::Conflict,
        format!(
            "could not check whether this session is still running, so nothing was deleted: \
             {error:#}"
        ),
    )
}

/// Both Delete routes check the displayed run before teardown or seal.
/// Keep the lifecycle claim until cleanup finishes so a Restart or tab
/// open cannot slip past this check. An agent's Replace discards these
/// findings before launch and checks again on removal.
pub(super) async fn prepare_session_delete<'a>(
    sup: &'a Supervisor,
    entry: &SessionEntry,
    session_id: &str,
    guard: farhelm_proto::DeleteGuard,
    mode: super::core::DeleteMode,
) -> Result<super::teardown::PreparedTeardown<'a>, RequestError> {
    let (alive, hosts) = sup
        .still_alive_for_delete(entry, guard, mode)
        .await
        .map_err(delete_check_error)?;
    if let Some(alive) = alive {
        return Err(RequestError::new(
            ErrorKind::Conflict,
            format!("{alive}, so nothing was deleted. Check the session and try again."),
        ));
    }
    sup.prepare_teardown(entry, session_id, hosts)
        .await
        .map_err(|error| {
            // A runtime can become unreadable after its first check,
            // while teardown takes its root (R-NNGTQ). Give that loss
            // the same recovery as an earlier one.
            if let TeardownError::HostDiscovery(why) = &error
                && let Some(refusal) = why.downcast_ref::<RequestError>()
                && refusal.kind == ErrorKind::DeleteNeedsUnconditional
            {
                return mode.unverified(refusal.message.clone());
            }
            RequestError::new(ErrorKind::Conflict, teardown_failure_message(error))
        })
}

/// Both Delete requests use the same teardown. The agent replacement
/// request fixes the fence policy and permits neither force nor a bulk check.
struct SessionDelete {
    session_id: String,
    expected_agent_instance: Option<String>,
    guard: farhelm_proto::DeleteGuard,
    force_damaged_records: bool,
    refuse_if_agent_request_in_flight: bool,
    bulk_replace: bool,
    expected_launch: Option<Box<SessionLaunch>>,
}

/// Delete's mutation belongs to the supervisor, not to the connection that
/// requested it. The connection-owned task waits only to deliver the reply;
/// forced connection shutdown may abort that waiter, but cannot interrupt a
/// process sweep after it has begun or release its admission slot early.
///
/// This handler can wait on a session fence before it acquires
/// admission. A retained agent mutation can hold that fence for ten
/// minutes, and parking eight deletes on the common admission semaphore would
/// prevent the reply that releases the fence from being dispatched.
async fn handle_delete_session(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
    request: SessionDelete,
) {
    let SessionDelete {
        session_id: mutation_id,
        expected_agent_instance,
        guard,
        force_damaged_records,
        refuse_if_agent_request_in_flight,
        bulk_replace,
        expected_launch,
    } = request;
    let mutation_sup = Arc::clone(sup);
    // Spawn before waiting on either the retained fence or admission. This
    // keeps the connection read loop available for unrelated requests while
    // the delete waits, and the tracked task still owns the permit once the
    // teardown has actually been admitted.
    let mutation = tokio::spawn(async move {
        // Force only widens the set of *records* Delete can leave
        // unaccounted for. Permission to end the session is separate.
        let mode = if force_damaged_records {
            if guard != farhelm_proto::DeleteGuard::Unconditional {
                return (
                    Err(RequestError::new(
                        ErrorKind::InvalidRequest,
                        "Ignoring damaged launch records requires unconditional deletion."
                            .to_string(),
                    )),
                    None,
                );
            }
            super::core::DeleteMode::Force
        } else {
            super::core::DeleteMode::Ordinary
        };
        // Claim the fence before admission so a retained mutation does not
        // consume one of the eight process-wide permits while this delete
        // waits. The claim is still BEFORE the lifecycle lock, and that order
        // is load-bearing (see `Supervisor::agent_request_locks`). An asking
        // session's own credential is validated once, at the top of the
        // `AgentRequest` handler, and this delete may be racing a mutation
        // that credential already authorized — a rename, stop, or restart
        // still in flight up to the helm and back. Waiting here for that fence
        // to clear means such a mutation finishes against a session this
        // delete has not yet torn down (an environment launch may still be
        // running on the helm, R-XMMNT), rather than the delete invalidating
        // the very credential mid-flight.
        // A relay already holds the asking session's fence. Waiting here
        // on an agent's Delete or Replace could cycle against the target
        // deleting its asker. Refuse the contender without releasing either
        // request's authority fence.
        let _agent_fence = if refuse_if_agent_request_in_flight {
            let Some(fence) = mutation_sup.agent_request_locks.try_claim(&mutation_id) else {
                return (Err(RequestError::new(ErrorKind::Conflict,
                    "the target session has a Farhelm command in flight; nothing was deleted, retry after it finishes".to_string())), None);
            };
            fence
        } else {
            mutation_sup.agent_request_locks.claim(&mutation_id).await
        };
        // Admission follows the fence deliberately. This task is already
        // tracked by the connection, so a parked delete remains observable
        // while its permit is held only for teardown and reply delivery after
        // the fence clears.
        let permit = Arc::clone(&mutation_sup.admission)
            .acquire_owned()
            .await
            .expect("admission semaphore is never closed");
        // Directory admission (R1.1): taken in this OUTER owned mutation
        // BEFORE the lifecycle claim, and held across the whole teardown.
        // Lock order is agent fence → admission permit → directory
        // admission → lifecycle claim (the table on `Supervisor`), matching
        // every create's intent → directory → lifecycle sequence. Neither
        // teardown phase acquires it (that would order lifecycle → directory and
        // cycle against a create). Holding it across the slow
        // sweep is deliberate: the last-reference archival decision and
        // the final membership-removing transaction must see the same
        // world, and a create admitted in between could bind a membership
        // after the reference count said zero.
        let _directory_admission = Arc::clone(&mutation_sup.working_copy_operations)
            .lock_owned()
            .await;
        let outcome = async {
            let _lifecycle = mutation_sup.lifecycle_locks.claim(&mutation_id).await;
            let entry = mutation_sup
                .sessions
                .lock()
                .await
                .get(&mutation_id)
                .cloned()
                .ok_or_else(|| {
                    RequestError::new(
                        ErrorKind::NotFound,
                        format!("no such session: {}", truncate_for_error(&mutation_id)),
                    )
                })?;
            entry.require_agent(expected_agent_instance.as_deref())?;
            check_copied_launch(&entry, expected_launch.as_deref())?;
            let prepared =
                prepare_session_delete(&mutation_sup, &entry, &mutation_id, guard, mode).await?;
            // A first report can arrive during the replacement launch or
            // even while settling hosts. This is the last point where a
            // refusal keeps the whole source intact. Keep the ordinary
            // guard above. Requiring an exact match again would strand
            // both sessions if a tab closed during the launch.
            if bulk_replace {
                mutation_sup.check_bulk_replace(&entry, None).await?;
            }
            mutation_sup
                .finish_teardown(
                    &entry,
                    &mutation_id,
                    _directory_admission,
                    prepared,
                    super::teardown::CheckoutDisposition::Archive,
                )
                .await
                .map_err(|error| {
                    RequestError::new(ErrorKind::Internal, teardown_failure_message(error))
                })
        }
        .await;
        (outcome, Some(permit))
    });
    let tx = tx.clone();
    tasks.spawn(async move {
        match mutation.await {
            Ok((Ok(outcome), _permit)) => {
                send_reply(
                    &tx,
                    &ControlMsg::SessionDeleted {
                        req_id,
                        notice: outcome.notice,
                        notice_paths: outcome.notice_paths,
                        archived: outcome.archived,
                    },
                )
                .await;
            }
            Ok((Err(error), _permit)) => {
                reply_error(&tx, req_id, error.kind, error.message).await;
            }
            Err(join) => {
                reply_error(
                    &tx,
                    req_id,
                    ErrorKind::Internal,
                    format!("the session delete task failed: {join}"),
                )
                .await;
            }
        }
    });
}

/// An ordinary Delete and an environment Delete before the seal have
/// the same options when cleanup fails.
pub(super) fn teardown_failure_message(error: TeardownError) -> String {
    delete_failure_message(error, CleanupAction::Delete)
}

/// Keep the seal decision even when a Podman warning wraps the failure.
/// After the seal a second request won't retry cleanup (R-BDF96, R-YNYEV).
fn delete_failure_message(error: TeardownError, action: CleanupAction<'_>) -> String {
    match error {
        TeardownError::WithPodmanWarning(reason, warning) => {
            let reason = delete_failure_message(*reason, action);
            format!("{}. {warning}", reason.trim_end_matches('.'))
        }
        TeardownError::NoScopeManager(why) => {
            // The two endings differ because the ways out do: a slow manager
            // is asked again once the minute is over (R-EJ80N), a broken one
            // has to be fixed first.
            let way_out = CleanupAction::Delete.retry_advice(Some(why));
            format!(
                "{why}, so Farhelm can't check for processes this session left running. The \
                 session was kept. {way_out}"
            )
        }
        TeardownError::TabScopeEnumeration(error) => format!(
            "Farhelm couldn't list the groups of processes this session started, so the session was kept: {error:#}"
        ),
        TeardownError::Sweep(error) => cleanup_failure(&error, action),
        TeardownError::HostDiscovery(error) => {
            format!("could not check this session's processes, so nothing was deleted: {error:#}")
        }
        TeardownError::HostShutdown(message) if matches!(action, CleanupAction::SealedDelete) => {
            format!("couldn't confirm that this session's terminals ended ({message})")
        }
        TeardownError::AgentShutdown(message) if matches!(action, CleanupAction::SealedDelete) => {
            format!("couldn't confirm that all of this session's agent processes ended ({message})")
        }
        TeardownError::HostShutdown(message) => format!(
            "could not confirm that this session's terminal hosts ended, so the session was kept \
             for a retry: {message}"
        ),
        TeardownError::AgentShutdown(message) => format!(
            "could not confirm that this session's agent process ended, so the session was kept \
             for a retry: {message}"
        ),
        TeardownError::FailClosed(message) => message,
    }
}

/// The environment Delete ([`ControlMsg::DeleteSessionOrSeal`]; R-HGZ4T): delete this session and, if no other
/// session remains on this supervisor, seal it.
///
/// Owned like [`handle_delete_session`] and taking the same locks in the
/// same order (agent fence, admission, directory admission, lifecycle
/// claim), so the session's in-flight agent requests finish first and a
/// create is either already recorded or will meet the seal. Those admission
/// waits share `SupervisorTimeouts::seal_delete_wait`. Expiry there refuses
/// without deciding. The session lookup, preflight and seal transaction
/// follow admission, so a missing reply leaves their result unknown.
///
/// The decision sits between teardown's two halves: after every preflight
/// that could refuse, before anything destructive. A failure to record the
/// seal therefore leaves the session whole and the supervisor open. Once
/// sealed the reply is `Sealed` whatever the rest of the teardown does; a
/// failure there becomes the notice, the row stays, and the seal refuses to
/// restart it until the environment's destruction ends it. Only completed
/// teardown can report which checkout paths it released.
async fn handle_delete_session_or_seal(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
    session_id: String,
    expected_agent_instance: Option<String>,
    failed_run: Option<farhelm_proto::FailedRun>,
) {
    let mutation_sup = Arc::clone(sup);
    let mutation_id = session_id;
    let mutation = tokio::spawn(async move {
        let already_sealed = || {
            Ok((
                farhelm_proto::SealOutcome::Sealed,
                farhelm_proto::SessionDeleteOutcome::default(),
            ))
        };
        // A seal is never undone, so a repeat (a lost reply's retry, a
        // concurrent Delete of the other session) is answered at once,
        // without waiting behind the cleanup that the environment's
        // destruction supersedes.
        if mutation_sup.sealed.load(Ordering::SeqCst) {
            return (already_sealed(), None);
        }
        let bound = mutation_sup.timeouts.seal_delete_wait;
        // Bound admission, including the lifecycle claim held through
        // Restart or tab open. The session lookup, teardown preparation
        // and durable seal decision follow admission.
        let waited = tokio::time::timeout(bound, async {
            let fence = mutation_sup.agent_request_locks.claim(&mutation_id).await;
            let permit = Arc::clone(&mutation_sup.admission)
                .acquire_owned()
                .await
                .expect("admission semaphore is never closed");
            let directory = Arc::clone(&mutation_sup.working_copy_operations)
                .lock_owned()
                .await;
            let lifecycle = mutation_sup.lifecycle_locks.claim(&mutation_id).await;
            (fence, permit, directory, lifecycle)
        })
        .await;
        let Ok((_agent_fence, permit, directory_admission, _lifecycle)) = waited else {
            // Another Delete may have sealed while this one waited.
            if mutation_sup.sealed.load(Ordering::SeqCst) {
                return (already_sealed(), None);
            }
            return (
                Err(RequestError::new(
                    ErrorKind::Conflict,
                    "this environment is busy with other work (a launch, a delete, a restart or \
                     an agent command); nothing was deleted, try again",
                )),
                None,
            );
        };
        let decided = async {
            if mutation_sup.sealed.load(Ordering::SeqCst) {
                // Any repeat, a lost reply's retry included, gets the same
                // answer: the environment is to be destroyed.
                return already_sealed();
            }
            let entry = mutation_sup
                .sessions
                .lock()
                .await
                .get(&mutation_id)
                .cloned()
                .ok_or_else(|| {
                    // On an unsealed supervisor this means an earlier
                    // attempt deleted only this session: Delete waits for
                    // directory admission, which a create holds until its
                    // launch settles, and for the lifecycle claim, which a
                    // Restart holds throughout.
                    RequestError::new(
                        ErrorKind::NotFound,
                        format!("no such session: {}", truncate_for_error(&mutation_id)),
                    )
                })?;
            entry.require_agent(expected_agent_instance.as_deref())?;
            // The environment warning covers all tabs. The request still
            // carries the failed run (R-5939G, R-P529B). Check it before
            // sealing, since sealing commits to removing the environment.
            let guard = failed_run.map_or(farhelm_proto::DeleteGuard::Unconditional, |run| {
                farhelm_proto::DeleteGuard::FailedRun {
                    run,
                    refuse_if_tabs_open: false,
                }
            });
            let prepared = prepare_session_delete(
                &mutation_sup,
                &entry,
                &mutation_id,
                guard,
                super::core::DeleteMode::Environment,
            )
            .await?;
            let count = mutation_sup
                .store
                .seal_unless_other_sessions(&mutation_id)
                .await
                .map_err(|error| {
                    RequestError::new(
                        ErrorKind::Internal,
                        format!(
                            "could not count this environment's other sessions or record its \
                             seal, so nothing was deleted: {error:#}"
                        ),
                    )
                })?;
            match count {
                crate::store::SealCount::Others(remaining) => {
                    let done = mutation_sup
                        .finish_teardown(
                            &entry,
                            &mutation_id,
                            directory_admission,
                            prepared,
                            super::teardown::CheckoutDisposition::Discard,
                        )
                        .await
                        .map_err(|error| {
                            RequestError::new(ErrorKind::Internal, teardown_failure_message(error))
                        })?;
                    Ok((farhelm_proto::SealOutcome::Deleted { remaining }, done))
                }
                crate::store::SealCount::Sealed => {
                    // Only after the commit, so no refusal is ever based on
                    // a seal a crash could still take back.
                    mutation_sup.sealed.store(true, Ordering::SeqCst);
                    // The helm learns of the seal from listings; teardown
                    // hints again on success, but a failure below would not.
                    mutation_sup.hint_sessions_changed();
                    let cleanup = match mutation_sup
                        .finish_teardown(
                            &entry,
                            &mutation_id,
                            directory_admission,
                            prepared,
                            super::teardown::CheckoutDisposition::Abandon,
                        )
                        .await
                    {
                        Ok(done) => done,
                        Err(error) => {
                            let message =
                                delete_failure_message(error, CleanupAction::SealedDelete);
                            warn!(session = %mutation_id, error = %message,
                                "the environment is sealed but its last session's teardown failed; \
                                 the environment's destruction is left to end it");
                            farhelm_proto::SessionDeleteOutcome {
                                notice: Some(format!(
                                    "The environment was sealed for deletion, but this session's \
                                     cleanup inside it failed: {message}"
                                )),
                                ..Default::default()
                            }
                        }
                    };
                    Ok((farhelm_proto::SealOutcome::Sealed, cleanup))
                }
            }
        }
        .await;
        (decided, Some(permit))
    });
    let tx = tx.clone();
    tasks.spawn(async move {
        match mutation.await {
            Ok((Ok((outcome, cleanup)), _permit)) => {
                send_reply(
                    &tx,
                    &ControlMsg::SessionDeletedOrSealed {
                        req_id,
                        outcome,
                        notice: cleanup.notice,
                        notice_paths: cleanup.notice_paths,
                    },
                )
                .await;
            }
            Ok((Err(error), _permit)) => {
                reply_error(&tx, req_id, error.kind, error.message).await;
            }
            Err(join) => {
                reply_error(
                    &tx,
                    req_id,
                    ErrorKind::Internal,
                    format!("the environment delete task failed: {join}"),
                )
                .await;
            }
        }
    });
}

/// How long a Stop that found a host terminal's child dead waits for the
/// host's exit record before it records a plain exit instead of classifying
/// a launch that never started (`HostTerminal::holds_final_state`). The host
/// sends the record as soon as it has drained the child's output, normally
/// within milliseconds of reaping it; two seconds is ample on a loaded
/// machine and short beside the stop's own sweeps, which run under the same
/// lifecycle claim.
pub(crate) const HOST_EXIT_RECORD_WAIT: Duration = Duration::from_secs(2);

/// Keep the recovery hint on the initial refusal. Established streams
/// report their own detach and input loss separately (R-48MNQ).
fn unavailable_attach(req_id: u64, message: String, lasting_refusal: bool) -> ControlMsg {
    ControlMsg::Error {
        req_id,
        kind: ErrorKind::Unavailable,
        message,
        lasting_refusal,
        create_unaccepted: false,
    }
}

/// Refuse before takeover so a failed attach leaves the current viewer alone.
/// The message and recovery hint must describe the same observation (R-YP71A).
fn host_attach_refusal(
    req_id: u64,
    host: &crate::hosts::HostTerminal,
    terminal: &TerminalId,
    entry: &SessionEntry,
) -> Option<ControlMsg> {
    use super::core::TerminalRequest;
    let crate::hosts::Liveness::Unavailable { reason, .. } = host.status().liveness else {
        return None;
    };
    let request = if *terminal == TerminalId::Agent {
        TerminalRequest::AttachMain
    } else {
        TerminalRequest::AttachShell
    };
    let (message, lasting) = request.unreadable(host, entry, &reason);
    Some(unavailable_attach(req_id, message, lasting))
}

/// What an attach streams. Only the grid can be prepared outside
/// the takeover lock (`super::direct_stream`, "Attach").
enum AttachTarget {
    Grid(crate::hosts::HostTerminal),
    Direct {
        handle: crate::direct_agent::DirectAgentHandle,
        // Boxed: a snapshot is a large value, and the grid variant is a
        // handle; the target lives for one attach.
        snapshot: Box<farhelm_proto::direct_agent::DirectAgentOutput>,
        prompts: Vec<farhelm_proto::direct_agent::DirectAgentOutput>,
        events: tokio::sync::broadcast::Receiver<crate::direct_agent::DirectEventBatch>,
        core: crate::direct_agent::CoreInstall,
    },
}

/// Every request-shape check the attach can make lives here,
/// ahead of the first lookup and far ahead of the takeover: a
/// malformed attach must cost the session's current client
/// nothing. See [`MAX_LEASE_BYTES`] for why an unbounded lease
/// is a memory question rather than a parsing one.
/// A channel carrying a live upload counts as in use too: the two
/// route maps are separate, but the channel-id space they name
/// is one and the same, and a data frame that could mean either
/// terminal input or upload bytes is a frame nothing can route
/// correctly. A finished upload route is only a tombstone for
/// late upload diagnostics, so it does not reserve the channel.
#[allow(clippy::too_many_arguments)]
async fn handle_attach(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    channels: &mut ConnectionChannels,
    req_id: u64,
    session_id: String,
    channel: u32,
    cols: u16,
    rows: u16,
    selector: TerminalSelector,
    lease: String,
    if_unowned: bool,
    stream: farhelm_proto::StreamKind,
) {
    if cols == 0 || rows == 0 {
        reply_error(
            tx,
            req_id,
            ErrorKind::InvalidRequest,
            format!("terminal attach requires at least one column and one row (got {cols}x{rows})"),
        )
        .await;
        return;
    }
    if !channels.can_begin_stream(channel) || lease.len() > MAX_LEASE_BYTES {
        let message = if channel == 0 {
            "attachment channel 0 is reserved".to_string()
        } else if !channels.can_begin_stream(channel) {
            format!("attachment channel {channel} is already in use")
        } else {
            format!(
                "attachment lease is {} bytes, over the {MAX_LEASE_BYTES}-byte cap",
                lease.len()
            )
        };
        reply_error(tx, req_id, ErrorKind::InvalidRequest, message).await;
        return;
    }
    let terminal_id = TerminalId::from(selector);
    // A TAB attach holds the session's lifecycle claim across its
    // resolution and its takeover; an AGENT attach does not.
    //
    // The asymmetry is deliberate. A tab is a window another
    // client can CLOSE, so between resolving it and displacing the
    // incumbent it can stop existing — and a refused attach must
    // be side-effect-free even when the close wins the race, which
    // it cannot be if the terminal was resolved outside any claim.
    // Holding it is what makes `close_tab`'s own claim mean
    // something from this side. The agent terminal has no such
    // race (nothing removes it while its session lives), and
    // taking the claim for it would refuse ordinary attaches during
    // a stop or delete for no gain. A contested tab claim is refused
    // immediately: this handler runs on the shared connection reader,
    // which must never wait out a process teardown's grace period.
    let _lifecycle = match &terminal_id {
        TerminalId::Tab(_) => match sup.lifecycle_locks.try_claim(&session_id) {
            Some(claim) => Some(claim),
            None => {
                reply_error(
                    tx,
                    req_id,
                    ErrorKind::Conflict,
                    format!(
                        "session {} is being stopped or deleted; retry attaching",
                        truncate_for_error(&session_id)
                    ),
                )
                .await;
                return;
            }
        },
        TerminalId::Agent => None,
    };
    let entry = sup.sessions.lock().await.get(&session_id).cloned();
    let Some(entry) = entry else {
        reply_error(
            tx,
            req_id,
            ErrorKind::NotFound,
            format!("no such session: {}", truncate_for_error(&session_id)),
        )
        .await;
        return;
    };
    if let Err(error) = require_active_launch(&entry.info.launch) {
        reply_error(tx, req_id, error.kind, error.message).await;
        return;
    }
    // The stream an attachment carries is the session kind's, never the
    // viewer's choice: a viewer that asked for the other one would read
    // every frame in the wrong format. Refused here, before the takeover,
    // so a mismatched attach costs the current client nothing. A tab is
    // always a terminal and always streams as a grid.
    let expected = match &terminal_id {
        TerminalId::Agent => entry.snapshot.kind.stream_kind(),
        TerminalId::Tab(_) => farhelm_proto::StreamKind::Grid,
    };
    if stream != expected {
        reply_error(
            tx,
            req_id,
            ErrorKind::InvalidRequest,
            format!(
                "this terminal streams as {}, not {}",
                expected.word(),
                stream.word()
            ),
        )
        .await;
        return;
    }
    // Which terminal this attach is FOR, resolved once here and used for
    // everything below.
    //
    // Resolved BEFORE the takeover below, deliberately: an attach that
    // cannot be honored must take nothing over, so naming a terminal that
    // does not exist can never cost this session's current client its
    // attachments.
    //
    // A directly integrated agent has no terminal. Its runtime's
    // snapshot has to wait until input on the old link is fenced out.
    let grid = if expected == farhelm_proto::StreamKind::DirectAgent {
        if entry
            .direct
            .as_ref()
            .is_none_or(|h| h.status().host_missing())
        {
            let error = missing_agent_host(&entry);
            reply_error(tx, req_id, error.kind, error.message).await;
            return;
        }
        None
    } else {
        let terminal = match resolve_terminal(sup, &entry, &terminal_id).await {
            Ok(terminal) => terminal,
            Err(e) => {
                reply_error(tx, req_id, e.kind, e.message).await;
                return;
            }
        };
        // A terminal's screen lives in the supervisor's emulator, and reaches a
        // viewer only as a grid (`farhelm_proto::grid`), from a grid sender of
        // its own (`super::grid_stream::GridSender`) and an input side
        // (`super::grid_stream::HostAttach`). An attach to a host that cannot be
        // read is refused (`host_attach_refusal`), for now, before the attach
        // takes anything over or opens anything, so the session's current client
        // keeps its attachments.
        if let Some(refusal) = host_attach_refusal(req_id, &terminal, &terminal_id, &entry) {
            send_reply(tx, &refusal).await;
            return;
        }
        Some(terminal)
    };
    let key = AttachmentKey::new(&session_id, terminal_id);

    // Reserve one writer slot BEFORE taking any lock, so this
    // handler's eventual reply — success or failure — can be enqueued
    // without awaiting. Everything below either holds
    // `attachments` or must not race the output task it is about to
    // spawn, and awaiting a bounded queue in either position is
    // what this reservation exists to make impossible. Waiting
    // here instead is exactly right: it backpressures the
    // connection's read loop before the attach has touched
    // anything.
    let Ok(permit) = tx.reserve().await else {
        // The connection is gone; there is nobody to attach for.
        return;
    };

    // The whole takeover — kick every attachment this attach displaces,
    // install the new one — runs under ONE lock hold. Without it, two
    // concurrent attaches can both pass the kick step and both install
    // output tasks, leaving one terminal with two live attachments (and,
    // worse, a session whose terminals are split between two clients,
    // which R-CQ5K5 forbids). It also makes the winner the *last* attach.
    let mut attachments = sup.attachments.lock().await;
    // Checked under `attachments`, before any output task exists: a stop
    // that began while this attach was being set up must not gain a new
    // streaming attachment it would then have to close abruptly.
    if sup.is_stopping() {
        drop(attachments);
        permit.send(error_frame(
            req_id,
            ErrorKind::Conflict,
            SUPERVISOR_STOPPING.to_string(),
        ));
        return;
    }

    // Revalidate the entry this attach resolved BEFORE installing
    // anything on it (fix-batch item 6). The lookup above released
    // the `sessions` lock, and a restart landing in that window
    // replaces the entry (and its terminal) — so an attachment
    // installed from the stale entry would be
    // wired to the NEW run's terminal while nothing in this handler
    // ever checked that the user may drive it.
    //
    // A changed POINTER is not by itself a changed run, though, and
    // treating it as one made a rename racing an attach fail with a
    // spurious `Conflict` (PLAN_M5.md item 3 publishes a rebuilt
    // entry for a title change — same run, same terminal, same
    // generation). A replacement is accepted when it still
    // describes what this attach resolved: same generation, same
    // terminal (`HostTerminal`'s equality: the same runtime). Everything else is refused exactly as before — a
    // changed generation is a restart, a vanished entry is a delete
    // (or an id something else took), and a changed terminal is a
    // substrate this attach never validated.
    //
    // The accepted entry — not the one resolved earlier — is what
    // gets installed below, so the route pins the CURRENT title and
    // the shared cells behind it.
    let current = sup.sessions.lock().await.get(&session_id).cloned();
    let entry = match current {
        Some(current)
            if Arc::ptr_eq(&current, &entry)
                || (current.generation == entry.generation
                    && current.terminal == entry.terminal
                    && current.direct == entry.direct) =>
        {
            current
        }
        _ => {
            drop(attachments);
            permit.send(error_frame(
                req_id,
                ErrorKind::Conflict,
                format!(
                    "session {} changed while this attach was being set up (it was \
                     restarted or deleted); attach again",
                    truncate_for_error(&session_id)
                ),
            ));
            return;
        }
    };

    // R-CQ5K5's one-viewer-per-session rule, enforced across
    // the WHOLE session (PLAN_M4.md item 3): every channel held under
    // a different lease loses its attachment, whichever of the
    // session's terminals it was on. Running inside the same lock
    // hold as the installation below is what makes the wire
    // contract's "atomically" true — no observer can see a moment
    // where the old lease still holds one terminal while the new
    // one already holds another.
    //
    // The empty lease is not a lease (see `same_lease_client`), so
    // a legacy attach sweeps everything and is itself swept by
    // anything: exactly the pre-M4 behavior every un-leased client
    // was written against.
    //
    // Nothing here touches the losers' input routes: those are
    // connection-local, and a connection that swept away its own
    // earlier channels (a client reattaching under a new
    // lease) simply carries stale routes until their next frame,
    // which the input arm drops on the same two-part ownership
    // check that has always guarded it. A stale route can never
    // deliver to the winner — the channel ids differ, and the
    // arm compares both.
    // A non-displacing attach refuses instead of sweeping (PLAN_M6.md
    // item 7; `ControlMsg::Attach::if_unowned`). Checked with the SAME
    // predicate the sweep below uses, so "would this attach take the
    // session from someone" cannot drift from "who does this attach take
    // it from", and inside the same lock hold for the reason that hold
    // exists at all: a check outside it could be answered before a
    // concurrent attach installed the owner it was asking about.
    //
    // The refusal names the takeover, because that is what happened —
    // see `ATTACH_REFUSED_TAKEN_OVER`. Nothing is installed and nothing
    // is torn down: the caller's channel stays unattached, which is what
    // makes an auto-reconnect that loses this race a no-op rather than an
    // eviction.
    if if_unowned
        && attachments
            .iter()
            .any(|(k, a)| displaced_by_attach(k, &a.lease, &session_id, &lease))
    {
        drop(attachments);
        permit.send(error_frame(
            req_id,
            ErrorKind::TakenOver,
            farhelm_proto::ATTACH_REFUSED_TAKEN_OVER.to_string(),
        ));
        return;
    }
    // Take the snapshot under the same lock route_input holds through
    // delivery (R-ZE9PQ). Otherwise a send or take-back on the old
    // connection can miss the snapshot while we wait for a writer slot.
    // Do this before removing anyone, since the runtime can still refuse.
    let target = if let Some(terminal) = grid {
        AttachTarget::Grid(terminal)
    } else {
        let handle = entry
            .direct
            .clone()
            .expect("direct runtime revalidated above");
        match handle.attach() {
            Ok((snapshot, events, core, prompts)) => AttachTarget::Direct {
                prompts,
                handle,
                snapshot: Box::new(snapshot),
                events,
                core,
            },
            Err(refusal) => {
                drop(attachments);
                if refusal.gone {
                    let error = missing_agent_host(&entry);
                    permit.send(error_frame(req_id, error.kind, error.message));
                } else {
                    permit.send(reply_frame(&unavailable_attach(
                        req_id,
                        refusal.message,
                        refusal.lasting_refusal,
                    )));
                }
                return;
            }
        }
    };
    let displaced: Vec<(AttachmentKey, ActiveAttach)> = attachments
        .extract_if(|k, a| displaced_by_attach(k, &a.lease, &session_id, &lease))
        .collect();
    // Same terminal, same lease: an ordinary reconnect, and the
    // one-attachment-per-terminal enforcement point. It cannot
    // overlap the sweep above — a same-lease incumbent is never
    // swept — so removing it separately is not a second takeover,
    // just the cutover that has always happened here. Which is
    // exactly why it is told a DIFFERENT reason: see
    // `DETACH_REASON_REPLACED`.
    let incumbent = attachments
        .remove(&key)
        .map(|attachment| (key.clone(), attachment));

    // Stop every doomed output task BEFORE awaiting any of them, so that a
    // quick one cannot finish and emit effects while later ones are still
    // live. Output tasks never take this lock, so awaiting them under it
    // cannot deadlock.
    for (_, old) in displaced.iter().chain(incumbent.iter()) {
        old.request_forwarder_shutdown();
    }
    let mut notices = Vec::with_capacity(displaced.len() + usize::from(incumbent.is_some()));
    let doomed = displaced
        .into_iter()
        .map(|(key, old)| (key, old, (DETACH_REASON_TAKEOVER, DetachCode::TakenOver)))
        .chain(
            incumbent
                .into_iter()
                .map(|(key, old)| (key, old, (DETACH_REASON_REPLACED, DetachCode::Replaced))),
        );
    for (old_key, old, reason) in doomed {
        let ActiveAttach {
            channel,
            notify,
            forwarder,
            ..
        } = old;
        join_forwarder(&old_key, forwarder).await;
        notices.push((channel, notify, reason));
    }
    // Every notice is enqueued back to back, after the last
    // output task is gone, so a client that lost several terminals
    // at once sees them as one event and can coalesce the
    // identical reasons into a single banner (which is why the
    // protocol needs no session-scoped takeover message).
    //
    // One accepted caveat, stated so nobody "fixes" it: a client
    // whose own writer queue is completely full has its notice
    // handed to a spawned sender (`notify_detached`), which can
    // land after the winner's `Attached`. That is benign — the
    // losing channel is already dead, and a `Detached` is the
    // last frame it will ever carry — and the alternative,
    // awaiting a full queue here, would let one wedged peer
    // freeze every session's attach behind the `attachments`
    // mutex.
    for (channel, notify, reason) in notices {
        notify_detached(&notify, channel, reason.0.to_string(), reason.1);
    }

    // Size the window now, not during prep: resizing is a
    // mutation the incumbent would have seen, and a later prep
    // failure would have left its terminal reflowed to a size
    // nobody is using. A direct agent has no window to size.
    if let AttachTarget::Grid(terminal) = &target
        && let Err(e) = resize_terminal(
            terminal,
            &key,
            &entry,
            terminal_host::protocol::Size { cols, rows },
        )
    {
        warn!(session = %session_id, error = %e, "resize during attach failed");
    }

    // Everything that streams the terminal to the client (the grid's attach
    // sequence and live updates) happens inside the output task spawned
    // below rather than here, and that placement is load-bearing. A grid's
    // history is megabytes, and this handler runs under the supervisor-wide
    // `attachments` mutex; sending it here would mean AWAITING a bounded
    // queue (see CONNECTION_WRITER_QUEUE) with that lock held, letting one
    // slow client stall every other session's attach and input. Ordering is
    // unaffected: the output task is this channel's only writer.
    //
    // A host terminal has no setup that can fail: its runtime is already
    // connected. The reply goes first, through the permit reserved before
    // any lock: it must precede the catch-up so the client's `attach()` can
    // return and its consumer can start draining, and it must not AWAIT
    // here, because `attachments` is held.
    permit.send(reply_frame(&ControlMsg::Attached {
        req_id,
        channel,
        stream,
        // An attach can beat the next list. Name the agent whose stream
        // we actually installed. Tabs outlive the agent.
        agent_instance: match &key.terminal {
            TerminalId::Agent => entry.agent_instance.clone(),
            TerminalId::Tab(_) => None,
        },
    }));
    let (pause_tx, pause_rx) = watch::channel(None);
    let (forwarder_shutdown, shutdown_rx) = watch::channel(false);
    let (input, task) = match target {
        AttachTarget::Grid(terminal) => {
            let (input, input_failure) = super::grid_stream::HostAttach::new(terminal.clone());
            let stream = super::grid_stream::GridStream::new(super::grid_stream::GridStreamParts {
                channel,
                tx: tx.clone(),
                notices: Some(terminal.subscribe_notices()),
                host: terminal,
                pause_rx,
                stall_timeout: sup.timeouts.stall_detach,
                attach_size: Some(terminal_host::protocol::Size { cols, rows }),
                input_failure: Some(input_failure),
                seams: super::grid_stream::StreamSeams::default(),
            });
            let sender = super::grid_stream::GridSender {
                sup: Arc::clone(sup),
                key: key.clone(),
                channel,
                tx: tx.clone(),
                stream,
                stall_timeout: sup.timeouts.stall_detach,
            };
            (
                AttachInput::Grid(input),
                tokio::spawn(sender.run(shutdown_rx)),
            )
        }
        AttachTarget::Direct {
            handle,
            snapshot,
            prompts,
            events,
            core,
        } => {
            let (input, refusals) = super::direct_stream::DirectInput::new(handle, core);
            let sender = super::direct_stream::DirectSender {
                sup: Arc::clone(sup),
                key: key.clone(),
                channel,
                tx: tx.clone(),
                snapshot: *snapshot,
                prompts,
                events,
                refusals,
                pause_rx,
                stall_timeout: sup.timeouts.stall_detach,
            };
            (
                AttachInput::Direct(input),
                tokio::spawn(sender.run(shutdown_rx)),
            )
        }
    };
    attachments.insert(
        key.clone(),
        ActiveAttach {
            channel,
            lease,
            notify: tx.clone(),
            forwarder: task,
            forwarder_shutdown,
            pause: pause_tx,
            input,
        },
    );
    drop(attachments);
    // The route carries the same key the attachment was installed
    // under, so input, resize, and detach all address this
    // attachment by lookup rather than by search.
    channels.attach(channel, InputRoute { entry, key });
}

/// `Detach` names no session and no terminal, but the route
/// this connection registered at attach time does — so the
/// attachment is addressed by key rather than found by
/// scanning every session's attachments. A channel with no
/// route was never attached here (or was already detached),
/// which `Detach` treats as the no-op its idempotence promises.
async fn handle_detach(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    route: Option<InputRoute>,
    channel: u32,
) {
    let Some(route) = route else {
        return;
    };
    let mut attachments = sup.attachments.lock().await;
    // The same two-part ownership check the input and resize
    // paths make, and for the same reason: by now a takeover may
    // have installed somebody else's attachment under this key,
    // and a stale `Detach` must never tear that one down. Channel
    // ids are unique only within a connection, so `same_channel`
    // is what identifies the owner.
    let mine = attachments
        .get(&route.key)
        .is_some_and(|a| a.channel == channel && a.notify.same_channel(tx));
    if mine && let Some(a) = attachments.remove(&route.key) {
        // Request shutdown AND await, mirroring the takeover path, so that
        // nothing of this attachment streams once the detach is done.
        // Awaiting cannot deadlock: output tasks never take this lock.
        a.request_forwarder_shutdown();
        join_forwarder(&route.key, a.forwarder).await;
    }
}

/// The channel's own route is both the lookup key and the
/// target: it names the (session, terminal) this channel
/// attached to, so a resize can only ever reflow the terminal
/// its sender actually holds — a client with two of a
/// session's terminals cannot reflow the one it did not name
/// (PLAN_M4.md item 3: resize goes per window, which is why
/// `Resize` carries no terminal selector at all). A channel
/// with no route on this connection is not attached here, and
/// a route naming a different session than the request does is
/// a client contradicting itself; both are ignored.
async fn handle_resize(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    route: Option<&InputRoute>,
    session_id: String,
    channel: u32,
    cols: u16,
    rows: u16,
) {
    let Some(route) = route else {
        return;
    };
    if route.key.session != session_id {
        return;
    }
    // Same trust boundary as input, and the same two-part check
    // as the Data arm: `same_channel` identifies the owning
    // connection, and the channel id tells apart clients
    // multiplexed over ONE connection — every attachment of the
    // helm's clients rides the helm's single supervisor
    // connection, so a connection-level check alone would let a
    // client that just lost a takeover reflow the winner's
    // terminal.
    //
    // The check and the resize run UNDER one hold of the
    // attachments lock. Checking ownership and then resizing after
    // releasing the lock is a TOCTOU: a takeover can interleave in
    // that gap, and the kicked client's already-authorized resize
    // would land after the winner's attach-time resize, reflowing
    // the winner's terminal with nothing to correct it.
    // Resolved BEFORE the lock: the ownership check that follows is
    // what makes resolving early safe, since a resolution that went
    // stale by the time the lock is held simply does not act.
    //
    // Re-resolved rather than remembered, and fallible: a TAB is a
    // terminal another client can close while this one still holds
    // an attachment to it, so "the terminal this channel names" can
    // genuinely stop existing between attach and resize. Reflowing
    // nothing is the right answer then — the output task is already
    // on its way to detaching this channel — and it is the same
    // fire-and-forget silence a resize gets for any other reason it
    // cannot land.
    let terminal = match resolve_terminal(sup, &route.entry, &route.key.terminal).await {
        Ok(terminal) => terminal,
        Err(e) => {
            debug!(
                session = %session_id, channel,
                reason = %e.message,
                "ignoring a resize for a terminal that no longer resolves"
            );
            return;
        }
    };
    let attachments = sup.attachments.lock().await;
    let owns = attachments
        .get(&route.key)
        .is_some_and(|a| a.channel == channel && a.notify.same_channel(tx));
    if owns {
        // Fire-and-forget: a resize has no req_id to answer, and a
        // failure here must not take the connection (and every other
        // session on it) down. Each terminal has a host of its own, so
        // a resize reaches only the terminal this channel names
        // (PLAN_M4.md item 3: resize goes per terminal).
        if let Err(e) = resize_terminal(
            &terminal,
            &route.key,
            &route.entry,
            terminal_host::protocol::Size { cols, rows },
        ) {
            warn!(session = %session_id, error = %e, "resize failed");
        }
    }
}

/// Both attach and resize hold the attachments lock until the request is
/// recorded, so the next input can clear its redraw window even before
/// the emulator applies it. Shell tabs have no bearing on session status.
fn resize_terminal(
    terminal: &crate::hosts::HostTerminal,
    key: &AttachmentKey,
    entry: &SessionEntry,
    size: terminal_host::protocol::Size,
) -> Result<(), crate::hosts::ResizeRefused> {
    if key.terminal != TerminalId::Agent {
        return terminal.resize(size).map(|_| ());
    }
    // While replaying, the published size can be from an earlier
    // screen. It can't establish that this attach is a no-op. Read
    // the status without touching the emulator (R-Z2KD2, R-ZF624).
    let status = terminal.status();
    let previous = status.caught_up.then_some(status.size);
    super::ticker::ActivitySample::queue_resize(
        &entry.run.activity,
        terminal,
        size,
        previous,
        || terminal.resize(size),
    )
}

/// Wire fields owned by the admitted restart task after the connection yields.
///
/// Keeping the optional bundle together makes an ordinary restart's absent
/// fields explicit while preserving the protocol's partial-bundle refusal.
struct RestartSessionRequest {
    /// A marked session must still qualify when its turn comes.
    bulk: bool,
    setup_persistent_hooks: farhelm_proto::PersistentHookOptIns,
    /// The relaunch's extra instructions from the helm; see `ControlMsg::RestartSession::extra_instructions`.
    extra_instructions: Option<String>,
    named_start: Option<farhelm_proto::NamedConversationStart>,
    goal_consent: Option<farhelm_proto::ResumeGoalConsent>,
    req_id: u64,
    session_id: String,
    expected_agent_instance: Option<String>,
    stop_if_running: bool,
    /// Restart with's replacement launch; `None` is a plain Restart.
    with: Option<SessionLaunch>,
    /// The stored launch the requester's user approved; see
    /// `ControlMsg::RestartSession::expected_launch`.
    expected_launch: Option<SessionLaunch>,
}

/// The command channel has no reason to open another viewer. Resolve
/// the main attachment only on the connection that owns it, and perform
/// admission before takeover can replace it. Never await the receipt here.
async fn with_permission_viewer<T>(
    sup: &Supervisor,
    tx: &mpsc::Sender<Frame>,
    session: &str,
    check: impl FnOnce(&super::direct_stream::DirectInput) -> Result<T, String>,
) -> Result<T, String> {
    let key = AttachmentKey::new(session, TerminalId::Agent);
    let attachments = sup.attachments.lock().await;
    if let Some(active) = attachments.get(&key)
        && active.notify.same_channel(tx)
        && let AttachInput::Direct(input) = &active.input
    {
        return check(input);
    }
    Err("This window is no longer connected to the session. Reopen the session.".into())
}

/// Admission transfers responsibility to the runtime. A disconnected
/// caller can lose its receipt, but cannot cancel a checkpoint or cause
/// a replacement session to be reported as the origin of that receipt.
async fn handle_permission_change(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
    session_id: String,
    change: farhelm_proto::direct_agent::permissions::PermissionChange,
) {
    let Some(permit) = admit_or_refuse(&sup.admission, tx, req_id).await else {
        return;
    };
    let sup = Arc::clone(sup);
    let waiter = tx.clone();
    let tx = tx.clone();
    let mutation = tokio::spawn(async move {
        let _permit = permit;
        if let Some(panic) = sup.seams.faults.lifecycle_mutation_panic() {
            panic();
        }
        let request = change.request;
        let Some(entry) = sup.sessions.lock().await.get(&session_id).cloned() else {
            return reply_error(&tx, req_id, ErrorKind::NotFound, "The session closed.").await;
        };
        let receipt = with_permission_viewer(&sup, &tx, &session_id, |input| {
            input.change_permission(change)
        })
        .await;
        let receipt = match receipt {
            Ok(receipt) => receipt,
            Err(reason) => return reply_error(&tx, req_id, ErrorKind::Conflict, reason).await,
        };
        // A stalled host must not occupy an admission slot indefinitely.
        // Timing out abandons only this reply. The runtime still owns the
        // change and its checkpoint, so the client must consult live state.
        let saved = matches!(
            tokio::time::timeout(Duration::from_secs(30), receipt).await,
            Ok(Ok(()))
        );
        // A rename replaces the entry while retaining the run. Return
        // the new name without crediting a replacement run for the save.
        let current = sup.sessions.lock().await.get(&session_id).cloned();
        let Some(entry) = current.filter(|now| saved && now.generation == entry.generation) else {
            // The runtime took the change, so this is no refusal. The app
            // reads a conflict as proof that nothing happened (R-QHC43).
            return reply_error(
                &tx,
                req_id,
                ErrorKind::Timeout,
                "Farhelm couldn't confirm the change. Check Permissions.",
            )
            .await;
        };
        match session_info_now(&sup, &entry).await {
            Ok(session) => {
                send_reply(
                    &tx,
                    &ControlMsg::PermissionRecorded {
                        req_id,
                        request,
                        session,
                    },
                )
                .await
            }
            Err(error) => reply_failure(&tx, req_id, &error).await,
        }
    });
    tasks.spawn(wait_for_mutation_reply(
        mutation,
        waiter,
        req_id,
        LifecycleMutation::ChangePermission,
    ));
}

/// Snapshot authoritative target facts for an approval card. Any attachment
/// this supervisor holds for the session counts, terminal tabs included: the
/// supervisor's attachment table is the authority on which terminals are held,
/// which the helm's channel registry cannot answer. The snapshot may age while
/// approval waits; no attachment lock crosses I/O.
async fn handle_prompt_target_info(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
    session_id: String,
) {
    let sup2 = Arc::clone(sup);
    spawn_admitted(&sup.admission, tasks, tx, req_id, |tx| async move {
        let attached = sup2
            .attachments
            .lock()
            .await
            .keys()
            .any(|key| key.session == session_id);
        let entry = sup2.sessions.lock().await.get(&session_id).cloned();
        let Some(entry) = entry else {
            reply_error(
                &tx,
                req_id,
                ErrorKind::NotFound,
                "the target session does not exist",
            )
            .await;
            return;
        };
        match session_info_now(&sup2, &entry).await {
            Ok(session) => {
                send_reply(
                    &tx,
                    &ControlMsg::PromptTarget {
                        req_id,
                        session,
                        attached,
                    },
                )
                .await
            }
            Err(error) => reply_failure(&tx, req_id, &error).await,
        }
    })
    .await;
}

/// Accepted typing belongs to the supervisor: disconnecting the requesting
/// helm must not cancel after the paste but before its submit. The connection
/// owns only the panic/reply waiter, and one management permit bounds the task.
async fn handle_prompt_session(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
    session_id: String,
    expected_agent_instance: Option<String>,
    prompt: String,
) {
    let Some(permit) = admit_or_refuse(&sup.admission, tx, req_id).await else {
        return;
    };
    let sup = Arc::clone(sup);
    let tx = tx.clone();
    let waiter_tx = tx.clone();
    let mutation = tokio::spawn(async move {
        let _permit = permit;
        if let Some(panic) = sup.seams.faults.lifecycle_mutation_panic() {
            panic();
        }
        match sup
            .prompt_session(&session_id, expected_agent_instance.as_deref(), &prompt)
            .await
        {
            Ok(()) => send_reply(&tx, &ControlMsg::SessionPrompted { req_id }).await,
            Err(error) => reply_failure(&tx, req_id, &error).await,
        }
    });
    tasks.spawn(wait_for_mutation_reply(
        mutation,
        waiter_tx,
        req_id,
        LifecycleMutation::Prompt,
    ));
}

/// Spawned for the same reason `StopSession` is: a restart that
/// has to stop a live agent first runs that handler's whole kill
/// sweep — a grace period plus repeated `/proc` walks, real
/// wall-clock seconds — and awaiting it inline would stall every
/// other session's attach, input, and list behind this one
/// request. Safe for the same reasons too: this handler resolves the
/// session through the same lock-guarded map clone, and it never
/// touches channel routes (connection-local state a spawned task
/// must not see). Tracked and admitted like Stop — see
/// `HANDLER_ADMISSION_PERMITS` — which means a restart on a host whose
/// management slots are all taken is refused with a "try again" before
/// anything happens to the session.
async fn handle_restart_session(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    request: RestartSessionRequest,
) {
    // Owned by the supervisor, not the connection, for the reason Stop's is
    // (see `handle_stop_session`): a restart first stops the old run, with
    // its durable stop intent, its scope kill and signal escalation, and the
    // leftover reap, all under the session's lifecycle claim. On the
    // connection's task, a client disconnect aborted that phase part-way
    // after the connection's shutdown grace, leaving the stop intent
    // unfinished, the old tree signalled but not confirmed gone, and the
    // lifecycle claim released while signals were still in flight
    // (R-S6GA7). The connection keeps
    // only the reply waiter.
    //
    // Refused rather than waited for when every management slot is taken,
    // exactly as Stop is: this runs in the connection's read loop, which
    // must keep delivering input. See `admit_or_refuse`.
    let Some(permit) = admit_or_refuse(&sup.admission, tx, request.req_id).await else {
        return;
    };
    let sup = Arc::clone(sup);
    let tx = tx.clone();
    let waiter_tx = tx.clone();
    let req_id = request.req_id;
    let mutation = tokio::spawn(async move {
        let _permit = permit;
        if let Some(panic) = sup.seams.faults.lifecycle_mutation_panic() {
            panic();
        }
        let RestartSessionRequest {
            bulk,
            setup_persistent_hooks,
            extra_instructions,
            named_start,
            goal_consent,
            req_id,
            session_id,
            expected_agent_instance,
            stop_if_running,
            with,
            expected_launch,
        } = request;
        let result = sup
            .restart_session_named(
                goal_consent,
                &session_id,
                expected_agent_instance.as_deref(),
                bulk,
                stop_if_running,
                with,
                expected_launch,
                named_start,
                setup_persistent_hooks,
                extra_instructions,
            )
            .await;
        match result {
            Ok(session) => {
                send_reply(&tx, &ControlMsg::SessionRestarted { req_id, session }).await;
            }
            Err(e) => {
                reply_failure(&tx, req_id, &e).await;
            }
        }
    });
    tasks.spawn(wait_for_mutation_reply(
        mutation,
        waiter_tx,
        req_id,
        LifecycleMutation::Restart,
    ));
}

/// Every request-shape check a rename can make lives here, ahead
/// of the lookup and the write, and it is deliberately
/// `validate_create`'s explicit-title rule and nothing more
/// (PLAN_M5.md item 3): [`ensure_title_printable`] is the shared
/// refusal, and the cap is create's own [`CREATE_FIELD_CAP`],
/// applied to the title alone because it is the only field this
/// request carries into the reply that echoes it back. An empty
/// title is ACCEPTED, exactly as an explicit empty title on
/// create is — rename inventing a stricter rule than create
/// would be an asymmetry the product spec nowhere asks for.
///
/// Validation precedes the session lookup, so a malformed rename
/// of a session that does not exist reports what the CALLER can
/// fix. Everything after it is [`Supervisor::rename_session`]'s.
///
/// Spawned like the other slow handlers: the commit takes the
/// session's lifecycle claim, so it can legitimately wait out a
/// multi-second stop or delete, and the reply reads the checkout
/// registry for its session. Awaiting either inline
/// would stall every other request on this connection. It touches
/// neither channel routes (connection-local) nor `attachments`.
///
/// ## One admission slot, moved along the phases
///
/// A rename is the one request whose halves have different
/// cancellation rules — the commit must outlive its connection,
/// the reply must not — so it cannot simply wrap the whole thing
/// in [`spawn_admitted`]. What it does instead is take ONE
/// owned permit here, through [`admit_or_refuse`] (so a rename on a
/// host whose management slots are all taken is refused with a "try
/// again" rather than waited for in this read loop), and then move
/// it: into
/// [`Supervisor::rename_session`]'s supervisor-owned commit task,
/// which hands it back with a successful result, and from there
/// into the reply build.
///
/// Exactly one admission per request, taken before the commit, is
/// not a tidiness point. A busy refusal promises that nothing
/// happened, so it is only honest before the title has changed; a
/// second, refusable admission for the reply phase would let a
/// rename land and then answer "this host is busy, try again". An
/// even earlier shape took that second permit through a WAITING
/// acquisition, which deadlocked: with `HANDLER_ADMISSION_PERMITS`
/// renames in flight, each held a slot while waiting for another,
/// and no commit task existed yet to release one. Moving a single
/// slot along the phases makes both unrepresentable, and keeps both
/// phases bounded by the same semaphore every other slow handler
/// answers to.
///
/// The slot is held until the reply has been HANDED OVER, on both
/// the success and the failure path — the same parity every other
/// handler has, since each of their replies awaits the bounded
/// writer queue under admission. A refused rename that freed its
/// slot before sending would let a peer that never reads reclaim
/// capacity per request while its error replies piled up.
///
/// The task itself is therefore tracked in this connection's
/// `JoinSet` WITHOUT going through `spawn_admitted` — it is
/// carrying admission it already holds.
async fn handle_rename_session(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
    session_id: String,
    title: String,
    expected_title: Option<String>,
) {
    let refusal = if title.len() > CREATE_FIELD_CAP {
        Some(format!(
            "title is {} bytes, exceeding the {CREATE_FIELD_CAP}-byte limit",
            title.len()
        ))
    } else {
        ensure_title_printable(&title).err().map(|e| e.message)
    };
    if let Some(message) = refusal {
        reply_error(tx, req_id, ErrorKind::InvalidRequest, message).await;
        return;
    }
    // THE request's admission slot — taken here, in the read loop, without
    // waiting (a busy host refuses the rename instead, see
    // `admit_or_refuse`), and moved through both phases afterwards. See
    // this function's docs for why there is exactly one.
    let Some(permit) = admit_or_refuse(&sup.admission, tx, req_id).await else {
        return;
    };
    let sup2 = Arc::clone(sup);
    let tx = tx.clone();
    // Tracked like every other spawned handler (so this connection's
    // shutdown drains or reaps it) but NOT re-admitted: the slot it needs
    // is already in hand.
    tasks.spawn(async move {
        let sup = sup2;
        // The slot comes back with the outcome whatever it is, and is held
        // for the rest of this task — through the reply's construction
        // on the success path, and through the error reply's wait on the
        // bounded writer queue on the other. Dropping it at either reply's
        // send is what keeps a peer that never reads from reclaiming
        // capacity per request (see `Supervisor::rename_session`).
        let (outcome, _permit) = sup
            .rename_session(&session_id, title, expected_title, permit)
            .await;
        let renamed = match outcome {
            Ok(renamed) => renamed,
            Err(e) => {
                reply_error(&tx, req_id, e.kind, e.message).await;
                return;
            }
        };
        // Built after the commit, and reported as a failure if it cannot be
        // built even though the rename itself has already landed — with a
        // message that says exactly that. The alternative is fabricating the
        // dynamic fields this reply promises to have probed. The caller's
        // next list corrects the title on its own, so the honest error costs
        // a poll interval rather than the rename.
        match session_info_now(&sup, &renamed).await {
            Ok(session) => send_reply(&tx, &ControlMsg::SessionRenamed { req_id, session }).await,
            Err(e) => {
                reply_error(
                    &tx,
                    req_id,
                    error_kind(&e),
                    format!(
                        "session {} was renamed, but reading back its current state \
                             failed: {e:#}",
                        truncate_for_error(&session_id)
                    ),
                )
                .await;
            }
        }
    });
}

/// Spawned for the same reason the other slow handlers are: an
/// open starts a terminal host and waits for it to settle,
/// and awaiting it inline would stall every other request on
/// this connection. It touches neither channel routes (which are
/// connection-local) nor `attachments`.
async fn handle_open_tab(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
    session_id: String,
) {
    let sup2 = Arc::clone(sup);
    spawn_admitted(&sup.admission, tasks, tx, req_id, |tx| async move {
        let sup = sup2;
        match sup.open_tab(&session_id).await {
            Ok(tab) => send_reply(&tx, &ControlMsg::TabOpened { req_id, tab }).await,
            Err(e) => {
                reply_error(&tx, req_id, e.kind, e.message).await;
            }
        }
    })
    .await;
}

/// Spawned like `StopSession`, and for the identical reason:
/// closing a tab runs the same multi-second process-tree
/// escalation on that tab's own tree.
async fn handle_close_tab(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    tasks: &mut tokio::task::JoinSet<()>,
    req_id: u64,
    session_id: String,
    tab_id: String,
) {
    let sup2 = Arc::clone(sup);
    spawn_admitted(&sup.admission, tasks, tx, req_id, |tx| async move {
        let sup = sup2;
        match sup.close_tab(&session_id, &tab_id).await {
            Ok(()) => send_reply(&tx, &ControlMsg::TabClosed { req_id }).await,
            Err(e) => {
                reply_error(&tx, req_id, e.kind, e.message).await;
            }
        }
    })
    .await;
}

/// Every request-shape check lives here, ahead of anything
/// that touches disk — and note what is NOT among them: the
/// filename. A name is never grounds for refusing an upload
/// (R-9A5T9 rejects directories, never a file for what it is
/// called), so it is sanitized rather than validated, just
/// below.
///
/// "In use" means a LIVE transfer (or an attachment): a
/// finished transfer's route lingers as a tombstone, and the
/// channel it names is legitimately reusable — this begin
/// replaces it. Admission counts live transfers for the same
/// reason.
#[allow(clippy::too_many_arguments)]
async fn handle_begin_upload(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    priority: &mpsc::Sender<Frame>,
    channels: &mut ConnectionChannels,
    req_id: u64,
    session_id: String,
    channel: u32,
    filename: String,
    size: u64,
) {
    let live_uploads = channels.live_uploads();
    let refusal = if channel == 0 {
        Some("attachment channel 0 is reserved".to_string())
    } else if !channels.can_begin_stream(channel) {
        Some(format!("attachment channel {channel} is already in use"))
    } else if live_uploads >= MAX_UPLOADS_PER_CONNECTION {
        // The admission bound `BeginUpload`'s contract leaves to
        // the receiver; see `MAX_UPLOADS_PER_CONNECTION`.
        Some(format!(
            "this connection already has {MAX_UPLOADS_PER_CONNECTION} uploads in flight, \
             which is the most it may have at once"
        ))
    } else {
        None
    };
    if let Some(message) = refusal {
        reply_error(tx, req_id, ErrorKind::InvalidRequest, message).await;
        return;
    }
    // Unknown and retired sessions are refused HERE rather than left to
    // the transfer's task, even though the task must re-check it
    // anyway (under the session's lifecycle claim, which is what
    // makes the check race-tight against a concurrent delete —
    // see `stage_upload`). Doing it up front is what keeps a
    // refused begin from having created a route at all, so the
    // channel number stays immediately reusable: a route is
    // otherwise only reclaimed once the task it points at has been
    // observed to finish (`prune_finished_uploads`), which is
    // eventual rather than immediate.
    //
    // A session being restarted is known too, although it is off the map
    // until its new run is up: the row the restart holds for it stands in.
    // The transfer then waits for the restart, which holds the same claim,
    // and looks the session up again. If the restart ended with the session
    // gone, that lookup refuses.
    let admission = {
        let sessions = sup.sessions.lock().await;
        let restarting = sup
            .restarting_rows
            .lock()
            .expect("restarting-rows mutex poisoned");
        sessions
            .get(&session_id)
            .map(|entry| &entry.info)
            .or_else(|| restarting.get(&session_id).map(|row| &row.info))
            .map(|info| require_active_launch(&info.launch))
    }
    .unwrap_or_else(|| {
        Err(RequestError::new(
            ErrorKind::NotFound,
            format!("no such session: {}", truncate_for_error(&session_id)),
        ))
    });
    if let Err(error) = admission {
        reply_error(tx, req_id, error.kind, error.message).await;
        return;
    }

    let transfer = sup.next_transfer.fetch_add(1, Ordering::Relaxed);
    let inbox = Arc::new(TcpRelayState::default());
    let (commits_tx, commits_rx) = mpsc::channel(UPLOAD_COMMIT_QUEUE);
    let (signals_tx, signals_rx) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
    let (finished_tx, finished_rx) = oneshot::channel();
    let outcome = UploadOutcome::live();
    // Registered BEFORE the task exists, so a `DeleteSession` that
    // starts in the same instant cannot conclude there is nothing
    // in flight while this transfer is already staging into the
    // directory that delete is about to detach (see
    // `UploadHandle::finished`).
    sup.uploads.lock().await.insert(
        transfer,
        UploadHandle {
            session: session_id.clone(),
            signals: signals_tx.clone(),
            finished: finished_rx,
        },
    );
    let route_inbox = Arc::downgrade(&inbox);
    // A plain spawn, deliberately untracked by this connection's
    // `JoinSet`: a transfer is not a request handler, it outlives
    // the frame that started it by design, and every wait it
    // performs is bounded — for a client command by the progress
    // timeout, for a disk operation by
    // `SupervisorTimeouts::upload_disk_stage`, and for the
    // session's lifecycle claim by a cancellation it always
    // selects on (see `run_upload`).
    tokio::spawn(run_upload(
        Arc::clone(sup),
        priority.clone(),
        UploadRequest {
            req_id,
            session_id: session_id.clone(),
            channel,
            // Resolved HERE, once, and only the bounded result is
            // kept: the raw proposal is caller-controlled and can
            // be as large as a frame, and a name generated twice
            // would differ between the log and the disk (see
            // `UploadRequest::name`).
            name: crate::attachments::publish_name(&filename),
            size,
            transfer,
        },
        UploadIntake {
            inbox,
            commits: commits_rx,
            signals: signals_rx,
        },
        finished_tx,
        outcome.clone(),
    ));
    let admitted = transfer;
    channels.begin_upload(
        channel,
        UploadRoute {
            transfer,
            session: session_id,
            inbox: route_inbox,
            commits: commits_tx,
            signals: signals_tx,
            outcome,
            answered: false,
            admitted,
        },
    );
}

/// The route is deliberately NOT removed here — it stays until
/// its transfer has fully finished (holding the channel and the
/// admission slot, see `UploadRoute`), and then lingers as a
/// tombstone. What is consumed is the client's ONE terminal
/// message per transfer: `answered` is what makes a second
/// commit an immediate error rather than another publication
/// queued behind the first, and what stops a pipelined flood of
/// commits from being treated as if each freed a slot.
async fn handle_commit_upload(
    tx: &mpsc::Sender<Frame>,
    route: Option<&mut UploadRoute>,
    req_id: u64,
    channel: u32,
) {
    let refusal = match route {
        Some(route) if route.is_live() && !route.answered => {
            route.answered = true;
            // False when the transfer ended between the client sending
            // this and it arriving; its tombstone knows why.
            if route.commit(req_id) {
                None
            } else {
                Some(commit_without_upload(Some(&*route), channel))
            }
        }
        Some(route) if route.is_live() => Some((
            format!("channel {channel}'s upload has already been committed or aborted"),
            ErrorKind::InvalidRequest,
        )),
        other => Some(commit_without_upload(other.map(|route| &*route), channel)),
    };
    if let Some((message, kind)) = refusal {
        reply_error(tx, req_id, kind, message).await;
    }
}

/// An out-of-band signal rather than a dropped route, and the
/// difference is exactly what the client asked for: dropping
/// the route would let the transfer keep writing every chunk
/// already queued ahead of the abort, while a signal is
/// selected on FIRST and stops it where it stands.
///
/// The route itself stays until the transfer finishes, so the
/// channel and its admission slot are released by the task
/// rather than by this message — a client that aborted and
/// immediately reused the channel would otherwise receive the
/// dying transfer's own events on its new one.
///
/// No reply and no error for a channel that never carried an
/// upload, or whose transfer already ended: `AbortUpload` is
/// fire-and-forget and idempotent for `Detach`'s reason — a
/// client tearing down (a cancelled drop, a closed view) must
/// never have to reason about who won a race against a
/// concurrent completion.
fn handle_abort_upload(route: Option<&mut UploadRoute>, channel: u32) {
    if let Some(route) = route
        && route.is_live()
    {
        route.answered = true;
        let _ = route.signals.try_send(UploadSignal {
            reason: "the client abandoned this upload".to_string(),
            tell_client: false,
            session_gone: false,
        });
        debug!(
            session = %route.session, transfer = route.transfer, channel,
            "client abandoned an attachment upload"
        );
    }
}

/// Dispatch one control message from a connected client.
///
/// Failures belonging to one request—bad cwd, a host that would not start, an unknown
/// session—become `ControlMsg::Error` replies here. They must not escape
/// into the connection loop: one connection carries every session the
/// helm is driving, so request-local failure cannot be allowed to detach
/// unrelated terminals.
///
/// `ctx.tx` doubles as this connection's identity: `same_channel` against
/// it is how the handlers tell "the connection that owns this attachment"
/// from any other, which channel ids alone cannot do.
///
/// Every connection-local borrow arrives in [`ConnectionCtx`] rather than
/// as its own parameter; each arm below still hands the per-message
/// handler only the fields its message may touch. See that struct's docs
/// for why the bundle stops at this function.
pub(crate) async fn handle_control(sup: &Arc<Supervisor>, msg: ControlMsg, ctx: ConnectionCtx<'_>) {
    match msg {
        ControlMsg::SetBrowserForwarding { req_id, enabled } => {
            // Admission separated full-authority peers from session credentials before
            // reaching this dispatcher. Apply before acknowledging: the helm will not
            // offer creates, relaunches or tabs until this reply arrives.
            sup.set_browser_forwarding(enabled);
            send_reply(ctx.tx, &ControlMsg::BrowserForwardingSet { req_id }).await;
        }
        ControlMsg::CreateSession {
            agent_replace,
            bulk_replace,
            setup_persistent_hooks,
            synthetic_prompt,
            prompt,
            extra_instructions,
            named_start,
            goal_consent,
            req_id,
            cwd,
            launch,
            inherit_agent,
            title,
            cols,
            rows,
            intent_key,
            // Unused: a spawn whose launch the helm resolves is the helm's
            // own create (protocol 40), checked there before it is sent.
            confirm_yolo: _,
            github_checkout,
            // Protocol 40's spawn marker remains accepted on the wire.
            // Every create now gives its key the created session's lifetime.
            key_lives_with_session: _,
            request_fingerprint,
        } => {
            // The fresh-checkout payload flows straight through to the
            // create path (Design C): the supervisor validates the
            // helm-resolved intent fail-closed and allocates the checkout
            // atomically before the launch. No refusal here any more —
            // this arm refused only while the backend did not exist, and
            // a refusal that dropped the checkout intent while reporting
            // an ordinary create would be a lie about what was launched.
            // (REST-level requests whose repo text does not parse are
            // refused by the HELM, which owns raw repo text; the
            // supervisor sees only resolved payloads.)
            let request = CreateRequest {
                agent_replace,
                bulk_replace,
                setup_persistent_hooks,
                synthetic_prompt,
                prompt,
                extra_instructions,
                named_start,
                goal_consent,
                cwd,
                launch,
                inherit_agent,
                title,
                cols,
                rows,
                intent_key,
                request_fingerprint,
                github_checkout,
            };
            handle_create_session(sup, ctx.tx, ctx.tasks, ctx.panics, req_id, request).await
        }
        ControlMsg::ListSessions { req_id } => {
            handle_list_sessions(sup, ctx.tx, ctx.tasks, req_id).await
        }
        ControlMsg::InspectResumeGoal {
            req_id,
            session_id,
            cwd,
            named_start,
            with,
            use_authorized_launch,
        } => {
            // The probe only reads the thread, but a refusal can add a session
            // warning. If a disconnect cancelled the refresh after commit,
            // another refusal would find the same warning and skip the refresh.
            let Some(permit) = admit_or_refuse(&sup.admission, ctx.tx, req_id).await else {
                return;
            };
            let sup = Arc::clone(sup);
            let tx = ctx.tx.clone();
            let mutation = tokio::spawn(async move {
                let _permit = permit;
                match sup
                    .inspect_resume_goal(session_id, cwd, named_start, with, use_authorized_launch)
                    .await
                {
                    Ok(inspection) => {
                        send_reply(&tx, &ControlMsg::ResumeGoalInspected { req_id, inspection })
                            .await
                    }
                    Err(error) => reply_failure(&tx, req_id, &error).await,
                }
            });
            ctx.tasks.spawn(wait_for_mutation_reply(
                mutation,
                ctx.tx.clone(),
                req_id,
                LifecycleMutation::InspectResumeGoal,
            ));
        }
        ControlMsg::ReadPermissionOffer {
            req_id,
            session_id,
            binding,
        } => {
            let owner = Arc::clone(sup);
            spawn_admitted(&sup.admission, ctx.tasks, ctx.tx, req_id, |tx| async move {
                match with_permission_viewer(&owner, &tx, &session_id, |input| {
                    input.permission_offer(binding)
                })
                .await
                {
                    Ok(offer) => {
                        send_reply(&tx, &ControlMsg::PermissionOffered { req_id, offer }).await
                    }
                    Err(reason) => reply_error(&tx, req_id, ErrorKind::Conflict, reason).await,
                }
            })
            .await;
        }
        ControlMsg::ChangePermission {
            req_id,
            session_id,
            change,
        } => handle_permission_change(sup, ctx.tx, ctx.tasks, req_id, session_id, change).await,
        ControlMsg::PromptTargetInfo { req_id, session_id } => {
            handle_prompt_target_info(sup, ctx.tx, ctx.tasks, req_id, session_id).await
        }
        ControlMsg::PromptSession {
            req_id,
            session_id,
            expected_agent_instance,
            prompt,
        } => {
            handle_prompt_session(
                sup,
                ctx.tx,
                ctx.tasks,
                req_id,
                session_id,
                expected_agent_instance,
                prompt,
            )
            .await
        }
        ControlMsg::ClearCheckoutCaches { req_id, scope } => {
            spawn_admitted(&sup.admission, ctx.tasks, ctx.tx, req_id, |tx| {
                // Queue on admission. Only waiting for the worker and sending
                // the reply belong to the connection, so even a disconnect
                // before the waiter first runs leaves the sweep intact.
                let reply = sup.spare_builder.clear(scope);
                async move {
                    match reply.await {
                        Ok(mut result) => {
                            result.cap_first_error();
                            send_reply(&tx, &ControlMsg::CheckoutCachesCleared { req_id, result })
                                .await
                        }
                        Err(error) => reply_error(&tx, req_id, ErrorKind::Internal, error).await,
                    }
                }
            })
            .await;
        }
        ControlMsg::ListCheckoutTrash {
            req_id,
            measure_sizes,
        } => {
            let sup = Arc::clone(sup);
            spawn_admitted(
                &sup.clone().admission,
                ctx.tasks,
                ctx.tx,
                req_id,
                |tx| async move {
                    match tokio::time::timeout(
                        DIRECTORY_BROWSE_TIMEOUT,
                        sup.list_checkout_trash(measure_sizes),
                    )
                    .await
                    {
                        Ok(Ok(listing)) => {
                            send_reply(&tx, &ControlMsg::CheckoutTrashListed { req_id, listing })
                                .await
                        }
                        Ok(Err(error)) => {
                            reply_error(&tx, req_id, ErrorKind::Internal, format!("{error:#}"))
                                .await
                        }
                        Err(_) => {
                            reply_error(
                                &tx,
                                req_id,
                                ErrorKind::Internal,
                                "trash listing did not finish in time",
                            )
                            .await
                        }
                    }
                },
            )
            .await;
        }
        ControlMsg::DeleteCheckoutTrash { req_id, ids } => {
            let sup = Arc::clone(sup);
            spawn_admitted(
                &sup.clone().admission,
                ctx.tasks,
                ctx.tx,
                req_id,
                |tx| async move {
                    match sup.delete_checkout_trash(ids).await {
                        Ok(deleted) => {
                            send_reply(&tx, &ControlMsg::CheckoutTrashDeleted { req_id, deleted })
                                .await
                        }
                        Err(error) => {
                            reply_error(&tx, req_id, ErrorKind::Internal, format!("{error:#}"))
                                .await
                        }
                    }
                },
            )
            .await;
        }
        ControlMsg::BrowseDirectory {
            req_id,
            cwd,
            membership_only,
        } => {
            // Keep this at debug level because directory names can be private,
            // but make the receiving supervisor observable when a deployment
            // needs to distinguish a routed browse from a locally answered one.
            // The request is logged before its async filesystem work begins, so
            // a later timeout or invalid-directory reply still has a receipt.
            debug!(%cwd, "received directory browse request");
            handle_browse_directory(sup, ctx.tx, ctx.tasks, req_id, cwd, membership_only).await
        }
        // The GitHub-checkout preview: the supervisor's half of the
        // three-way preview contract. The HELM resolves its configuration
        // (root + revision) and supplies both in the request; this side
        // expands `~` against ITS OWN captured home, canonicalizes, proves
        // the root is a real usable directory, runs the bounded occupancy
        // scan, and proposes the deterministic name. NOTHING is created:
        // preview is a precondition, not a reservation. The claim context
        // in the reply is a placeholder the HELM overwrites with its
        // authoritative (host id, incarnation) before the client sees it —
        // the incarnation is a helm-side fact this process cannot know.
        ControlMsg::GithubCheckoutPreview {
            req_id,
            request:
                GithubPreviewRequest {
                    repo,
                    title,
                    root,
                    config_revision,
                    ..
                },
        } => {
            let reply = Supervisor::github_checkout_preview(
                sup,
                &repo,
                title.as_deref(),
                root,
                config_revision,
            )
            .await;
            match reply {
                Ok(preview) => {
                    send_reply(
                        ctx.tx,
                        &ControlMsg::GithubCheckoutPreviewed { req_id, preview },
                    )
                    .await
                }
                Err(error) => {
                    // Unlike every other handler, an unclassified preview
                    // failure falls back to `InvalidRequest` rather than
                    // `Internal`. That preserves the preview's long-standing
                    // behavior, which suits its most common unclassified
                    // failures (a `~user` in the requested root that does not
                    // resolve, a root that cannot be stat'ed). It is not a
                    // guarantee that every such failure is the caller's: a
                    // store read failing while checking existing working
                    // copies also lands here.
                    let message = format!("{error:#}");
                    let kind = error
                        .downcast_ref::<RequestError>()
                        .map(|e| e.kind)
                        .unwrap_or(ErrorKind::InvalidRequest);
                    // Shipped launchers look anywhere in the reply for
                    // this phrase, even in a configured folder name.
                    // Escape only the displayed refusal, after all path
                    // and OS details have been assembled (R-BHMV9).
                    const TAKEN: &str = "a directory with that checkout name already exists";
                    let message = if kind != ErrorKind::Conflict && message.contains(TAKEN) {
                        let escaped = message.replace('\\', "\\\\").replace(
                            TAKEN,
                            r"a\x20directory with that checkout name already exists",
                        );
                        format!(r"{escaped} (Here \x20 means a space and \\ means a backslash.)")
                    } else {
                        message
                    };
                    reply_error(ctx.tx, req_id, kind, message).await;
                }
            }
        }
        ControlMsg::ReconcileGithubCheckout {
            req_id,
            intent_key,
            client_identity,
            cols,
            rows,
            refuse_unknown,
            inspect_only,
            expected_fingerprint,
            approve_wrapper_recovery,
        } => {
            if let Err(error) = Supervisor::validate_github_checkout_reconciliation(
                &intent_key,
                &client_identity,
                refuse_unknown,
                inspect_only,
                expected_fingerprint.as_deref(),
                approve_wrapper_recovery,
            ) {
                reply_failure(ctx.tx, req_id, &error).await;
                return;
            }
            let Some(permit) = admit_or_refuse(&sup.admission, ctx.tx, req_id).await else {
                return;
            };
            // Reconciliation can refuse a key durably or recover an accepted
            // launch. Its intent/directory waits and reply therefore belong to
            // the supervisor, just as an accepted create does. The reader owns
            // only the panic waiter and stays available for following frames.
            let sup = Arc::clone(sup);
            let tx = ctx.tx.clone();
            let mutation = tokio::spawn(async move {
                let _permit = permit;
                match sup
                    .reconcile_github_checkout_validated(
                        intent_key,
                        &client_identity,
                        cols,
                        rows,
                        refuse_unknown,
                        inspect_only,
                        expected_fingerprint.as_deref(),
                        approve_wrapper_recovery,
                    )
                    .await
                {
                    Ok((session, snapshot)) => {
                        send_reply(
                            &tx,
                            &ControlMsg::GithubCheckoutReconciled {
                                req_id,
                                session,
                                snapshot: snapshot.map(Box::new),
                            },
                        )
                        .await
                    }
                    Err(error) => reply_failure(&tx, req_id, &error).await,
                }
            });
            ctx.tasks
                .spawn(forward_owned_request_panic(mutation, ctx.panics.clone()));
        }
        ControlMsg::StopSession {
            req_id,
            session_id,
            expected_agent,
            refuse_if_tabs_open,
            refuse_if_agent_running,
            refuse_if_working,
            failed_run,
        } => {
            handle_stop_session(
                sup,
                ctx.tx,
                ctx.tasks,
                req_id,
                session_id,
                StopGuard {
                    expected_agent,
                    refuse_if_tabs_open,
                    refuse_if_agent_running,
                    refuse_if_working,
                    failed_run,
                },
            )
            .await
        }
        ControlMsg::DeleteSession {
            expected_agent_instance,
            force_damaged_records,
            bulk_replace,
            req_id,
            session_id,
            guard,
            refuse_if_agent_request_in_flight,
        } => {
            handle_delete_session(
                sup,
                ctx.tx,
                ctx.tasks,
                req_id,
                SessionDelete {
                    session_id,
                    expected_agent_instance,
                    guard,
                    force_damaged_records,
                    refuse_if_agent_request_in_flight,
                    bulk_replace,
                    expected_launch: None,
                },
            )
            .await
        }
        ControlMsg::DeleteReplacedSession { req_id, source } => {
            handle_delete_session(
                sup,
                ctx.tx,
                ctx.tasks,
                req_id,
                SessionDelete {
                    session_id: source.session_id,
                    // The create-then-delete request has no agent ID.
                    // It can only authorize deleting the first agent.
                    expected_agent_instance: None,
                    guard: source.guard,
                    force_damaged_records: false,
                    refuse_if_agent_request_in_flight: true,
                    bulk_replace: false,
                    expected_launch: source.expected_launch,
                },
            )
            .await
        }
        ControlMsg::DeleteSessionOrSeal {
            req_id,
            session_id,
            expected_agent_instance,
            failed_run,
        } => {
            handle_delete_session_or_seal(
                sup,
                ctx.tx,
                ctx.tasks,
                req_id,
                session_id,
                expected_agent_instance,
                failed_run,
            )
            .await
        }
        ControlMsg::Attach {
            req_id,
            session_id,
            channel,
            cols,
            rows,
            terminal: selector,
            lease,
            if_unowned,
            stream,
        } => {
            handle_attach(
                sup,
                ctx.tx,
                ctx.channels,
                req_id,
                session_id,
                channel,
                cols,
                rows,
                selector,
                lease,
                if_unowned,
                stream,
            )
            .await
        }
        ControlMsg::PauseOutput { channel } => {
            set_attachment_paused(sup, ctx.tx, channel, true).await;
        }
        ControlMsg::ResumeOutput { channel } => {
            set_attachment_paused(sup, ctx.tx, channel, false).await;
        }
        ControlMsg::Detach { channel } => {
            handle_detach(sup, ctx.tx, ctx.channels.detach(channel), channel).await
        }
        ControlMsg::Resize {
            session_id,
            channel,
            cols,
            rows,
        } => {
            handle_resize(
                sup,
                ctx.tx,
                ctx.channels.input(channel),
                session_id,
                channel,
                cols,
                rows,
            )
            .await
        }
        ControlMsg::Hello { .. } => {
            // A second hello is a protocol violation; ignore rather than
            // kill the connection over it.
        }
        ControlMsg::ReplaceAgent { req_id, request } => {
            // Replace takes its own admission permit after the agent-request
            // fence. Only the waiter belongs to the connection (R-S6GA7).
            let mutation = sup.replace_agent((*request).into());
            let tx = ctx.tx.clone();
            ctx.tasks.spawn(async move {
                let outcome = match mutation.await {
                    Ok(session) => farhelm_proto::ReplaceOutcome::Started {
                        session: Box::new(session),
                        notice: None,
                    },
                    Err(error) => error.into_outcome(),
                };
                send_reply(&tx, &ControlMsg::AgentReplaced { req_id, outcome }).await;
            });
        }
        ControlMsg::RestartSession {
            expected_agent_instance,
            bulk,
            setup_persistent_hooks,
            extra_instructions,
            named_start,
            goal_consent,
            req_id,
            session_id,
            stop_if_running,
            with,
            expected_launch,
        } => {
            handle_restart_session(
                sup,
                ctx.tx,
                ctx.tasks,
                RestartSessionRequest {
                    expected_agent_instance,
                    bulk,
                    setup_persistent_hooks,
                    extra_instructions,
                    named_start,
                    goal_consent,
                    req_id,
                    session_id,
                    stop_if_running,
                    with,
                    expected_launch,
                },
            )
            .await
        }
        ControlMsg::RenameSession {
            req_id,
            session_id,
            title,
            expected_title,
        } => {
            handle_rename_session(
                sup,
                ctx.tx,
                ctx.tasks,
                req_id,
                session_id,
                title,
                expected_title,
            )
            .await
        }
        ControlMsg::OpenTab { req_id, session_id } => {
            handle_open_tab(sup, ctx.tx, ctx.tasks, req_id, session_id).await
        }
        ControlMsg::CloseTab {
            req_id,
            session_id,
            tab_id,
        } => handle_close_tab(sup, ctx.tx, ctx.tasks, req_id, session_id, tab_id).await,
        ControlMsg::BeginUpload {
            req_id,
            session_id,
            channel,
            filename,
            size,
        } => {
            handle_begin_upload(
                sup,
                ctx.tx,
                ctx.priority,
                ctx.channels,
                req_id,
                session_id,
                channel,
                filename,
                size,
            )
            .await
        }
        ControlMsg::CommitUpload { req_id, channel } => {
            handle_commit_upload(ctx.tx, ctx.channels.upload_mut(channel), req_id, channel).await
        }
        ControlMsg::AbortUpload { channel } => {
            handle_abort_upload(ctx.channels.upload_mut(channel), channel)
        }
        // An agent request is made AS a particular session, which only that
        // session's credential can establish, so a full-authority connection
        // cannot make one. The
        // refusal rides in `AgentResponse`, the one reply shape an agent
        // request's sender decodes; merely logging it would leave it waiting.
        ControlMsg::AgentRequest { req_id, .. } => {
            send_reply(
                ctx.tx,
                &ControlMsg::AgentResponse {
                    req_id,
                    outcome: farhelm_proto::AgentOutcome::Err {
                        kind: ErrorKind::Unauthorized,
                        message: "agent requests must be made with a session credential"
                            .to_string(),
                    },
                },
            )
            .await;
        }
        // Response/event messages arriving at the supervisor are peer
        // bugs; log and continue. Transfer requests below belong to the
        // connection's pre-dispatch path and cannot reach this arm normally.
        // Listing them explicitly makes a new variant require a dispatch
        // decision as well as an execution-class declaration.
        // `AgentResponse` is one of them here by
        // construction: the connection loop completes it against that
        // connection's own pending table before dispatch runs (see
        // `handle_connection`'s control arm), so it can only reach this
        // point if that interception is bypassed — which this arm reports
        // like any other message that should not have arrived.
        other @ (ControlMsg::BeginTcpRelay { .. }
        | ControlMsg::ClaimTcpTunnelPorts { .. }
        | ControlMsg::TcpTunnelPortsClaimed { .. }
        | ControlMsg::TcpTunnelAccepted { .. }
        | ControlMsg::BeginAcceptedTcpRelay { .. }
        | ControlMsg::RejectTcpTunnel { .. }
        | ControlMsg::TcpRelayEof { .. }
        | ControlMsg::TcpRelayAck { .. }
        | ControlMsg::CloseTcpRelay { .. }
        | ControlMsg::StatFile { .. }
        | ControlMsg::SyncCredentialFile { .. }
        | ControlMsg::BeginDownload { .. }
        | ControlMsg::DownloadAck { .. }
        | ControlMsg::AbortDownload { .. }
        | ControlMsg::TcpRelayStarted { .. }
        | ControlMsg::TcpRelayEnded { .. }
        | ControlMsg::BrowserForwardingSet { .. }
        | ControlMsg::CredentialFileSynced { .. }
        | ControlMsg::CredentialFileBehind { .. }
        | ControlMsg::CredentialFileReplaced { .. }
        | ControlMsg::FileStat { .. }
        | ControlMsg::DownloadStarted { .. }
        | ControlMsg::DownloadEnded { .. }
        | ControlMsg::SessionCreated { .. }
        | ControlMsg::AgentReplacementRetained { .. }
        | ControlMsg::GithubCheckoutReconciled { .. }
        | ControlMsg::SessionList { .. }
        | ControlMsg::DirectoryListing { .. }
        | ControlMsg::CheckoutCachesCleared { .. }
        | ControlMsg::CheckoutTrashListed { .. }
        | ControlMsg::CheckoutTrashDeleted { .. }
        | ControlMsg::GithubCheckoutPreviewed { .. }
        | ControlMsg::SessionStopped { .. }
        | ControlMsg::SessionDeleted { .. }
        | ControlMsg::SessionDeletedOrSealed { .. }
        | ControlMsg::ResumeGoalInspected { .. }
        | ControlMsg::SessionRestarted { .. }
        | ControlMsg::AgentReplaced { .. }
        | ControlMsg::PermissionOffered { .. }
        | ControlMsg::PermissionRecorded { .. }
        | ControlMsg::PromptTarget { .. }
        | ControlMsg::SessionPrompted { .. }
        | ControlMsg::SessionRenamed { .. }
        | ControlMsg::TabOpened { .. }
        | ControlMsg::TabClosed { .. }
        | ControlMsg::Attached { .. }
        | ControlMsg::Detached { .. }
        | ControlMsg::ReplayComplete { .. }
        | ControlMsg::SessionsChanged
        | ControlMsg::UploadStarted { .. }
        | ControlMsg::UploadAck { .. }
        | ControlMsg::UploadCommitted { .. }
        | ControlMsg::UploadAborted { .. }
        | ControlMsg::AgentResponse { .. }
        | ControlMsg::Error { .. }) => warn!(?other, "unexpected control message at supervisor"),
    }
}

/// Dispatch the deliberately narrow operation slice granted to a
/// session-authenticated peer.
///
/// Presence of hello auth selected this path before any request was read.
/// The peer can create a child and ask the helm about the fleet, and
/// nothing else; keeping that split outside ordinary dispatch means a future
/// handler cannot accidentally become available to spawn merely by being
/// added to the full-authority match. (Conversation reports do not come this
/// way at all: a hook drops them as files, see `super::report_files`.)
///
/// The two admitted operations are admitted for different reasons, which is
/// worth keeping in view when a third is proposed. A create is an action the
/// peer takes on the host, so it is authorized and serialized like any other
/// lifecycle operation. An agent request is not: this supervisor does not
/// answer it at all, it carries it to the helm and brings the answer back
/// (see [`super::agent_relay`]), so what is being authorized here is the
/// right to ASK AS this session, not any authority over what the answer
/// contains.
pub(crate) async fn handle_restricted_control(
    sup: &Arc<Supervisor>,
    msg: ControlMsg,
    tx: &mpsc::Sender<Frame>,
    auth: &farhelm_proto::SessionAuth,
) {
    match msg {
        // A session-authenticated create is no longer answered here. Every
        // `farhelm spawn`, `--inherit-agent` included, is relayed to the helm
        // as an agent `create` (protocol 41), which asks the user before it
        // creates anything (R-PHYNF). Answering this
        // shape locally would be a spawn no one was asked about, so it is
        // refused whatever it carries, before any credential or admission
        // work.
        ControlMsg::CreateSession { req_id, .. } => {
            reply_error(
                tx,
                req_id,
                ErrorKind::Unauthorized,
                "a session can no longer create sessions directly; `farhelm spawn` asks the \
                 helm, which asks the user"
                    .to_string(),
            )
            .await;
        }
        ControlMsg::AgentRequest {
            req_id,
            session_id,
            request,
            // Only the supervisor can vouch for the asking launch.
            ..
        } => {
            // NO claim on `lifecycle_locks` — that registry is keyed by
            // the TARGET of a mutation, and this request may not even name
            // a session on this host (a `Some(id)` target can live
            // anywhere in the fleet, and the two read-only verbs name no
            // session at all). Taking it here would also serialize an
            // unrelated restart or stop behind a peer that may be waiting
            // out the full upcall budget, for no correctness gain.
            //
            // What IS held, for the MUTATING verbs only, is a claim
            // on `agent_request_locks` keyed by THIS connection's OWN
            // asking session id — see that field's docs for the full
            // reasoning. In short: `authenticates_session` below is a
            // snapshot taken once, not a lease held for the round trip,
            // and the trip to the helm and back can run long enough for
            // `DeleteSession` to remove the very row that snapshot vouched
            // for. Holding the claim is what keeps a delete from
            // invalidating this credential out from under a mutation it
            // already authorized. Listings, OpenUrl and Notify take no
            // claim (see `AgentVerb::is_mutating`).
            //
            // Shape validation comes first because it never observes or
            // changes shared state. A malformed mutating request must not
            // wait behind an earlier mutation merely to receive a local
            // refusal. This intentionally gives malformed shape precedence
            // over credential revalidation; only a request that could reach
            // the relay needs the deletion fence below.
            if let Err(message) = validate_agent_verb(&request) {
                send_reply(
                    tx,
                    &ControlMsg::AgentResponse {
                        req_id,
                        outcome: farhelm_proto::AgentOutcome::Err {
                            kind: ErrorKind::InvalidRequest,
                            message,
                        },
                    },
                )
                .await;
                return;
            }
            // Only the helm knows which entry a full ID belongs to. A
            // matching suffix alone could name another host (R-568QD).
            // Refuse exact bare self targets before taking our own fence.
            let self_refusal = match &request {
                AgentVerb::Delete {
                    session_id: Some(target),
                    ..
                } if target == &auth.session_id => Some(
                    "a session cannot delete itself; use stop to end its agent while keeping the session",
                ),
                AgentVerb::Replace {
                    session_id: Some(target),
                    ..
                } if target == &auth.session_id => Some(farhelm_proto::AGENT_REPLACE_SELF_REFUSAL),
                // A trusted host could otherwise let an agent indefinitely re-prompt itself.
                AgentVerb::Prompt {
                    session_id: Some(target),
                    ..
                } if target == &auth.session_id => Some("a session cannot send a prompt to itself"),
                _ => None,
            };
            if let Some(message) = self_refusal {
                send_reply(
                    tx,
                    &ControlMsg::AgentResponse {
                        req_id,
                        outcome: farhelm_proto::AgentOutcome::Err {
                            kind: ErrorKind::InvalidRequest,
                            message: message.to_string(),
                        },
                    },
                )
                .await;
                return;
            }
            // CLAIMED BEFORE THE CREDENTIAL IS CHECKED, not after, and that
            // order is the whole guarantee for every shape-valid mutation.
            // Claiming afterwards leaves a gap the fence cannot see: a
            // `DeleteSession` for this same id can take the key, finish the
            // entire teardown, and drop it again between
            // `authenticates_session` returning `true` and this handler
            // reaching for the key — after which the claim succeeds
            // immediately against a session that no longer exists, and the
            // mutation is relayed on an identity the delete already revoked.
            // `relay_agent_request` re-authorizes nothing, so nothing
            // downstream would catch it. Claiming first makes the credential
            // check itself happen under the fence: either the delete got
            // there first and the check fails honestly, or it is parked
            // behind this claim and cannot revoke anything until the mutation
            // it is racing has finished.
            //
            // The claim is keyed by this connection's OWN session id, so a
            // peer holding an invalid or already-revoked credential can
            // only ever fence itself — the cost of taking it before the
            // check rather than after is bounded to the asker's own row.
            //
            // Every refusal below is an `AgentResponse` rather than a bare
            // `Error`: this exchange has two hops and refusals from both,
            // and one reply shape means the asking CLI decodes exactly one
            // thing (see `ControlMsg::AgentRequest`'s docs).
            // Create and Clone also need this fence. A create that
            // completes while this credential is being invalidated leaves a
            // real session running on some host with the asking process
            // told nothing about it. Which verbs count is not decided here
            // — `AgentVerb::is_mutating` is the single exhaustive answer
            // both sides of the relay read, so a verb added to the enum
            // cannot be fenced on one side and not the other.
            // Refusal delivery may wait on the writer, outside the fence.
            //
            // The fence wait is bounded. An earlier mutation still inside its
            // budgets holds the fence for at most `agent_deliver` +
            // `agent_upcall`, so a request that waits that long is queued
            // behind one whose answer budget already expired and whose fence
            // the relay retains for up to `agent_fence_retain` (ten minutes).
            // The asking CLI has no timeout of its own because the supervisor
            // bounds the exchange; an unbounded wait here would let a request
            // its caller long since abandoned run minutes later. Nothing has
            // been relayed at that point, so `Unavailable` is a safe retry.
            let outcome = 'fenced: {
                // A Replace can finish while we wait for the fence. Read
                // the identity first even for Notify, which never waits
                // and needs the launch number it reported from.
                use super::agent_relay::Asker;
                let asker = match Asker::read(sup, &auth.session_id).await {
                    Ok(asker) => asker,
                    Err(refusal) => break 'fenced *refusal,
                };
                let fence = if request.is_mutating() {
                    // Deliberately the ordinary budget, not the approval
                    // wait an earlier request may be sitting in: a second
                    // change from a session whose first one waits for the
                    // user is refused quickly rather than queued behind the
                    // card for minutes.
                    let deadline = tokio::time::Instant::now()
                        + sup.timeouts.agent_deliver
                        + sup.timeouts.agent_upcall;
                    match sup
                        .agent_request_locks
                        .claim_before(&auth.session_id, deadline)
                        .await
                    {
                        Some(fence) => Some(fence),
                        None => {
                            break 'fenced farhelm_proto::AgentOutcome::Err {
                                kind: ErrorKind::Unavailable,
                                message: "an earlier change requested by this session is still \
                                          in progress or waiting for the user's approval in \
                                          Farhelm; this request was not sent, so it is safe to \
                                          retry later"
                                    .to_string(),
                            };
                        }
                    }
                } else {
                    None
                };
                // The claim-before-check window, held open on demand so a test
                // can attempt the delete inside it — see `AgentAuthGate` for
                // why nothing observable distinguishes the two orderings from
                // outside. Production installs no gate.
                if let Some(gate) = sup.seams.faults.agent_auth_gate() {
                    gate().await;
                }
                match sup
                    .store
                    .authenticates_session(&auth.session_id, &auth.token)
                    .await
                {
                    // The fence moves into the relay, which releases it when the
                    // mutation is really over rather than when this call returns
                    // — see `HelmLink::upcall`.
                    Ok(true) if session_id == auth.session_id => {
                        // R-4TE2D. Restart can advance the launch number
                        // without changing whose request this is.
                        if fence.is_some() {
                            let current = match Asker::read(sup, &auth.session_id).await {
                                Ok(current) => current,
                                Err(refusal) => break 'fenced *refusal,
                            };
                            if current.agent_instance != asker.agent_instance {
                                break 'fenced farhelm_proto::AgentOutcome::Err {
                                    kind: ErrorKind::Conflict,
                                    message:
                                        "the asking session's agent changed while this request \
                                              was waiting. The request was not sent."
                                            .into(),
                                };
                            }
                        }
                        match with_inherited_launch(sup, &session_id, request).await {
                            Ok(request) => sup.relay_agent_request(asker, request, fence).await,
                            Err(refusal) => *refusal,
                        }
                    }
                    // A credential for one session is not authority to speak AS
                    // another. The check is here rather than at the far end
                    // because the helm never sees the credential: by the time
                    // the request reaches it, the supervisor has to vouch
                    // for the whole identity.
                    //
                    // The refusal names the distinction it is enforcing,
                    // because the obvious reading of the old wording ("may ask
                    // only as itself") was that a session could not touch any
                    // other session at all — which is not the rule. This field
                    // is the ASKER's identity; the lifecycle verbs carry their
                    // own target and may name any session in the fleet.
                    Ok(true) => farhelm_proto::AgentOutcome::Err {
                        kind: ErrorKind::Unauthorized,
                        message: format!(
                            "a session-authenticated peer may only send requests under its own \
                         identity ({}); to act on a different session, ask as yourself and name \
                         that session as the verb's own target",
                            truncate_for_error(&auth.session_id)
                        ),
                    },
                    Ok(false) => farhelm_proto::AgentOutcome::Err {
                        kind: ErrorKind::Unauthorized,
                        message:
                            "the session credential is invalid or its session no longer exists"
                                .to_string(),
                    },
                    Err(error) => farhelm_proto::AgentOutcome::Err {
                        kind: ErrorKind::Internal,
                        message: format!("could not validate the session credential: {error:#}"),
                    },
                }
            };
            send_reply(tx, &ControlMsg::AgentResponse { req_id, outcome }).await;
        }
        other => {
            reply_error(
                tx,
                other.request_req_id().unwrap_or(0),
                ErrorKind::Unauthorized,
                "a session-authenticated peer may only send requests to the helm".to_string(),
            )
            .await;
        }
    }
}

/// Fill in the launch a `farhelm spawn --inherit-agent` reuses, as the
/// request is relayed to the helm.
///
/// The asking session's stored launch is read from this supervisor's own
/// store, and whatever the asking CLI sent in its place is discarded: the
/// session's own launch is the only one inheritance may name (R-89YGK).
/// A spawn that does not inherit must not carry a
/// launch either, since the helm resolves its launch from templates and
/// flags; one that does is refused rather than silently stripped, because
/// only a modified CLI sends it. A legacy session has no launch a new session
/// may start from, so inheriting one is refused with the remedy R-EY4Z6
/// names, before anything is relayed.
///
/// Called with the asking session's request fence held, after the credential
/// check, so the launch read is the authenticated session's own and the
/// session cannot be deleted under it.
async fn with_inherited_launch(
    sup: &Arc<Supervisor>,
    session_id: &str,
    mut request: AgentVerb,
) -> Result<AgentVerb, Box<farhelm_proto::AgentOutcome>> {
    let AgentVerb::Create {
        spawn: Some(placement),
        ..
    } = &mut request
    else {
        return Ok(request);
    };
    let invalid = |message: &str| farhelm_proto::AgentOutcome::Err {
        kind: ErrorKind::InvalidRequest,
        message: message.to_string(),
    };
    if !placement.inherit_agent {
        if placement.inherited_launch.is_some() {
            return Err(Box::new(invalid(
                "a spawn that does not inherit its launch cannot name one; its launch comes from \
                 templates and flags",
            )));
        }
        return Ok(request);
    }
    let stored = match sup.store.session(session_id).await {
        Ok(Some(row)) => row.launch,
        Ok(None) => {
            return Err(Box::new(farhelm_proto::AgentOutcome::Err {
                kind: ErrorKind::Unauthorized,
                message: "the asking session no longer exists".to_string(),
            }));
        }
        Err(error) => {
            return Err(Box::new(farhelm_proto::AgentOutcome::Err {
                kind: ErrorKind::Internal,
                message: format!("could not read the asking session's launch: {error:#}"),
            }));
        }
    };
    if let SessionLaunch::Legacy { .. } = stored {
        return Err(Box::new(invalid(
            "this session was created before launch kinds, so its launch cannot be inherited; \
             create the new session with its own launch (`farhelm agent create --command`) \
             instead",
        )));
    }
    placement.inherited_launch = Some(Box::new(stored));
    Ok(request)
}

/// Bound and sanitize an `AgentRequest`'s TARGET before it is logged or
/// relayed anywhere.
///
/// This is the first hop under this connection's own control, and the only
/// one able to enforce a bound cheaply: an explicit `session_id` target, a
/// `Rename` `title`, a link, and a creating verb's host name, directory,
/// selector and title otherwise ride two more shared, byte-unbounded queues
/// — this connection's writer queue, then the helm's own — before
/// `route_session` at the far end ever gets a chance to reject an oversized
/// or unknown one. Rejecting here, before either queue ever sees the
/// bytes, is also what keeps a control character or an empty string out of
/// `resolve_target`'s `info!` audit line on the helm side: that function
/// logs `target` verbatim on the assumption that whatever reaches it has
/// already been validated, which before this function existed was not
/// true.
///
/// The bounds mirror ones enforced elsewhere for the SAME kind of value —
/// [`MAX_SESSION_ID_BYTES`] is the connection hello's own cap on a session
/// id, [`CREATE_FIELD_CAP`] is `RenameSession::title`'s existing 64 KiB
/// field cap, and [`INTENT_KEY_CAP`] is what `handle_create_session`
/// already holds an idempotency key to — rather than inventing new numbers:
/// a value that would be refused when read straight off the wire elsewhere
/// should be refused here too, before it ever leaves this process a second
/// time. Control characters are refused for the same reason and by the same
/// rule ([`char::is_control`], Unicode's `Cc` category) in the three fields
/// something on THIS side of the wire goes on to echo — the target, a
/// `Rename` title, and a creating verb's host name — which for the title is
/// exactly what the TARGET supervisor's own `ensure_title_printable` will
/// apply at the far end.
///
/// The CREATING verbs are bounded as a GROUP, the way
/// `handle_create_session` bounds a create's fields: a clone's cwd and
/// title, and a create's or replace's flags (title, command and the rest, as the
/// JSON they travel as), are summed against one cap rather than each given
/// its own, because
/// what the cap protects against is the total a single request can push
/// through the two queues downstream, and three individually-legal fields
/// can add up to three times the intended ceiling. The intent key is
/// separate for the same reason it is separate over there — it bounds a
/// durable table keyed by whatever the caller sent, not a reply.
///
/// A host NAME, and the template names, are bounded on their own
/// allowances (see [`validate_create_fields`]). Both are caller-supplied
/// text the helm quotes back in a not-found refusal, so they are exactly
/// the kind of field this function exists to stop early.
///
/// WHAT IT IS NOT: this is a doorway bound, not the target's admission
/// check restated. It knows nothing about whether the named session exists,
/// which host owns it, whether the named host is registered, or whether the
/// owning host will accept the mutation or the create — `route_session`,
/// the helm's own host lookup and the owning supervisor decide all of that,
/// and a request that passes here can still be refused at any of them. The
/// parity claimed above is limited to the field-shape rules a byte-unbounded
/// queue makes it worth enforcing early.
///
/// The verbs that only list something carry no such field and pass.
fn validate_agent_verb(verb: &AgentVerb) -> Result<(), String> {
    /// Bound one session-id field. `flag` and `remedy` name the CLI option
    /// the caller actually has and what to put there. Some verbs allow
    /// the asking session and others don't.
    fn validate_target(target: &Option<String>, flag: &str, remedy: &str) -> Result<(), String> {
        let Some(target) = target else {
            return Err(format!("{flag} is required; {remedy}"));
        };
        if target.is_empty() {
            return Err(format!("{flag} must not be empty; {remedy}"));
        }
        if target.len() > MAX_SESSION_ID_BYTES {
            return Err(format!(
                "an explicit {flag} target is {} bytes, exceeding the {MAX_SESSION_ID_BYTES}-\
                 byte limit every session id is already held to",
                target.len()
            ));
        }
        if target.chars().any(char::is_control) {
            return Err(format!(
                "an explicit {flag} target must not contain control characters"
            ));
        }
        Ok(())
    }
    const LIFECYCLE_FLAG: &str = "--session";
    const LIFECYCLE_REMEDY: &str = "name the asking session explicitly to act on it";

    /// Charge every launch edit against the same cap, even for a verb
    /// like Replace whose folder never travels in the request (R-MT5QX).
    fn edits_bytes(edits: &farhelm_proto::launcher::TemplateFields) -> usize {
        serde_json::to_string(edits).map_or(usize::MAX, |json| json.len())
    }

    /// Bound the template names a request applies. They are quoted back in
    /// the helm's unknown-template refusal, so they are held to a size and
    /// kept free of control characters here like a host name.
    fn validate_templates(templates: &[String]) -> Result<(), String> {
        if templates.len() > AGENT_TEMPLATES_CAP {
            return Err(format!(
                "{} templates were named, more than the {AGENT_TEMPLATES_CAP} one request may \
                 apply",
                templates.len()
            ));
        }
        for name in templates {
            if name.len() > farhelm_proto::launcher::TEMPLATE_NAME_CAP
                || name.chars().any(char::is_control)
            {
                return Err(
                    "a --template name is too long or contains control characters; \
                     farhelm agent templates lists the names"
                        .to_string(),
                );
            }
        }
        Ok(())
    }
    match verb {
        // Only the size of a link is this hop's business (R-QYJS7). A request that arrived just under
        // the frame limit can pass it once relayed, and a frame that can't be written ends the
        // connection to the helm for every session on this host. What a link may be (R-VNDSJ) and
        // whether it opens stay the helm's to decide (R-716X2): an untrusted host cannot grant a link.
        AgentVerb::OpenUrl { url } => {
            if url.len() > farhelm_proto::MAX_URL_BYTES {
                return Err(farhelm_proto::URL_TOO_LONG.to_string());
            }
            Ok(())
        }
        // The helm cleans the reason and caps it in characters. This hop only
        // bounds its bytes, so a runaway reason cannot ride the relay's queues:
        // four bytes for each character the helm would keep is the most UTF-8 needs.
        // It counts bytes before cleaning, so a reason padded past it with whitespace
        // or characters the helm would strip is refused here even though it would
        // clean down to the helm's limit.
        // The refusal names the helm's character limit, not this byte bound: the
        // character limit is the one an agent shortening its reason has to meet,
        // and naming two different sizes for "a notification" sent agents
        // contradictory instructions.
        AgentVerb::Notify { reason } => {
            let cap_chars = farhelm_proto::AGENT_NOTIFY_REASON_CAP;
            if reason.len() > cap_chars * 4 {
                return Err(format!(
                    "the reason is {} bytes, too long for a notification, which may carry {cap_chars} \
                     characters; keep it to one short sentence",
                    reason.len()
                ));
            }
            Ok(())
        }
        AgentVerb::Hosts {}
        | AgentVerb::Sessions {}
        | AgentVerb::Agents {}
        | AgentVerb::Templates {} => Ok(()),
        AgentVerb::Prompt { session_id, prompt } => {
            validate_target(session_id, "--session", "name another session's exact id")?;
            farhelm_proto::launcher::check_agent_prompt(prompt)
        }
        AgentVerb::Rename {
            session_id,
            expected_title,
            title,
        } => {
            validate_target(session_id, LIFECYCLE_FLAG, LIFECYCLE_REMEDY)?;
            if title.len() > CREATE_FIELD_CAP {
                return Err(format!(
                    "title is {} bytes, exceeding the {CREATE_FIELD_CAP}-byte limit",
                    title.len()
                ));
            }
            // The same refusal the TARGET's `ensure_title_printable` would
            // produce, applied at this hop for the same reason the id's is:
            // a newline-laced title otherwise rides two byte-unbounded
            // queues and lands in the helm's `resolve_target` audit line
            // before anything rejects it. The empty title stays legal here,
            // exactly as it is at the far end.
            if title.chars().any(char::is_control) {
                return Err("title must not contain control characters".to_string());
            }
            let Some(expected_title) = expected_title else {
                return Err(
                    "--expected-title is required; an explicitly empty title is legal".to_string(),
                );
            };
            if expected_title.len() > CREATE_FIELD_CAP {
                return Err(format!(
                    "expected title is {} bytes, exceeding the {CREATE_FIELD_CAP}-byte limit",
                    expected_title.len()
                ));
            }
            if expected_title.chars().any(char::is_control) {
                return Err("expected title must not contain control characters".to_string());
            }
            Ok(())
        }
        AgentVerb::Stop { session_id }
        | AgentVerb::Restart { session_id, .. }
        | AgentVerb::Delete { session_id, .. } => {
            validate_target(session_id, LIFECYCLE_FLAG, LIFECYCLE_REMEDY)
        }
        AgentVerb::Replace {
            session_id,
            templates,
            edits,
            ..
        } => {
            validate_target(
                session_id,
                LIFECYCLE_FLAG,
                "use farhelm agent sessions to find another session",
            )?;
            // A saved template may repeat the source's location. Only the
            // helm can check that. The flags themselves never set a place.
            if edits.host.is_some()
                || edits.destination.is_some()
                || edits.recipe.is_some()
                || edits.target.is_some()
                || edits.container.is_some()
            {
                return Err("farhelm agent replace keeps the session's host and folder \
                            and takes no destination flags"
                    .into());
            }
            validate_templates(templates)?;
            validate_create_fields(None, "", edits_bytes(edits), None, None)
        }
        AgentVerb::Create {
            host,
            templates,
            edits,
            conversation,
            intent_key,
            confirm_yolo: _,
            spawn,
        } => {
            // Whether the create says enough to launch is the helm's to
            // decide, since a template may supply any of it; this doorway
            // only bounds what travels upward.
            if spawn.is_some() && host.is_some() {
                return Err(
                    "farhelm spawn always creates on its own host and takes no --host".to_string(),
                );
            }
            validate_templates(templates)?;
            if let Some(value) = conversation {
                // A misspelled built-in looks like a custom agent here.
                // Let the helm resolve that ID before rejecting a possible
                // session path on length alone (R-Z7720). A malformed
                // selector still gets the field name the caller supplied.
                if let Some(harness) = edits.agent {
                    if !harness.uses_custom_catalog()
                        || farhelm_proto::conversation::validate_selector_for_any_agent(value)
                            .is_err()
                    {
                        farhelm_proto::conversation::validate_launch_conversation(harness, value)?;
                    }
                } else {
                    farhelm_proto::conversation::validate_selector_for_any_agent(value)?;
                }
            }
            validate_create_fields(
                host.as_deref(),
                "",
                edits_bytes(edits),
                None,
                intent_key.as_deref(),
            )
        }
        AgentVerb::CreateEnvironment {
            recipe,
            container_host,
            templates,
            edits,
        } => {
            // Whether the recipe exists and can run at that place is the
            // helm's to decide; this doorway only bounds what travels upward,
            // the recipe name like a host name.
            if recipe.is_empty()
                || recipe.len() > farhelm_proto::launcher::TEMPLATE_NAME_CAP
                || recipe.chars().any(char::is_control)
            {
                return Err(
                    "--recipe must be a nonempty recipe name without control characters"
                        .to_string(),
                );
            }
            validate_templates(templates)?;
            validate_create_fields(
                container_host.as_deref(),
                "",
                edits_bytes(edits),
                None,
                None,
            )
        }
        AgentVerb::Clone {
            source_session_id,
            host,
            cwd,
            title,
            intent_key,
            confirm_yolo: _,
        } => {
            validate_target(
                source_session_id,
                "--source-session",
                "name the session to copy",
            )?;
            // Absent and empty are different requests: an absent --cwd makes
            // the helm use the source session's directory, while an explicit
            // empty one would replace it with "" and fail only at the target.
            // The collapse below is only safe once "" has been refused here.
            if cwd.as_deref() == Some("") {
                return Err(
                    "--cwd must not be empty; omit it to use the source session's directory"
                        .to_string(),
                );
            }
            validate_create_fields(
                host.as_deref(),
                cwd.as_deref().unwrap_or_default(),
                0,
                title.as_deref(),
                intent_key.as_deref(),
            )
        }
        // A template write: the name is quoted back in the helm's refusals
        // and is a template name's shape, and the fields are bounded by the
        // same cap the helm stores a template under, counted as the JSON they
        // travel as. Whether the write is acceptable is the helm's.
        AgentVerb::TemplateCreate {
            name,
            fields,
            host,
            shortcuts,
            ..
        }
        | AgentVerb::TemplateEdit {
            name,
            fields,
            host,
            shortcuts,
            ..
        } => {
            validate_template_name(name)?;
            // A key is one digit (R-2AB7P), which is the helm's to check, so a longer one is only text to carry.
            if let Some(farhelm_proto::TemplateKeyEdit::Set(key)) = &shortcuts.key
                && key.len() > 1
            {
                return Err("--key must be one digit, 1–9 or 0".to_string());
            }
            let fields_bytes = serde_json::to_string(fields).map_or(usize::MAX, |json| json.len());
            if fields_bytes > farhelm_proto::launcher::TEMPLATE_FIELDS_CAP {
                return Err(format!(
                    "the template's fields are {fields_bytes} bytes, exceeding the {}-byte limit",
                    farhelm_proto::launcher::TEMPLATE_FIELDS_CAP
                ));
            }
            validate_create_fields(host.as_deref(), "", 0, None, None)
        }
        AgentVerb::TemplateDelete { name } => validate_template_name(name),
        // A host verb's name is quoted back in the helm's unknown-host
        // refusal and logged, as a creating verb's `--host` is, so it gets
        // the same bounds; so does a new alias, which the helm's audit and
        // the card carry. The alias's own rules (trimmed, at most 64
        // characters) are the helm's, applied where it is stored. Host add's
        // Tailscale request is a bool with nothing to bound here; whether the
        // destination suits Tailscale is the helm's check, because the
        // parser for it lives there and this crate does not depend on it.
        AgentVerb::HostAdd {
            destination,
            alias,
            tailscale: _,
        } => {
            farhelm_proto::approvals::validate_host_add_destination(destination)?;
            if let Some(alias) = alias
                && (alias.len() > AGENT_HOST_NAME_CAP || alias.chars().any(char::is_control))
            {
                return Err("--alias is too long or contains control characters".into());
            }
            Ok(())
        }
        AgentVerb::HostEdit { host, alias, .. } => {
            validate_host_name(host)?;
            match alias {
                Some(farhelm_proto::HostAliasEdit::Set(alias)) => {
                    if alias.len() > AGENT_HOST_NAME_CAP || alias.chars().any(char::is_control) {
                        return Err(
                            "--alias is too long or contains control characters".to_string()
                        );
                    }
                    Ok(())
                }
                Some(farhelm_proto::HostAliasEdit::Clear) | None => Ok(()),
            }
        }
        AgentVerb::HostRemove { host } => validate_host_name(host),
    }
}

/// Bound the host a `farhelm agent host` verb names, with the rules
/// [`validate_create_fields`] holds a creating verb's `--host` to, worded for
/// the positional argument these verbs take it as.
fn validate_host_name(host: &str) -> Result<(), String> {
    if host.is_empty() {
        return Err("the host name must not be empty; list hosts and pass one exact name".into());
    }
    if host.len() > AGENT_HOST_NAME_CAP || host.chars().any(char::is_control) {
        return Err("the host name is too long or contains control characters".to_string());
    }
    Ok(())
}

/// Bound a template name an agent verb carries, as a `--template` name is
/// bounded in a create: the helm stores names of at most `TEMPLATE_NAME_CAP`
/// bytes and quotes them back in refusals, so a longer one or one with a
/// control character is refused at this doorway.
fn validate_template_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("a template needs a name".to_string());
    }
    if name.len() > farhelm_proto::launcher::TEMPLATE_NAME_CAP || name.chars().any(char::is_control)
    {
        return Err("the template name is too long or contains control characters".to_string());
    }
    Ok(())
}

/// The shared bound on everything a CREATING verb can push downstream.
///
/// Factored out because `Create` and `Clone` carry overlapping subsets of
/// the same fields and must be held to identical limits: a clone is a
/// create whose launch the helm copies, so a looser cap on one of them
/// would be a way to send through the other's doorway. `Create` passes its
/// flags' encoded size as `launch_bytes` and an empty `cwd`, because its
/// folder and title travel inside the flags.
///
/// THREE bounds, not one, and the split follows what each field is:
///
/// - The CREATE PAYLOAD — cwd, launch, title — is summed against
///   [`CREATE_FIELD_CAP`], because those are exactly the fields
///   `handle_create_session` holds a create to over there and a create that
///   would be refused at the far end should be refused here first. Summed
///   rather than checked one by one for the reason [`validate_agent_verb`]
///   documents.
/// - The HOST NAME, when there is one (a create may leave it to a
///   template), gets [`AGENT_HOST_NAME_CAP`], its own allowance. It is
///   ROUTING metadata: the helm matches it against the registry and never
///   forwards it to any supervisor, so charging it against the create's
///   payload budget would let a long registered host name make an
///   otherwise-legal create fail through the agent surface alone. It still
///   needs a bound of its own — it rides the same two byte-unbounded queues
///   as everything else here, and the helm quotes it back in a not-found
///   refusal.
/// - The INTENT KEY gets [`INTENT_KEY_CAP`], for the reason it is separate
///   over there: it keys a durable table, not a reply.
///
/// Control characters are refused in the host name alone — the one field of
/// these that this process's own downstream (the helm's not-found refusal)
/// echoes back as free text (template names get the same refusal in the
/// `Create` arm). `cwd`, the launch (`launch_bytes`) and `title` are the
/// helm's and the TARGET supervisor's to judge, with rules this one has no
/// business duplicating; what happens to them here is a size bound.
///
/// `cwd` arrives as `""` for a `Clone` that named none, and that is the
/// wire's `None` rather than an empty directory (an explicitly empty clone
/// `--cwd` is refused before this is called, so `""` here always means
/// absent). It contributes nothing to
/// the sum, correctly: the directory such a clone will actually use is the
/// SOURCE's, which was bounded when the source was created and never
/// travels through this doorway at all.
fn validate_create_fields(
    host: Option<&str>,
    cwd: &str,
    launch_bytes: usize,
    title: Option<&str>,
    intent_key: Option<&str>,
) -> Result<(), String> {
    if let Some(host) = host {
        if host.is_empty() {
            return Err("--host must not be empty; list hosts and pass one exact name".to_string());
        }
        if host.chars().any(char::is_control) {
            return Err("an explicit --host must not contain control characters".to_string());
        }
        if host.len() > AGENT_HOST_NAME_CAP {
            return Err(format!(
                "an explicit --host is {} bytes, exceeding the {AGENT_HOST_NAME_CAP}-byte limit",
                host.len()
            ));
        }
    }
    let field_len = cwd.len() + launch_bytes + title.map_or(0, str::len);
    if field_len > CREATE_FIELD_CAP {
        return Err(format!(
            "The session settings total {field_len} bytes, including the folder, title and any \
             encoded launch options (command, resume command and first message), exceeding \
             the {CREATE_FIELD_CAP}-byte limit."
        ));
    }
    match intent_key {
        Some("") => Err("intent key must not be empty".to_string()),
        Some(key) if key.len() > INTENT_KEY_CAP => Err(format!(
            "intent key is {} bytes, exceeding the {INTENT_KEY_CAP}-byte limit",
            key.len()
        )),
        _ => Ok(()),
    }
}

/// The most templates one request may name. Far past any real stack of
/// templates; it bounds the helm's lookups, not a use.
const AGENT_TEMPLATES_CAP: usize = 64;

/// The longest a creating verb's `--host` value may be.
///
/// [`MAX_SESSION_ID_BYTES`]'s number, borrowed rather than newly invented,
/// and for the same shape of reason: both are identifiers a peer supplies
/// to name something the receiver already knows about, and neither is
/// content. A kilobyte is far past any real ssh destination while staying
/// small enough that a fleet-sized refusal listing many of them still fits
/// in one frame.
///
/// The registry itself imposes no length limit on a display name, so this
/// is a bound on what may be ASKED FOR, not a claim about what may be
/// stored. A registered host whose name exceeds it simply cannot be named
/// as a target — which the helm's own refusal explains (see
/// `agent_requests::unnameable_hosts` for the sibling case).
const AGENT_HOST_NAME_CAP: usize = MAX_SESSION_ID_BYTES;

#[cfg(test)]
mod tests {
    use super::super::capture::CaptureState;
    use super::super::connection::CONNECTION_WRITER_QUEUE;
    use super::super::core::tests::{
        StateDir, declared_command, dummy_exe, entry_with, host_seams, host_supervisor,
        refusable_host_program, scopeless_seams,
    };
    use super::super::core::{HANDLER_ADMISSION_PERMITS, LIST_ADMISSION_PERMITS};
    use super::super::core::{RunCells, SessionCells};
    use super::super::core::{SupervisorSeams, SupervisorTimeouts};
    use super::*;
    use crate::agent_kind::IntegrationSnapshot;
    use farhelm_proto::LaunchHarness;
    use farhelm_proto::io::{FrameReader, FrameWriter, parse_control};
    use farhelm_proto::{AgentKind, AgentOutcome, LaunchSelection};
    use farhelm_proto::{Frame, FrameKind};
    use farhelm_proto::{ReportVendor, RestartOffer, SessionStatus};
    use std::sync::atomic::AtomicBool;

    /// Own the stopped lifecycle fixture through both success and unwind.
    /// A suspended sleeper cannot reach its normal lifetime limit. Keeping
    /// the Child unreaped until our wait also prevents its pid from being
    /// recycled before cleanup; Child::wait caches the success-path reap,
    /// so Drop remains safe after that wait too.
    struct LifecycleChild(std::process::Child);

    impl LifecycleChild {
        /// Establish suspension without releasing ownership on an early exit.
        /// A raw waitpid can reap an unexpectedly dead fixture behind Child's
        /// back, leaving Drop able to kill a recycled pid. WNOWAIT keeps both
        /// stop and exit reports waitable until Child performs its own reap.
        fn assert_stopped(&self) {
            // SAFETY: waitid initializes the valid output buffer for our own
            // child; WNOWAIT preserves the child's reserved process identity.
            let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
            let waited = unsafe {
                libc::waitid(
                    libc::P_PID,
                    self.0.id() as libc::id_t,
                    &mut info,
                    libc::WSTOPPED | libc::WEXITED | libc::WNOWAIT,
                )
            };
            assert_eq!(waited, 0, "the fixture must report stopped");
            assert_eq!(
                unsafe { info.si_pid() },
                self.0.id() as libc::pid_t,
                "the observation must belong to the owned fixture"
            );
            assert_eq!(
                info.si_code,
                libc::CLD_STOPPED,
                "fixture premise must be stopped"
            );
        }
    }

    impl Drop for LifecycleChild {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// A failed suspension premise must leave the dead child reserved for
    /// its owner's reap. Otherwise unwind cleanup can signal a reused pid.
    #[test]
    fn a_stopped_fixture_observation_leaves_exited_children_waitable() {
        let mut child = LifecycleChild(crate::procs::sleeper::spawn(&[]));
        child
            .0
            .kill()
            .expect("kill the owned fixture before observation");
        let observed = std::panic::catch_unwind(|| child.assert_stopped());
        assert!(
            observed.is_err(),
            "an exited fixture cannot establish suspension"
        );
        let status = child
            .0
            .wait()
            .expect("the failed premise must leave Child able to reap");
        assert!(!status.success(), "the fixture was deliberately killed");
    }

    /// Read the next message queued for the client, for the upload tests
    /// below.
    async fn next_control(frames: &mut mpsc::Receiver<Frame>) -> ControlMsg {
        let frame = tokio::time::timeout(Duration::from_secs(30), frames.recv())
            .await
            .expect("a message within the wait")
            .expect("the queue is open");
        parse_control(&frame).expect("a control message")
    }

    /// Possession of the exact binding is insufficient on a different
    /// connection. Try the nonowner first so revision consumption cannot
    /// mask an ownership bug. A lost receipt must never look like success.
    #[farhelm_testtrace::test]
    async fn permission_commands_require_the_viewers_connection_and_save() {
        use crate::direct_agent::runtime::tests::{finish_permission_save, permission_runtime};
        use crate::service::direct_stream::DirectInput;
        use farhelm_proto::direct_agent::permissions::{PermissionChange, PermissionTarget};
        for saved in [true, false] {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            let entry = entry_with(None, LastOutcome::Running);
            let session = entry.info.id.clone();
            sup.sessions
                .lock()
                .await
                .insert(session.clone(), Arc::new(entry));
            let handle = permission_runtime();
            let (farhelm_proto::direct_agent::DirectAgentOutput::Snapshot(snapshot), _, seen, _) =
                handle.attach().unwrap()
            else {
                unreachable!()
            };
            let binding = snapshot.meta.permissions.unwrap().binding.unwrap();
            let (input, _refusals) = DirectInput::new(handle.clone(), seen);
            let (owner, mut replies) = mpsc::channel(4);
            let (other, mut refusals) = mpsc::channel(4);
            let key = AttachmentKey::new(&session, TerminalId::Agent);
            sup.attachments.lock().await.insert(
                key,
                ActiveAttach {
                    channel: 1,
                    lease: "owner".into(),
                    notify: owner.clone(),
                    input: AttachInput::Direct(input),
                    forwarder_shutdown: tokio::sync::watch::channel(false).0,
                    pause: tokio::sync::watch::channel(None).0,
                    forwarder: tokio::spawn(async {}),
                },
            );
            let mut tasks = tokio::task::JoinSet::new();
            for (tx, rx) in [(&other, &mut refusals), (&owner, &mut replies)] {
                let owns = tx.same_channel(&owner);
                let mut channels = ConnectionChannels::default();
                let request = [7; 16];
                for msg in [
                    ControlMsg::ReadPermissionOffer {
                        req_id: 1,
                        session_id: session.clone(),
                        binding,
                    },
                    ControlMsg::ChangePermission {
                        req_id: 2,
                        session_id: session.clone(),
                        change: PermissionChange {
                            binding,
                            request,
                            target: PermissionTarget::Choose("full".into()),
                        },
                    },
                ] {
                    let read = matches!(msg, ControlMsg::ReadPermissionOffer { .. });
                    handle_control(
                        &sup,
                        msg,
                        ConnectionCtx {
                            panics: &mpsc::channel(1).0,
                            tx,
                            priority: tx,
                            channels: &mut channels,
                            tasks: &mut tasks,
                        },
                    )
                    .await;
                    if owns && !read {
                        finish_permission_save(&handle, saved).await;
                    }
                    let reply = next_control(rx).await;
                    if !owns {
                        assert!(
                            matches!(reply, ControlMsg::Error {kind: ErrorKind::Conflict, message, ..}
                            if message.contains("no longer connected"))
                        );
                    } else if read {
                        assert!(matches!(reply, ControlMsg::PermissionOffered {offer, ..}
                            if offer.binding == Some(binding)));
                    } else if saved {
                        assert!(
                            matches!(reply, ControlMsg::PermissionRecorded {request: id, ..} if id == request)
                        );
                    } else {
                        assert!(
                            matches!(reply, ControlMsg::Error {kind: ErrorKind::Timeout, message, ..}
                            if message.contains("couldn't confirm"))
                        );
                    }
                }
            }
        }
    }

    /// Why: a file dropped on one of a session's shell tabs while the agent
    /// was being restarted was refused with "no such session", though the
    /// session was right there: a Restart takes it off the supervisor's map
    /// until the new run is up.
    ///
    /// Specified: with a Restart held inside that window, an upload that
    /// begins is accepted and starts nothing yet. Once the Restart finishes,
    /// the same upload starts, and its commit publishes the file.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn an_upload_begun_during_a_restart_waits_for_it_and_commits() {
        use super::super::core::RestartWindowGate;
        use super::super::core::tests::create_resumable_session;

        let (reached_tx, reached_rx) = oneshot::channel::<()>();
        let (release_tx, release_rx) = oneshot::channel::<()>();
        let ends = Arc::new(std::sync::Mutex::new(Some((reached_tx, release_rx))));
        let gate: RestartWindowGate = Arc::new(move || {
            let ends = ends.lock().expect("gate mutex").take();
            Box::pin(async move {
                if let Some((reached, release)) = ends {
                    let _ = reached.send(());
                    let _ = release.await;
                }
            })
        });
        let mut seams = host_seams();
        seams.faults.restart_window_gate = Some(gate);
        let state = StateDir::new();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            seams,
        )
        .await
        .expect("supervisor");
        let id = create_resumable_session(&sup, "/tmp", "sleep 300").await.id;
        let mut restart = tokio::spawn({
            let (sup, id) = (Arc::clone(&sup), id.clone());
            async move { sup.restart_session(&id, true, None, None).await }
        });
        tokio::time::timeout(Duration::from_secs(30), async {
            tokio::select! {
                reached = reached_rx => reached.expect("the window gate reports arrival"),
                done = &mut restart => panic!("the restart ended before its window: {done:?}"),
            }
        })
        .await
        .expect("the restart reaches its window");
        assert!(
            !sup.sessions.lock().await.contains_key(&id),
            "premise: the session is off the map inside the window"
        );
        let claims = sup.lifecycle_locks.claims_for_test(&id);

        let (tx, mut replies) = mpsc::channel::<Frame>(4);
        let (priority, mut started) = mpsc::channel::<Frame>(4);
        let mut channels = ConnectionChannels::default();
        handle_begin_upload(
            &sup,
            &tx,
            &priority,
            &mut channels,
            1,
            id.clone(),
            5,
            "notes.txt".to_string(),
            0,
        )
        .await;
        assert!(
            channels.upload(5).is_some_and(UploadRoute::is_live) && replies.is_empty(),
            "the upload is accepted: {:?}",
            replies.try_recv()
        );
        // Without this, an upload whose task has not run yet would pass for
        // one that waits.
        tokio::time::timeout(
            Duration::from_secs(30),
            sup.lifecycle_locks.claims_reached_for_test(&id, claims + 1),
        )
        .await
        .expect("the upload asks for the claim the restart holds");
        assert!(started.is_empty(), "it waits for the restart");

        release_tx.send(()).expect("release the restart window");
        tokio::time::timeout(Duration::from_secs(30), restart)
            .await
            .expect("the restart finishes once released")
            .expect("the restart task")
            .expect("the restart succeeds");
        let reply = next_control(&mut started).await;
        assert!(
            matches!(reply, ControlMsg::UploadStarted { req_id: 1, .. }),
            "{reply:?}"
        );
        handle_commit_upload(&tx, channels.upload_mut(5), 2, 5).await;
        let reply = next_control(&mut started).await;
        let ControlMsg::UploadCommitted { req_id: 2, path } = reply else {
            panic!("the upload commits: {reply:?}");
        };
        assert!(
            std::path::Path::new(&path).is_file(),
            "the file is published at {path}"
        );
    }

    /// Why: letting an upload wait for a Restart must not turn every
    /// unknown session into a wait. A Delete holds the same lifecycle claim,
    /// and an upload parked on it would leave the client without an answer
    /// and its channel taken.
    ///
    /// Specified: while another operation holds the lifecycle claim of a
    /// session that is neither on the map nor being restarted, as a Delete
    /// does once it has taken the session off, an upload is refused at once
    /// as "no such session", and its channel stays free.
    #[farhelm_testtrace::test]
    async fn an_upload_to_a_session_being_deleted_is_refused_at_once() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let _claim = sup.lifecycle_locks.claim("gone").await;
        let (tx, mut replies) = mpsc::channel::<Frame>(4);
        let (priority, _started) = mpsc::channel::<Frame>(4);
        let mut channels = ConnectionChannels::default();
        handle_begin_upload(
            &sup,
            &tx,
            &priority,
            &mut channels,
            1,
            "gone".to_string(),
            5,
            "notes.txt".to_string(),
            0,
        )
        .await;
        let reply = next_control(&mut replies).await;
        assert!(
            matches!(&reply, ControlMsg::Error { req_id: 1, kind: ErrorKind::NotFound, message, .. }
                if message.contains("no such session")),
            "{reply:?}"
        );
        assert!(channels.can_begin_stream(5), "the channel stays free");
    }

    /// Explain skipped folders even when no usable folder remains.
    /// Check the actual reply so the handler
    /// can't drop that information or send it on a membership check.
    /// Linux allows the raw bytes in this fixture. APFS refuses them.
    #[cfg(target_os = "linux")]
    #[farhelm_testtrace::test]
    async fn directory_browse_reports_only_invalid_folder_names() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt as _;
        use std::os::unix::fs::symlink;

        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let cwd = root.to_str().unwrap();
        let child = |name: &[u8]| root.join(OsStr::from_bytes(name));
        let folder = child(b"old\\xFF\xff");
        let alias = child(b"alias-\xfe");
        let file = child(b"file-\xff");
        std::fs::create_dir(&folder).unwrap();
        symlink(&folder, &alias).unwrap();
        std::fs::write(&file, b"").unwrap();
        let file_link = child(b"file-link-\xff");
        let dangling = child(b"dangling-\xff");
        let control = root.join("valid\nutf8");
        symlink(&file, &file_link).unwrap();
        symlink("missing", &dangling).unwrap();
        std::fs::create_dir(&control).unwrap();
        assert!(folder.is_dir() && alias.is_dir() && file.is_file());
        assert!(file_link.is_file() && dangling.is_symlink() && !dangling.exists());
        assert!(control.is_dir());

        for mixed in [false, true] {
            let mut expected = Vec::new();
            if mixed {
                let usable = root.join("usable");
                std::fs::create_dir(&usable).unwrap();
                assert!(usable.is_dir());
                expected.push(usable.to_str().unwrap().to_owned());
            }
            let reply = directory_browse_reply(
                17,
                DIRECTORY_BROWSE_TIMEOUT,
                sup.inspect_directory(cwd, false),
            )
            .await;
            let ControlMsg::DirectoryListing {
                children,
                invalid_utf8: Some(diagnostic),
                truncated,
                ..
            } = reply
            else {
                panic!("expected a successful listing with examples, got {reply:?}");
            };
            assert_eq!(children, expected);
            assert!(!truncated);
            assert_eq!(diagnostic.count, 2);
            assert_eq!(diagnostic.examples, [r"alias-\xFE", r"old\\xFF\xFF"]);
        }

        let reply = directory_browse_reply(
            18,
            DIRECTORY_BROWSE_TIMEOUT,
            sup.inspect_directory(cwd, true),
        )
        .await;
        assert!(matches!(reply, ControlMsg::DirectoryListing {
            invalid_utf8: None, children, parent: None, truncated: false, ..
        } if children.is_empty()));
    }

    /// Records cancellation of a synthetic browse future. The timeout test
    /// needs this observable because an error reply alone could come from a
    /// timeout implementation that leaves its stalled work alive.
    struct BrowseCancellation(Arc<AtomicBool>);

    impl Drop for BrowseCancellation {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    /// A stalled directory browse must yield an internal error and cancel
    /// its pending filesystem future, so its handler cannot retain an
    /// admission permit after the request lifetime ends.
    ///
    /// This uses Tokio's paused clock instead of making the test wait for
    /// the production thirty-second protection window. The synthetic future
    /// never completes on its own; its drop flag distinguishes cancellation
    /// from an implementation that merely sends an error while leaking the
    /// operation in the background.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn directory_browse_timeout_cancels_the_stalled_operation() {
        let cancelled = Arc::new(AtomicBool::new(false));
        let cancellation = BrowseCancellation(Arc::clone(&cancelled));
        let browse = async move {
            let _cancellation = cancellation;
            std::future::pending::<anyhow::Result<super::super::core::DirectoryBrowse>>().await
        };

        let reply = tokio::spawn(directory_browse_reply(71, Duration::from_secs(1), browse));
        tokio::task::yield_now().await;
        assert!(
            !reply.is_finished(),
            "the pending browse must remain in flight until its configured lifetime expires"
        );

        tokio::time::advance(Duration::from_secs(1)).await;
        let reply = reply
            .await
            .expect("directory browse reply task must not panic");
        let ControlMsg::Error {
            req_id,
            message,
            kind,
            ..
        } = reply
        else {
            panic!("a stalled directory browse must reply with ControlMsg::Error");
        };
        assert_eq!(req_id, 71);
        assert_eq!(kind, ErrorKind::Internal);
        assert!(
            message.contains("directory browse did not finish"),
            "timeout reply must identify the failed operation, got: {message}"
        );
        assert!(
            cancelled.load(Ordering::SeqCst),
            "timeout must drop the pending browse rather than leaving it alive after replying"
        );
    }

    /// Stop refuses an unconfirmed terminal-less launch whoever asks, the
    /// ended-agent display's guarded Stop and an unguarded Stop alike: with
    /// no terminal to probe, Stop cannot tell what is running, and reporting
    /// success would claim a stop while the agent may still be starting. The refusal must come
    /// before classification (no durable row is seeded, so falling through
    /// would surface a recording failure instead), must leave the launch's
    /// outcome untouched, and must name what settles it.
    #[farhelm_testtrace::test]
    async fn stop_refuses_an_unconfirmed_terminal_less_launch_whoever_asks() {
        for (req_id, refuse_if_agent_running, shell) in
            [(73, true, false), (74, false, false), (75, true, true)]
        {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .expect("supervisor");
            let session_id = uuid::Uuid::new_v4().to_string();
            let mut entry = fake_entry(&session_id, 1_700_000_000);
            if shell {
                // A structured Bash launch and a custom command both
                // have generic agent kind. Exercise the stored distinction.
                let launch = SessionLaunch::from_pre_launch_kinds(
                    "bash",
                    AgentKind::Generic,
                    None,
                    Some(LaunchSelection {
                        harness: LaunchHarness::Bash,
                        custom_agent: None,
                        model: None,
                        effort: None,
                        permissions: None,
                        guarded_reviewer: None,
                        permission_flags: None,
                        wrapper_prefix: None,
                        container: None,
                        workspace_trust: None,
                    }),
                );
                assert!(launch.is_shell());
                Arc::get_mut(&mut entry).unwrap().info.launch = launch;
                assert_eq!(entry.program_name(), "shell");
            }
            assert!(
                entry.terminal.is_none(),
                "premise: there is no terminal to probe"
            );
            *entry.run.outcome.lock().unwrap() = LastOutcome::Launching;
            sup.sessions
                .lock()
                .await
                .insert(session_id.clone(), Arc::clone(&entry));
            let (mut tasks, mut rx) = dispatch_for_test(
                &sup,
                ControlMsg::StopSession {
                    expected_agent: farhelm_proto::AgentTarget::Exact(None),
                    failed_run: None,
                    req_id,
                    session_id,
                    refuse_if_tabs_open: false,
                    refuse_if_agent_running,
                    refuse_if_working: false,
                },
            )
            .await;
            while tasks.join_next().await.is_some() {}
            let frame = rx.recv().await.expect("refusal");
            let ControlMsg::Error { kind, message, .. } =
                parse_control(&frame).expect("decode refusal")
            else {
                panic!(
                    "an unconfirmed launch must not be classified or stopped \
                     (refuse_if_agent_running={refuse_if_agent_running})"
                );
            };
            assert_eq!(kind, ErrorKind::Conflict);
            assert_eq!(message, UNCONFIRMED_LAUNCH_STOP_REFUSAL);
            assert!(!message.to_lowercase().contains("agent"), "{message}");
            if shell {
                // A failed Stop does not make the launch safe to delete.
                // The second guard must identify the same shell.
                let Err(refusal) = sup
                    .still_alive_for_delete(
                        &entry,
                        farhelm_proto::DeleteGuard::AgentEnded,
                        crate::service::core::DeleteMode::Ordinary,
                    )
                    .await
                else {
                    panic!("an unconfirmed Bash launch needs consent")
                };
                let refusal = refusal.downcast_ref::<RequestError>().unwrap();
                assert_eq!(refusal.kind, ErrorKind::DeleteNeedsUnconditional);
                assert!(
                    refusal.message.contains("its shell may still be running"),
                    "{refusal}"
                );
                assert!(!refusal.message.contains("agent"), "{refusal}");
            }
            assert!(matches!(
                *entry.run.outcome.lock().unwrap(),
                LastOutcome::Launching
            ));
        }
    }

    /// A panicking Stop mutation must settle the real dispatched request with
    /// an internal error. The test-only lifecycle seam supplies a deterministic
    /// panic in the supervisor-owned mutation, before it can reply. Without
    /// the error reply the helm waits until the connection drops: it has no
    /// deadline for a supervisor's answer.
    #[farhelm_testtrace::test]
    async fn panicking_stop_mutation_replies_with_internal_error() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: crate::service::FaultHooks {
                    lifecycle_mutation_panic: Some(Arc::new(|| {
                        panic!("synthetic stop mutation panic")
                    })),
                    ..crate::service::FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("supervisor");
        let (mut tasks, mut rx) = dispatch_for_test(
            &sup,
            ControlMsg::StopSession {
                expected_agent: farhelm_proto::AgentTarget::Exact(None),
                failed_run: None,
                req_id: 71,
                session_id: "panic-stop".to_string(),
                refuse_if_tabs_open: false,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            },
        )
        .await;
        while tasks.join_next().await.is_some() {}

        let frame = rx.recv().await.expect("panicking Stop must send a reply");
        let ControlMsg::Error {
            req_id,
            kind,
            message,
            ..
        } = parse_control(&frame).expect("decode Stop panic reply")
        else {
            panic!("a panicking Stop must reply with ControlMsg::Error");
        };
        assert_eq!(req_id, 71);
        assert_eq!(kind, ErrorKind::Internal);
        assert!(message.contains("session stop task failed"));
        assert!(message.contains("synthetic stop mutation panic"));
    }

    /// A panicking Restart mutation must settle the real dispatched request
    /// with an internal error and warn that its result is unknown. The
    /// test-only lifecycle seam supplies a panic in the supervisor-owned
    /// mutation before the operation can answer normally. Without the error
    /// reply the helm waits until the connection drops, since it has no
    /// deadline for the answer.
    #[farhelm_testtrace::test]
    async fn panicking_restart_mutation_replies_with_unknown_outcome() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: crate::service::FaultHooks {
                    lifecycle_mutation_panic: Some(Arc::new(|| {
                        panic!("synthetic restart mutation panic")
                    })),
                    ..crate::service::FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("supervisor");
        let session_id = "panic-restart".to_string();

        let (mut tasks, mut rx) = dispatch_for_test(
            &sup,
            ControlMsg::RestartSession {
                expected_agent_instance: None,
                bulk: false,
                extra_instructions: None,
                setup_persistent_hooks: Default::default(),
                named_start: None,
                goal_consent: None,
                req_id: 72,
                session_id,
                stop_if_running: false,
                with: None,
                expected_launch: None,
            },
        )
        .await;
        while tasks.join_next().await.is_some() {}

        let frame = rx
            .recv()
            .await
            .expect("panicking Restart must send a reply");
        let ControlMsg::Error {
            req_id,
            kind,
            message,
            ..
        } = parse_control(&frame).expect("decode Restart panic reply")
        else {
            panic!("a panicking Restart must reply with ControlMsg::Error");
        };
        assert_eq!(req_id, 72);
        assert_eq!(kind, ErrorKind::Internal);
        assert!(message.contains("session restart task failed"));
        assert!(message.contains("synthetic restart mutation panic"));
        assert!(message.contains("unknown whether the old agent was stopped or a new one started"));
    }

    /// The command launch [`authenticated_parent`] seeds: a declared Codex
    /// command with its own resume command, so an inherited child has a
    /// whole launch to copy.
    fn parent_launch() -> SessionLaunch {
        declared_command(
            "/fixture/parent-agent --flag {farhelm_args}",
            LaunchHarness::Codex,
            Some("/fixture/parent-agent resume {conversation} {farhelm_args}"),
        )
    }

    /// Seed the durable half of a parent, which is the authority source a
    /// restricted connection must revalidate before every create.
    async fn authenticated_parent(
        sup: &Supervisor,
        cwd: &std::path::Path,
        id: &str,
    ) -> farhelm_proto::SessionAuth {
        authenticated_parent_with(sup, cwd, id, parent_launch()).await
    }

    /// [`authenticated_parent`] with the parent's launch chosen by the test.
    async fn authenticated_parent_with(
        sup: &Supervisor,
        cwd: &std::path::Path,
        id: &str,
        launch: SessionLaunch,
    ) -> farhelm_proto::SessionAuth {
        let claimed = sup
            .store
            .insert_session(
                crate::store::StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.to_string(),
                    title: id.to_string(),
                    created_at: crate::store::now_unix(),
                    last_activity_at: crate::store::now_unix(),
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: cwd.to_string_lossy().into_owned(),
                    launch,
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Launching,
                    canonical_cwd: None,
                    captured_conversation: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("seed authenticated parent");
        let crate::store::Claimed::Ours { session_token, .. } = claimed else {
            panic!("an unkeyed parent insert cannot be taken");
        };
        farhelm_proto::SessionAuth {
            session_id: id.to_string(),
            token: session_token,
        }
    }

    /// The agent launch [`authenticated_structured_parent`] seeds, as a
    /// structured Codex session from before launch kinds converts to one.
    fn structured_parent_launch() -> SessionLaunch {
        SessionLaunch::from_pre_launch_kinds(
            "codex -m gpt-6-astra -c model_reasoning_effort=high --yolo",
            AgentKind::Codex,
            Some(vec![
                "codex".to_string(),
                "resume".to_string(),
                crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
            ]),
            Some(LaunchSelection {
                guarded_reviewer: None,
                custom_agent: None,
                permission_flags: None,
                harness: LaunchHarness::Codex,
                model: Some("gpt-6-astra".to_string()),
                effort: Some(farhelm_proto::LaunchEffort::High.into()),
                permissions: Some(farhelm_proto::LaunchPermission::Yolo),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            }),
        )
    }

    /// Seed an agent-launch parent without involving the helm. Restricted
    /// creates must inherit this already-durable launch while remaining
    /// unable to claim a new one as their own authority.
    async fn authenticated_structured_parent(
        sup: &Supervisor,
        cwd: &std::path::Path,
        id: &str,
    ) -> farhelm_proto::SessionAuth {
        authenticated_parent_with(sup, cwd, id, structured_parent_launch()).await
    }

    /// The create launch's shape rules, at the admission boundary before any
    /// reservation can bind a retry key to a malformed request: a
    /// launch is required, the inheritance choice is refused (it is answered
    /// by the helm now), and a launch must pass its own rules (a legacy
    /// launch never does).
    ///
    /// Why: a session's own `farhelm spawn --inherit-agent` used to be
    /// answered here with no one asked. It now goes through the helm, which
    /// asks the user (R-PHYNF), so a create that still
    /// carries the inheritance choice must not be carried out locally.
    #[test]
    fn create_launch_refuses_inheritance_and_invalid_launches() {
        let valid = SessionLaunch::plain_command("agent");
        for (launch, inherit, expected) in [
            (Some(valid.clone()), true, "cannot inherit"),
            (None, true, "cannot inherit"),
            (None, false, "must carry a launch"),
            (
                Some(SessionLaunch::Legacy {
                    invocation: "agent".to_string(),
                    agent_kind: AgentKind::Generic,
                    resume_template: None,
                }),
                false,
                "before launch kinds",
            ),
            (
                Some(SessionLaunch::plain_command("agent {farhelm_args}")),
                false,
                "needs a declared agent type",
            ),
        ] {
            let error = match create_launch(launch, inherit) {
                Ok(_) => panic!("{expected}: the create must be refused"),
                Err(error) => error,
            };
            assert!(
                error.contains(expected),
                "expected {expected:?} in {error:?}"
            );
        }
        assert_eq!(create_launch(Some(valid.clone()), false), Ok(valid));
    }

    /// An inheriting spawn's create, as the asking CLI sends it: the
    /// placement and no launch of its own (or a forged one, in `forged`).
    fn inheriting_spawn(forged: Option<SessionLaunch>) -> AgentVerb {
        AgentVerb::Create {
            conversation: None,
            host: None,
            templates: Vec::new(),
            edits: farhelm_proto::launcher::TemplateFields::default(),
            intent_key: None,
            confirm_yolo: false,
            spawn: Some(farhelm_proto::SpawnPlacement {
                inherit_agent: true,
                inherited_launch: forged.map(Box::new),
            }),
        }
    }

    /// Spec: relaying `farhelm spawn --inherit-agent` puts the asking
    /// session's own stored launch into the request, replacing whatever the
    /// CLI sent in its place.
    ///
    /// Why: the helm shows this launch on the approval card and judges it by
    /// the YOLO rule, and the only launch inheritance may name is the
    /// session's own (R-89YGK). A CLI-supplied launch
    /// passed through would let a session spawn anything under the label of
    /// inheriting.
    #[farhelm_testtrace::test]
    async fn an_inheriting_spawn_is_relayed_with_the_sessions_own_launch() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let auth = authenticated_structured_parent(&sup, state.path(), "asker").await;
        let forged = SessionLaunch::plain_command("something-else");
        let relayed = with_inherited_launch(&sup, &auth.session_id, inheriting_spawn(Some(forged)))
            .await
            .unwrap_or_else(|refusal| panic!("relayed, got {refusal:?}"));
        let AgentVerb::Create {
            spawn: Some(placement),
            ..
        } = relayed
        else {
            panic!("still a spawn");
        };
        assert_eq!(
            placement.inherited_launch.as_deref(),
            Some(&structured_parent_launch())
        );
    }

    /// Spec: a spawn that does not inherit but carries a launch is refused
    /// before it is relayed, and so is inheriting from a session created
    /// before launch kinds, with the remedy R-EY4Z6 names.
    ///
    /// Why: the first can only come from a modified CLI trying to pass its own
    /// launch off as inherited; the second has no launch a new session may
    /// start from, and refusing it here keeps the user from being asked about
    /// a spawn that cannot happen.
    #[farhelm_testtrace::test]
    async fn a_forged_or_legacy_inheritance_is_refused_before_relaying() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let auth = authenticated_structured_parent(&sup, state.path(), "asker").await;
        let mut forged = inheriting_spawn(Some(SessionLaunch::plain_command("x")));
        if let AgentVerb::Create {
            spawn: Some(placement),
            ..
        } = &mut forged
        {
            placement.inherit_agent = false;
        }
        let refusal = with_inherited_launch(&sup, &auth.session_id, forged)
            .await
            .expect_err("a launch without inheritance is refused");
        assert!(
            matches!(&*refusal, farhelm_proto::AgentOutcome::Err { kind: ErrorKind::InvalidRequest, message } if message.contains("cannot name one")),
            "{refusal:?}"
        );

        let legacy = authenticated_parent_with(
            &sup,
            state.path(),
            "legacy",
            SessionLaunch::Legacy {
                invocation: "agent".to_string(),
                agent_kind: AgentKind::Generic,
                resume_template: None,
            },
        )
        .await;
        let refusal = with_inherited_launch(&sup, &legacy.session_id, inheriting_spawn(None))
            .await
            .expect_err("a legacy launch cannot be inherited");
        assert!(
            matches!(&*refusal, farhelm_proto::AgentOutcome::Err { kind: ErrorKind::InvalidRequest, message } if message.contains("before launch kinds")),
            "{refusal:?}"
        );
    }

    use std::time::Duration;

    /// The pre-storage create refusals, driven through the
    /// real dispatcher against a real supervisor rather than through
    /// `create_mode` alone: what matters is not only that the resolver
    /// returns an error, but that the error reaches the CALLER as a
    /// correlated `InvalidRequest` and that NOTHING was created on the way.
    ///
    /// The table covers every full-authority shape refusal: naming no
    /// selector, naming multiple selectors, and pairing explicit inheritance
    /// with resolved-bundle fields. The override
    /// rows are the subtle ones — a client that "helpfully" forwards a
    /// default `agent_kind` or resume template alongside a selector has
    /// written a request whose meaning nobody can defend, and the refusal
    /// stops an invented precedence rule at launch time.
    ///
    /// Every row carries an INTENT KEY, and the keys are asserted unclaimed
    /// afterwards. That is the half a refusal test usually forgets: a
    /// request refused for its shape must not spend the client's key on the
    /// way out, or the corrected retry — the entire point of an idempotency
    /// key — is answered with a stale `Conflict` forever. Checked with
    /// `reservation(key)`, not with "the table is empty": a claim that was
    /// wrongly settled is still a claim, and only asking for the key by
    /// name can tell the difference.
    #[farhelm_testtrace::test]
    async fn a_pre_storage_create_refusal_leaves_no_session_or_reservation() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor construction does not touch the launch shim");
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        for (req_id, launch, inherit_agent) in [
            // Neither selector.
            (1u64, None, false),
            // Both selectors.
            (2, Some(SessionLaunch::plain_command("agent")), true),
            // A launch that breaks its own rules.
            (
                3,
                Some(SessionLaunch::plain_command("agent {farhelm_args}")),
                false,
            ),
            // A legacy launch, which nothing creates.
            (
                4,
                Some(SessionLaunch::Legacy {
                    invocation: "agent".to_string(),
                    agent_kind: AgentKind::Claude,
                    resume_template: None,
                }),
                false,
            ),
        ] {
            handle_control(
                &sup,
                ControlMsg::CreateSession {
                    agent_replace: None,
                    bulk_replace: None,
                    extra_instructions: None,
                    setup_persistent_hooks: false,
                    synthetic_prompt: false,
                    prompt: None,
                    named_start: None,
                    goal_consent: None,
                    req_id,
                    inherit_agent,
                    // A real, usable directory, so nothing about the
                    // refusal can be attributed to the cwd check further
                    // in — the mode is what is under test.
                    cwd: state.path().to_string_lossy().to_string(),
                    launch,
                    title: None,
                    cols: 80,
                    rows: 24,
                    intent_key: Some(format!("ambiguous-{req_id}")),
                    confirm_yolo: false,
                    github_checkout: None,
                    key_lives_with_session: false,
                    request_fingerprint: None,
                },
                ConnectionCtx {
                    panics: &mpsc::channel(1).0,
                    tx: &tx,
                    priority: &tx,
                    channels: &mut channels,
                    tasks: &mut tasks,
                },
            )
            .await;
            let frame = rx.try_recv().expect("a reply must have been sent");
            let decoded: ControlMsg = serde_json::from_slice(&frame.body).expect("decode");
            let ControlMsg::Error {
                req_id: got, kind, ..
            } = decoded
            else {
                panic!("a pre-storage create refusal must return an error: {decoded:?}");
            };
            assert_eq!(got, req_id);
            assert_eq!(
                kind,
                ErrorKind::InvalidRequest,
                "an ambiguous request is the caller's mistake, not a server fault"
            );
            let key = format!("ambiguous-{req_id}");
            assert!(
                sup.store
                    .reservation(&key)
                    .await
                    .expect("reservation lookup")
                    .is_none(),
                "a pre-storage refusal must leave its intent key unspent so a corrected or \
                 newly-supported retry can use it: {key}"
            );
        }
        assert!(
            sup.sessions.lock().await.is_empty(),
            "a refused request must create nothing"
        );
        assert!(
            sup.store.load_all().await.expect("load").is_empty(),
            "and must not have reached the store either"
        );
    }
    /// Stopping a session whose agent already exited fails when its scope
    /// cannot be confirmed gone.
    ///
    /// Why it matters: a detached descendant can outlive the agent inside its
    /// cgroup scope, and this path is the one a retried Stop takes once a first
    /// attempt killed the agent; reporting success here would hide survivors
    /// the sweep cannot see (R-A2RY0, R-TMNM3). Specified: with a
    /// scope manager whose kills never confirm, Stop on an exited, scoped
    /// session replies with an error, not `SessionStopped`.
    #[farhelm_testtrace::test]
    async fn stop_of_an_exited_agent_refuses_an_unconfirmed_scope() {
        let state = StateDir::new();
        let session_id = "3e4f5a6b-7c8d-4e9f-a0b1-c2d3e4f5a6b7";
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                scopes: Arc::new(crate::scope::ScopeManager::fake_failing_kills(Arc::new(
                    |_| {},
                ))),
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("supervisor");
        let exited = LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        };
        sup.store
            .insert_session(
                crate::store::StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: session_id.to_string(),
                    title: "t".to_string(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: exited.clone(),
                    canonical_cwd: None,
                    captured_conversation: None,
                    generation: 0,
                    launch_scoped: true,
                },
                None,
            )
            .await
            .expect("store fixture");
        let mut entry = Arc::try_unwrap(fake_entry(session_id, 1_700_000_000))
            .unwrap_or_else(|_| panic!("the fixture entry has one owner"));
        entry.scope = Some(crate::scope::unit_name(session_id, 0).expect("a UUID names a scope"));
        *entry.run.outcome.lock().unwrap() = exited;
        sup.sessions
            .lock()
            .await
            .insert(session_id.to_string(), Arc::new(entry));

        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        handle_control(
            &sup,
            ControlMsg::StopSession {
                expected_agent: farhelm_proto::AgentTarget::Exact(None),
                failed_run: None,
                req_id: 52,
                session_id: session_id.to_string(),
                refuse_if_tabs_open: false,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;

        let frame = tokio::time::timeout(Duration::from_secs(30), rx.recv())
            .await
            .expect("stop replies")
            .expect("reply frame");
        let reply: ControlMsg = serde_json::from_slice(&frame.body).expect("decode");
        assert!(
            matches!(reply, ControlMsg::Error { req_id: 52, .. }),
            "an unconfirmed scope must fail the stop: {reply:?}"
        );
    }

    /// Once a stop has quiesced its marked process, cancelling the connection
    /// waiter must not cancel the supervisor-owned sweep. This drives the
    /// same terminal-less, marker-only stop path used for a lost terminal and
    /// observes the child disappear after the connection task is aborted.
    #[farhelm_testtrace::test]
    async fn stop_survives_connection_task_cancellation() {
        let state = StateDir::new();
        // Host-wide marker sweeps must distinguish simultaneous fixture runs.
        let session_id = uuid::Uuid::new_v4().to_string();
        let mut child = LifecycleChild(crate::procs::sleeper::spawn(&[(
            crate::launch::SESSION_ID_ENV_VAR,
            session_id.as_str(),
        )]));
        let pid = child.0.id();
        let result = unsafe { libc::kill(pid as libc::pid_t, libc::SIGSTOP) };
        assert_eq!(result, 0, "SIGSTOP must reach the owned fixture");
        child.assert_stopped();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor construction must not touch the fixture process");
        sup.store
            .insert_session(
                crate::store::StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: session_id.to_string(),
                    title: "t".to_string(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("store fixture");
        sup.sessions.lock().await.insert(
            session_id.to_string(),
            fake_entry(&session_id, 1_700_000_000),
        );

        let (tx, _rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        handle_control(
            &sup,
            ControlMsg::StopSession {
                expected_agent: farhelm_proto::AgentTarget::Exact(None),
                failed_run: None,
                req_id: 51,
                session_id: session_id.to_string(),
                refuse_if_tabs_open: false,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;

        // The lifecycle claim is acquired at the start of the mutation. It
        // proves the supervisor-owned task has begun before the connection-
        // owned waiter is cancelled, while the pre-stopped fixture prevents
        // the initial SIGTERM from ending the test process before the sweep.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            if sup.lifecycle_locks.claimed_for_test(&session_id) {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "supervisor-owned stop task did not begin"
            );
            // sleep-ok: poll for the supervisor-owned mutation to claim the session.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        tasks.abort_all();
        while tasks.join_next().await.is_some() {}

        // The stopped fixture cannot act on its SIGTERM, so the detached
        // sweep waits out the whole SIGTERM grace (five seconds) before the
        // quiesce and SIGKILL end it; this budget must clear that grace plus
        // the kill confirmation with room for a loaded host, or a sweep that
        // survived the cancellation would still read as one that did not.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
        loop {
            let gone = matches!(
                crate::procs::read_process(pid),
                Ok(None) | Ok(Some((_, _, crate::procs::ProcessState::Zombie)))
            );
            if gone {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "cancelling the connection waiter cancelled the stop sweep"
            );
            // sleep-ok: poll for completion of the detached supervisor-owned sweep.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        child.0.wait().expect("the owned fixture must be reaped");
    }

    /// A restart's stop phase is owned by the supervisor like Stop's: once it
    /// has begun, cancelling the connection waiter must not cancel the sweep
    /// of the old run.
    ///
    /// Why it matters: Restart used to run on the connection's task set,
    /// which a client disconnect aborts after its shutdown grace, leaving the
    /// stop intent unfinished, the old tree signalled but not confirmed gone,
    /// and the lifecycle claim released while signals were in flight
    /// (R-S6GA7). Specified: with the
    /// same terminal-less, marker-only fixture the Stop test uses, a
    /// `RestartSession` whose connection tasks are aborted once it has
    /// claimed the session still sweeps the marked process away.
    #[farhelm_testtrace::test]
    async fn restart_survives_connection_task_cancellation() {
        let state = StateDir::new();
        // A fresh marker: the sweep scans the whole process table, so a
        // fixed id shared with another fixture (the Stop test's, or a
        // concurrent run's) would let either sweep kill the other's child.
        let session_id_owned = uuid::Uuid::new_v4().to_string();
        let session_id = session_id_owned.as_str();
        let mut child = LifecycleChild(crate::procs::sleeper::spawn(&[(
            crate::launch::SESSION_ID_ENV_VAR,
            session_id,
        )]));
        let pid = child.0.id();
        let result = unsafe { libc::kill(pid as libc::pid_t, libc::SIGSTOP) };
        assert_eq!(result, 0, "SIGSTOP must reach the owned fixture");
        child.assert_stopped();
        // No systemd scope manager: the fixture is terminal-less and
        // marker-only, and probing the host's real user manager can take up
        // to 15 seconds, which with the stop grace would crowd the deadline
        // below on a host that has one.
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                scopes: Arc::new(crate::scope::ScopeManager::disabled()),
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("supervisor construction must not touch the fixture process");
        sup.store
            .insert_session(
                crate::store::StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: Some("hook".to_string()),
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: session_id.to_string(),
                    title: "t".to_string(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: AgentKind::Goose,
                        resume_template: Some(vec![
                            "agent".to_string(),
                            "--resume".to_string(),
                            crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
                        ]),
                    },
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    // Restart only resumes, so the row can resume: a reported
                    // conversation and a resume command to enter it.
                    canonical_cwd: None,
                    captured_conversation: Some("conv-test".to_string()),
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("store fixture");
        sup.sessions.lock().await.insert(
            session_id.to_string(),
            fake_entry(session_id, 1_700_000_000),
        );

        let (tx, _rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        handle_control(
            &sup,
            ControlMsg::RestartSession {
                expected_agent_instance: None,
                bulk: false,
                extra_instructions: None,
                setup_persistent_hooks: Default::default(),
                named_start: None,
                goal_consent: None,
                req_id: 53,
                session_id: session_id.to_string(),
                stop_if_running: true,
                with: None,
                expected_launch: None,
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;

        // The lifecycle claim is acquired at the start of the mutation. It
        // proves the supervisor-owned task has begun before the connection-
        // owned waiter is cancelled, while the pre-stopped fixture prevents
        // the initial SIGTERM from ending the test process before the sweep.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            if sup.lifecycle_locks.claimed_for_test(session_id) {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "supervisor-owned restart task did not begin"
            );
            // sleep-ok: poll for the supervisor-owned restart to claim the session.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        tasks.abort_all();
        while tasks.join_next().await.is_some() {}

        // The stopped fixture cannot act on its SIGTERM, so the detached
        // sweep waits out the whole SIGTERM grace (five seconds) before the
        // quiesce and SIGKILL end it; this budget must clear that grace plus
        // the kill confirmation with room for a loaded host, or a sweep that
        // survived the cancellation would still read as one that did not.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
        loop {
            let gone = matches!(
                crate::procs::read_process(pid),
                Ok(None) | Ok(Some((_, _, crate::procs::ProcessState::Zombie)))
            );
            if gone {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "cancelling the connection waiter cancelled the restart's sweep"
            );
            // sleep-ok: poll for completion of the detached restart's sweep.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        child.0.wait().expect("the owned fixture must be reaped");
    }
    /// Dispatch one request exactly as a connection would, retaining its
    /// task set and reply queue so race tests can observe the in-flight
    /// interval before joining it.
    async fn dispatch_for_test(
        sup: &Arc<Supervisor>,
        message: ControlMsg,
    ) -> (tokio::task::JoinSet<()>, mpsc::Receiver<Frame>) {
        let (tx, rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        handle_control(
            sup,
            message,
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;
        (tasks, rx)
    }

    /// Bound observations of queued create/recovery work without timing its
    /// success path. A held real admission guard, not this deadline, proves
    /// why the request has not completed.
    const CREATE_REQUEST_WAIT: Duration = Duration::from_secs(20);

    /// Post-admission create replies now arrive from owned work. Keeping this
    /// observation bounded distinguishes a missing reply from a hung test,
    /// while cheap validation tests can still assert their immediate reply.
    async fn recv_create_reply(replies: &mut mpsc::Receiver<Frame>) -> Frame {
        tokio::time::timeout(CREATE_REQUEST_WAIT, replies.recv())
            .await
            .expect("the admitted create must reply")
            .expect("the owned create retains its reply sender")
    }

    /// A real multiplexed reader without terminal fixtures. These tests park
    /// create admission and use a following policy acknowledgment as the
    /// positive oracle that the same reader remains available.
    struct CreatePeer {
        reader: FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        writer: FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
        server: Option<tokio::task::JoinHandle<anyhow::Result<()>>>,
    }

    impl CreatePeer {
        /// Retain the server task so failures cannot leave a detached fixture
        /// connection using the state directory after its test has unwound.
        async fn new(sup: &Arc<Supervisor>) -> Self {
            let (client, server) = tokio::io::duplex(1 << 20);
            let sup = Arc::clone(sup);
            let server = tokio::spawn(async move {
                super::super::connection::handle_connection(sup, server).await
            });
            let (read, write) = tokio::io::split(client);
            let mut peer = Self {
                reader: FrameReader::new(read),
                writer: FrameWriter::new(write),
                server: Some(server),
            };
            let handshake = tokio::time::timeout(
                CREATE_REQUEST_WAIT,
                farhelm_proto::io::handshake(&mut peer.reader, &mut peer.writer, "helm"),
            )
            .await;
            if !matches!(handshake, Ok(Ok(_))) {
                // Construction can fail before the caller owns this peer.
                // Settle its reader here so outer StateDir cleanup cannot
                // race a merely requested cancellation during unwinding.
                let server = peer.server.take().expect("constructor owns its reader");
                server.abort();
                let _ = server.await;
                panic!("create fixture handshake failed: {handshake:?}");
            }
            peer
        }

        /// Establish that this connection is still alive before relying on a
        /// write to it; a buffered duplex write alone would not establish that.
        async fn send(&mut self, message: &ControlMsg) {
            assert!(self.server.as_ref().is_some_and(|task| !task.is_finished()));
            tokio::time::timeout(CREATE_REQUEST_WAIT, self.writer.write_control(message))
                .await
                .expect("write to the live create fixture must finish")
                .expect("write create fixture frame");
        }

        /// Only hints may precede the selected reply: no terminal channels
        /// exist, and the create under observation must still be behind its
        /// held gate. An unexpected create reply therefore fails the premise.
        async fn reply(&mut self, req_id: u64) -> ControlMsg {
            tokio::time::timeout(CREATE_REQUEST_WAIT, async {
                for _ in 0..16 {
                    let frame = self
                        .reader
                        .read_frame()
                        .await
                        .unwrap()
                        .expect("live reply stream");
                    let reply = parse_control(&frame).expect("control reply");
                    if matches!(reply, ControlMsg::SessionsChanged) {
                        continue;
                    }
                    assert_eq!(
                        reply.reply_req_id(),
                        Some(req_id),
                        "unexpected reply: {reply:?}"
                    );
                    return reply;
                }
                panic!("create fixture received too many hints without its reply");
            })
            .await
            .expect("the following frame must pass the held create gate")
        }

        /// Finish this fixture before its owner drops the state directory.
        /// The tests drain their replies first, so no bulk output needs a
        /// separate drain task here. Abort is always followed by a join.
        async fn finish(&mut self) {
            let Some(mut server) = self.server.take() else {
                return;
            };
            if let Err(error) = self.writer.shutdown().await {
                server.abort();
                let _ = server.await;
                panic!("closing create fixture input failed: {error}");
            }
            let joined = tokio::time::timeout(CREATE_REQUEST_WAIT, &mut server).await;
            if joined.is_err() {
                server.abort();
                let _ = server.await;
                panic!("create fixture connection did not finish after its gates were released");
            }
            joined
                .unwrap()
                .expect("create fixture task must not panic")
                .expect("clean EOF");
        }
    }

    impl Drop for CreatePeer {
        fn drop(&mut self) {
            // Normal paths join in finish. On assertion unwind, cancelling
            // the reader at least prevents another fixture frame from acting.
            if let Some(server) = &self.server {
                server.abort();
            }
        }
    }

    /// Supply a valid ordinary keyed create; an oversized title exercises
    /// the combined cap that deliberately runs only after create admission.
    fn queued_create(cwd: &std::path::Path, key: &str, oversized: bool) -> ControlMsg {
        ControlMsg::CreateSession {
            agent_replace: None,
            bulk_replace: None,
            extra_instructions: None,
            setup_persistent_hooks: false,
            synthetic_prompt: false,
            prompt: None,
            named_start: None,
            goal_consent: None,
            req_id: 41,
            cwd: cwd.to_str().expect("fixture cwd is UTF-8").into(),
            launch: Some(SessionLaunch::plain_command("agent")),
            inherit_agent: false,
            title: oversized.then(|| "x".repeat(CREATE_FIELD_CAP + 1)),
            cols: 80,
            rows: 24,
            intent_key: Some(key.into()),
            confirm_yolo: false,
            github_checkout: None,
            key_lives_with_session: false,
            request_fingerprint: None,
        }
    }

    /// With free management admission, real Pending intent and directory
    /// acquisitions must leave the same reader able to acknowledge its next
    /// frame. Releasing the gate then exposes the original post-guard cap
    /// refusal, proving it was neither moved ahead nor bypassed by busy refusal.
    #[farhelm_testtrace::test]
    async fn queued_creates_leave_the_reader_available_before_the_field_cap() {
        for intent_wait in [true, false] {
            let state = StateDir::new();
            let waiting = Arc::new(tokio::sync::Notify::new());
            let key = "queued-create-field-cap";
            let signal = Arc::clone(&waiting);
            let faults = if intent_wait {
                crate::service::FaultHooks {
                    create_intent_waiting: Some(Arc::new(move |observed| {
                        assert_eq!(observed, key);
                        signal.notify_one();
                    })),
                    ..crate::service::FaultHooks::default()
                }
            } else {
                crate::service::FaultHooks {
                    create_directory_waiting: Some(Arc::new(move || signal.notify_one())),
                    ..crate::service::FaultHooks::default()
                }
            };
            let sup = Supervisor::new_with_seams(
                state.path(),
                dummy_exe(),
                SupervisorTimeouts::default(),
                SupervisorSeams {
                    faults,
                    ..SupervisorSeams::default()
                },
            )
            .await
            .unwrap();
            assert_eq!(sup.admission.available_permits(), HANDLER_ADMISSION_PERMITS);
            let intent = if intent_wait {
                Some(sup.intent_locks_for_test().claim(key).await)
            } else {
                None
            };
            let directory = if intent_wait {
                None
            } else {
                Some(sup.working_copy_operations.lock().await)
            };
            let peer = Arc::new(tokio::sync::Mutex::new(CreatePeer::new(&sup).await));
            let request = queued_create(state.path(), key, true);
            // The parent retains the real blockers and the connection while
            // assertions run elsewhere. Failure must not drop the state
            // directory ahead of a create released by unwinding its gate.
            let observed = tokio::spawn({
                let sup = Arc::clone(&sup);
                let peer = Arc::clone(&peer);
                async move {
                    let mut peer = peer.lock().await;
                    peer.send(&request).await;
                    let pending =
                        tokio::time::timeout(CREATE_REQUEST_WAIT, waiting.notified()).await;
                    assert!(sup.intent_locks_for_test().claimed_for_test(key));
                    if !intent_wait {
                        assert!(sup.working_copy_operations.try_lock().is_err());
                    }
                    assert!(
                        pending.is_ok(),
                        "create never reached its held gate; intent={intent_wait}"
                    );
                    assert_eq!(
                        sup.admission.available_permits(),
                        HANDLER_ADMISSION_PERMITS - 1
                    );
                    assert!(sup.store.reservation(key).await.unwrap().is_none());
                    peer.send(&ControlMsg::SetBrowserForwarding {
                        req_id: 42,
                        enabled: false,
                    })
                    .await;
                    assert_eq!(
                        peer.reply(42).await,
                        ControlMsg::BrowserForwardingSet { req_id: 42 }
                    );
                    assert!(sup.intent_locks_for_test().claimed_for_test(key));
                    assert!(sup.store.reservation(key).await.unwrap().is_none());
                }
            })
            .await;
            if observed.is_err() {
                eprintln!(
                    "queued create failed before gate release: intent_case={intent_wait}, intent_held={}, directory_held={}, management_free={}, reader_finished={}",
                    sup.intent_locks_for_test().claimed_for_test(key),
                    sup.working_copy_operations.try_lock().is_err(),
                    sup.admission.available_permits(),
                    peer.lock()
                        .await
                        .server
                        .as_ref()
                        .is_none_or(|task| task.is_finished()),
                );
            }
            drop(intent);
            drop(directory);
            let settled = tokio::time::timeout(
                CREATE_REQUEST_WAIT,
                Arc::clone(&sup.admission).acquire_many_owned(HANDLER_ADMISSION_PERMITS as u32),
            )
            .await;
            let cap_reply = tokio::spawn({
                let peer = Arc::clone(&peer);
                let sup = Arc::clone(&sup);
                async move {
                    assert!(
                        matches!(peer.lock().await.reply(41).await, ControlMsg::Error {
                        kind: ErrorKind::InvalidRequest, message, create_unaccepted: false, ..
                    } if message.contains("65536-byte limit"))
                    );
                    assert!(sup.store.reservation(key).await.unwrap().is_none());
                    assert!(sup.sessions.lock().await.is_empty());
                }
            })
            .await;
            let closed = tokio::spawn({
                let peer = Arc::clone(&peer);
                async move { peer.lock().await.finish().await }
            })
            .await;
            // Cleanup has completed before either assertion task's original
            // panic is resumed. The permit barrier also covers owned work
            // whose tracked waiter was lost during connection cleanup.
            for outcome in [observed, cap_reply, closed] {
                if let Err(error) = outcome {
                    if error.is_panic() {
                        std::panic::resume_unwind(error.into_panic());
                    }
                    panic!("queued create observation was cancelled: {error}");
                }
            }
            assert!(
                settled.is_ok(),
                "queued create did not settle after its held gate was released"
            );
        }
    }

    /// A repaired directory cannot change a refusal during its replay window,
    /// including the helm's marked spawn path. Both retries must retain the
    /// original request and definite-refusal proof; only expiry permits a
    /// newly validated create. Backdating SQLite exercises admission's actual
    /// prune without sleeping or replacing the process clock.
    #[farhelm_testtrace::test]
    async fn ordinary_and_spawn_refusals_replay_until_their_window_expires() {
        let state = StateDir::new();
        let sup = host_supervisor(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        for marked in [false, true] {
            let key = format!("refused-marker-{marked}");
            let cwd = state.path().join(&key);
            assert!(
                !cwd.exists(),
                "premise: validation must refuse this directory"
            );
            assert!(sup.store.reservation(&key).await.unwrap().is_none());
            let mut request = queued_create(&cwd, &key, false);
            let ControlMsg::CreateSession {
                key_lives_with_session,
                ..
            } = &mut request
            else {
                unreachable!("queued_create supplies a create");
            };
            *key_lives_with_session = marked;
            let mut original = None;
            for attempt in 0..3 {
                let (mut tasks, mut replies) = dispatch_for_test(&sup, request.clone()).await;
                let frame = recv_create_reply(&mut replies).await;
                while let Some(joined) = tasks.join_next().await {
                    joined.expect("the refusal waiter must finish");
                }
                let reply: ControlMsg = serde_json::from_slice(&frame.body).unwrap();
                let ControlMsg::Error {
                    kind,
                    message,
                    create_unaccepted,
                    ..
                } = reply
                else {
                    panic!("a retained refusal must not launch: {reply:?}");
                };
                assert_eq!(kind, ErrorKind::InvalidRequest);
                assert!(
                    create_unaccepted,
                    "a session-free matching refusal proves non-acceptance"
                );
                let recorded = sup.store.reservation(&key).await.unwrap().unwrap();
                assert_eq!(recorded.dedup_scope, DedupScope::SessionLifetime);
                assert!(
                    sup.store
                        .session(&recorded.session_id)
                        .await
                        .unwrap()
                        .is_none()
                );
                if attempt == 0 {
                    assert!(message.contains("directory"), "{message}");
                    original = Some((recorded, message));
                    std::fs::create_dir(&cwd).expect("repair the refused directory");
                    assert!(
                        cwd.is_dir(),
                        "premise: later requests could validate afresh"
                    );
                } else {
                    let (expected, expected_message) = original.as_ref().unwrap();
                    assert_eq!(
                        &recorded, expected,
                        "replay must preserve request and outcome"
                    );
                    assert_eq!(&message, expected_message);
                }
            }
            {
                let conn = sup.store.conn.lock();
                let expired_at = crate::store::now_unix() - 24 * 60 * 60 - 1;
                assert_eq!(
                    conn.execute(
                        "UPDATE create_reservations SET created_at = ?2 WHERE intent_key = ?1",
                        rusqlite::params![key, expired_at],
                    )
                    .expect("backdate the refusal beyond its window"),
                    1
                );
                let recorded_at: i64 = conn
                    .query_row(
                        "SELECT created_at FROM create_reservations WHERE intent_key = ?1",
                        [&key],
                        |row| row.get(0),
                    )
                    .unwrap();
                assert_eq!(
                    recorded_at, expired_at,
                    "premise: admission must expire this row"
                );
            }
            let refused_id = original.unwrap().0.session_id;
            let (mut tasks, mut replies) = dispatch_for_test(&sup, request).await;
            let frame = recv_create_reply(&mut replies).await;
            while let Some(joined) = tasks.join_next().await {
                joined.expect("the fresh create waiter must finish");
            }
            let reply: ControlMsg = serde_json::from_slice(&frame.body).unwrap();
            let ControlMsg::SessionCreated { session, .. } = reply else {
                panic!("expiry must validate the now-usable directory: {reply:?}");
            };
            assert_ne!(
                session.id, refused_id,
                "expiry must allocate a fresh identity"
            );
            assert!(sup.store.session(&session.id).await.unwrap().is_some());
        }
    }

    /// Pure shape errors keep their existing precedence over busy admission.
    /// A shaped request refused at the management cap must claim no intent,
    /// create no reservation, and leave no handler behind that could run later.
    #[farhelm_testtrace::test]
    async fn create_shape_refusal_precedes_busy_admission_without_spawning() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let _all_permits = Arc::clone(&sup.admission)
            .acquire_many_owned(HANDLER_ADMISSION_PERMITS as u32)
            .await
            .unwrap();
        let (tx, mut replies) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let (panics, _panic_receiver) = mpsc::channel(1);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        for (key, refusal) in [
            (
                "malformed-busy-create",
                Some("a create must carry a launch"),
            ),
            (
                "orphan-source",
                Some("Agent attribution requires an initial Claude (Farhelm) prompt."),
            ),
            ("shaped-busy-create", None),
        ] {
            let mut request = queued_create(state.path(), key, false);
            if let ControlMsg::CreateSession {
                launch,
                synthetic_prompt,
                ..
            } = &mut request
            {
                if key == "malformed-busy-create" {
                    *launch = None;
                }
                *synthetic_prompt = key == "orphan-source";
            }
            handle_control(
                &sup,
                request,
                ConnectionCtx {
                    tx: &tx,
                    priority: &tx,
                    channels: &mut channels,
                    tasks: &mut tasks,
                    panics: &panics,
                },
            )
            .await;
            let reply = parse_control(&replies.try_recv().expect("refusal is inline")).unwrap();
            let ControlMsg::Error {
                req_id: 41,
                kind,
                message,
                lasting_refusal: false,
                create_unaccepted: false,
            } = reply
            else {
                panic!("unexpected create refusal: {reply:?}");
            };
            if let Some(expected) = refusal {
                assert_eq!(kind, ErrorKind::InvalidRequest);
                assert_eq!(message, expected);
            } else {
                assert_eq!(kind, ErrorKind::Unavailable);
                assert_eq!(message, farhelm_proto::HOST_BUSY_REFUSAL);
            }
            assert!(tasks.is_empty(), "an inline refusal must spawn no waiter");
            assert!(!sup.intent_locks_for_test().claimed_for_test(key));
            assert!(sup.store.reservation(key).await.unwrap().is_none());
            assert!(sup.sessions.lock().await.is_empty());
            assert_eq!(sup.admission.available_permits(), 0);
        }
    }

    /// Once admitted, a keyed create belongs to the supervisor even while it
    /// waits for directory ownership. Aborting and joining every tracked task
    /// before releasing that gate must still yield a fully published, settled
    /// session whose retry returns the same identity rather than a second launch.
    #[farhelm_testtrace::test]
    async fn accepted_create_survives_cancellation_of_its_tracked_waiter() {
        let state = StateDir::new();
        let waiting = Arc::new(tokio::sync::Notify::new());
        let signal = Arc::clone(&waiting);
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: crate::service::FaultHooks {
                    create_directory_waiting: Some(Arc::new(move || signal.notify_one())),
                    ..crate::service::FaultHooks::default()
                },
                ..host_seams()
            },
        )
        .await
        .unwrap();
        let key = "create-after-waiter-cancellation";
        let request = queued_create(state.path(), key, false);
        // Keep state and the supervisor in the parent. Even an assertion
        // unwind releases the held gate and drops only the tracked waiter;
        // the parent then waits for owned work before removing its terminal.
        let observed = tokio::spawn({
            let sup = Arc::clone(&sup);
            async move {
        let directory = sup.working_copy_operations.lock().await;
        let (mut tasks, mut replies) = dispatch_for_test(&sup, request.clone()).await;
        tokio::time::timeout(CREATE_REQUEST_WAIT, waiting.notified()).await.expect("real directory Pending");
        assert!(sup.working_copy_operations.try_lock().is_err());
        assert!(sup.store.reservation(key).await.unwrap().is_none());
        tasks.abort_all();
        while tasks.join_next().await.is_some() {}
        assert_eq!(sup.admission.available_permits(), HANDLER_ADMISSION_PERMITS - 1);
        drop(directory);
        let reply = parse_control(&recv_create_reply(&mut replies).await).unwrap();
        let ControlMsg::SessionCreated { session, .. } = reply else { panic!("owned create failed: {reply:?}") };
        assert!(sup.sessions.lock().await.contains_key(&session.id));
        let reservation = sup.store.reservation(key).await.unwrap().expect("settled key");
        assert_eq!(reservation.session_id, session.id);
        assert!(matches!(reservation.outcome, crate::store::ReservationOutcome::Created));
        let (mut replay_tasks, mut replay_replies) = dispatch_for_test(&sup, request).await;
        let replay = parse_control(&recv_create_reply(&mut replay_replies).await).unwrap();
        assert!(matches!(replay, ControlMsg::SessionCreated { session: replay, .. } if replay.id == session.id));
        while replay_tasks.join_next().await.is_some() {}
            }
        }).await;
        let settled = tokio::time::timeout(
            CREATE_REQUEST_WAIT,
            Arc::clone(&sup.admission).acquire_many_owned(HANDLER_ADMISSION_PERMITS as u32),
        )
        .await;
        assert!(
            settled.is_ok(),
            "owned create did not settle before fixture cleanup"
        );
        let all_permits = settled.unwrap().expect("admission remains open");
        // The settled session's agent runs in a real host; end it as the
        // fixture's cleanup, best effort, before the permits go.
        let _ = crate::hosts::stop_terminal_hosts(state.path()).await;
        drop(all_permits);
        if let Err(error) = observed {
            if error.is_panic() {
                std::panic::resume_unwind(error.into_panic());
            }
            panic!("create ownership observation was cancelled: {error}");
        }
    }

    /// The new task boundary must preserve a genuine create panic as the
    /// original connection unwind, including while the reader has no next
    /// frame to wake it. An Error reply or a panicked tracked waiter would
    /// leave that reader alive and fail this observation.
    #[farhelm_testtrace::test]
    async fn owned_create_panic_wakes_the_idle_reader_with_its_original_payload() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: crate::service::FaultHooks {
                    create_crash: Some(Arc::new(|stage| {
                        if stage == crate::service::CreateStage::BeforeRecord {
                            std::panic::panic_any("owned create panic sentinel");
                        }
                        Ok(())
                    })),
                    ..crate::service::FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .unwrap();
        let mut peer = CreatePeer::new(&sup).await;
        peer.send(&queued_create(state.path(), "create-panic-key", false))
            .await;
        let mut server = peer.server.take().expect("owned reader task");
        let joined = tokio::time::timeout(CREATE_REQUEST_WAIT, &mut server).await;
        if joined.is_err() {
            server.abort();
            let _ = server.await;
            panic!("owned create panic did not wake the idle reader");
        }
        let error = joined
            .unwrap()
            .expect_err("create must unwind its connection");
        assert!(error.is_panic());
        assert_eq!(
            error.into_panic().downcast_ref::<&'static str>(),
            Some(&"owned create panic sentinel")
        );
        assert!(
            sup.store
                .reservation("create-panic-key")
                .await
                .unwrap()
                .is_none()
        );
    }

    /// A wire-accepted refusal must survive cancellation of its reply waiter.
    /// Actual Pending intent acquisition proves acceptance preceded cancellation;
    /// a later same-key lookup is the FIFO barrier proving durable settlement
    /// without sleeping or observing an empty queue as a completion signal.
    #[farhelm_testtrace::test]
    async fn an_accepted_checkout_refusal_survives_its_connection_waiter() {
        let state = StateDir::new();
        let key = uuid::Uuid::new_v4().to_string();
        let identity = "refusal request";
        let waiting = Arc::new(tokio::sync::Notify::new());
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: super::super::core::FaultHooks {
                    create_intent_waiting: Some(Arc::new({
                        let waiting = Arc::clone(&waiting);
                        let key = key.clone();
                        move |observed| {
                            assert_eq!(observed, key);
                            waiting.notify_one();
                        }
                    })),
                    ..super::super::core::FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("supervisor");
        assert!(sup.store.reservation(&key).await.unwrap().is_none());
        assert!(sup.store.load_all().await.unwrap().is_empty());
        assert!(sup.store.working_copy_rows().await.unwrap().is_empty());
        assert!(!state.path().join("checkout-preparation").exists());
        let held = sup.intent_locks_for_test().claim(&key).await;
        // Keep the state and blocker outside this assertion task. Even a failed
        // assertion releases the blocker and settles owned work before teardown.
        let observed =
            tokio::spawn({
                let sup = Arc::clone(&sup);
                let waiting = Arc::clone(&waiting);
                let key = key.clone();
                async move {
                    tokio::time::timeout(BUSY_HOST_WAIT, async {
                    let (mut tasks, replies) = dispatch_for_test(&sup,
                        ControlMsg::ReconcileGithubCheckout {
                            req_id: 91,
                            intent_key: key.clone(),
                            client_identity: identity.into(),
                            cols: 80,
                            rows: 24,
                            refuse_unknown: true,
                            inspect_only: false,
                            expected_fingerprint: None,
                            approve_wrapper_recovery: false,
                        },
                    ).await;
                    waiting.notified().await;
                    assert!(sup.intent_locks_for_test().claimed_for_test(&key));
                    assert_eq!(sup.admission.available_permits(), HANDLER_ADMISSION_PERMITS - 1);
                    assert!(sup.store.reservation(&key).await.unwrap().is_none());
                    tasks.abort_all();
                    while let Some(joined) = tasks.join_next().await {
                        assert!(joined.unwrap_err().is_cancelled());
                    }
                    drop(replies);
                    assert_eq!(sup.admission.available_permits(), HANDLER_ADMISSION_PERMITS - 1,
                        "cancelling only the waiter must not release the owned operation's permit");
                }).await.expect("the accepted refusal must reach and survive waiter cancellation");
                }
            })
            .await;
        drop(held);
        let settled = tokio::time::timeout(
            BUSY_HOST_WAIT,
            sup.reconcile_github_checkout(key.clone(), identity, 80, 24, false),
        )
        .await;
        let all_slots = tokio::time::timeout(
            BUSY_HOST_WAIT,
            sup.admission.acquire_many(HANDLER_ADMISSION_PERMITS as u32),
        )
        .await;
        if let Err(error) = observed {
            drop(all_slots);
            eprintln!(
                "refusal ownership cleanup: intent held={}, management slots free={}",
                sup.intent_locks_for_test().claimed_for_test(&key),
                sup.admission.available_permits()
            );
            if error.is_panic() {
                std::panic::resume_unwind(error.into_panic());
            }
            panic!("the ownership observation was cancelled: {error}");
        }
        let error = settled
            .expect("same-key lookup must follow the owned refusal")
            .expect_err("accepted refusal must spend the key despite the lost reply");
        assert_eq!(error_kind(&error), ErrorKind::CheckoutConflict);
        drop(
            all_slots
                .expect("owned work must return every admission permit")
                .expect("admission remains open"),
        );
        let recorded = sup.store.reservation(&key).await.unwrap().unwrap();
        assert_eq!(recorded.dedup_scope, DedupScope::SessionLifetime);
        assert!(matches!(
            recorded.outcome,
            crate::store::ReservationOutcome::Failed {
                kind: ErrorKind::CheckoutConflict,
                ..
            }
        ));
        for refuse_unknown in [false, true] {
            let replay = sup
                .reconcile_github_checkout(key.clone(), identity, 80, 24, refuse_unknown)
                .await
                .expect_err("the same identity must recover the durable refusal");
            assert_eq!(error_kind(&replay), ErrorKind::CheckoutConflict);
            assert_eq!(
                sup.store.reservation(&key).await.unwrap().unwrap(),
                recorded
            );
        }
        let other = sup
            .reconcile_github_checkout(key.clone(), "another request", 80, 24, false)
            .await
            .expect_err("the refusal remains bound to its original identity");
        assert_eq!(error_kind(&other), ErrorKind::Conflict);
        assert_eq!(
            sup.store.reservation(&key).await.unwrap().unwrap(),
            recorded
        );
        assert!(sup.store.load_all().await.unwrap().is_empty());
        assert!(sup.store.working_copy_rows().await.unwrap().is_empty());
        assert!(!state.path().join("checkout-preparation").exists());
    }

    /// Shape errors keep their existing precedence over a busy host. A valid
    /// request must instead refuse general admission without recording a key;
    /// these refusals cannot establish durable non-acceptance of an older try.
    #[farhelm_testtrace::test]
    async fn reconciliation_shape_refusals_precede_busy_admission() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let held = Arc::clone(&sup.admission)
            .acquire_many_owned(HANDLER_ADMISSION_PERMITS as u32)
            .await
            .expect("admission remains open");
        assert_eq!(sup.admission.available_permits(), 0);
        for (key, inspect_only, refuse_unknown, kind, expected) in [
            (
                "",
                false,
                false,
                ErrorKind::InvalidRequest,
                "fresh reconciliation requires a nonempty key of at most 512 bytes and a nonempty request identity of at most 512 KiB",
            ),
            (
                "invalid-combination",
                true,
                true,
                ErrorKind::InvalidRequest,
                "checkout inspection cannot refuse or approve, and recovery approval needs an inspected fingerprint",
            ),
            (
                "valid-but-busy",
                false,
                false,
                ErrorKind::Unavailable,
                farhelm_proto::HOST_BUSY_REFUSAL,
            ),
        ] {
            let (mut tasks, mut replies) = dispatch_for_test(
                &sup,
                ControlMsg::ReconcileGithubCheckout {
                    req_id: 92,
                    intent_key: key.into(),
                    client_identity: "request".into(),
                    cols: 80,
                    rows: 24,
                    refuse_unknown,
                    inspect_only,
                    expected_fingerprint: None,
                    approve_wrapper_recovery: false,
                },
            )
            .await;
            let frame = tokio::time::timeout(BUSY_HOST_WAIT, replies.recv())
                .await
                .expect("a validation or admission refusal must be immediate")
                .expect("the request must reply");
            assert_eq!(
                parse_control(&frame).unwrap(),
                ControlMsg::Error {
                    req_id: 92,
                    kind,
                    message: expected.into(),
                    lasting_refusal: false,
                    create_unaccepted: false,
                }
            );
            assert!(
                tasks.is_empty(),
                "a refused request must start no owned operation"
            );
            assert!(tasks.join_next().await.is_none());
            assert!(sup.store.reservation(key).await.unwrap().is_none());
            assert_eq!(sup.admission.available_permits(), 0);
        }
        assert!(sup.store.load_all().await.unwrap().is_empty());
        assert!(sup.store.working_copy_rows().await.unwrap().is_empty());
        drop(held);
    }

    /// Intent serialization is allowed to delay reconciliation, but the same
    /// real connection must still apply a following cheap control frame.
    #[farhelm_testtrace::test]
    async fn reconciliation_intent_wait_keeps_the_reader_moving() {
        reconciliation_wait_keeps_the_reader_moving(true).await;
    }

    /// Directory admission may be held by a long Delete. An admitted lookup
    /// must wait in its owned task while the reader continues serving frames.
    #[farhelm_testtrace::test]
    async fn reconciliation_directory_wait_keeps_the_reader_moving() {
        reconciliation_wait_keeps_the_reader_moving(false).await;
    }

    /// Observe the actual Pending acquisition with admission free, avoiding
    /// the busy-refusal shortcut exercised by the all-held conformance pass.
    /// Retain state, peer and blockers outside assertion tasks so either
    /// outcome releases the operation and settles its connection before unwind.
    async fn reconciliation_wait_keeps_the_reader_moving(wait_on_intent: bool) {
        let state = StateDir::new();
        let key = uuid::Uuid::new_v4().to_string();
        let waiting = Arc::new(tokio::sync::Notify::new());
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: super::super::core::FaultHooks {
                    create_intent_waiting: Some(Arc::new({
                        let waiting = Arc::clone(&waiting);
                        let key = key.clone();
                        move |observed| {
                            assert_eq!(observed, key);
                            waiting.notify_one();
                        }
                    })),
                    create_directory_waiting: Some(Arc::new({
                        let waiting = Arc::clone(&waiting);
                        move || waiting.notify_one()
                    })),
                    ..super::super::core::FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("supervisor");
        assert_eq!(sup.admission.available_permits(), HANDLER_ADMISSION_PERMITS);
        assert!(sup.store.reservation(&key).await.unwrap().is_none());
        assert!(sup.store.load_all().await.unwrap().is_empty());
        assert!(sup.store.working_copy_rows().await.unwrap().is_empty());
        let peer = Arc::new(tokio::sync::Mutex::new(CreatePeer::new(&sup).await));
        let held_intent = if wait_on_intent {
            Some(sup.intent_locks_for_test().claim(&key).await)
        } else {
            None
        };
        let held_directory = if wait_on_intent {
            None
        } else {
            Some(Arc::clone(&sup.working_copy_operations).lock_owned().await)
        };
        let observed = tokio::spawn({
            let peer = Arc::clone(&peer);
            let sup = Arc::clone(&sup);
            let key = key.clone();
            async move {
                let mut peer = peer.lock().await;
                peer.send(&ControlMsg::ReconcileGithubCheckout {
                    req_id: 93,
                    intent_key: key.clone(),
                    client_identity: "lookup request".into(),
                    cols: 80,
                    rows: 24,
                    refuse_unknown: false,
                    inspect_only: false,
                    expected_fingerprint: None,
                    approve_wrapper_recovery: false,
                }).await;
                tokio::time::timeout(CREATE_REQUEST_WAIT, waiting.notified()).await
                    .unwrap_or_else(|_| panic!(
                        "reconciliation did not reach its held {} gate; general slots free={}, intent held={}, directory held={}",
                        if wait_on_intent { "intent" } else { "directory" },
                        sup.admission.available_permits(),
                        sup.intent_locks_for_test().claimed_for_test(&key),
                        sup.working_copy_operations.try_lock().is_err(),
                    ));
                assert_eq!(sup.admission.available_permits(), HANDLER_ADMISSION_PERMITS - 1);
                assert!(sup.store.reservation(&key).await.unwrap().is_none());
                peer.send(&ControlMsg::SetBrowserForwarding { req_id: 94, enabled: false }).await;
                assert_eq!(peer.reply(94).await, ControlMsg::BrowserForwardingSet { req_id: 94 });
                if wait_on_intent {
                    assert!(sup.intent_locks_for_test().claimed_for_test(&key));
                } else {
                    assert!(sup.working_copy_operations.try_lock().is_err());
                }
                assert!(sup.store.reservation(&key).await.unwrap().is_none());
                assert!(sup.store.load_all().await.unwrap().is_empty());
                assert!(sup.store.working_copy_rows().await.unwrap().is_empty());
            }
        }).await;
        drop(held_intent);
        drop(held_directory);
        let settled = tokio::spawn({
            let peer = Arc::clone(&peer);
            let sup = Arc::clone(&sup);
            let key = key.clone();
            async move {
                assert_eq!(
                    peer.lock().await.reply(93).await,
                    ControlMsg::GithubCheckoutReconciled {
                        req_id: 93,
                        session: None,
                        snapshot: None
                    }
                );
                let all_slots = tokio::time::timeout(
                    CREATE_REQUEST_WAIT,
                    sup.admission.acquire_many(HANDLER_ADMISSION_PERMITS as u32),
                )
                .await
                .expect("the completed lookup must release its management permit")
                .expect("admission remains open");
                drop(all_slots);
                assert!(sup.store.reservation(&key).await.unwrap().is_none());
                assert!(sup.store.load_all().await.unwrap().is_empty());
                assert!(sup.store.working_copy_rows().await.unwrap().is_empty());
            }
        })
        .await;
        let closed = tokio::spawn({
            let peer = Arc::clone(&peer);
            async move { peer.lock().await.finish().await }
        })
        .await;
        if let Err(error) = observed {
            eprintln!("reconciliation cleanup: settlement={settled:?}, connection={closed:?}");
            if error.is_panic() {
                std::panic::resume_unwind(error.into_panic());
            }
            panic!("the reader-progress observation was cancelled: {error}");
        }
        settled.expect("the released reconciliation must settle without mutation");
        closed.expect("the owned fixture connection must settle");
    }

    /// Disconnect cleanup owns only the reply waiter, so an accepted prompt
    /// still delivers after that waiter is cancelled. Parking at the target's
    /// lifecycle claim proves cancellation happens before either write; exact
    /// recorder bytes then prove the supervisor-owned task survived it.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn accepted_prompt_survives_connection_task_cancellation() {
        use super::super::core::tests::{prompt_recorder, recorded_prompt_bytes};
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let (entry, path) = prompt_recorder(&sup, &state, AgentKind::Claude, true).await;
        let lifecycle = sup.lifecycle_locks.claim("s1").await;
        let (mut tasks, mut replies) = dispatch_for_test(
            &sup,
            ControlMsg::PromptSession {
                expected_agent_instance: None,
                req_id: 81,
                session_id: "s1".into(),
                prompt: "after disconnect".into(),
            },
        )
        .await;
        tokio::time::timeout(
            Duration::from_secs(5),
            sup.lifecycle_locks.claims_reached_for_test("s1", 2),
        )
        .await
        .expect("accepted prompt must reach the held target lifecycle claim");
        assert!(
            std::fs::read(&path).unwrap().is_empty(),
            "no input before the claim"
        );
        tasks.abort_all();
        while tasks.join_next().await.is_some() {}
        drop(lifecycle);
        let reply = tokio::time::timeout(Duration::from_secs(10), replies.recv())
            .await
            .expect("accepted prompt did not settle")
            .expect("mutation owns its reply sender");
        assert_eq!(
            serde_json::from_slice::<ControlMsg>(&reply.body).unwrap(),
            ControlMsg::SessionPrompted { req_id: 81 }
        );
        recorded_prompt_bytes(&sup, &entry, &path, b"\x1b[200~after disconnect\x1b[201~\r").await;
    }

    /// Target information must return an authoritative single-session snapshot
    /// and a correlated absence error, rather than leaving an approval caller
    /// waiting on a wrong reply kind or synthesizing a nonexistent target.
    #[farhelm_testtrace::test]
    async fn prompt_target_info_replies_with_display_facts_or_correlated_absence() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        sup.sessions.lock().await.insert(
            "s1".into(),
            Arc::new(super::super::core::tests::entry_with(
                None,
                LastOutcome::Running,
            )),
        );
        for (req_id, id) in [(82, "s1"), (83, "missing")] {
            let (mut tasks, mut replies) = dispatch_for_test(
                &sup,
                ControlMsg::PromptTargetInfo {
                    req_id,
                    session_id: id.into(),
                },
            )
            .await;
            let frame = tokio::time::timeout(Duration::from_secs(5), replies.recv())
                .await
                .unwrap()
                .unwrap();
            let reply = serde_json::from_slice::<ControlMsg>(&frame.body).unwrap();
            if id == "s1" {
                assert!(
                    matches!(reply, ControlMsg::PromptTarget { req_id: 82, session, attached: false } if session.id == "s1")
                );
            } else {
                assert!(matches!(
                    reply,
                    ControlMsg::Error {
                        req_id: 83,
                        kind: ErrorKind::NotFound,
                        ..
                    }
                ));
            }
            while tasks.join_next().await.is_some() {}
        }
    }

    /// Spec: an in-flight `AgentRequest` mutation's fence on session `id` —
    /// `Supervisor::agent_request_locks`, claimed by `handle_restricted_control`
    /// for the whole of any `AgentVerb::is_mutating` upcall — makes a
    /// concurrent `DeleteSession` for the SAME id wait, rather than let the
    /// delete invalidate the credential that mutation was authorized under.
    ///
    /// This is the mechanism the `AgentRequest` arm's stale comment used to
    /// contradict ("the two verbs this version carries are read-only
    /// questions"): with mutating verbs on the wire, a session deleted
    /// between its credential's one-time validation and the mutation's
    /// completion would otherwise keep authority it had already lost. The
    /// fence is claimed directly here, the way the `AgentRequest` handler
    /// itself would, rather than by driving a real relay round trip —
    /// exercising the relay's own routing belongs to
    /// `tests/e2e/agent_relay.rs`, and this test's whole point is the LOCAL
    /// ordering guarantee this crate owns end to end.
    ///
    /// No session row exists for `s1` in this fixture, which is deliberate:
    /// the interesting fact is that the delete WAITS while the fence is
    /// held, not what it finds once it looks — so it resolves to `NotFound`
    /// the moment it is finally allowed to run, and a `SessionDeleted`
    /// here would mean the test built a real session by accident and
    /// stopped exercising the fence.
    #[farhelm_testtrace::test]
    async fn restricted_delete_waits_for_an_in_flight_agent_request_fence() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let fence = sup.agent_request_locks.claim("s1").await;

        let (mut delete_tasks, mut delete_rx) = dispatch_for_test(
            &sup,
            ControlMsg::DeleteSession {
                expected_agent_instance: None,
                force_damaged_records: false,
                bulk_replace: false,
                req_id: 1,
                session_id: "s1".to_string(),
                guard: farhelm_proto::DeleteGuard::Unconditional,
                refuse_if_agent_request_in_flight: false,
            },
        )
        .await;
        // The delete's OWN claim of `s1` — the second on that key, after
        // the one held above — which is what makes the empty queue below an
        // ordering fact. Yielding a turn or two instead proves nothing: a
        // task that has not been polled at all leaves exactly the same
        // empty queue as one parked on the fence.
        //
        // Bounded: the observation is unbounded by nature, so against the
        // very regression it exists to catch — a delete that stopped
        // claiming the fence — an unbounded await parks the suite instead
        // of failing it.
        tokio::time::timeout(
            Duration::from_secs(5),
            sup.agent_request_locks.claims_reached_for_test("s1", 2),
        )
        .await
        .expect("the delete never reached the agent-request fence");
        assert!(
            matches!(
                delete_rx.try_recv(),
                Err(tokio::sync::mpsc::error::TryRecvError::Empty)
            ),
            "delete must wait while an agent-request fence is held on the same session"
        );

        drop(fence);
        delete_tasks.join_next().await.unwrap().unwrap();
        let reply: ControlMsg =
            serde_json::from_slice(&delete_rx.try_recv().unwrap().body).unwrap();
        assert!(
            matches!(
                reply,
                ControlMsg::Error {
                    req_id: 1,
                    kind: ErrorKind::NotFound,
                    ..
                }
            ),
            "expected a not-found refusal once the fence cleared, got {reply:?}"
        );
    }

    /// Crossing agent deletes must finish their refusals while both asking
    /// fences remain held. Waiting for either fence would recreate the cycle;
    /// no session rows are needed because refusal must precede teardown.
    #[farhelm_testtrace::test]
    async fn agent_deletes_refuse_crossing_request_fences_without_waiting() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let _first = sup.agent_request_locks.claim("first").await;
        let _second = sup.agent_request_locks.claim("second").await;
        assert!(sup.agent_request_locks.try_claim("first").is_none());
        assert!(sup.agent_request_locks.try_claim("second").is_none());
        for target in ["second", "first"] {
            let (mut tasks, mut rx) = dispatch_for_test(
                &sup,
                ControlMsg::DeleteSession {
                    expected_agent_instance: None,
                    force_damaged_records: false,
                    bulk_replace: false,
                    req_id: 1,
                    session_id: target.into(),
                    guard: farhelm_proto::DeleteGuard::Unconditional,
                    refuse_if_agent_request_in_flight: true,
                },
            )
            .await;
            tokio::time::timeout(Duration::from_secs(5), tasks.join_next())
                .await
                .expect("crossing delete waited on the target's request fence")
                .unwrap()
                .unwrap();
            let reply: ControlMsg = serde_json::from_slice(&rx.try_recv().unwrap().body).unwrap();
            assert!(
                matches!(reply, ControlMsg::Error { kind: ErrorKind::Conflict, ref message, .. } if message.contains("command in flight")),
                "{reply:?}"
            );
        }
    }

    /// A retained agent fence must not consume the whole handler admission
    /// pool. Eight deletes are enough to exhaust that pool in the old order,
    /// so this test holds one fence, parks eight deletes on it, and proves an
    /// unrelated management request still gets a permit and a reply. Opening
    /// a tab is that request because it takes a management slot; the
    /// session list has its own limit and would pass whatever the deletes
    /// held. Releasing the fence then proves the parked deletes were waiting
    /// on the fence rather than lost before dispatch.
    #[farhelm_testtrace::test]
    async fn fenced_deletes_do_not_starve_unrelated_handler_admission() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let fence = sup.agent_request_locks.claim("s1").await;
        let mut deletes = Vec::new();

        for req_id in 1..=8 {
            deletes.push(
                dispatch_for_test(
                    &sup,
                    ControlMsg::DeleteSession {
                        expected_agent_instance: None,
                        force_damaged_records: false,
                        bulk_replace: false,
                        req_id,
                        session_id: "s1".to_string(),
                        guard: farhelm_proto::DeleteGuard::Unconditional,
                        refuse_if_agent_request_in_flight: false,
                    },
                )
                .await,
            );
        }
        tokio::time::timeout(
            Duration::from_secs(5),
            sup.agent_request_locks.claims_reached_for_test("s1", 9),
        )
        .await
        .expect("all deletes must reach the retained agent fence");
        assert_eq!(
            sup.admission.available_permits(),
            8,
            "fenced deletes must not consume handler admission permits"
        );

        let (mut open_tasks, mut open_rx) = dispatch_for_test(
            &sup,
            ControlMsg::OpenTab {
                req_id: 100,
                session_id: "unrelated".to_string(),
            },
        )
        .await;
        let open_reply = tokio::time::timeout(Duration::from_secs(5), open_rx.recv())
            .await
            .expect("unrelated tab open must be admitted while deletes wait")
            .expect("unrelated tab open reply channel closed");
        let open_reply: ControlMsg = serde_json::from_slice(&open_reply.body).unwrap();
        assert!(
            matches!(
                open_reply,
                ControlMsg::Error {
                    req_id: 100,
                    kind: ErrorKind::NotFound,
                    ..
                }
            ),
            "unrelated tab open must be admitted and answered normally, got {open_reply:?}"
        );
        open_tasks.join_next().await.unwrap().unwrap();

        drop(fence);
        for (mut delete_tasks, mut delete_rx) in deletes {
            delete_tasks.join_next().await.unwrap().unwrap();
            let reply: ControlMsg = serde_json::from_slice(
                &delete_rx
                    .recv()
                    .await
                    .expect("parked delete reply channel closed")
                    .body,
            )
            .unwrap();
            assert!(
                matches!(
                    reply,
                    ControlMsg::Error {
                        kind: ErrorKind::NotFound,
                        ..
                    }
                ),
                "parked delete must complete after the fence clears, got {reply:?}"
            );
        }
    }

    /// Model the interval after a Replace claims the durable row and
    /// before it publishes an entry. The session token survives the claim.
    async fn claim_asking_agent(sup: &Supervisor) {
        assert_eq!(
            sup.store
                .conn
                .lock()
                .execute(
                    "UPDATE sessions SET agent_instance = 'second', generation = 7
                     WHERE id = 'asker' AND agent_instance IS NULL",
                    [],
                )
                .unwrap(),
            1
        );
        let row = sup.store.session("asker").await.unwrap().unwrap();
        assert_eq!(row.agent_instance.as_deref(), Some("second"));
        assert_eq!(row.generation, 7);
        assert!(!sup.sessions.lock().await.contains_key("asker"));
    }

    /// The new agent can send its first command before its entry appears.
    /// Both a Notify during Replace and a change after the fence opens
    /// must reach the helm as that agent, even if the peer claims another.
    #[farhelm_testtrace::test]
    async fn the_relay_names_the_stored_agent_before_publication() {
        use farhelm_proto::AgentReply;

        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let auth = authenticated_parent(&sup, state.path(), "asker").await;
        let mut fence = Some(sup.agent_request_locks.claim("asker").await);
        claim_asking_agent(&sup).await;
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let (notify, mut requests) = mpsc::channel(2);
        let (shutdown, _) = watch::channel(false);
        let link = sup.register_helm_link(notify, shutdown).await;
        for (request, reply) in [
            (
                AgentVerb::Notify {
                    reason: "blocked".into(),
                },
                AgentReply::Notified {},
            ),
            (
                AgentVerb::Stop {
                    session_id: Some("target".into()),
                },
                AgentReply::Stopped {},
            ),
        ] {
            let incoming = ControlMsg::AgentRequest {
                req_id: 17,
                session_id: auth.session_id.clone(),
                agent_instance: Some("forged".into()),
                generation: 42,
                request: request.clone(),
            };
            let outcome = AgentOutcome::Ok { reply };
            let helm = async {
                let frame = requests.recv().await.expect("helm link closed");
                let ControlMsg::AgentRequest {
                    req_id,
                    session_id,
                    agent_instance,
                    generation,
                    request: relayed,
                } = parse_control(&frame).unwrap()
                else {
                    panic!("expected a request")
                };
                assert_eq!(session_id, auth.session_id);
                assert_eq!(agent_instance.as_deref(), Some("second"));
                assert_eq!(generation, 7);
                assert_eq!(relayed, request);
                link.complete(req_id, outcome.clone()).await;
            };
            tokio::time::timeout(Duration::from_secs(5), async {
                tokio::join!(handle_restricted_control(&sup, incoming, &tx, &auth), helm);
            })
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "request {request:?} stalled, fence held: {}, reply: {:?}",
                    fence.is_some(),
                    rx.try_recv()
                )
            });
            assert!(matches!(
                parse_control(&rx.try_recv().unwrap()).unwrap(),
                ControlMsg::AgentResponse { req_id: 17, outcome: answer } if answer == outcome
            ));
            drop(fence.take());
        }
        sup.unregister_helm_link(&link).await;
    }

    /// Spec: dispatching a MUTATING `AgentRequest` claims the delete fence
    /// as a side effect — before the relay runs, and before the credential
    /// is even checked — while a read-only verb claims nothing.
    ///
    /// The delete tests prove the DELETE side of the same fence by
    /// claiming the key by hand, which leaves the other half unproven: that
    /// dispatch takes it at all. Nothing in the handler's shape forces it —
    /// the claim is one hoisted `if` away from being lost in a refactor,
    /// and with no helm connected the relay would answer `Unavailable`.
    /// A Replace while the mutation waits must instead give a conflict,
    /// since the same credential now belongs to another agent.
    ///
    /// Both directions are asserted from ONE fixture on purpose. "The
    /// mutation parked" is only meaningful next to "the listing did not" —
    /// a handler that had simply stopped answering would satisfy the first
    /// clause alone, and a fence claimed for every verb would serialize
    /// every listing behind an unrelated delete for no correctness gain.
    ///
    /// The verb is `Rename` rather than `Stop` because the point
    /// is reached before any of the three diverge, and rename is the one
    /// whose name does not invite a reader to wonder what it tore down.
    #[farhelm_testtrace::test]
    async fn a_mutating_agent_request_claims_the_delete_fence_and_a_listing_does_not() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let auth = authenticated_parent(&sup, state.path(), "asker").await;
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let fence = sup.agent_request_locks.claim("asker").await;

        // The control. No helm is connected, so the relay refuses at once —
        // which is exactly what makes the refusal ARRIVING the evidence:
        // had a listing taken the fence, this call could not have returned.
        handle_restricted_control(
            &sup,
            ControlMsg::AgentRequest {
                agent_instance: None,
                generation: 0,
                req_id: 1,
                session_id: "asker".to_string(),
                request: AgentVerb::Hosts {},
            },
            &tx,
            &auth,
        )
        .await;
        let listing = rx.try_recv().expect("a listing must not wait on the fence");
        assert!(matches!(
            serde_json::from_slice::<ControlMsg>(&listing.body).unwrap(),
            ControlMsg::AgentResponse { req_id: 1, .. }
        ));

        let mutation = tokio::spawn({
            let sup = Arc::clone(&sup);
            let tx = tx.clone();
            let auth = auth.clone();
            async move {
                handle_restricted_control(
                    &sup,
                    ControlMsg::AgentRequest {
                        agent_instance: None,
                        generation: 0,
                        req_id: 2,
                        session_id: "asker".to_string(),
                        request: AgentVerb::Rename {
                            session_id: Some("asker".to_string()),
                            expected_title: Some("old title".to_string()),
                            title: "new title".to_string(),
                        },
                    },
                    &tx,
                    &auth,
                )
                .await;
            }
        });
        // The dispatch's own claim of `asker` — the second on that key,
        // after the one held above — which is the observation that makes
        // the empty queue below mean "parked on the fence". A count of
        // scheduler turns cannot: a task that has not been polled leaves
        // the same empty queue as one that is genuinely blocked, so a
        // version that had lost the claim entirely would still pass.
        // Bounded so that a dispatch which stopped claiming fails here
        // rather than parking the suite on an observation that can no
        // longer arrive.
        tokio::time::timeout(
            Duration::from_secs(5),
            sup.agent_request_locks.claims_reached_for_test("asker", 2),
        )
        .await
        .expect("the mutating dispatch never reached the fence, so it never claimed it");
        assert!(
            matches!(
                rx.try_recv(),
                Err(tokio::sync::mpsc::error::TryRecvError::Empty)
            ),
            "a mutating verb must park on the fence rather than relaying under it"
        );

        claim_asking_agent(&sup).await;
        assert!(
            sup.store
                .authenticates_session(&auth.session_id, &auth.token)
                .await
                .unwrap()
        );
        drop(fence);
        mutation.await.expect("the parked dispatch finishes");
        let answered = rx.try_recv().expect("the mutation answers once released");
        assert!(matches!(
            serde_json::from_slice::<ControlMsg>(&answered.body).unwrap(),
            ControlMsg::AgentResponse {
                req_id: 2,
                outcome: farhelm_proto::AgentOutcome::Err {
                    kind: ErrorKind::Conflict,
                    ..
                }
            }
        ));
    }

    /// A mutating agent request gives up on a fence held past the relay's
    /// budgets and answers `Unavailable` instead of waiting indefinitely.
    ///
    /// Why it matters: a mutation whose answer budget expired keeps its
    /// fence for up to `agent_fence_retain` (ten minutes). The asking CLI
    /// has no timeout of its own, so without this bound the next mutation
    /// from the same session would park that long and could still run after
    /// its caller gave up. Spec: after `agent_deliver` + `agent_upcall` the
    /// request is refused as `Unavailable`, having relayed nothing.
    #[farhelm_testtrace::test]
    async fn a_mutating_agent_request_stops_waiting_for_a_retained_fence() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe_and_timeouts(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts {
                agent_deliver: Duration::from_millis(10),
                agent_upcall: Duration::from_millis(20),
                ..SupervisorTimeouts::default()
            },
        )
        .await
        .unwrap();
        let auth = authenticated_parent(&sup, state.path(), "asker").await;
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let _retained = sup.agent_request_locks.claim("asker").await;

        tokio::time::timeout(
            Duration::from_secs(5),
            handle_restricted_control(
                &sup,
                ControlMsg::AgentRequest {
                    agent_instance: None,
                    generation: 0,
                    req_id: 3,
                    session_id: "asker".to_string(),
                    request: AgentVerb::Rename {
                        session_id: Some("asker".to_string()),
                        expected_title: Some("old title".to_string()),
                        title: "new title".to_string(),
                    },
                },
                &tx,
                &auth,
            ),
        )
        .await
        .expect("the fence wait must be bounded by the relay budgets");
        let answered = rx.try_recv().expect("the refused mutation answers");
        assert!(
            matches!(
                serde_json::from_slice::<ControlMsg>(&answered.body).unwrap(),
                ControlMsg::AgentResponse {
                    req_id: 3,
                    outcome: farhelm_proto::AgentOutcome::Err {
                        kind: ErrorKind::Unavailable,
                        ref message,
                    },
                } if message.contains("still in progress")
            ),
            "a request that never got the fence must be refused as Unavailable"
        );
    }

    /// Spec: the delete fence is claimed BEFORE the asker's credential is
    /// checked — a `DeleteSession` for the same id cannot get in while that
    /// check is in flight.
    ///
    /// This is the ordering the `AgentRequest` arm's comment calls "the
    /// whole guarantee", and it is exactly the thing its two sibling tests
    /// cannot see. Both of them observe the fence from OUTSIDE the check:
    /// one pre-claims the key and watches a mutation park, the other
    /// pre-claims it and watches a delete park, and an implementation that
    /// authenticated first and claimed afterwards would satisfy both. What
    /// the order actually buys is the interval covered here: with the check
    /// unfenced, a delete for this same session can take the key, finish the
    /// entire teardown, and drop it again while `authenticates_session` is
    /// still reading — after which the claim succeeds instantly against a
    /// session that no longer exists and the mutation is relayed on a
    /// credential the delete already revoked. Nothing downstream
    /// re-authorizes it.
    ///
    /// The interval is a database read wide in production, which is to say
    /// unobservable by timing; `SupervisorSeams::agent_auth_gate` holds it
    /// open instead. That seam is only meaningful where it sits — below the
    /// claim, above the check — so a refactor that moves the claim must move
    /// the gate with it or this test stops pinning anything.
    #[farhelm_testtrace::test]
    async fn the_delete_fence_is_claimed_before_the_credential_is_checked() {
        let state = StateDir::new();
        let entered = Arc::new(tokio::sync::Notify::new());
        let release = Arc::new(tokio::sync::Notify::new());
        let gate_entered = Arc::clone(&entered);
        let gate_release = Arc::clone(&release);
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            super::super::core::SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: crate::service::FaultHooks {
                    agent_auth_gate: Some(Arc::new(move || {
                        let entered = Arc::clone(&gate_entered);
                        let release = Arc::clone(&gate_release);
                        Box::pin(async move {
                            entered.notify_one();
                            release.notified().await;
                        })
                    })),
                    ..crate::service::FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .unwrap();
        let auth = authenticated_parent(&sup, state.path(), "asker").await;
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);

        let mutation = tokio::spawn({
            let sup = Arc::clone(&sup);
            let tx = tx.clone();
            let auth = auth.clone();
            async move {
                handle_restricted_control(
                    &sup,
                    ControlMsg::AgentRequest {
                        agent_instance: None,
                        generation: 0,
                        req_id: 1,
                        session_id: "asker".to_string(),
                        request: AgentVerb::Stop {
                            session_id: Some("asker".to_string()),
                        },
                    },
                    &tx,
                    &auth,
                )
                .await;
            }
        });
        // Parked inside the window: the claim is behind us, the credential
        // check is not.
        entered.notified().await;

        let (mut delete_tasks, mut delete_rx) = dispatch_for_test(
            &sup,
            ControlMsg::DeleteSession {
                expected_agent_instance: None,
                force_damaged_records: false,
                bulk_replace: false,
                req_id: 2,
                session_id: "asker".to_string(),
                guard: farhelm_proto::DeleteGuard::Unconditional,
                refuse_if_agent_request_in_flight: false,
            },
        )
        .await;
        // The delete's own claim of `asker` — the second on that key, after
        // the mutation's, which is parked in the gate above still holding
        // it. Waiting for the ARRIVAL rather than for a number of scheduler
        // turns is what makes the empty queue below evidence: an unpolled
        // task and a fenced one are indistinguishable by turn count, so the
        // turn-based form passed whether or not the delete ever reached the
        // lock. Bounded, so a claim that moved above the credential check
        // (which is exactly what this test forbids) fails here instead of
        // hanging.
        tokio::time::timeout(
            Duration::from_secs(5),
            sup.agent_request_locks.claims_reached_for_test("asker", 2),
        )
        .await
        .expect("the delete never reached the fence the gated mutation is holding");
        assert!(
            matches!(
                delete_rx.try_recv(),
                Err(tokio::sync::mpsc::error::TryRecvError::Empty)
            ),
            "a delete must not run while the mutation's credential is being checked under the \
             fence"
        );

        release.notify_one();
        mutation.await.expect("the gated dispatch finishes");
        let answered = rx.try_recv().expect("the mutation answers once released");
        assert!(matches!(
            serde_json::from_slice::<ControlMsg>(&answered.body).unwrap(),
            ControlMsg::AgentResponse { req_id: 1, .. }
        ));

        // And the delete runs afterwards, which is what makes the emptiness
        // above a wait rather than a delete that was never going to answer.
        // It resolves to `NotFound` — the asking row is seeded in the store
        // but not in the live session map, exactly as in
        // `restricted_delete_waits_for_an_in_flight_agent_request_fence` —
        // and what matters here is WHEN it answers, not what it found.
        delete_tasks.join_next().await.unwrap().unwrap();
        let deleted: ControlMsg =
            serde_json::from_slice(&delete_rx.try_recv().unwrap().body).unwrap();
        assert!(
            matches!(
                deleted,
                ControlMsg::Error {
                    req_id: 2,
                    kind: ErrorKind::NotFound,
                    ..
                }
            ),
            "the delete must run once the fence clears, got {deleted:?}"
        );
    }

    /// Spec: a verb `validate_agent_verb` refuses is refused BY DISPATCH,
    /// as an `AgentResponse` carrying `InvalidRequest` — not as a bare
    /// `Error`, and not by being forwarded and refused somewhere else.
    ///
    /// The unit test below covers the predicate; this covers the wiring,
    /// which is a separate thing to get wrong in two ways. The validator
    /// could stop being called at all (the relay would then carry the
    /// hostile target onto two byte-unbounded queues, which is the whole
    /// reason it exists), and its refusal could be sent as a
    /// `ControlMsg::Error` instead — a shape the asking CLI decodes on a
    /// different path from every other relay refusal, so half the failures
    /// would render differently from the other half.
    #[farhelm_testtrace::test]
    async fn dispatch_refuses_an_invalid_agent_verb_as_an_agent_response() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let auth = authenticated_parent(&sup, state.path(), "asker").await;
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);

        handle_restricted_control(
            &sup,
            ControlMsg::AgentRequest {
                agent_instance: None,
                generation: 0,
                req_id: 9,
                session_id: "asker".to_string(),
                request: AgentVerb::Rename {
                    session_id: Some("evil\nid".to_string()),
                    expected_title: Some("old".to_string()),
                    title: "fine".to_string(),
                },
            },
            &tx,
            &auth,
        )
        .await;

        let frame = rx.try_recv().expect("dispatch answers immediately");
        let ControlMsg::AgentResponse {
            req_id: 9,
            outcome: farhelm_proto::AgentOutcome::Err { kind, message },
        } = serde_json::from_slice::<ControlMsg>(&frame.body).unwrap()
        else {
            panic!("a validator refusal must travel as an AgentResponse");
        };
        assert_eq!(kind, ErrorKind::InvalidRequest);
        assert!(
            message.contains("control character"),
            "the refusal must name what was wrong: {message}"
        );
    }

    /// A malformed mutating verb must not wait for an earlier mutation's
    /// deletion fence before dispatch can tell its caller to correct it.
    ///
    /// The held guard establishes the only premise this regression needs:
    /// an otherwise-eligible mutating request would be parked. Receiving the
    /// local refusal while that guard remains held distinguishes validation
    /// before the fence from validation after it without depending on
    /// scheduler turns or a connected helm.
    #[farhelm_testtrace::test]
    async fn invalid_mutating_agent_request_bypasses_an_occupied_fence() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let auth = authenticated_parent(&sup, state.path(), "asker").await;
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let fence = sup.agent_request_locks.claim("asker").await;

        let dispatch = tokio::spawn({
            let sup = Arc::clone(&sup);
            let tx = tx.clone();
            let auth = auth.clone();
            async move {
                handle_restricted_control(
                    &sup,
                    ControlMsg::AgentRequest {
                        agent_instance: None,
                        generation: 0,
                        req_id: 10,
                        session_id: "asker".to_string(),
                        request: AgentVerb::Rename {
                            session_id: Some("invalid\nid".to_string()),
                            expected_title: Some("old".to_string()),
                            title: "new".to_string(),
                        },
                    },
                    &tx,
                    &auth,
                )
                .await;
            }
        });

        let frame = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .expect("invalid dispatch must not wait for the occupied fence")
            .expect("invalid dispatch must send its refusal");
        let reply: ControlMsg = serde_json::from_slice(&frame.body).unwrap();
        assert!(
            matches!(
                reply,
                ControlMsg::AgentResponse {
                    req_id: 10,
                    outcome: farhelm_proto::AgentOutcome::Err {
                        kind: ErrorKind::InvalidRequest,
                        ..
                    },
                }
            ),
            "a malformed verb must be refused locally while the fence is occupied: {reply:?}"
        );
        drop(fence);
        dispatch
            .await
            .expect("invalid dispatch finishes after its refusal");
    }

    /// A locally refused mutation releases its deletion fence before its
    /// reply can wait behind a client that has stopped reading.
    ///
    /// Filling the owned writer queue makes the refusal's send wait without
    /// involving a socket. The second claim is the observable that separates
    /// the two mechanisms: it can complete only after the refusal releases
    /// the fence, while the still-full queue keeps the original handler from
    /// completing by accident.
    #[farhelm_testtrace::test]
    async fn refused_mutating_agent_request_releases_its_fence_before_reply_delivery() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let auth = authenticated_parent(&sup, state.path(), "asker").await;
        let (tx, mut rx) = mpsc::channel(1);
        let fence = sup.agent_request_locks.claim("asker").await;
        tx.send(reply_frame(&ControlMsg::Error {
            lasting_refusal: false,
            create_unaccepted: false,
            req_id: 0,
            message: "occupy the only writer slot".to_string(),
            kind: ErrorKind::Internal,
        }))
        .await
        .expect("the test's writer queue starts empty");

        let dispatch = tokio::spawn({
            let sup = Arc::clone(&sup);
            let tx = tx.clone();
            let auth = auth.clone();
            async move {
                handle_restricted_control(
                    &sup,
                    ControlMsg::AgentRequest {
                        agent_instance: None,
                        generation: 0,
                        req_id: 11,
                        session_id: "someone-else".to_string(),
                        request: AgentVerb::Stop {
                            session_id: Some("asker".to_string()),
                        },
                    },
                    &tx,
                    &auth,
                )
                .await;
            }
        });
        drop(fence);
        tokio::time::timeout(
            Duration::from_secs(5),
            sup.agent_request_locks.claims_reached_for_test("asker", 2),
        )
        .await
        .expect("the refused request must claim the asking session's fence");

        let released_fence = tokio::time::timeout(
            Duration::from_secs(5),
            sup.agent_request_locks.claim("asker"),
        )
        .await
        .expect("a refusal must release its fence before its blocked reply is delivered");
        let occupied = rx
            .recv()
            .await
            .expect("the occupied writer slot remains queued");
        assert!(
            matches!(
                serde_json::from_slice::<ControlMsg>(&occupied.body).unwrap(),
                ControlMsg::Error { req_id: 0, .. }
            ),
            "the test must free only its own queued frame"
        );
        drop(released_fence);
        dispatch
            .await
            .expect("the refusal completes once its writer slot is free");
        let reply = rx
            .recv()
            .await
            .expect("the refused request sends one reply");
        assert!(
            matches!(
                serde_json::from_slice::<ControlMsg>(&reply.body).unwrap(),
                ControlMsg::AgentResponse {
                    req_id: 11,
                    outcome: AgentOutcome::Err {
                        kind: ErrorKind::Unauthorized,
                        ..
                    },
                }
            ),
            "the identity refusal must remain an AgentResponse"
        );
    }

    /// Spec: the `agent_request_locks` fence and a session's own
    /// `lifecycle_locks` claim are independent locks even for the identical
    /// id — the property that keeps a lifecycle verb explicitly targeting
    /// the asking session from deadlocking against its own fence.
    ///
    /// See `Supervisor::agent_request_locks`'s docs for the two-thread
    /// argument this pins: if the fence reused `lifecycle_locks` for the
    /// same key, a self-stop's own target-side execution — which claims
    /// `lifecycle_locks` for that same id — would wait forever on a fence
    /// held by the very upcall waiting for it to finish. Wrapped in an
    /// explicit timeout rather than left to hang, so a regression here
    /// fails this test instead of wedging the run.
    #[farhelm_testtrace::test]
    async fn agent_request_fence_does_not_block_the_same_ids_lifecycle_claim() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let _fence = sup.agent_request_locks.claim("s1").await;

        let claimed =
            tokio::time::timeout(Duration::from_secs(2), sup.lifecycle_locks.claim("s1")).await;
        assert!(
            claimed.is_ok(),
            "a lifecycle claim on the same id must not be blocked by an agent-request fence"
        );
    }

    /// Prompt text and target shape are bounded before the relay's queues.
    /// A follow-up must contain non-whitespace text because its submit key
    /// could act on an existing draft. Newline and tab remain literal data
    /// in nonblank messages, and the cap counts bytes rather than characters.
    #[farhelm_testtrace::test]
    fn prompt_relay_validation_requires_text_and_preserves_literal_message_rules() {
        let request = |target: Option<&str>, prompt: &str| AgentVerb::Prompt {
            session_id: target.map(str::to_string),
            prompt: prompt.to_string(),
        };
        for text in [" \tfirst\n\tlast ", &"é".repeat(32 * 1024)] {
            assert!(validate_agent_verb(&request(Some("target"), text)).is_ok());
        }
        for text in ["", " \t\n ", "\u{a0}\u{2003}"] {
            assert!(
                validate_agent_verb(&request(Some("target"), text))
                    .unwrap_err()
                    .contains("must contain non-whitespace text"),
                "{text:?}"
            );
        }
        for target in [
            None,
            Some(""),
            Some("bad\n"),
            Some(&"x".repeat(MAX_SESSION_ID_BYTES + 1)),
        ] {
            assert!(validate_agent_verb(&request(target, "ok")).is_err());
        }
        for text in ["bad\r", "bad\x1b[201~", &"é".repeat(32 * 1024 + 1)] {
            assert!(validate_agent_verb(&request(Some("target"), text)).is_err());
        }
    }

    /// Only an exact bare self target can be refused locally. A full ID
    /// with the same suffix could name another host, so it must reach the
    /// relay (and here fail for lack of a connected helm).
    #[farhelm_testtrace::test]
    async fn replace_relay_refuses_only_the_exact_bare_self_target() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let auth = authenticated_parent(&sup, state.path(), "asker").await;
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        for (target, expected, remedy) in [
            (
                "asker",
                ErrorKind::InvalidRequest,
                farhelm_proto::AGENT_REPLACE_SELF_REFUSAL,
            ),
            (
                "00000000-0000-4000-8000-000000000001:asker",
                ErrorKind::Unavailable,
                farhelm_proto::AGENT_UNAVAILABLE_REMEDY,
            ),
        ] {
            handle_restricted_control(
                &sup,
                ControlMsg::AgentRequest {
                    agent_instance: None,
                    generation: 0,
                    req_id: 1,
                    session_id: "asker".into(),
                    request: AgentVerb::Replace {
                        session_id: Some(target.into()),
                        stop_if_running: true,
                        templates: vec![],
                        edits: Default::default(),
                    },
                },
                &tx,
                &auth,
            )
            .await;
            let frame = rx.try_recv().unwrap();
            let ControlMsg::AgentResponse {
                req_id: 1,
                outcome: farhelm_proto::AgentOutcome::Err { kind, message },
            } = serde_json::from_slice::<ControlMsg>(&frame.body).unwrap()
            else {
                panic!("expected a correlated refusal for {target}");
            };
            assert_eq!(kind, expected, "{target}: {message}");
            assert!(message.contains(remedy), "{target}: {message}");
        }
    }

    /// A self prompt is refused locally even while the asker's mutation fence
    /// is occupied. Otherwise a trusted host could accept an agent's self-loop;
    /// the early refusal also avoids waiting for a relay that must never run.
    #[farhelm_testtrace::test]
    async fn prompt_relay_refuses_self_before_its_occupied_mutation_fence() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let auth = authenticated_parent(&sup, state.path(), "asker").await;
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let _fence = sup.agent_request_locks.claim("asker").await;
        tokio::time::timeout(
            Duration::from_secs(5),
            handle_restricted_control(
                &sup,
                ControlMsg::AgentRequest {
                    agent_instance: None,
                    generation: 0,
                    req_id: 91,
                    session_id: "asker".into(),
                    request: AgentVerb::Prompt {
                        session_id: Some("asker".into()),
                        prompt: "again".into(),
                    },
                },
                &tx,
                &auth,
            ),
        )
        .await
        .expect("self prompt must refuse before the held fence");
        let frame = rx.try_recv().expect("the refusal is already queued");
        assert!(matches!(
            serde_json::from_slice::<ControlMsg>(&frame.body).unwrap(),
            ControlMsg::AgentResponse { req_id: 91, outcome: farhelm_proto::AgentOutcome::Err {
                kind: ErrorKind::InvalidRequest, message,
            } } if message.contains("itself")
        ));
    }

    /// Spec: `validate_agent_verb` bounds and sanitizes exactly the fields
    /// the merged review flagged as unbounded at this hop — an explicit
    /// `--session` target and a `Rename` title, admits the two public
    /// read-only verbs. Every otherwise-legal target and title
    /// remains untouched.
    ///
    /// The BOUNDARY cases are the ones worth spelling out. A bound is a
    /// place where an off-by-one is invisible from either side: a cap that
    /// refused a value of exactly its own size would reject ids the
    /// connection hello had already admitted, and one that admitted a value
    /// one over would leave the queue it protects unbounded by exactly the
    /// margin somebody would eventually find. The multibyte case pins the
    /// other half of the same rule — the limit counts BYTES, because bytes
    /// are what ride the queue, and `str::len` agreeing with character
    /// count in every ASCII fixture is what would hide a switch to
    /// `chars().count()`.
    ///
    /// The empty TITLE is admitted on purpose and asserted here so it stays
    /// that way: the target supervisor accepts one (see
    /// `RenameSession::title`), and a doorway check that refused it would
    /// be inventing a rule the far end does not have.
    #[farhelm_testtrace::test]
    fn validate_agent_verb_bounds_targets_and_titles() {
        assert!(validate_agent_verb(&AgentVerb::Hosts {}).is_ok());
        assert!(validate_agent_verb(&AgentVerb::Sessions {}).is_ok());
        assert!(
            validate_agent_verb(&AgentVerb::Stop { session_id: None })
                .unwrap_err()
                .contains("required"),
            "the old implicit-self shape must be refused"
        );
        assert!(
            validate_agent_verb(&AgentVerb::Restart {
                session_id: None,
                stop_if_running: false,
            })
            .unwrap_err()
            .contains("required"),
            "restart must not recover an implicit self target"
        );
        assert!(
            validate_agent_verb(&AgentVerb::Stop {
                session_id: Some("other".to_string())
            })
            .is_ok()
        );

        let empty = validate_agent_verb(&AgentVerb::Stop {
            session_id: Some(String::new()),
        });
        assert!(empty.unwrap_err().contains("empty"));

        let oversized = validate_agent_verb(&AgentVerb::Stop {
            session_id: Some("x".repeat(MAX_SESSION_ID_BYTES + 1)),
        });
        assert!(
            oversized
                .unwrap_err()
                .contains(&MAX_SESSION_ID_BYTES.to_string())
        );

        let control_char = validate_agent_verb(&AgentVerb::Rename {
            session_id: Some("evil\nid".to_string()),
            expected_title: Some("old".to_string()),
            title: "fine".to_string(),
        });
        assert!(control_char.unwrap_err().contains("control character"));

        let oversized_title = validate_agent_verb(&AgentVerb::Rename {
            session_id: Some("session".to_string()),
            expected_title: Some("old".to_string()),
            title: "x".repeat(CREATE_FIELD_CAP + 1),
        });
        assert!(
            oversized_title
                .unwrap_err()
                .contains(&CREATE_FIELD_CAP.to_string())
        );

        let control_title = validate_agent_verb(&AgentVerb::Rename {
            session_id: Some("session".to_string()),
            expected_title: Some("old".to_string()),
            title: "one\ntwo".to_string(),
        });
        assert!(
            control_title.unwrap_err().contains("control characters"),
            "a title is held to the same rule the target and the far end are"
        );

        // Exactly at each cap: admitted, both of them.
        assert!(
            validate_agent_verb(&AgentVerb::Stop {
                session_id: Some("x".repeat(MAX_SESSION_ID_BYTES)),
            })
            .is_ok(),
            "a target of exactly the cap is inside it"
        );
        assert!(
            validate_agent_verb(&AgentVerb::Rename {
                session_id: Some("session".to_string()),
                expected_title: Some("old".to_string()),
                title: "x".repeat(CREATE_FIELD_CAP),
            })
            .is_ok(),
            "a title of exactly the cap is inside it"
        );
        assert!(
            validate_agent_verb(&AgentVerb::Rename {
                session_id: Some("session".to_string()),
                expected_title: Some("old".to_string()),
                title: String::new(),
            })
            .is_ok(),
            "the empty title is legal here because it is legal at the target"
        );

        // Multibyte: half as many characters as the cap allows, twice as
        // many bytes — refused, because the bound is on bytes.
        let multibyte = "é".repeat(MAX_SESSION_ID_BYTES);
        assert_eq!(multibyte.chars().count(), MAX_SESSION_ID_BYTES);
        assert!(
            validate_agent_verb(&AgentVerb::Stop {
                session_id: Some(multibyte),
            })
            .is_err(),
            "the cap counts bytes, not characters"
        );
    }

    /// The relay's refusal must name the same field and limit the launcher would (R-MT5QX).
    /// Without `--agent`, the helm may resolve a template to Pi, so even a value too long for an ID
    /// must pass here if it could be a session file path.
    #[farhelm_testtrace::test]
    fn validate_agent_verb_bounds_a_named_conversation() {
        let create = |agent, conversation: String| {
            validate_agent_verb(&AgentVerb::Create {
                conversation: Some(conversation),
                host: None,
                templates: Vec::new(),
                edits: farhelm_proto::launcher::TemplateFields {
                    agent,
                    ..Default::default()
                },
                intent_key: None,
                confirm_yolo: false,
                spawn: None,
            })
        };
        assert_eq!(create(None, "p".repeat(129)), Ok(()));
        assert_eq!(create(None, "p".repeat(4096)), Ok(()));
        // Only the helm can tell a registered custom agent from a typo of Pi.
        assert_eq!(create(Some(LaunchHarness::Custom), "p".repeat(129)), Ok(()));
        assert_eq!(
            create(Some(LaunchHarness::Custom), "-x".into()).unwrap_err(),
            "conversation ID must not start with a dash"
        );
        for (refused, reason) in [
            ("p".repeat(4097), "the limit is 4096"),
            ("/home/é".to_string(), "printable ASCII"),
            ("--resume".to_string(), "start with a dash"),
        ] {
            let message = create(None, refused).unwrap_err();
            assert!(
                message.starts_with("conversation ID or session file path "),
                "{message}"
            );
            assert!(message.contains(reason), "{reason}: {message}");
        }
        for (harness, field, limit) in [
            (LaunchHarness::Goose, "session ID", 128),
            (LaunchHarness::OpenCode, "session ID", 128),
            (LaunchHarness::Pi, "session file path", 4096),
            (LaunchHarness::Claude, "conversation ID", 128),
        ] {
            assert_eq!(create(Some(harness), "p".repeat(limit)), Ok(()));
            assert_eq!(
                create(Some(harness), "p".repeat(limit + 1)).unwrap_err(),
                format!(
                    "{field} is {} characters long, and the limit is {limit}",
                    limit + 1
                ),
                "{harness:?}"
            );
        }
    }

    /// Spec: the template verbs are bounded at this doorway like a create:
    /// a name must be non-empty, at most `TEMPLATE_NAME_CAP` bytes and free
    /// of control characters, and a write's fields at most
    /// `TEMPLATE_FIELDS_CAP` bytes as JSON; a number key longer than one
    /// byte is refused; a delete is held to the same name rule.
    ///
    /// Why: the helm stores names of that size and quotes them back in its
    /// refusals, and stores fields of that size; anything larger would only
    /// be refused after crossing the connection, and a control character in
    /// a quoted name is the injection the name rule exists to keep out.
    #[farhelm_testtrace::test]
    fn validate_agent_verb_bounds_template_writes() {
        use farhelm_proto::launcher::{TEMPLATE_FIELDS_CAP, TEMPLATE_NAME_CAP, TemplateFields};
        let create = |name: &str, command: Option<String>| AgentVerb::TemplateCreate {
            name: name.to_string(),
            fields: TemplateFields {
                command,
                ..Default::default()
            },
            host: None,
            shortcuts: Default::default(),
        };
        let longest = "n".repeat(TEMPLATE_NAME_CAP);
        assert!(validate_agent_verb(&create(&longest, None)).is_ok());
        for name in ["", "bad\u{1b}name", &format!("{longest}n")] {
            assert!(
                validate_agent_verb(&create(name, None)).is_err(),
                "{name:?} is refused"
            );
            assert!(
                validate_agent_verb(&AgentVerb::TemplateDelete {
                    name: name.to_string()
                })
                .is_err(),
                "a delete of {name:?} is refused"
            );
        }
        let oversized = validate_agent_verb(&create("t", Some("c".repeat(TEMPLATE_FIELDS_CAP))))
            .expect_err("oversized fields are refused");
        assert!(oversized.contains("byte limit"), "{oversized}");

        let keyed = |key: &str| AgentVerb::TemplateEdit {
            name: "t".to_string(),
            fields: Default::default(),
            clear: Default::default(),
            host: None,
            shortcuts: farhelm_proto::TemplateShortcutEdit {
                key: Some(farhelm_proto::TemplateKeyEdit::Set(key.to_string())),
                ..Default::default()
            },
        };
        assert_eq!(validate_agent_verb(&keyed("1")), Ok(()));
        assert_eq!(
            validate_agent_verb(&keyed("11")),
            Err("--key must be one digit, 1–9 or 0".to_string())
        );
    }

    /// Spec: the host verbs hold the host they name to a creating verb's
    /// `--host` bounds (non-empty, at most `AGENT_HOST_NAME_CAP` bytes, no
    /// control characters), and a host edit's new alias to the same length
    /// and control-character bounds; clearing the alias passes.
    ///
    /// Why: the helm quotes the host name back in its unknown-host refusal
    /// and logs it, and puts the alias on the user's card, so both are the
    /// caller-supplied text this doorway stops before it crosses the
    /// connection. The alias's own rules stay the helm's.
    #[farhelm_testtrace::test]
    fn validate_agent_verb_bounds_the_host_verbs() {
        use farhelm_proto::HostAliasEdit;
        let edit = |host: &str, alias: Option<HostAliasEdit>| AgentVerb::HostEdit {
            host: host.to_string(),
            alias,
            icon: None,
            color: None,
        };
        let longest = "h".repeat(AGENT_HOST_NAME_CAP);
        assert!(validate_agent_verb(&edit(&longest, Some(HostAliasEdit::Clear))).is_ok());
        assert!(
            validate_agent_verb(&AgentVerb::HostRemove {
                host: longest.clone()
            })
            .is_ok()
        );
        for host in ["", "bad\u{1b}host", &format!("{longest}h")] {
            assert!(
                validate_agent_verb(&edit(host, None)).is_err(),
                "an edit of {host:?} is refused"
            );
            assert!(
                validate_agent_verb(&AgentVerb::HostRemove {
                    host: host.to_string()
                })
                .is_err(),
                "a remove of {host:?} is refused"
            );
        }
        for alias in ["bad\nalias", &format!("{longest}a")] {
            assert!(
                validate_agent_verb(&edit("h", Some(HostAliasEdit::Set(alias.to_string()))))
                    .is_err(),
                "the alias {alias:?} is refused"
            );
        }
        assert!(validate_agent_verb(&edit("h", Some(HostAliasEdit::Set("baz".into())))).is_ok());
    }

    /// The helm cleans and caps a notify reason in characters, but the relay's queues carry it first, so this hop bounds
    /// its bytes. Specified: a reason of four bytes per character of `AGENT_NOTIFY_REASON_CAP` passes, and one byte more
    /// is refused with a message that names the size, cites the helm's character limit as the size a notification may
    /// carry, and asks for one short sentence. The message never names the byte bound as a notification's size.
    ///
    /// Why: the helm refuses an over-long cleaned reason with "more than the 500 a notification may carry", and this
    /// refusal used to say a notification may carry 2000 (bytes), so an agent shortening its reason got two
    /// contradictory limits depending on which hop refused it.
    #[farhelm_testtrace::test]
    fn validate_agent_verb_bounds_the_notify_reason() {
        let cap_chars = farhelm_proto::AGENT_NOTIFY_REASON_CAP;
        let bytes = cap_chars * 4;
        let notify = |reason: String| AgentVerb::Notify { reason };
        assert!(validate_agent_verb(&notify("x".repeat(bytes))).is_ok());
        let refused = validate_agent_verb(&notify("x".repeat(bytes + 1))).unwrap_err();
        assert!(
            refused.contains(&format!("{} bytes", bytes + 1))
                && refused.contains(&format!("may carry {cap_chars} characters"))
                && refused.contains("one short sentence"),
            "{refused}"
        );
        assert!(
            !refused.contains(&bytes.to_string()),
            "the byte bound is not presented as a notification's size: {refused}"
        );
    }

    /// Specified: a link of exactly the 4096 bytes the helm accepts passes this hop, and one byte more is refused in the
    /// helm's own words.
    ///
    /// Why: the relay sends a request as one frame, and a link that brought it just past the frame limit used to end the
    /// host's connection to the helm, so every session there had to reconnect. The bound counts bytes, so the refused
    /// link here is within the limit when counted in characters.
    #[farhelm_testtrace::test]
    fn validate_agent_verb_bounds_a_link() {
        let open = |url: String| AgentVerb::OpenUrl { url };
        let prefix = "https://example.test/";
        let longest = format!("{prefix}{}", "x".repeat(4096 - prefix.len()));
        assert_eq!(longest.len(), 4096);
        assert_eq!(validate_agent_verb(&open(longest.clone())), Ok(()));
        let over = format!("{}é", &longest[..4095]);
        assert_eq!((over.len(), over.chars().count()), (4097, 4096));
        assert_eq!(
            validate_agent_verb(&open(over)),
            Err("the URL is too long (maximum 4096 bytes)".to_string())
        );
    }

    /// The environment verb crosses this doorway with the same bounds as an
    /// ordinary create: a recipe name held like a host name, the container
    /// host like `--host`, and the template list like create's.
    ///
    /// Why: nothing about a recipe launch is checked until the helm, so this
    /// hop is the only thing keeping an oversized or control-laced request
    /// out of the byte-unbounded queues and the helm's audit lines.
    #[farhelm_testtrace::test]
    fn validate_agent_verb_bounds_the_environment_verb() {
        let launch = |recipe: &str, container_host: Option<&str>, templates: Vec<String>| {
            AgentVerb::CreateEnvironment {
                recipe: recipe.to_string(),
                container_host: container_host.map(str::to_string),
                templates,
                edits: Default::default(),
            }
        };
        assert!(validate_agent_verb(&launch("dev", None, Vec::new())).is_ok());
        assert!(validate_agent_verb(&launch("dev", Some("build-box"), Vec::new())).is_ok());
        for refused in [
            launch("", None, Vec::new()),
            launch("dev\n", None, Vec::new()),
            launch(
                &"r".repeat(farhelm_proto::launcher::TEMPLATE_NAME_CAP + 1),
                None,
                Vec::new(),
            ),
            launch("dev", Some(""), Vec::new()),
            launch("dev", Some("box\u{7}"), Vec::new()),
            launch("dev", None, vec!["t".to_string(); AGENT_TEMPLATES_CAP + 1]),
            launch("dev", None, vec!["bad\nname".to_string()]),
        ] {
            assert!(validate_agent_verb(&refused).is_err(), "{refused:?}");
        }
    }

    /// A direct relay caller can send fields the CLI never offers. Enforce the
    /// same encoded budget as Create, even when only the prompt was supplied,
    /// and refuse every spelling of a destination before forwarding the request.
    #[farhelm_testtrace::test]
    fn validate_agent_verb_bounds_replace_and_refuses_destination_flags() {
        use farhelm_proto::launcher::{TemplateDestination, TemplateFields};
        let replace = |id: Option<&str>, templates, edits| AgentVerb::Replace {
            session_id: id.map(str::to_owned),
            stop_if_running: false,
            templates,
            edits,
        };
        let target = Some("target");
        assert!(validate_agent_verb(&replace(target, vec![], Default::default())).is_ok());
        let oversized = "x".repeat(MAX_SESSION_ID_BYTES + 1);
        for id in [None, Some(""), Some("bad\n"), Some(oversized.as_str())] {
            assert!(validate_agent_verb(&replace(id, vec![], Default::default())).is_err());
        }
        for names in [
            vec!["bad\n".into()],
            vec!["t".into(); AGENT_TEMPLATES_CAP + 1],
        ] {
            assert!(validate_agent_verb(&replace(target, names, Default::default())).is_err());
        }
        for edits in [
            TemplateFields {
                host: Some("other".into()),
                ..Default::default()
            },
            TemplateFields {
                recipe: Some("fresh".into()),
                ..Default::default()
            },
            TemplateFields {
                target: Some(farhelm_proto::LaunchTarget::Environment {
                    recipe: "fresh".into(),
                    place: farhelm_proto::Place::TensorlakeAccount,
                }),
                ..Default::default()
            },
            TemplateFields {
                destination: Some(TemplateDestination::Folder("/other".into())),
                ..Default::default()
            },
            TemplateFields {
                container: Some(None),
                ..Default::default()
            },
        ] {
            assert!(
                validate_agent_verb(&replace(target, vec![], edits))
                    .unwrap_err()
                    .contains("destination")
            );
        }
        let prompt = |bytes| TemplateFields {
            prompt: Some("a".repeat(bytes)),
            ..Default::default()
        };
        let limit = CREATE_FIELD_CAP - serde_json::to_vec(&prompt(0)).unwrap().len();
        assert!(validate_agent_verb(&replace(target, vec!["setup".into()], prompt(limit))).is_ok());
        assert!(validate_agent_verb(&replace(target, vec![], prompt(limit + 1))).is_err());
    }

    /// Spec: the two CREATING verbs refuse an empty, control-laced or
    /// oversized `--host`, refuse a field TOTAL past [`CREATE_FIELD_CAP`],
    /// and hold an intent key to [`INTENT_KEY_CAP`]. `Clone` needs an explicit
    /// source and can omit a host at this boundary. The helm checks the
    /// destination against the source. `Create` may name no host (a template
    /// may set it), but a spawn may not
    /// name one, and its template names are bounded in number and length
    /// and refused with control characters. A create's flags count against
    /// the total as the JSON they travel as.
    ///
    /// Why: this doorway bounds what an agent can push through the two
    /// byte-unbounded queues between it and the helm (this connection's
    /// writer queue, then the helm's), the reasoning `handle_create_session`
    /// applies to a create arriving on the wire directly. The SUM clause is
    /// pinned at the cap and one byte past it for each payload, because a
    /// per-field check would let a request several times the intended
    /// ceiling through. The host name is pinned separately, on its own
    /// allowance, for the reason [`validate_create_fields`] gives.
    #[farhelm_testtrace::test]
    fn validate_agent_verb_bounds_the_creating_verbs() {
        use farhelm_proto::launcher::{TemplateDestination, TemplateFields};
        let create = |host: Option<&str>, edits: TemplateFields, intent_key: Option<&str>| {
            AgentVerb::Create {
                conversation: None,
                host: host.map(str::to_string),
                templates: Vec::new(),
                edits,
                intent_key: intent_key.map(str::to_string),
                confirm_yolo: false,
                spawn: None,
            }
        };
        let folder = |path: &str| TemplateFields {
            destination: Some(TemplateDestination::Folder(path.to_string())),
            ..Default::default()
        };
        assert!(
            validate_agent_verb(&create(None, folder("/w"), None)).is_ok(),
            "a create may leave its host to a template"
        );
        assert!(
            validate_agent_verb(&AgentVerb::Clone {
                source_session_id: None,
                host: None,
                cwd: None,
                title: None,
                intent_key: None,
                confirm_yolo: false,
            })
            .is_err(),
            "the old implicit source and destination shape must be refused"
        );

        let empty_host = validate_agent_verb(&create(Some(""), folder("/w"), None));
        assert!(empty_host.unwrap_err().contains("empty"));

        let spawn_with_host = validate_agent_verb(&AgentVerb::Create {
            conversation: None,
            host: Some("h".to_string()),
            templates: Vec::new(),
            edits: folder("/w"),
            intent_key: None,
            confirm_yolo: false,
            spawn: Some(farhelm_proto::SpawnPlacement::default()),
        });
        assert!(spawn_with_host.unwrap_err().contains("its own host"));

        let with_templates = |templates: Vec<String>| {
            validate_agent_verb(&AgentVerb::Create {
                conversation: None,
                host: Some("h".to_string()),
                templates,
                edits: TemplateFields::default(),
                intent_key: None,
                confirm_yolo: false,
                spawn: None,
            })
        };
        assert!(with_templates(vec!["a".to_string(); AGENT_TEMPLATES_CAP]).is_ok());
        assert!(with_templates(vec!["a".to_string(); AGENT_TEMPLATES_CAP + 1]).is_err());
        assert!(with_templates(vec!["bad\nname".to_string()]).is_err());
        assert!(
            with_templates(vec![
                "n".repeat(farhelm_proto::launcher::TEMPLATE_NAME_CAP + 1)
            ])
            .is_err()
        );

        let control_host = validate_agent_verb(&AgentVerb::Clone {
            source_session_id: Some("source".to_string()),
            host: Some("evil\nhost".to_string()),
            cwd: None,
            title: None,
            intent_key: None,
            confirm_yolo: false,
        });
        assert!(control_host.unwrap_err().contains("control character"));

        // An explicitly empty clone --cwd is refused at this hop: the helm
        // would otherwise use "" instead of the source's directory. Absent
        // stays legal (it means "the source's directory").
        let clone = |host: Option<&str>, cwd: Option<&str>| {
            validate_agent_verb(&AgentVerb::Clone {
                source_session_id: Some("source".to_string()),
                host: host.map(str::to_string),
                cwd: cwd.map(str::to_string),
                title: None,
                intent_key: None,
                confirm_yolo: false,
            })
        };
        assert!(
            clone(Some("host"), Some(""))
                .unwrap_err()
                .contains("--cwd must not be empty")
        );
        assert!(clone(Some("host"), None).is_ok());
        assert!(
            clone(None, None).is_ok(),
            "Clone can default to the source host"
        );

        // A bad clone source names the flag clone actually has, and not the
        // lifecycle verbs' "name the asking session" remedy: the source can
        // be any session.
        let empty_source = validate_agent_verb(&AgentVerb::Clone {
            source_session_id: Some(String::new()),
            host: Some("host".to_string()),
            cwd: None,
            title: None,
            intent_key: None,
            confirm_yolo: false,
        })
        .unwrap_err();
        assert!(
            empty_source.contains("--source-session") && !empty_source.contains("asking session"),
            "{empty_source}"
        );

        // A host name is bounded on its OWN allowance rather than against
        // the create payload, because it is routing metadata the helm
        // consumes and no supervisor ever sees.
        let long_host = validate_agent_verb(&create(
            Some(&"h".repeat(AGENT_HOST_NAME_CAP + 1)),
            folder("/w"),
            None,
        ));
        assert!(
            long_host
                .unwrap_err()
                .contains(&AGENT_HOST_NAME_CAP.to_string()),
            "the host name has its own limit, not the create payload's"
        );

        // The flags, folder, title and command included, are one payload
        // counted as JSON: at the cap is legal, one byte past is not.
        let with_command = |len: usize| TemplateFields {
            command: Some("c".repeat(len)),
            ..Default::default()
        };
        let overhead = serde_json::to_string(&with_command(0)).unwrap().len();
        assert!(
            validate_agent_verb(&create(
                Some(&"h".repeat(AGENT_HOST_NAME_CAP)),
                with_command(CREATE_FIELD_CAP - overhead),
                None
            ))
            .is_ok(),
            "flags exactly at the cap are legal, beside a host name at its own cap"
        );
        assert!(
            validate_agent_verb(&create(
                Some("h"),
                with_command(CREATE_FIELD_CAP - overhead + 1),
                None
            ))
            .unwrap_err()
            .contains(&CREATE_FIELD_CAP.to_string()),
            "flags one byte past the cap are refused"
        );

        let half = "x".repeat(CREATE_FIELD_CAP / 2 + 1);
        let summed_clone = validate_agent_verb(&AgentVerb::Clone {
            source_session_id: Some("source".to_string()),
            host: Some("h".to_string()),
            cwd: Some(half.clone()),
            title: Some(half),
            intent_key: None,
            confirm_yolo: false,
        });
        assert!(
            summed_clone
                .unwrap_err()
                .contains(&CREATE_FIELD_CAP.to_string()),
            "a clone's cwd and title share one total"
        );

        let empty_key = validate_agent_verb(&create(Some("h"), folder("/w"), Some("")));
        assert!(empty_key.unwrap_err().contains("empty"));

        let oversized_key = validate_agent_verb(&AgentVerb::Clone {
            source_session_id: Some("source".to_string()),
            host: Some("h".to_string()),
            cwd: None,
            title: None,
            intent_key: Some("k".repeat(INTENT_KEY_CAP + 1)),
            confirm_yolo: false,
        });
        assert!(
            oversized_key
                .unwrap_err()
                .contains(&INTENT_KEY_CAP.to_string())
        );
    }
    /// Spec: an attach that reaches `attachments` after a stop drained them
    /// is refused before it starts any output task, and the stop completes.
    ///
    /// Why: attach resolves its terminal outside the `attachments` lock, so
    /// a stop can start in between. Letting that attach install would leave
    /// a fresh streaming attachment the stopping supervisor never closes,
    /// which is exactly the abrupt end the stop exists to prevent. The test
    /// holds `attachments` itself, waits until the attach has done its
    /// pre-lock work and is parked on that lock (it reserves its reply's
    /// writer slot just before taking it, so the queue's capacity drops by
    /// one), and only then sets the stop boundary under the lock, the way a
    /// stop's drain does. A check moved ahead of the lock would then see no
    /// stop and fail this test.
    #[farhelm_testtrace::test]
    async fn an_attach_racing_a_stop_is_refused() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let id = uuid::Uuid::new_v4().to_string();
        let (host, _test_host) = crate::hosts::terminal::test_host::adopt_test_host(None).await;
        let mut entry = entry_with(Some(host), LastOutcome::Running);
        entry.info.id = id.clone();
        sup.sessions
            .lock()
            .await
            .insert(id.clone(), Arc::new(entry));

        let held = sup.attachments.lock().await;
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let queue = tx.clone();
        let attach = tokio::spawn({
            let sup = Arc::clone(&sup);
            let id = id.clone();
            async move {
                let mut channels = ConnectionChannels::default();
                let mut tasks = tokio::task::JoinSet::new();
                handle_control(
                    &sup,
                    ControlMsg::Attach {
                        req_id: 7,
                        session_id: id,
                        channel: 1,
                        cols: 80,
                        rows: 24,
                        terminal: TerminalSelector::default(),
                        lease: "stop-test".to_string(),
                        if_unowned: false,
                        stream: farhelm_proto::StreamKind::Grid,
                    },
                    ConnectionCtx {
                        panics: &mpsc::channel(1).0,
                        tx: &tx,
                        priority: &tx,
                        channels: &mut channels,
                        tasks: &mut tasks,
                    },
                )
                .await;
            }
        });
        // Premise: the attach has resolved its terminal and reserved its
        // reply's slot, the last step before it waits for `attachments`.
        let parked = tokio::time::timeout(Duration::from_secs(10), async {
            while queue.capacity() != CONNECTION_WRITER_QUEUE - 1 {
                tokio::task::yield_now().await;
            }
        })
        .await;
        assert!(
            parked.is_ok() && !attach.is_finished(),
            "premise: the attach must be parked on `attachments` before the stop begins"
        );
        // Establish the stop boundary the way `shutdown_output_clients`
        // does: under `attachments`.
        sup.attachments_closed
            .store(true, std::sync::atomic::Ordering::SeqCst);
        drop(held);

        attach.await.expect("attach task must not panic");
        let reply: ControlMsg =
            serde_json::from_slice(&rx.recv().await.expect("the attach must reply").body)
                .expect("the attach reply must decode");
        let ControlMsg::Error { kind, message, .. } = reply else {
            panic!("an attach racing a stop must be refused, got {reply:?}");
        };
        assert_eq!(kind, ErrorKind::Conflict);
        assert_eq!(message, SUPERVISOR_STOPPING);
        assert!(sup.attachments.lock().await.is_empty());
        assert!(
            sup.shutdown_output_clients(Duration::from_secs(10)).await,
            "with nothing attached the stop must complete"
        );
    }

    /// A contested tab attach must return without advancing the clock while
    /// the lifecycle claim stays held. Even a bounded wait would park every
    /// later request on the shared reader behind a process teardown.
    #[farhelm_testtrace::test]
    async fn tab_attach_lifecycle_claim_refuses_without_waiting_and_hands_off() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        tokio::time::pause();
        let held = sup.lifecycle_locks.claim("session-1").await;
        assert!(sup.lifecycle_locks.try_claim("session-1").is_none());
        let started = tokio::time::Instant::now();
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        let attach = tokio::spawn({
            let sup = Arc::clone(&sup);
            async move {
                handle_control(
                    &sup,
                    ControlMsg::Attach {
                        req_id: 44,
                        session_id: "session-1".to_string(),
                        channel: 1,
                        cols: 80,
                        rows: 24,
                        terminal: TerminalSelector::Tab {
                            id: "tab-1".to_string(),
                        },
                        lease: "timeout-test".to_string(),
                        if_unowned: false,
                        stream: farhelm_proto::StreamKind::Grid,
                    },
                    ConnectionCtx {
                        panics: &mpsc::channel(1).0,
                        tx: &tx,
                        priority: &tx,
                        channels: &mut channels,
                        tasks: &mut tasks,
                    },
                )
                .await;
                assert!(!channels.has_inputs());
            }
        });
        attach.await.expect("tab attach task must not panic");
        assert_eq!(tokio::time::Instant::now(), started, "attach must not wait");
        let reply: ControlMsg =
            serde_json::from_slice(&rx.recv().await.expect("the refused attach must reply").body)
                .expect("the attach reply must decode");
        let ControlMsg::Error { kind, message, .. } = reply else {
            panic!("a held lifecycle claim must produce an error reply");
        };
        assert_eq!(kind, ErrorKind::Conflict);
        assert!(
            message.contains("being stopped or deleted") && message.contains("retry"),
            "the conflict must explain the retryable lifecycle race: {message}"
        );

        drop(held);
        tokio::time::timeout(
            Duration::from_secs(1),
            sup.lifecycle_locks.claim("session-1"),
        )
        .await
        .expect("releasing the lifecycle operation must let a retry claim the session");
    }

    /// A session-authenticated peer has a SHORT list of operations, and a
    /// message outside it is refused as an authority question rather than
    /// falling through to a catch-all; a create, which a session used to be
    /// able to send here, is refused outright and reserves nothing.
    ///
    /// Why: the first half pins that the allowlist is still an ALLOWLIST (an
    /// off-list message gets `Unauthorized`, not a reply built from the
    /// session's own credential). The second pins that a session's spawn can
    /// no longer be carried out by this supervisor alone: every spawn goes
    /// through the helm, which asks the user (R-PHYNF), so a create answered here would be one nobody was asked
    /// about.
    #[farhelm_testtrace::test]
    async fn restricted_dispatch_refuses_an_off_list_message_and_any_create() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let auth = authenticated_parent(&sup, state.path(), "parent-session").await;

        // Placement, file access and loopback TCP belong to the helm. A session
        // credential must not acquire one of these direct host side channels.
        for request in [
            ControlMsg::SetBrowserForwarding {
                req_id: 38,
                enabled: true,
            },
            ControlMsg::PromptTargetInfo {
                req_id: 43,
                session_id: "parent-session".into(),
            },
            ControlMsg::PromptSession {
                expected_agent_instance: None,
                req_id: 44,
                session_id: "parent-session".into(),
                prompt: "a direct request must not bypass approval".into(),
            },
            ControlMsg::StatFile {
                req_id: 39,
                session_id: "parent-session".into(),
                path: "/file".into(),
            },
            ControlMsg::BeginDownload {
                req_id: 40,
                session_id: "parent-session".into(),
                path: "/file".into(),
                channel: 7,
            },
            ControlMsg::BeginTcpRelay {
                req_id: 42,
                session_id: "parent-session".into(),
                channel: 8,
                address: None,
                port: 3000,
            },
            ControlMsg::ClaimTcpTunnelPorts {
                req_id: 45,
                ports: vec![3000],
            },
            ControlMsg::BeginAcceptedTcpRelay {
                req_id: 46,
                accepted: 1,
                channel: 9,
            },
            // Sealing is the helm's to ask for, on the user's Delete; a
            // session could otherwise close its own environment for good.
            ControlMsg::DeleteSessionOrSeal {
                expected_agent_instance: None,
                failed_run: None,
                req_id: 47,
                session_id: "parent-session".into(),
            },
        ] {
            let req_id = request.request_req_id().unwrap();
            handle_restricted_control(&sup, request, &tx, &auth).await;
            let reply: ControlMsg = serde_json::from_slice(&rx.recv().await.unwrap().body).unwrap();
            assert!(
                matches!(reply, ControlMsg::Error { req_id: id, kind: ErrorKind::Unauthorized, .. } if id == req_id)
            );
        }

        assert!(
            sup.browser_command().is_none(),
            "a session peer cannot enable browser forwarding"
        );
        // Credit, close and peer replies remain off-list too. They are not
        // requests, so their refusals are unsolicited rather than correlated.
        for request in [
            ControlMsg::TcpRelayAck {
                channel: 8,
                received: 1,
            },
            ControlMsg::RejectTcpTunnel { accepted: 1 },
            ControlMsg::TcpRelayEof { channel: 8 },
            ControlMsg::TcpTunnelAccepted {
                accepted: 1,
                port: 3000,
            },
            ControlMsg::TcpTunnelPortsClaimed { req_id: 45 },
            ControlMsg::CloseTcpRelay { channel: 8 },
            ControlMsg::TcpRelayStarted {
                req_id: 42,
                channel: 8,
            },
            ControlMsg::TcpRelayEnded {
                channel: 8,
                reason: None,
            },
        ] {
            handle_restricted_control(&sup, request, &tx, &auth).await;
            let reply: ControlMsg = serde_json::from_slice(&rx.recv().await.unwrap().body).unwrap();
            assert!(matches!(
                reply,
                ControlMsg::Error {
                    req_id: 0,
                    kind: ErrorKind::Unauthorized,
                    ..
                }
            ));
        }

        handle_restricted_control(&sup, ControlMsg::ListSessions { req_id: 41 }, &tx, &auth).await;
        let unauthorized: ControlMsg =
            serde_json::from_slice(&rx.recv().await.expect("authority refusal").body).unwrap();
        assert!(matches!(
            unauthorized,
            ControlMsg::Error {
                req_id: 41,
                kind: ErrorKind::Unauthorized,
                ..
            }
        ));

        handle_restricted_control(
            &sup,
            ControlMsg::CreateSession {
                agent_replace: None,
                bulk_replace: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                named_start: None,
                goal_consent: None,
                req_id: 42,
                cwd: state.path().to_string_lossy().into_owned(),
                launch: None,
                inherit_agent: true,
                title: None,
                cols: 80,
                rows: 24,
                intent_key: Some("forged-key".to_string()),
                confirm_yolo: false,
                github_checkout: None,
                key_lives_with_session: false,
                request_fingerprint: None,
            },
            &tx,
            &auth,
        )
        .await;
        let forged: ControlMsg =
            serde_json::from_slice(&rx.recv().await.expect("create refusal").body).unwrap();
        let ControlMsg::Error {
            req_id,
            kind,
            message,
            ..
        } = forged
        else {
            panic!("a session-authenticated create must be refused");
        };
        assert_eq!(req_id, 42);
        assert_eq!(kind, ErrorKind::Unauthorized);
        assert!(message.contains("asks the user"), "{message}");
        assert!(sup.sessions.lock().await.is_empty());
        assert_eq!(sup.store.reservation("forged-key").await.unwrap(), None);
    }

    /// Restricted callers cannot clear either cache, preview, discover,
    /// reconcile or request fresh checkouts. A full-authority preview
    /// still needs a configured root, and a
    /// full-authority create goes to the checkout route: the dispatcher must
    /// hand on the checkout payload rather than create an ordinary session.
    ///
    /// The create here is refused by its host, which happens after the checkout
    /// was allocated, so it keeps the session and its checkout (R-GQ3YZ). Only
    /// the checkout route says so in its refusal and records the checkout, and
    /// that is how this test recognizes the route. What such a refusal leaves
    /// behind is pinned below the dispatcher, by
    /// `a_host_start_failure_after_allocation_retains_the_error_session_and_ownership`.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn github_checkout_dispatch_paths_preserve_authority_and_require_configuration() {
        use farhelm_proto::{CheckoutPreviewBinding, GithubPreviewRequest, ResolvedGithubCheckout};

        let state = StateDir::new();
        // The create gets as far as starting a host. A started host would make
        // the create succeed, so the start is refused: the refusal is where the
        // checkout route names itself.
        let (host_program, starts) = refusable_host_program(&state);
        starts.refuse();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                host_program: Some(host_program),
                ..scopeless_seams()
            },
        )
        .await
        .expect("supervisor");
        let auth = authenticated_parent(&sup, state.path(), "checkout-parent").await;
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);

        let preview_request = GithubPreviewRequest {
            host: None,
            expected_incarnation: None,
            repo: "acme/bar".to_string(),
            title: None,
            // The preview backend exists in unit 2; the restricted path
            // still refuses the whole variant off-list, so the resolved
            // fields here are irrelevant to the restricted assertions.
            root: None,
            config_revision: None,
        };

        for scope in [
            farhelm_proto::CheckoutCacheClearScope::ReadyCheckoutsOnly,
            farhelm_proto::CheckoutCacheClearScope::All,
        ] {
            handle_restricted_control(
                &sup,
                ControlMsg::ClearCheckoutCaches { req_id: 59, scope },
                &tx,
                &auth,
            )
            .await;
            let reply: ControlMsg =
                serde_json::from_slice(&rx.recv().await.expect("cache clear refusal").body)
                    .unwrap();
            assert!(matches!(
                reply,
                ControlMsg::Error {
                    req_id: 59,
                    kind: ErrorKind::Unauthorized,
                    ..
                }
            ));
        }

        // Restricted peers cannot use lookup to discover or recover another
        // caller's intent or record a refusal against its key. Both lookup-only
        // and refusal modes must stop before reservation access.
        for refuse_unknown in [false, true] {
            handle_restricted_control(
                &sup,
                ControlMsg::ReconcileGithubCheckout {
                    req_id: 60,
                    intent_key: "unknown-checkout-key".into(),
                    client_identity: "fixture-request".into(),
                    cols: 80,
                    rows: 24,
                    refuse_unknown,
                    inspect_only: false,
                    expected_fingerprint: None,
                    approve_wrapper_recovery: false,
                },
                &tx,
                &auth,
            )
            .await;
            let reply: ControlMsg =
                serde_json::from_slice(&rx.recv().await.expect("reconciliation refusal").body)
                    .unwrap();
            assert!(matches!(
                reply,
                ControlMsg::Error {
                    req_id: 60,
                    kind: ErrorKind::Unauthorized,
                    ..
                }
            ));
            assert!(
                sup.store
                    .reservation("unknown-checkout-key")
                    .await
                    .unwrap()
                    .is_none()
            );
        }

        handle_restricted_control(
            &sup,
            ControlMsg::GithubCheckoutPreview {
                req_id: 61,
                request: preview_request.clone(),
            },
            &tx,
            &auth,
        )
        .await;
        let reply: ControlMsg =
            serde_json::from_slice(&rx.recv().await.expect("preview refusal").body).unwrap();
        assert!(matches!(
            reply,
            ControlMsg::Error {
                req_id: 61,
                kind: ErrorKind::Unauthorized,
                ..
            }
        ));

        // Restricted path: a create carrying the resolved payload is cut
        // before the credential check that every other create runs first.
        let repo = farhelm_proto::parse_github_repo("acme/bar").expect("valid repo");
        handle_restricted_control(
            &sup,
            ControlMsg::CreateSession {
                agent_replace: None,
                bulk_replace: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                named_start: None,
                goal_consent: None,
                req_id: 63,
                cwd: state.path().to_string_lossy().into_owned(),
                launch: None,
                inherit_agent: true,
                title: None,
                cols: 80,
                rows: 24,
                intent_key: Some("checkout-key".to_string()),
                confirm_yolo: false,
                github_checkout: Some(ResolvedGithubCheckout {
                    client_identity: "fixture-request".into(),
                    agent_wrapper_supplied: false,
                    wrapper_approved: false,
                    repo: repo.clone(),
                    root: "/tmp/checkouts".to_string(),
                    post_clone: None,
                    claude_trust: false,
                    keep_spare: false,
                    preview: CheckoutPreviewBinding {
                        canonical_root: "/tmp/checkouts".to_string(),
                        basename: "bar".to_string(),
                        cwd: "/tmp/checkouts/bar".to_string(),
                        config_revision: 1,
                    },
                }),
                key_lives_with_session: false,
                request_fingerprint: None,
            },
            &tx,
            &auth,
        )
        .await;
        let reply: ControlMsg =
            serde_json::from_slice(&rx.recv().await.expect("payload refusal").body).unwrap();
        assert!(matches!(
            reply,
            ControlMsg::Error {
                req_id: 63,
                kind: ErrorKind::Unauthorized,
                ..
            }
        ));
        assert_eq!(
            sup.store.reservation("checkout-key").await.unwrap(),
            None,
            "the refusal must precede any idempotency reservation"
        );

        // Ordinary path: a preview without a root is refused with its own
        // request id, and a create with the payload reaches the checkout route.
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        handle_control(
            &sup,
            ControlMsg::GithubCheckoutPreview {
                req_id: 64,
                request: preview_request.clone(),
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;
        let reply: ControlMsg =
            serde_json::from_slice(&rx.recv().await.expect("ordinary preview reply").body).unwrap();
        let ControlMsg::Error {
            req_id, message, ..
        } = reply
        else {
            panic!("expected an error reply");
        };
        assert_eq!(req_id, 64);
        // The preview backend exists in unit 2; THIS request carries no
        // resolved root, so the refusal is the actionable
        // folder-not-configured message, not the old not-supported-yet one.
        assert!(message.contains("No checkout folder was supplied"));
        assert!(!message.contains("not supported yet"));

        // A path can contain the exact text older launchers take as
        // permission to try the next suffix. A settings failure must
        // stop that search even when the client ignores the error kind.
        let taken = "a directory with that checkout name already exists";
        let file = state.path().join(taken);
        std::fs::write(&file, b"wrong kind").unwrap();
        assert!(file.is_file());
        handle_control(
            &sup,
            ControlMsg::GithubCheckoutPreview {
                req_id: 65,
                request: GithubPreviewRequest {
                    root: Some(file.to_str().unwrap().to_owned()),
                    config_revision: Some(1),
                    title: Some("Fix".into()),
                    ..preview_request
                },
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;
        let reply: ControlMsg = serde_json::from_slice(&rx.recv().await.unwrap().body).unwrap();
        let ControlMsg::Error {
            req_id: 65,
            kind: ErrorKind::InvalidRequest,
            message,
            ..
        } = reply
        else {
            panic!("expected a folder refusal");
        };
        assert!(
            message.contains("doesn't point to a folder")
                && message.contains("Checkout folder")
                && !message.contains(taken)
                && message
                    .replace(r"\x20", " ")
                    .contains(file.to_str().unwrap()),
            "{message}"
        );

        // The root does not exist yet, which is no refusal: the create makes
        // it (R-JRGQJ). It is spelled from the canonical state path because
        // the binding must equal the root the supervisor resolves.
        let missing_root = std::fs::canonicalize(state.path())
            .expect("canonical state path")
            .join("missing-checkout-root");
        assert!(!missing_root.exists());
        handle_control(
            &sup,
            ControlMsg::CreateSession {
                agent_replace: None,
                bulk_replace: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                named_start: None,
                goal_consent: None,
                req_id: 66,
                // Fresh creates must NOT choose a cwd: the supervisor
                // allocates the directory under the configured root.
                cwd: String::new(),
                launch: Some(farhelm_proto::SessionLaunch::plain_command(
                    "claude".to_string(),
                )),
                inherit_agent: false,
                title: None,
                cols: 80,
                rows: 24,
                intent_key: Some("ordinary-checkout-key".to_string()),
                confirm_yolo: false,
                github_checkout: Some(ResolvedGithubCheckout {
                    client_identity: "fixture-request".into(),
                    agent_wrapper_supplied: false,
                    wrapper_approved: false,
                    repo: repo.clone(),
                    root: missing_root.to_string_lossy().into_owned(),
                    post_clone: None,
                    claude_trust: false,
                    keep_spare: false,
                    preview: CheckoutPreviewBinding {
                        canonical_root: missing_root.to_string_lossy().into_owned(),
                        // The name an untitled checkout gets in an empty root.
                        basename: "bar-1".to_string(),
                        cwd: missing_root.join("bar-1").to_string_lossy().into_owned(),
                        config_revision: 1,
                    },
                }),
                key_lives_with_session: false,
                request_fingerprint: None,
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;
        let reply: ControlMsg =
            serde_json::from_slice(&rx.recv().await.expect("ordinary payload handling").body)
                .unwrap();
        let ControlMsg::Error {
            req_id, message, ..
        } = reply
        else {
            panic!("expected an error reply, got: {reply:?}");
        };
        assert_eq!(req_id, 66);
        assert!(
            message.contains("allocated and is kept for inspection"),
            "only the checkout route adds this to a refusal: {message}"
        );
        assert!(
            message.contains("refused by the test"),
            "the host's refusal is what failed the create: {message}"
        );
        assert_eq!(
            sup.store
                .working_copy_rows()
                .await
                .expect("registry read")
                .len(),
            1,
            "the checkout route records the one checkout it allocated"
        );
        // The failed create settles its intent reservation as Failed —
        // durably, under the typed fresh fingerprint encoding —
        // so a same-key retry replays the recorded failure instead of
        // retrying the checkout (R1.2's settled-failure contract).
        let reservation = sup
            .store
            .reservation("ordinary-checkout-key")
            .await
            .unwrap()
            .expect("a failed fresh create settles its reservation");
        let fingerprint: serde_json::Value =
            serde_json::from_str(&reservation.fingerprint).unwrap();
        assert_eq!(fingerprint["kind"], "github_checkout_v4");
        assert_eq!(
            fingerprint["checkout"]["client_identity"],
            "fixture-request"
        );
        assert!(matches!(
            reservation.outcome,
            crate::store::ReservationOutcome::Failed { .. }
        ));
    }

    /// Seed a session that is able to report its own conversation
    /// identity: the durable row a restricted connection's credential is
    /// validated against, AND the in-memory entry the report itself lands
    /// in.
    ///
    /// Both halves are needed, and for different reasons —
    /// `authenticates_session` reads the row, while
    /// `Supervisor::report_conversation` looks up the ENTRY for the
    /// generation its durable write is fenced on and for the capture cell
    /// the accepted report advances. `authenticated_parent` above seeds
    /// only the durable half because a create needs nothing more, so a
    /// report driven through it would answer `NotFound` for a reason that
    /// has nothing to do with what is under test.
    ///
    /// Goose-kind with a placeholder-carrying resume template, so an
    /// accepted report can actually turn into `RestartOffer::Resume`: a
    /// Generic session has no integration, and its offer would stay
    /// `NotCaptured` no matter what was reported — an assertion that passed
    /// for the wrong reason.
    ///
    /// Goose rather than Claude because these tests pin the legacy
    /// admission mechanics (claim, shape, generation fence, replace,
    /// store-failure handling), which Goose and Claude share. A Claude
    /// report additionally has to come from the session's foreground
    /// process, which a fixture with no terminal and a reply channel with no
    /// kernel peer can never satisfy; the Claude-specific refusal has its
    /// own tests via [`reporting_session_of`].
    async fn reporting_session(sup: &Arc<Supervisor>, id: &str) -> farhelm_proto::SessionAuth {
        reporting_session_of(sup, id, AgentKind::Goose).await
    }

    /// [`reporting_session`] with the durable and in-memory kind chosen by
    /// the caller, as a command launch declaring the first agent type that
    /// runs under `kind`. The command and resume command stay
    /// `claude`-spelled for every kind: nothing on the report path reads
    /// them beyond the resume command's placeholder slot. A command launch
    /// rather than a legacy one so a child may inherit it.
    async fn reporting_session_of(
        sup: &Arc<Supervisor>,
        id: &str,
        kind: AgentKind,
    ) -> farhelm_proto::SessionAuth {
        let claimed = sup
            .store
            .insert_session(
                crate::store::StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.to_string(),
                    title: id.to_string(),
                    created_at: crate::store::now_unix(),
                    last_activity_at: crate::store::now_unix(),
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: declared_command(
                        "claude {farhelm_args}",
                        LaunchHarness::ALL
                            .iter()
                            .copied()
                            .find(|harness| harness.agent_kind() == kind)
                            .expect("every agent kind has an agent type"),
                        Some("claude --resume {conversation} {farhelm_args}"),
                    ),
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: Some("/tmp".to_string()),
                    captured_conversation: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("seed a reporting session");
        let crate::store::Claimed::Ours { session_token, .. } = claimed else {
            panic!("an unkeyed insert cannot be taken");
        };
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = id.to_string();
        entry.snapshot = IntegrationSnapshot {
            custom_reporting: None,
            restart_compatibility_refusal: None,
            kind,
            wrapper_prefix_words: 0,
            resume_template: None,
        };
        sup.sessions
            .lock()
            .await
            .insert(id.to_string(), Arc::new(entry));
        farhelm_proto::SessionAuth {
            session_id: id.to_string(),
            token: session_token,
        }
    }

    /// Run one report through the checks and admission (see
    /// [`admit_report`]), with the ordinary `startup` source every test that
    /// is not about the source field wants. The
    /// discriminator is the caller's: tests targeting the kind's own
    /// adapter pass it, and the mismatch tests pass another kind's.
    async fn send_report(
        sup: &Arc<Supervisor>,
        auth: &farhelm_proto::SessionAuth,
        req_id: u64,
        conversation: &str,
    ) -> Reply {
        send_report_with_vendor(sup, auth, req_id, conversation, ReportVendor::Goose).await
    }

    /// [`send_report`] with the discriminator chosen by the caller, for
    /// the tests that exercise the doorway's kind match rather than the
    /// happy path through it.
    async fn send_report_with_vendor(
        sup: &Arc<Supervisor>,
        auth: &farhelm_proto::SessionAuth,
        req_id: u64,
        conversation: &str,
        vendor: ReportVendor,
    ) -> Reply {
        send_report_with_vendor_and_source(sup, auth, req_id, conversation, vendor, "startup").await
    }

    /// [`send_report`] with the vendor's `source` string chosen by the
    /// caller, for the one test that has to drive a HOSTILE value through
    /// the real checks and admission rather than through the sanitizer
    /// alone.
    async fn send_report_with_source(
        sup: &Arc<Supervisor>,
        auth: &farhelm_proto::SessionAuth,
        req_id: u64,
        conversation: &str,
        source: &str,
    ) -> Reply {
        send_report_with_vendor_and_source(
            sup,
            auth,
            req_id,
            conversation,
            ReportVendor::Goose,
            source,
        )
        .await
    }

    /// [`send_report_with_vendor_and_source`] with the raw agent identity
    /// chosen by the caller, for the tests that pin the subagent rejection
    /// before sanitation.
    async fn send_report_with_agent_identity(
        sup: &Arc<Supervisor>,
        auth: &farhelm_proto::SessionAuth,
        req_id: u64,
        conversation: &str,
        vendor: ReportVendor,
        agent_id: Option<serde_json::Value>,
    ) -> Reply {
        let report = crate::hook_report::HookReport {
            version: crate::hook_report::FORMAT_VERSION,
            vendor,
            conversation: conversation.to_string(),
            source: "startup".to_string(),
            transcript_path: None,
            hook_event_name: None,
            agent_id,
            ancestry: None,
            ancestry_ended: None,
        };
        admit_report(sup, auth, req_id, report).await
    }

    /// The full-shape helper the shorthands above funnel into: the
    /// discriminator, the identity, and the raw source each chosen by the
    /// caller, with no agent identity attached.
    async fn send_report_with_vendor_and_source(
        sup: &Arc<Supervisor>,
        auth: &farhelm_proto::SessionAuth,
        req_id: u64,
        conversation: &str,
        vendor: ReportVendor,
        source: &str,
    ) -> Reply {
        let report = crate::hook_report::HookReport {
            version: crate::hook_report::FORMAT_VERSION,
            vendor,
            conversation: conversation.to_string(),
            source: source.to_string(),
            transcript_path: None,
            hook_event_name: None,
            agent_id: None,
            ancestry: None,
            ancestry_ended: None,
        };
        admit_report(sup, auth, req_id, report).await
    }

    /// The outcome of one report, in the shape these tests were written
    /// against when reports arrived over the socket and were answered there:
    /// `Reported` for an accepted report, `Error` for a refusal, each carrying
    /// the caller's `req_id` so a test can tell its reports apart.
    #[derive(Debug)]
    enum Reply {
        Reported {
            req_id: u64,
        },
        Error {
            req_id: u64,
            kind: ErrorKind,
            message: String,
        },
    }

    /// Run one report through the checks a dropped report gets
    /// (`report_files::check_hook_report`) and then admission itself,
    /// reading the session row the way the drain does.
    ///
    /// The anchor at the session's terminal root is skipped and the report is
    /// admitted without ancestry: these fixtures have no terminal, and they pin
    /// the checks and the legacy admission mechanics (claim, shape,
    /// generation fence, replace, store-failure handling), not the launch
    /// tie, which the report-file and e2e tests cover. The session must
    /// exist; `auth` names it and its token is not consulted, since a
    /// dropped report carries no credential.
    async fn admit_report(
        sup: &Arc<Supervisor>,
        auth: &farhelm_proto::SessionAuth,
        req_id: u64,
        report: crate::hook_report::HookReport,
    ) -> Reply {
        let row = sup
            .store
            .session(&auth.session_id)
            .await
            .expect("read the reporting session")
            .expect("the reporting session exists");
        let admitted = match super::super::report_files::check_hook_report(&row, &report) {
            Err(error) => Err(error),
            Ok(source) => {
                sup.report_conversation(
                    &auth.session_id,
                    super::super::core::ReportedConversation {
                        vendor: report.vendor,
                        conversation: report.conversation,
                        source,
                        transcript_path: report.transcript_path,
                        hook_event_name: report.hook_event_name,
                        ancestry: None,
                        launch_generation: None,
                    },
                )
                .await
            }
        };
        match admitted {
            Ok(_) => Reply::Reported { req_id },
            Err(error) => Reply::Error {
                req_id,
                kind: error.kind,
                message: error.message,
            },
        }
    }

    /// An agent request on a full-authority connection gets a refusal
    /// instead of silence.
    ///
    /// Why it matters: an agent request is made as a particular session,
    /// which a connection without a session credential cannot be, and the
    /// catch-all for unexpected messages only logged, leaving the sender
    /// waiting forever. Spec: the refusal is an `AgentResponse` carrying
    /// `Unauthorized`, the reply shape an agent request's sender decodes.
    #[farhelm_testtrace::test]
    async fn a_full_authority_agent_request_is_answered_with_a_refusal() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let (_tasks, mut rx) = dispatch_for_test(
            &sup,
            ControlMsg::AgentRequest {
                agent_instance: None,
                generation: 0,
                req_id: 62,
                session_id: "some-session".to_string(),
                request: AgentVerb::Sessions {},
            },
        )
        .await;
        let reply: ControlMsg = serde_json::from_slice(
            &rx.recv()
                .await
                .expect("the refusal must be SENT, not merely logged")
                .body,
        )
        .unwrap();
        assert!(
            matches!(
                reply,
                ControlMsg::AgentResponse {
                    req_id: 62,
                    outcome: farhelm_proto::AgentOutcome::Err {
                        kind: ErrorKind::Unauthorized,
                        ..
                    },
                }
            ),
            "{reply:?}"
        );
    }

    /// A success reply certifies applied placement, not queued work. Both true and false
    /// must take effect before the helm can publish this accepted connection as usable.
    #[farhelm_testtrace::test]
    async fn browser_forwarding_is_applied_before_its_acknowledgement() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        for (req_id, enabled) in [(81, true), (82, false)] {
            let (_tasks, mut rx) =
                dispatch_for_test(&sup, ControlMsg::SetBrowserForwarding { req_id, enabled }).await;
            let reply: ControlMsg =
                serde_json::from_slice(&rx.recv().await.expect("acknowledgement").body).unwrap();
            assert_eq!(reply, ControlMsg::BrowserForwardingSet { req_id });
            assert_eq!(
                sup.browser_command().is_some(),
                enabled,
                "the policy must already be applied when acknowledgement is observed"
            );
        }
    }

    /// An identity this build will not store is refused as an INVALID
    /// REQUEST, before any WRITE.
    ///
    /// Not before every lookup — the credential check runs first and reads
    /// the session row, deliberately, so that an unauthenticated peer
    /// cannot use the shape of the refusal to learn which half of its
    /// request was wrong. What the shape check precedes is the store write
    /// and the log line.
    ///
    /// Every row is a shape that reaches an agent's command line if it is
    /// admitted. A leading `-` is the sharp one: `--resume --last` is not
    /// a weird identifier, it is a different flag, and the argv slot
    /// substitution that keeps an id in one argument does nothing about
    /// it — slot substitution guarantees the id stays ONE argument, never
    /// that the argument is not a flag. Whitespace is a different and
    /// milder argument: it is not an injection vector at all once the id is
    /// one argv element, it is simply not a shape any plausible vendor id
    /// has. And the 129-byte row pins the handler's OWN bound —
    /// post-handshake frames are capped only at `MAX_FRAME_LEN`, so nothing
    /// upstream of this check bounds the field.
    ///
    /// `InvalidRequest` rather than `Unauthorized` because the peer is
    /// entitled to report; what it sent is not reportable. The distinction
    /// is what a hook's trace file records, and it is the difference
    /// between "your credential is wrong" and "your vendor changed its id
    /// format".
    ///
    /// The `req_id` is asserted per row rather than only the kind: a
    /// refusal is a REPLY, and a reply carrying the wrong correlation id
    /// leaves a request/reply client waiting on one that never comes —
    /// exactly the hang the helm-refusal arm exists to prevent, reached
    /// here by a different route.
    #[farhelm_testtrace::test]
    async fn a_report_carrying_an_implausible_identity_is_refused() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;

        let oversized = "a".repeat(super::super::report_files::MAX_CONVERSATION_BYTES + 1);
        for (req_id, conversation) in [
            (63u64, "-bad"),
            (64, "has space"),
            (65, ""),
            (66, oversized.as_str()),
        ] {
            let reply = send_report(&sup, &auth, req_id, conversation).await;
            let Reply::Error {
                req_id: answered,
                kind,
                ..
            } = reply
            else {
                panic!("{conversation:?} is not an identity this build stores: {reply:?}");
            };
            assert_eq!(kind, ErrorKind::InvalidRequest);
            assert_eq!(
                answered, req_id,
                "{conversation:?}: the refusal must answer the request that caused it"
            );
        }
        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session still exists")
                .captured_conversation,
            None,
            "no refused shape may reach the column"
        );
    }

    /// A report whose discriminator names another kind's adapter is refused
    /// before any vendor I/O, and changes nothing durable or in memory.
    ///
    /// Why this test matters: this is the envelope half of the child
    /// confusion fix. A credential-holding child (a shell launch with
    /// forwarded settings, a sibling pane's teammate) can copy argv as
    /// easily as environment, so the discriminator alone proves nothing —
    /// but without it a Codex-shaped id addressed to a Claude session (or
    /// any cross-kind pairing) was accepted on shape alone, skipping the
    /// destination kind's proofs entirely. Converted from the pre-fix
    /// reproduction that showed an untagged report landing in the column.
    #[farhelm_testtrace::test]
    async fn a_report_whose_vendor_disagrees_with_the_session_kind_is_rejected() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;
        assert!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .is_some(),
            "the fixture session must exist before the reports it must refuse"
        );

        for (req_id, vendor) in [
            (71u64, ReportVendor::Codex),
            (72, ReportVendor::Claude),
            (73, ReportVendor::Pi),
            (74, ReportVendor::Omp),
            (75, ReportVendor::Grok),
        ] {
            let reply = send_report_with_vendor(&sup, &auth, req_id, "conv-foreign", vendor).await;
            let Reply::Error {
                req_id: answered,
                kind,
                ..
            } = reply
            else {
                panic!("a {vendor:?} report to a Goose session must be refused: {reply:?}");
            };
            assert_eq!(kind, ErrorKind::InvalidRequest);
            assert_eq!(
                answered, req_id,
                "the refusal must answer the request that caused it"
            );
        }
        let snapshot = sup
            .session_snapshot(&auth.session_id)
            .await
            .unwrap()
            .expect("the session still exists");
        assert_eq!(
            snapshot.captured_conversation, None,
            "no refused report may reach the column"
        );
        assert_eq!(
            snapshot.restart_offer,
            RestartOffer::NotCaptured,
            "no refused report may conjure an offer"
        );
    }

    /// A report naming the session's own kind behind a matching
    /// discriminator is still accepted: the gate rejects confusion, not
    /// the foreground's own adapter.
    ///
    /// Why this test matters alongside the mismatch test above: the two
    /// together pin that the discriminator is a routing check rather than
    /// a second credential. A test that only refused could pass by
    /// refusing everything.
    #[farhelm_testtrace::test]
    async fn a_report_naming_the_session_kind_is_accepted() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;

        let reply = send_report(&sup, &auth, 75, "conv-own").await;
        let Reply::Reported { req_id } = reply else {
            panic!("the session's own adapter must be accepted: {reply:?}");
        };
        assert_eq!(req_id, 75);
        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session still exists")
                .captured_conversation
                .as_deref(),
            Some("conv-own"),
            "the matching report must still land"
        );
    }

    /// A Claude report that cannot be attributed to the session's
    /// foreground process is refused as a `Conflict` and changes nothing:
    /// not the stored identity, not the in-memory capture, not the offer.
    /// A malformed id is still refused as `InvalidRequest` first.
    ///
    /// Why this test matters: Claude admission attributes the hook by its
    /// position in a process chain anchored at the session's terminal root process,
    /// and pins the first admitted emitter, so that a shelled-out `claude`
    /// holding the inherited credential cannot replace its parent's
    /// conversation. A report with no recorded ancestry is the cheapest
    /// shape of "cannot be attributed", and it must fail closed rather than
    /// fall through to the old credential-only acceptance. The ordering half
    /// pins that the positional check runs after the shape check, so a bad id
    /// is refused before any evidence is read. The positional rule and the
    /// pin are covered by the corridor tests in `procs`, the pin tests in
    /// `service::core::tests::claude_pin`, and end to end in
    /// `e2e/hook_identity.rs`.
    #[farhelm_testtrace::test]
    async fn an_unattributed_claude_report_is_refused_and_changes_nothing() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session_of(&sup, "claude-session", AgentKind::Claude).await;
        assert!(
            sup.store
                .record_reported_conversation(&auth.session_id, 0, "conv-parent")
                .await
                .expect("seed the parent's reported identity"),
            "the seeded identity must land for the unchanged-assertions below to mean anything"
        );

        let reply =
            send_report_with_vendor(&sup, &auth, 90, "conv-child", ReportVendor::Claude).await;
        let Reply::Error { req_id, kind, .. } = reply else {
            panic!("an unattributed Claude report must be refused: {reply:?}");
        };
        assert_eq!(req_id, 90);
        assert_eq!(kind, ErrorKind::Conflict);

        let reply =
            send_report_with_vendor(&sup, &auth, 91, "--resume", ReportVendor::Claude).await;
        let Reply::Error { req_id, kind, .. } = reply else {
            panic!("an implausible Claude id must be refused: {reply:?}");
        };
        assert_eq!(req_id, 91);
        assert_eq!(
            kind,
            ErrorKind::InvalidRequest,
            "the shape check must answer before any attribution is attempted"
        );

        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session still exists")
                .captured_conversation
                .as_deref(),
            Some("conv-parent"),
            "a refused report must not replace the stored identity"
        );
        let state = sup.sessions.lock().await[&auth.session_id]
            .run
            .capture
            .lock()
            .expect("capture mutex poisoned")
            .clone();
        assert!(
            !matches!(state, CaptureState::Reported { .. }),
            "a refused report must not advance the in-memory capture: {state:?}"
        );
    }

    /// A report carrying a present subagent identity is rejected on every
    /// kind, while a wrong-typed identity is rejected as malformed rather
    /// than coerced to absent.
    ///
    /// Why this test matters: `agent_id` separates a foreground
    /// `SessionStart` from a delegated subagent event, and the doorway
    /// must see the raw value — checking after diagnostic sanitation
    /// could normalize an invalid marker into an allowed word. Absence
    /// (and an explicit null, which the hook forwards untouched) stays
    /// accepted: only a NAMED subagent, or a value of a shape no vendor
    /// sends, refuses.
    #[farhelm_testtrace::test]
    async fn a_report_naming_a_subagent_is_rejected_before_sanitation() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;

        for (req_id, agent_id, what) in [
            (
                76u64,
                Some(serde_json::Value::String("subagent-1".to_string())),
                "a named subagent",
            ),
            (
                77,
                Some(serde_json::json!({"id": "subagent-1"})),
                "a structured identity",
            ),
            (
                78,
                Some(serde_json::Value::from(7)),
                "a wrong-typed identity",
            ),
        ] {
            let reply = send_report_with_agent_identity(
                &sup,
                &auth,
                req_id,
                "conv-subagent",
                ReportVendor::Goose,
                agent_id,
            )
            .await;
            let Reply::Error {
                req_id: answered,
                kind,
                ..
            } = reply
            else {
                panic!("{what} must be refused: {reply:?}");
            };
            assert_eq!(kind, ErrorKind::InvalidRequest);
            assert_eq!(
                answered, req_id,
                "the refusal must answer the request that caused it"
            );
        }
        // An explicit null carries no identity and stays accepted.
        let reply = send_report_with_agent_identity(
            &sup,
            &auth,
            79,
            "conv-null-agent",
            ReportVendor::Goose,
            Some(serde_json::Value::Null),
        )
        .await;
        assert!(
            matches!(reply, Reply::Reported { req_id: 79 }),
            "a null agent identity must stay accepted: {reply:?}"
        );
        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session still exists")
                .captured_conversation
                .as_deref(),
            Some("conv-null-agent"),
            "only the accepted report may land"
        );
    }

    /// An accepted report becomes the session's resume identity, and a
    /// SECOND report replaces the first.
    ///
    /// The first half is the whole point of the mechanism: the offer the
    /// user sees, and the id a restart substitutes into the resume
    /// template, both come from the durable column this handler writes.
    /// Asserting through `session_snapshot` rather than the in-memory
    /// capture state is deliberate — the snapshot is what a restart
    /// actually reads, so it proves the write landed rather than that this
    /// process merely believes it did.
    ///
    /// The second half is the bug the design exists to fix. `/clear` and
    /// `/new` start a genuinely new conversation inside the SAME agent
    /// process; the hook fires again with a new id, and the previous one
    /// is then precisely what must never be resumed. A handler that
    /// treated the second report as a duplicate would leave farhelm
    /// offering to resume a conversation the user has already thrown away.
    #[farhelm_testtrace::test]
    async fn a_report_claims_the_resume_identity_and_a_later_one_replaces_it() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;

        let first = send_report(&sup, &auth, 67, "conv-first").await;
        assert!(
            matches!(first, Reply::Reported { req_id: 67 }),
            "a plausible report from the session's own agent must be accepted: {first:?}"
        );
        let snapshot = sup
            .session_snapshot(&auth.session_id)
            .await
            .unwrap()
            .expect("the session exists");
        assert_eq!(
            snapshot.captured_conversation.as_deref(),
            Some("conv-first")
        );
        assert_eq!(
            snapshot.restart_offer,
            RestartOffer::Resume,
            "an integrated session with a stored identity owes the user a resume offer"
        );

        let second = send_report(&sup, &auth, 68, "conv-second").await;
        assert!(
            matches!(second, Reply::Reported { req_id: 68 }),
            "a second report is a new conversation, not a duplicate request: {second:?}"
        );
        let snapshot = sup
            .session_snapshot(&auth.session_id)
            .await
            .unwrap()
            .expect("the session exists");
        assert_eq!(
            snapshot.captured_conversation.as_deref(),
            Some("conv-second"),
            "the identity the agent discarded must stop being offered"
        );
        let state = sup.sessions.lock().await[&auth.session_id]
            .run
            .capture
            .lock()
            .expect("capture mutex poisoned")
            .clone();
        assert!(
            matches!(
                &state,
                CaptureState::Reported { conversation, .. } if conversation == "conv-second"
            ),
            "and the in-memory mirror must follow the durable write: {state:?}"
        );
    }

    /// A supervisor that may not record refuses the report and changes
    /// NOTHING — not the row, not the in-memory state.
    ///
    /// `may_record` is false for a supervisor that does not hold its state
    /// directory's claim or could not read this host's boot id: it can
    /// still answer honestly from what is stored, but it has no standing
    /// to draw new conclusions. A report accepted in that state would be
    /// exactly such a conclusion. Advancing memory without the write would
    /// be worse still — `Reported` advertises `Resume`, which promises a
    /// restart there is a stored id to fill in, and there would not be.
    ///
    /// The hook may retry a dropped transport, but this is an explicit
    /// supervisor refusal after authentication and is therefore final. No
    /// supervisor task replays it; the session keeps its previous identity,
    /// if any, until a later accepted report replaces it.
    #[farhelm_testtrace::test]
    async fn a_report_is_refused_and_dropped_while_the_supervisor_is_not_recording() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;
        sup.may_record
            .store(false, std::sync::atomic::Ordering::SeqCst);

        let reply = send_report(&sup, &auth, 69, "conv-unrecorded").await;
        let Reply::Error {
            req_id,
            kind,
            message,
        } = reply
        else {
            panic!("a supervisor that may not record must refuse the report: {reply:?}");
        };
        assert_eq!(req_id, 69);
        assert_eq!(kind, ErrorKind::Internal);
        assert_eq!(message, "the supervisor is not recording right now");
        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session still exists")
                .captured_conversation,
            None,
            "nothing may be written by a supervisor with no standing to write"
        );
        let capture = sup.sessions.lock().await[&auth.session_id]
            .run
            .capture
            .lock()
            .expect("capture mutex poisoned")
            .clone();
        assert!(
            matches!(capture, CaptureState::Unclaimed),
            "and the session must hold no identity: {capture:?}"
        );
    }

    /// A report whose durable write FAILS is refused, and leaves both the
    /// row and the in-memory state exactly as they were.
    ///
    /// The invariant is the same one every capture write carries: the
    /// DURABLE write decides what is claimed, so an in-memory `Reported`
    /// installed after a failed write would advertise `RestartOffer::Resume`
    /// — a promise that a restart has a stored id to substitute — with
    /// nothing behind it. The session must instead keep its existing
    /// identity, which is precisely what not advancing achieves.
    ///
    /// Driven through the capture store-fault seam rather than a genuinely
    /// broken database, because what is under test is this handler's
    /// response to a failed write, not SQLite's behaviour. `Internal`
    /// rather than `Conflict` is the reply, because unlike a stale
    /// generation something really did malfunction.
    #[farhelm_testtrace::test]
    async fn a_report_whose_write_fails_changes_nothing_and_answers_internal() {
        let state = StateDir::new();
        let attempts: Arc<std::sync::Mutex<Vec<crate::service::CaptureWrite>>> =
            Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = Arc::clone(&attempts);
        let fault: crate::service::CaptureStoreFault = Arc::new(move |write, _id| {
            seen.lock().expect("fault log poisoned").push(write);
            Err(anyhow::anyhow!("the store is unavailable"))
        });
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            crate::service::core::SupervisorTimeouts::default(),
            crate::service::core::SupervisorSeams {
                faults: crate::service::FaultHooks {
                    capture_store_fault: Some(fault),
                    ..crate::service::FaultHooks::default()
                },
                ..crate::service::core::SupervisorSeams::default()
            },
        )
        .await
        .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;

        let reply = send_report(&sup, &auth, 70, "conv-unwritable").await;
        let Reply::Error { req_id, kind, .. } = reply else {
            panic!("a report whose write failed must be refused: {reply:?}");
        };
        assert_eq!(req_id, 70);
        assert_eq!(kind, ErrorKind::Internal);
        assert_eq!(
            attempts.lock().expect("fault log poisoned").as_slice(),
            [crate::service::CaptureWrite::Report],
            "the report's own write is the one that was attempted"
        );
        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session still exists")
                .captured_conversation,
            None,
            "a failed write must leave the column untouched"
        );
        let capture = sup.sessions.lock().await[&auth.session_id]
            .run
            .capture
            .lock()
            .expect("capture mutex poisoned")
            .clone();
        assert!(
            matches!(capture, CaptureState::Unclaimed),
            "and must not install a Reported state with nothing behind it: {capture:?}"
        );
    }

    /// A report is answered while the session's LIFECYCLE CLAIM is held by
    /// somebody else.
    ///
    /// This is the design's sharpest timing constraint, and it is invisible
    /// in the code — the report path is defined by a lock it does NOT take.
    /// Claude's hook fires at the replacement process's startup, which is
    /// inside `restart_session_named`'s claim. A report that waited on that
    /// claim would queue behind the tail of the very restart that caused it and
    /// eventually outlive the hook's bounded budget. The hook can retry a
    /// dropped transport, but it cannot recover a report that never gets an
    /// admission reply before its budget expires.
    ///
    /// Holding the claim from the test and requiring the reply BEFORE
    /// releasing it is the only way to state that as a test: a version that
    /// took the claim would deadlock here rather than fail an assertion,
    /// which is why the reply is awaited inside the guard's scope instead
    /// of after it.
    ///
    /// That deadlock is the reason for the timeout around the round trip.
    /// The regression this test exists to catch does not produce a wrong
    /// answer, it produces NO answer, and an un-timed await on it hangs the
    /// whole test binary until CI's job limit kills it with no indication
    /// of which test was at fault. The bound is deliberately generous — the
    /// path under test does no I/O beyond one SQLite write, so seconds are
    /// orders of magnitude of headroom, and nothing here is a latency
    /// assertion.
    #[farhelm_testtrace::test]
    async fn a_report_is_answered_while_the_session_lifecycle_claim_is_held() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;

        let held = sup.lifecycle_locks.claim(&auth.session_id).await;
        let reply = tokio::time::timeout(
            Duration::from_secs(30),
            send_report(&sup, &auth, 71, "conv-during-restart"),
        )
        .await
        .expect(
            "a report must not wait on the session lifecycle claim; this timing out means the \
             report path started taking it and would otherwise deadlock the suite",
        );
        assert!(
            matches!(reply, Reply::Reported { req_id: 71 }),
            "a report must not wait on the claim a restart holds: {reply:?}"
        );
        drop(held);
        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session exists")
                .captured_conversation
                .as_deref(),
            Some("conv-during-restart"),
            "and it must have written, not merely replied"
        );
    }

    /// The other half of the same rule, and the half the pure-function test
    /// cannot state: a hostile `source` driven through the REAL dispatch
    /// costs the report nothing.
    ///
    /// Sanitizing rather than refusing is a deliberate choice, and a choice
    /// is only real if something holds the other side of it. The pure test
    /// above proves the string is cleaned; it says nothing about whether
    /// the handler that cleans it also decides to reject the frame. A
    /// future reviewer looking at a field full of newlines, escapes, and
    /// four kilobytes of padding would find refusing it the obvious move —
    /// and refusing would trade a correct resume for a tidy log, on a path
    /// the vendor never retries.
    ///
    /// So the assertion is on the identity, not on the log: the report is
    /// ACCEPTED, and the conversation lands durably where a restart reads
    /// it. Whether the log line itself is clean is the pure function's
    /// business, tested without a tracing subscriber a few lines up. One
    /// value carries all three hostilities at once — a newline that would
    /// forge a log entry, an escape that would repaint a terminal, and
    /// enough bytes to blow the cap — because the property is that NONE of
    /// them can reject a report, and separate cases would only make it
    /// easier to fix one and lose the others.
    #[farhelm_testtrace::test]
    async fn a_hostile_report_source_is_sanitized_without_costing_the_report() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;

        let hostile = format!("start\nup\u{1b}[2J{}", "🙂".repeat(1024));
        let reply = send_report_with_source(&sup, &auth, 79, "conv-hostile-source", &hostile).await;
        assert!(
            matches!(reply, Reply::Reported { req_id: 79 }),
            "a diagnostic field's shape must never decide a report's fate: {reply:?}"
        );
        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session exists")
                .captured_conversation
                .as_deref(),
            Some("conv-hostile-source"),
            "and the identity must have been written, not merely acknowledged"
        );
        let capture = sup
            .sessions
            .lock()
            .await
            .get(&auth.session_id)
            .expect("the entry is still published")
            .run
            .capture
            .lock()
            .expect("capture mutex poisoned")
            .clone();
        assert!(
            matches!(
                &capture,
                CaptureState::Reported { conversation, .. } if conversation == "conv-hostile-source"
            ),
            "the in-memory mirror must follow the accepted report too: {capture:?}"
        );
    }

    /// A report that arrives before the session's entry is published is
    /// ACCEPTED, writing the durable row from the row's own generation.
    ///
    /// The gap is real and ordinary rather than a corner: Claude's hook
    /// fires at process start, which lands inside the window a create leaves
    /// between committing the reserved row and publishing the in-memory
    /// entry, and inside the equivalent window a relaunch leaves. Answering
    /// `NotFound` there would discard the report the vendor considers most
    /// reliable, and nothing would re-send it.
    ///
    /// Nothing in memory is advanced, because there is nothing to advance.
    /// The entry published afterwards does NOT read these columns — the
    /// create path mints `Unclaimed` — so the row and the mirror diverge for
    /// a while; `Supervisor::report_conversation`'s docs set out the three
    /// things that make that divergence harmless and self-correcting. The
    /// assertion is therefore on the row, which is what every decision that
    /// acts on the identity reads, a restart included.
    ///
    /// The entry is removed after seeding rather than never created,
    /// because the durable ROW is what makes the fallback possible and
    /// `reporting_session` is the one helper that seeds a row a report can
    /// legitimately claim.
    #[farhelm_testtrace::test]
    async fn a_report_during_the_publication_gap_is_written_from_the_row() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;
        sup.sessions
            .lock()
            .await
            .remove(&auth.session_id)
            .expect("test premise: the entry existed before the gap was simulated");

        let reply = send_report(&sup, &auth, 73, "conv-early").await;
        assert!(
            matches!(reply, Reply::Reported { req_id: 73 }),
            "a report arriving before publication must be accepted, not lost: {reply:?}"
        );
        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session exists")
                .captured_conversation
                .as_deref(),
            Some("conv-early"),
            "the durable row is what carries the report until an entry appears"
        );
        assert!(
            !sup.sessions.lock().await.contains_key(&auth.session_id),
            "and nothing may fabricate an entry to hold it in the meantime"
        );
    }

    /// A report from a launch the session has already moved past is
    /// refused as a CONFLICT, and changes nothing.
    ///
    /// The generation fence is what stands in for the lifecycle claim this
    /// path deliberately does not take (see
    /// `Supervisor::report_conversation`): a session's credential survives
    /// a relaunch, so a hook process that outlived the restart's kill sweep
    /// still authenticates. It simply cannot write, because the generation
    /// it belongs to is gone.
    ///
    /// `Conflict` rather than `Internal` because nothing malfunctioned —
    /// the surviving launch's own hook is the one entitled to speak for this
    /// session now. The entry is left at the OLD generation on purpose, which
    /// is exactly the state a stale hook's report is judged against.
    #[farhelm_testtrace::test]
    async fn a_report_for_a_superseded_launch_is_refused_as_a_conflict() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;
        // The row moves to generation 1 while the published entry — and so
        // the report that reads its generation — stays at 0.
        let claim = sup
            .store
            .begin_relaunch(
                &auth.session_id,
                crate::store::OfferBasis {
                    captured_conversation: None,
                    capture_ownership_version: 0,
                },
                false,
            )
            .await
            .expect("open a new generation");
        assert!(
            matches!(claim, crate::store::RelaunchDecision::Claimed(_)),
            "test premise: the relaunch must actually have opened generation 1"
        );

        let reply = send_report(&sup, &auth, 74, "conv-stale").await;
        let Reply::Error { req_id, kind, .. } = reply else {
            panic!("a report for a superseded launch must be refused: {reply:?}");
        };
        assert_eq!(req_id, 74);
        assert_eq!(kind, ErrorKind::Conflict);
        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session exists")
                .captured_conversation,
            None,
            "a fenced-out report may not reach the column"
        );
    }

    /// An ordinary ID accepts 128 bytes and rejects 129, independently of the
    /// larger report envelope needed for Pi's encoded locator.
    ///
    /// Pin both sides of this boundary rather than borrowing the envelope cap:
    /// growing that cap must not change what this plain-id fixture submits. The
    /// direction matters: a cap that refused at exactly 128 would not fail
    /// loudly anywhere — the session would simply stop being resumable the
    /// day a vendor's id format grew, and an existing identity could conceal
    /// it convincingly enough that nobody would look here.
    #[farhelm_testtrace::test]
    async fn ordinary_report_ids_keep_their_own_byte_cap() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let auth = reporting_session(&sup, "reporting-session").await;

        let at_cap = "a".repeat(128);
        let reply = send_report(&sup, &auth, 72, &at_cap).await;
        assert!(
            matches!(reply, Reply::Reported { req_id: 72 }),
            "an ordinary id of exactly 128 bytes is inside the bound: {reply:?}"
        );
        let oversized = format!("{at_cap}a");
        assert!(oversized.len() < super::super::report_files::MAX_CONVERSATION_BYTES);
        let reply = send_report(&sup, &auth, 73, &oversized).await;
        assert!(
            matches!(
                reply,
                Reply::Error {
                    req_id: 73,
                    kind: ErrorKind::InvalidRequest,
                    ..
                }
            ),
            "the larger envelope must not permit a 129-byte ordinary id: {reply:?}"
        );
        assert_eq!(
            sup.session_snapshot(&auth.session_id)
                .await
                .unwrap()
                .expect("the session exists")
                .captured_conversation
                .as_deref(),
            Some(at_cap.as_str())
        );
    }

    /// Every helm-mediated create reserves its key for the created session's
    /// lifetime. The older spawn marker is accepted without changing policy,
    /// so app and agent create/clone cannot accidentally keep permanent keys.
    #[farhelm_testtrace::test]
    async fn every_helm_create_key_has_the_created_sessions_lifetime() {
        let state = StateDir::new();
        let sup = host_supervisor(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        for (req_id, key, marked, expected) in [
            (71, "marked", true, DedupScope::SessionLifetime),
            (72, "unmarked", false, DedupScope::SessionLifetime),
        ] {
            handle_control(
                &sup,
                ControlMsg::CreateSession {
                    agent_replace: None,
                    bulk_replace: None,
                    extra_instructions: None,
                    setup_persistent_hooks: false,
                    synthetic_prompt: false,
                    prompt: None,
                    named_start: None,
                    goal_consent: None,
                    req_id,
                    cwd: state.path().to_string_lossy().into_owned(),
                    launch: Some(SessionLaunch::plain_command("agent")),
                    inherit_agent: false,
                    title: None,
                    cols: 80,
                    rows: 24,
                    intent_key: Some(key.to_string()),
                    confirm_yolo: false,
                    github_checkout: None,
                    key_lives_with_session: marked,
                    request_fingerprint: None,
                },
                ConnectionCtx {
                    panics: &mpsc::channel(1).0,
                    tx: &tx,
                    priority: &tx,
                    channels: &mut channels,
                    tasks: &mut tasks,
                },
            )
            .await;
            let reply: ControlMsg =
                serde_json::from_slice(&rx.recv().await.expect("create reply").body)
                    .expect("decode");
            assert!(
                matches!(reply, ControlMsg::SessionCreated { .. }),
                "premise: the create succeeded: {reply:?}"
            );
            assert_eq!(
                sup.store
                    .reservation(key)
                    .await
                    .unwrap()
                    .expect("the key is reserved")
                    .dedup_scope,
                expected,
                "{key}"
            );
        }
    }

    /// `RestartSession` carries a `req_id` a caller genuinely blocks on
    /// (unlike `PauseOutput`/`ResumeOutput`'s fire-and-forget precedent),
    /// so every request must produce a correlated reply — including the
    /// ones that fail. An unknown session is the cheapest such failure to
    /// drive end to end, and the one whose classification a client acts on
    /// differently (a 404 rather than a retryable error).
    ///
    /// The reply is awaited via the handler's own `JoinSet` rather than
    /// read immediately: this arm is spawned (a restart can run a
    /// multi-second kill sweep), so a `try_recv` straight after the call
    /// would race the task rather than test it.
    #[farhelm_testtrace::test]
    async fn restart_of_an_unknown_session_replies_not_found() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor construction does not touch the launch shim");
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();

        handle_control(
            &sup,
            ControlMsg::RestartSession {
                expected_agent_instance: None,
                bulk: false,
                extra_instructions: None,
                setup_persistent_hooks: Default::default(),
                named_start: None,
                goal_consent: None,
                req_id: 5,
                session_id: "no-such-session".to_string(),
                stop_if_running: false,
                with: None,
                expected_launch: None,
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;
        while tasks.join_next().await.is_some() {}

        let reply = rx.try_recv().expect("a reply must have been sent");
        let decoded: ControlMsg = serde_json::from_slice(&reply.body).unwrap();
        let ControlMsg::Error {
            req_id,
            kind,
            message,
            ..
        } = decoded
        else {
            panic!("expected an Error reply, got {decoded:?}");
        };
        assert_eq!(req_id, 5);
        assert_eq!(kind, ErrorKind::NotFound);
        assert!(
            message.contains("no-such-session"),
            "the refusal names what was not found: {message}"
        );
    }

    /// A small complete checkout payload for byte-accounting tests. Paths
    /// are inert strings; dispatcher tests replace them with an owned root
    /// so absence of allocation is observed on a real filesystem.
    fn checkout_size_fixture() -> ResolvedGithubCheckout {
        ResolvedGithubCheckout {
            client_identity: "original-request".into(),
            agent_wrapper_supplied: false,
            wrapper_approved: false,
            repo: farhelm_proto::parse_github_repo("acme/bar").unwrap(),
            root: "/checkouts".into(),
            post_clone: None,
            claude_trust: false,
            keep_spare: false,
            preview: farhelm_proto::CheckoutPreviewBinding {
                canonical_root: "/checkouts".into(),
                basename: "bar-1".into(),
                cwd: "/checkouts/bar-1".into(),
                config_revision: 1,
            },
        }
    }

    /// Each path and hook limit is inclusive and independent of the total.
    /// Multibyte paths establish byte rather than character accounting; hook
    /// refusal must not disclose command content. Identity escaping must also
    /// consume budget because storage keeps the whole snapshot.
    #[test]
    fn fresh_checkout_field_limits_cover_paths_hook_and_encoded_identity() {
        for field in 0..4 {
            let mut checkout = checkout_size_fixture();
            let value = match field {
                0 => &mut checkout.root,
                1 => &mut checkout.preview.canonical_root,
                2 => &mut checkout.preview.basename,
                _ => &mut checkout.preview.cwd,
            };
            *value = "é".repeat(2048);
            assert!(validate_checkout_fields(&checkout).is_ok());
            let value = match field {
                0 => &mut checkout.root,
                1 => &mut checkout.preview.canonical_root,
                2 => &mut checkout.preview.basename,
                _ => &mut checkout.preview.cwd,
            };
            value.push('x');
            assert!(
                validate_checkout_fields(&checkout)
                    .unwrap_err()
                    .contains("4096-byte")
            );
        }
        let mut checkout = checkout_size_fixture();
        checkout.post_clone = Some("x".repeat(16 * 1024));
        assert!(validate_checkout_fields(&checkout).is_ok());
        checkout.post_clone.as_mut().unwrap().push('x');
        assert_eq!(
            validate_checkout_fields(&checkout).unwrap_err(),
            "managed checkout post-clone command exceeds the 16384-byte limit"
        );

        checkout.post_clone = None;
        checkout.client_identity = "\"".repeat(CREATE_FIELD_CAP / 2);
        assert!(checkout.client_identity.len() < CREATE_FIELD_CAP);
        assert!(
            validate_checkout_fields(&checkout)
                .unwrap_err()
                .contains("65536-byte")
        );
        checkout.client_identity.clear();
        assert!(
            validate_checkout_fields(&checkout)
                .unwrap_err()
                .contains("nonempty")
        );
    }

    /// Why this matters: a request fingerprint replaces the resolved fields
    /// as what a keyed retry is compared by, and a fresh checkout's
    /// reconciliation decodes those fields from the stored fingerprint, so
    /// the two must never meet in one reservation. Agent creates never carry
    /// a checkout, so the combination can only be a malformed request.
    ///
    /// Spec: a keyed create carrying both a well-formed request fingerprint
    /// and a fresh checkout is refused as an invalid request before anything
    /// is reserved or allocated.
    #[farhelm_testtrace::test]
    async fn a_request_fingerprint_beside_a_fresh_checkout_is_refused() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        handle_control(
            &sup,
            ControlMsg::CreateSession {
                agent_replace: None,
                bulk_replace: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                named_start: None,
                goal_consent: None,
                req_id: 98,
                inherit_agent: false,
                cwd: String::new(),
                launch: Some(farhelm_proto::SessionLaunch::plain_command("agent")),
                title: None,
                cols: 80,
                rows: 24,
                intent_key: Some("checkout-and-fingerprint".into()),
                confirm_yolo: false,
                github_checkout: Some(checkout_size_fixture()),
                key_lives_with_session: false,
                request_fingerprint: Some("c".repeat(64)),
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut ConnectionChannels::default(),
                tasks: &mut tokio::task::JoinSet::new(),
            },
        )
        .await;
        let reply: ControlMsg = serde_json::from_slice(&rx.try_recv().unwrap().body).unwrap();
        assert!(matches!(reply, ControlMsg::Error {
            req_id: 98, kind: ErrorKind::InvalidRequest, message,
            ..
        } if message.contains("request fingerprint and a managed checkout")));
        assert!(
            sup.store
                .reservation("checkout-and-fingerprint")
                .await
                .unwrap()
                .is_none()
        );
    }

    /// A checkout and a launch that each fit separately must still share one
    /// allowance. Drive admission with a real empty root and keyed create:
    /// refusal must precede reservation, allocation and session publication.
    #[farhelm_testtrace::test]
    async fn fresh_checkout_total_cap_precedes_reservation_and_allocation() {
        let state = StateDir::new();
        let root = tempfile::tempdir().unwrap();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let mut checkout = checkout_size_fixture();
        checkout.root = root.path().canonicalize().unwrap().to_str().unwrap().into();
        checkout.preview.canonical_root = checkout.root.clone();
        checkout.preview.cwd = format!("{}/bar-1", checkout.root);
        let checkout_bytes = validate_checkout_fields(&checkout).unwrap();
        let invocation = "x".repeat(CREATE_FIELD_CAP - checkout_bytes + 1);
        assert!(invocation.len() < CREATE_FIELD_CAP);
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
        assert!(
            sup.store
                .reservation("oversized-checkout")
                .await
                .unwrap()
                .is_none()
        );
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        handle_control(
            &sup,
            ControlMsg::CreateSession {
                agent_replace: None,
                bulk_replace: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                named_start: None,
                goal_consent: None,
                req_id: 97,
                inherit_agent: false,
                cwd: String::new(),
                launch: Some(farhelm_proto::SessionLaunch::plain_command(invocation)),
                title: None,
                cols: 80,
                rows: 24,
                intent_key: Some("oversized-checkout".into()),
                confirm_yolo: false,
                github_checkout: Some(checkout),
                key_lives_with_session: false,
                request_fingerprint: None,
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut ConnectionChannels::default(),
                tasks: &mut tokio::task::JoinSet::new(),
            },
        )
        .await;
        let reply: ControlMsg =
            serde_json::from_slice(&recv_create_reply(&mut rx).await.body).unwrap();
        assert!(matches!(reply, ControlMsg::Error {
            req_id: 97, kind: ErrorKind::InvalidRequest, message,
            ..
        } if message.contains("65536-byte limit")));
        assert!(
            sup.store
                .reservation("oversized-checkout")
                .await
                .unwrap()
                .is_none()
        );
        assert!(sup.sessions.lock().await.is_empty());
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    }

    /// The pre-side-effect half of the `CREATE_FIELD_CAP` guard: a request
    /// whose fields already exceed the cap must be rejected — with an
    /// `Error` reply correlated to its `req_id` and naming the cap — before
    /// `create_session` ever runs, so no session is left behind for a
    /// caller who was told the request failed. Drives the real
    /// `handle_control` dispatcher (not just the cap arithmetic in
    /// isolation) against a real `Supervisor`, since the invariant this
    /// protects is about what happens at the call site.
    #[farhelm_testtrace::test]
    async fn create_session_over_field_cap_is_rejected_before_any_side_effect() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor construction does not touch the launch shim");
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        let req_id = 99;

        handle_control(
            &sup,
            ControlMsg::CreateSession {
                agent_replace: None,
                bulk_replace: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                named_start: None,
                goal_consent: None,
                req_id,
                inherit_agent: false,
                cwd: "x".repeat(CREATE_FIELD_CAP),
                launch: Some(farhelm_proto::SessionLaunch::plain_command(
                    "agent".to_string(),
                )),
                title: None,
                cols: 80,
                rows: 24,
                intent_key: None,
                confirm_yolo: false,
                github_checkout: None,
                key_lives_with_session: false,
                request_fingerprint: None,
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;

        let reply = recv_create_reply(&mut rx).await;
        let decoded: ControlMsg = serde_json::from_slice(&reply.body).unwrap();
        let ControlMsg::Error {
            req_id: got_req_id,
            message,
            kind,
            ..
        } = decoded
        else {
            panic!("expected ControlMsg::Error, got {decoded:?}");
        };
        assert_eq!(got_req_id, req_id);
        assert!(
            message.contains(&CREATE_FIELD_CAP.to_string()),
            "error message must name the limit that was exceeded: {message}"
        );
        assert_eq!(
            kind,
            ErrorKind::InvalidRequest,
            "an oversized request is the caller's mistake, not a server fault"
        );
        assert!(
            sup.sessions.lock().await.is_empty(),
            "a rejected request must create nothing"
        );
    }

    /// An intent key that could never do its job is refused at the edge,
    /// before it can reach the durable reservation
    /// table (`INTENT_KEY_CAP`).
    ///
    /// The empty key is the one worth spelling out: accepted, it would
    /// collapse every create from a client that forgot to fill the field
    /// into a single intent — the second such create would replay the
    /// first's session instead of making its own.
    /// Checking each key directly includes settled failures, which the
    /// pending-reservation list omits despite their retained storage.
    #[farhelm_testtrace::test]
    async fn a_degenerate_intent_key_is_rejected_before_anything_is_stored() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();

        // Every refusal shape, including the boundary either side of the
        // cap and a multibyte key whose CHARACTER count is comfortably
        // under it — the cap is bytes, because bytes are what the row
        // costs, and a char-counted cap would let a four-byte-per-char key
        // store four times the intended maximum.
        let over_by_one_char = "\u{1f600}".repeat(INTENT_KEY_CAP / 4 + 1);
        assert!(
            over_by_one_char.chars().count() < INTENT_KEY_CAP,
            "test fixture: this key is over the cap only when counted in bytes"
        );
        for (req_id, key) in [
            (1u64, String::new()),
            (2, "k".repeat(INTENT_KEY_CAP + 1)),
            (3, over_by_one_char),
        ] {
            handle_control(
                &sup,
                ControlMsg::CreateSession {
                    agent_replace: None,
                    bulk_replace: None,
                    extra_instructions: None,
                    setup_persistent_hooks: false,
                    synthetic_prompt: false,
                    prompt: None,
                    named_start: None,
                    goal_consent: None,
                    req_id,
                    inherit_agent: false,
                    cwd: "/".to_string(),
                    launch: Some(farhelm_proto::SessionLaunch::plain_command(
                        "agent".to_string(),
                    )),
                    title: None,
                    cols: 80,
                    rows: 24,
                    intent_key: Some(key.clone()),
                    confirm_yolo: false,
                    github_checkout: None,
                    key_lives_with_session: false,
                    request_fingerprint: None,
                },
                ConnectionCtx {
                    panics: &mpsc::channel(1).0,
                    tx: &tx,
                    priority: &tx,
                    channels: &mut channels,
                    tasks: &mut tasks,
                },
            )
            .await;
            let frame = rx.try_recv().expect("a reply must have been sent");
            let decoded: ControlMsg = serde_json::from_slice(&frame.body).expect("decode");
            let ControlMsg::Error { kind, message, .. } = decoded else {
                panic!("a degenerate intent key must be refused: {decoded:?}");
            };
            assert_eq!(kind, ErrorKind::InvalidRequest);
            assert!(
                message.contains("intent key"),
                "the refusal must name what was wrong: {message}"
            );
            assert!(
                sup.store
                    .reservation(&key)
                    .await
                    .expect("read refused key")
                    .is_none(),
                "a refused key must leave no reservation, including a settled failure"
            );
        }
        assert!(
            sup.store.load_all().await.expect("load").is_empty(),
            "a refused request must not have reached the store at all"
        );
        assert!(
            sup.store
                .pending_reservations()
                .await
                .expect("reservations")
                .is_empty(),
            "and must not have left a reservation either — a key refused at the edge is not \
             spent, so a corrected retry with the same key must still be able to use it"
        );
        // A key EXACTLY at the cap is accepted, which is what makes the
        // refusals above a boundary rather than a vague limit. It fails on
        // the working directory instead, well past the key check.
        handle_control(
            &sup,
            ControlMsg::CreateSession {
                agent_replace: None,
                bulk_replace: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                named_start: None,
                goal_consent: None,
                req_id: 4,
                inherit_agent: false,
                cwd: "/nonexistent/definitely/not/here".to_string(),
                launch: Some(farhelm_proto::SessionLaunch::plain_command(
                    "agent".to_string(),
                )),
                title: None,
                cols: 80,
                rows: 24,
                intent_key: Some("k".repeat(INTENT_KEY_CAP)),
                confirm_yolo: false,
                github_checkout: None,
                key_lives_with_session: false,
                request_fingerprint: None,
            },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;
        let frame = recv_create_reply(&mut rx).await;
        let decoded: ControlMsg = serde_json::from_slice(&frame.body).expect("decode");
        let ControlMsg::Error { message, .. } = decoded else {
            panic!("expected the cwd refusal: {decoded:?}");
        };
        assert!(
            message.contains("working directory"),
            "a key at exactly the cap must be accepted and the request judged on its merits: \
             {message}"
        );
    }

    /// A command launch's resume command is bounded on BOTH axes, before it
    /// can reach the reservation row that stores a copy of it.
    ///
    /// Two independent limits because they fail independently: a resume
    /// command of a few enormous arguments is caught by the shared byte cap
    /// (which the whole launch counts against, alongside cwd and title),
    /// while one of very many tiny arguments costs almost no bytes and is
    /// caught by the element cap. Either shape unbounded is a stored
    /// write sized by the request.
    /// Each refusal has its own key and must leave no reservation in any
    /// state; a settled failure is absent from the pending-only query.
    #[farhelm_testtrace::test]
    async fn an_oversized_resume_command_is_refused_before_anything_is_stored() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();

        for (req_id, filler, expected) in [
            (1u64, "x".repeat(CREATE_FIELD_CAP), "exceeding the"),
            (
                2,
                "x ".repeat(farhelm_proto::RESUME_TEMPLATE_ELEMENT_CAP),
                "word limit",
            ),
        ] {
            let resume = format!("claude {filler} {{conversation}} {{farhelm_args}}");
            let key = format!("oversized-resume-{req_id}");
            handle_control(
                &sup,
                ControlMsg::CreateSession {
                    agent_replace: None,
                    bulk_replace: None,
                    extra_instructions: None,
                    setup_persistent_hooks: false,
                    synthetic_prompt: false,
                    prompt: None,
                    named_start: None,
                    goal_consent: None,
                    req_id,
                    inherit_agent: false,
                    cwd: "/".to_string(),
                    launch: Some(SessionLaunch::Command(farhelm_proto::CommandLaunch {
                        custom_agent: None,
                        command: "claude {farhelm_args}".to_string(),
                        yolo: false,
                        agent: Some(LaunchHarness::Claude),
                        resume: Some(resume),
                    })),
                    title: None,
                    cols: 80,
                    rows: 24,
                    intent_key: Some(key.clone()),
                    confirm_yolo: false,
                    github_checkout: None,
                    key_lives_with_session: false,
                    request_fingerprint: None,
                },
                ConnectionCtx {
                    panics: &mpsc::channel(1).0,
                    tx: &tx,
                    priority: &tx,
                    channels: &mut channels,
                    tasks: &mut tasks,
                },
            )
            .await;
            let frame = recv_create_reply(&mut rx).await;
            let decoded: ControlMsg = serde_json::from_slice(&frame.body).expect("decode");
            let ControlMsg::Error { kind, message, .. } = decoded else {
                panic!("an oversized resume template must be refused: {decoded:?}");
            };
            assert_eq!(kind, ErrorKind::InvalidRequest);
            assert!(
                message.contains(expected),
                "the refusal must name the limit that was exceeded: {message}"
            );
            assert!(
                sup.store
                    .reservation(&key)
                    .await
                    .expect("read refused key")
                    .is_none(),
                "an oversized resume must leave no reservation, including a settled failure"
            );
        }
        assert!(
            sup.store.load_all().await.expect("load").is_empty()
                && sup
                    .store
                    .pending_reservations()
                    .await
                    .expect("reservations")
                    .is_empty(),
            "neither refusal may have written anything"
        );
    }

    /// Call-site regression: drives `handle_control` itself, not
    /// `reply_frame` in isolation. There is no byte budget in
    /// `listing::list_all` any more — the wire protocol dropped pagination
    /// entirely (`LIST_SESSIONS_CAP` is a ROW cap, not a size one) — so an
    /// oversized reply is caught only where it always could be: at
    /// `reply_frame`'s own encode-and-check backstop, which
    /// `reply_frame_substitutes_error_for_oversized_reply` in
    /// `connection`'s tests pins directly. This test pins the same
    /// defusal through the REAL call site (`handle_list_sessions` ->
    /// `send_reply` -> `reply_frame`) with a fixture that is not
    /// contrived to hit a cap that no longer exists — a single session
    /// whose title alone exceeds `MAX_FRAME_LEN` is already enough. It
    /// also proves the refusal is scoped to its own request: a second,
    /// ordinary request on the same connection (same `tx`) must still get
    /// an honest reply.
    #[farhelm_testtrace::test]
    async fn list_sessions_call_site_refuses_a_record_too_large_to_fit_alone() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor construction does not touch the launch shim");

        // Populate the session map directly with fake data, sidestepping
        // hosts and launches entirely: only the size-driven reply behavior at
        // the ListSessions call site is under test here.
        sup.sessions.lock().await.insert(
            "s1".to_string(),
            Arc::new(SessionEntry {
                info: SessionInfo {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    terminal_missing: false,
                    screen_yolo: false,
                    launch_order: farhelm_proto::LaunchOrder::Known(0),
                    permission_summary: None,
                    claude_trust_prompt: false,
                    unknown_authoritative: false,
                    workspace_trust_prompt: false,
                    unsaved_conversation: None,
                    restart_settling: false,
                    has_background_work: false,
                    background_work_unknown: false,
                    agent_kind: farhelm_proto::AgentKind::Generic,
                    id: "s1".to_string(),
                    title: "x".repeat(farhelm_proto::MAX_FRAME_LEN as usize),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: None,
                    cwd: "/tmp".to_string(),
                    canonical_cwd: None,
                    invocation: "agent".to_string(),
                    launch: farhelm_proto::SessionLaunch::plain_command("agent"),
                    status: SessionStatus::default(),
                    annotation: None,
                    restart_offer: RestartOffer::default(),
                    tabs: Vec::new(),
                    github_repo: None,
                    working_copy: None,
                    notifications: Vec::new(),
                },
                terminal: Some(super::super::core::tests::a_terminal()),
                direct: None,
                run: RunCells {
                    failed_before_host: false,
                    leftover_child: None,
                    previous_gone_conversation: None,
                    previous_prompts: None,
                    recovery: Default::default(),
                    launch_boot_ended: false,
                    launch_reads_settled: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                    launch_cleanup_done: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                    launch_error: Arc::new(std::sync::Mutex::new(None)),
                    outcome: Arc::new(std::sync::Mutex::new(LastOutcome::Running)),
                    first_input: Arc::new(std::sync::Mutex::new(None)),
                    handoff_seen: crate::service::core::hook_flag(true),
                    capture: Arc::new(std::sync::Mutex::new(CaptureState::Unclaimed)),
                    tracking_skip: None,
                    hooked: crate::service::core::hook_flag(false),
                    hook_warned: crate::service::core::hook_flag(false),
                    activity: crate::service::ticker::ActivitySample::unsampled(),
                },
                session: SessionCells {
                    duplicate_terminals: Default::default(),
                    unread_tabs: Default::default(),
                    last_activity_at: crate::service::core::activity_stamp(1_700_000_000),
                    last_work_started_at: crate::service::core::activity_stamp(1_700_000_000_000),
                    notifications: crate::service::core::notification_cell(),
                    held_activity_at: crate::service::core::held_activity_cell(),
                    host_tabs: crate::service::core::host_tab_cell(Vec::new()),
                },
                snapshot: IntegrationSnapshot {
                    custom_reporting: None,
                    restart_compatibility_refusal: None,
                    kind: AgentKind::Generic,
                    wrapper_prefix_words: 0,
                    resume_template: None,
                },
                canonical_cwd: None,
                generation: 0,
                agent_instance: None,
                scope: None,
            }),
        );

        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();

        handle_control(
            &sup,
            ControlMsg::ListSessions { req_id: 1 },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;
        // `ListSessions` is now spawned onto its own task (see that arm's
        // own comment on why), so `handle_control`'s `.await` above only
        // proves the request was ACCEPTED, not that the reply has been
        // sent yet — an immediate `try_recv` would be a race against the
        // spawned task's own listing. `recv().await`, bounded by
        // a timeout so a genuine regression fails fast instead of hanging
        // the test suite, is what actually waits for it.
        let reply = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .expect("spawned ListSessions handler never replied")
            .expect("reply channel closed before a reply arrived");
        let decoded: ControlMsg = serde_json::from_slice(&reply.body).unwrap();
        let ControlMsg::Error {
            req_id,
            message,
            kind,
            ..
        } = decoded
        else {
            panic!("expected a refusal ControlMsg::Error, got {decoded:?}");
        };
        assert_eq!(req_id, 1);
        assert_eq!(kind, ErrorKind::Internal);
        // The backstop speaks in frame terms, not session terms: it sees
        // an encoded reply, not the row that made it too big. What matters
        // is that the caller gets an explicit refusal rather than a
        // silently dropped or truncated list.
        assert!(
            message.contains("frame limit"),
            "the refusal must say the reply exceeded the frame limit: {message}"
        );

        // Clear the oversized fixture and send a normal request through
        // the SAME tx: a healthy reply here is what proves the earlier
        // substitution was scoped to its one request. Clearing only
        // AFTER the first reply was actually received (not merely after
        // the request was accepted) keeps this ordering deliberate rather
        // than racing the first spawned task's still-in-flight listing.
        sup.sessions.lock().await.clear();
        handle_control(
            &sup,
            ControlMsg::ListSessions { req_id: 2 },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;
        let reply2 = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .expect("spawned ListSessions handler never replied a second time")
            .expect("reply channel closed before a second reply arrived");
        let decoded2: ControlMsg = serde_json::from_slice(&reply2.body).unwrap();
        let ControlMsg::SessionList {
            req_id,
            sessions,
            truncated,
            ..
        } = decoded2
        else {
            panic!("expected a normal ControlMsg::SessionList, got {decoded2:?}");
        };
        assert_eq!(req_id, 2);
        assert!(sessions.is_empty());
        assert!(!truncated);
    }

    /// Production call-site coverage for `LIST_SESSIONS_CAP`: seeding one
    /// session past it must come back as EXACTLY `LIST_SESSIONS_CAP` rows,
    /// `truncated: true`, and — because the ordering contract
    /// (`listing::list_order_key`) keeps the newest and drops the oldest —
    /// missing precisely the session created first. `fake_entry` gives
    /// every entry a synthetic, terminal-less (`terminal: None`) fixture:
    /// real terminal hosts would add launch work without testing the cap.
    #[farhelm_testtrace::test]
    async fn list_sessions_honors_the_session_cap_at_the_handler_level() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor construction does not touch the launch shim");

        {
            let mut sessions = sup.sessions.lock().await;
            // created_at ascending with the loop index: s0 is the OLDEST
            // and therefore the one row the cap must drop.
            for i in 0..farhelm_proto::LIST_SESSIONS_CAP + 1 {
                let id = format!("s{i}");
                sessions.insert(id.clone(), fake_entry(&id, 1_700_000_000 + i as i64));
            }
        }

        let (sessions, truncated) = list_sessions(&sup, 1).await;
        assert_eq!(
            sessions.len(),
            farhelm_proto::LIST_SESSIONS_CAP,
            "the cap must win over the full count at the real handler call site"
        );
        assert!(
            truncated,
            "one session past the cap must be reported as a cut"
        );
        assert!(
            !sessions.iter().any(|s| s.id == "s0"),
            "the OLDEST session must be the one the cap drops"
        );
    }

    /// A terminal-less, synthetic session entry for the ordering tests
    /// below — real host/launch machinery is irrelevant to REPLY ORDER, so
    /// every fixture here skips it the same way
    /// `list_sessions_honors_the_session_cap_at_the_handler_level`'s
    /// fixtures do (`terminal: None`, decided by `session_status` without
    /// any terminal).
    fn fake_entry(id: &str, created_at: i64) -> Arc<SessionEntry> {
        Arc::new(SessionEntry {
            info: SessionInfo {
                agent_instance: None,
                tracking_skip: None,
                persistent_hook_setup: Default::default(),
                terminal_missing: false,
                screen_yolo: false,
                launch_order: farhelm_proto::LaunchOrder::Known(0),
                permission_summary: None,
                claude_trust_prompt: false,
                unknown_authoritative: false,
                workspace_trust_prompt: false,
                unsaved_conversation: None,
                restart_settling: false,
                has_background_work: false,
                background_work_unknown: false,
                agent_kind: farhelm_proto::AgentKind::Generic,
                id: id.to_string(),
                title: "t".to_string(),
                created_at,
                last_activity_at: created_at,
                last_work_started_at: 0,
                creation_seq: None,
                cwd: "/tmp".to_string(),
                canonical_cwd: None,
                invocation: "agent".to_string(),
                launch: farhelm_proto::SessionLaunch::plain_command("agent"),
                status: SessionStatus::default(),
                annotation: None,
                restart_offer: RestartOffer::default(),
                tabs: Vec::new(),
                github_repo: None,
                working_copy: None,
                notifications: Vec::new(),
            },
            terminal: None,
            direct: None,
            run: RunCells {
                failed_before_host: false,
                leftover_child: None,
                previous_gone_conversation: None,
                previous_prompts: None,
                recovery: Default::default(),
                launch_boot_ended: false,
                launch_reads_settled: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                launch_cleanup_done: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                launch_error: Arc::new(std::sync::Mutex::new(None)),
                outcome: Arc::new(std::sync::Mutex::new(LastOutcome::Running)),
                first_input: Arc::new(std::sync::Mutex::new(None)),
                handoff_seen: crate::service::core::hook_flag(true),
                capture: Arc::new(std::sync::Mutex::new(CaptureState::Unclaimed)),
                tracking_skip: None,
                hooked: crate::service::core::hook_flag(false),
                hook_warned: crate::service::core::hook_flag(false),
                activity: crate::service::ticker::ActivitySample::unsampled(),
            },
            session: SessionCells {
                duplicate_terminals: Default::default(),
                unread_tabs: Default::default(),
                last_activity_at: crate::service::core::activity_stamp(created_at),
                last_work_started_at: crate::service::core::activity_stamp(
                    created_at.saturating_mul(1_000),
                ),
                notifications: crate::service::core::notification_cell(),
                held_activity_at: crate::service::core::held_activity_cell(),
                host_tabs: crate::service::core::host_tab_cell(Vec::new()),
            },
            snapshot: IntegrationSnapshot {
                custom_reporting: None,
                restart_compatibility_refusal: None,
                kind: AgentKind::Generic,
                wrapper_prefix_words: 0,
                resume_template: None,
            },
            canonical_cwd: None,
            generation: 0,
            agent_instance: None,
            scope: None,
        })
    }

    /// Send one `ListSessions` request through the real `handle_control`
    /// dispatch and wait for its (spawned) reply — every ordering test
    /// below sends at least one such request, so the
    /// request/spawn/timeout/decode boilerplate lives here once rather
    /// than once per test. There is no page walk any more: a `ListSessions`
    /// reply is the WHOLE capped list in one shot, so this returns the
    /// sessions it carried and whether the cap cut any of them.
    async fn list_sessions(sup: &Arc<Supervisor>, req_id: u64) -> (Vec<SessionInfo>, bool) {
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        handle_control(
            sup,
            ControlMsg::ListSessions { req_id },
            ConnectionCtx {
                panics: &mpsc::channel(1).0,
                tx: &tx,
                priority: &tx,
                channels: &mut channels,
                tasks: &mut tasks,
            },
        )
        .await;
        let reply = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .expect("spawned ListSessions handler never replied")
            .expect("reply channel closed before a reply arrived");
        let decoded: ControlMsg = serde_json::from_slice(&reply.body).unwrap();
        let ControlMsg::SessionList {
            sessions,
            truncated,
            ..
        } = decoded
        else {
            panic!("expected ControlMsg::SessionList, got {decoded:?}");
        };
        (sessions, truncated)
    }

    /// The protocol's headline ordering guarantee, through a REAL
    /// `ListSessions` reply rather than `listing::order_and_cut` in
    /// isolation: newest-first by `created_at`, id ascending on ties,
    /// across a set spanning several distinct `created_at` values (so both
    /// halves of the ordering key are exercised, not just the tiebreak).
    /// Ids are zero-padded (`s00`..`s11`) specifically so their STRING
    /// order matches their NUMERIC order, which is what lets this test's
    /// expected sequence be written out by hand without a second,
    /// independent sort to compare against — the tiebreak direction itself
    /// is exercised, and separately pinned, by
    /// `list_sessions_same_created_at_tiebreaks_ascending_by_id` below.
    #[farhelm_testtrace::test]
    async fn list_sessions_replies_in_creation_order_newest_first() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor construction does not touch the launch shim");

        // Three sessions per `created_at` bucket, four buckets: descending
        // creation order puts the HIGHEST-numbered bucket (and, within it,
        // the lowest ids) first.
        {
            let mut sessions = sup.sessions.lock().await;
            for i in 0..12 {
                let id = format!("s{i:02}");
                let created_at = 1_000 + i / 3;
                sessions.insert(id.clone(), fake_entry(&id, created_at));
            }
        }
        let expected: Vec<&str> = vec![
            "s09", "s10", "s11", "s06", "s07", "s08", "s03", "s04", "s05", "s00", "s01", "s02",
        ];

        let (sessions, truncated) = list_sessions(&sup, 1).await;
        assert!(!truncated, "twelve sessions never approach the cap");
        assert_eq!(
            sessions.into_iter().map(|s| s.id).collect::<Vec<_>>(),
            expected,
            "the reply must be ordered newest-first exactly, with no duplicates and no gaps"
        );
    }

    /// The order's tiebreak direction, pinned in isolation: three sessions
    /// sharing one `created_at` must come back ascending by id.
    #[farhelm_testtrace::test]
    async fn list_sessions_same_created_at_tiebreaks_ascending_by_id() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor construction does not touch the launch shim");
        {
            let mut sessions = sup.sessions.lock().await;
            for id in ["sC", "sA", "sB"] {
                sessions.insert(id.to_string(), fake_entry(id, 1_700_000_000));
            }
        }
        let (sessions, truncated) = list_sessions(&sup, 1).await;
        assert!(!truncated);
        assert_eq!(
            sessions.into_iter().map(|s| s.id).collect::<Vec<_>>(),
            vec!["sA".to_string(), "sB".to_string(), "sC".to_string()],
            "sessions sharing one created_at must tiebreak ascending by id"
        );
    }

    // Interleaved create/delete mid-walk, a resume cursor from a deleted
    // session, an all-unseen-deleted continuation, and the byte-budget
    // cut/resume tests that used to live here all tested PAGE-WALK
    // behavior — cursors, `limit`, a byte budget mid-list — that no longer
    // exists: a `ListSessions` reply is now the whole capped list in one
    // shot, so there is no walk to interleave a mutation into and no
    // budget to force a mid-page cut. Deleted rather than adapted.

    // ---------------------------------------------------------------------
    // A busy host: every management slot held, seen through one connection
    // ---------------------------------------------------------------------

    /// The session id the busy-host fixture's parked Stops name. No such
    /// session exists; the Stops only ever reach its lifecycle claim.
    const BUSY_STOP_TARGET: &str = "busy-host-stop-target";

    /// Bound a frozen reader or cleanup without relying on elapsed time for readiness.
    const BUSY_HOST_WAIT: Duration = Duration::from_secs(20);

    /// One real multiplexed connection with a post-replay typing oracle (the
    /// agent's stand-in host records the input it is written) and all
    /// management slots held by Stops parked on their own lifecycle claim.
    ///
    /// The connection task and state remain owned outside assertion tasks. A
    /// failed assertion therefore cannot drop the fixture before async teardown
    /// releases the waits, drains the connection and settles its owned server.
    struct BusyHost {
        sup: Arc<Supervisor>,
        reader: FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        writer: FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
        server: Option<tokio::task::JoinHandle<anyhow::Result<()>>>,
        stop_claim: Option<super::super::core::KeyedGuard>,
        replies: Vec<ControlMsg>,
        /// The agent's stand-in host: what it has been written is the typing
        /// oracle. Kept until the fixture is dropped, which ends it.
        agent_host: crate::hosts::terminal::test_host::TestHost,
        /// Bytes of output frames channel 1 received, bounded.
        output_bytes: usize,
        replay_complete: bool,
        // Channel 2 belongs to the candidate, never the independent typing oracle.
        secondary_replayed: bool,
        secondary_bytes: u64,
        /// Optional contention keys included in failures while their guards live.
        contention: Option<(String, String)>,
        // Removed once the owned connection and its attachments have settled.
        _state: StateDir,
    }

    /// These tests receive one small grid catch-up and a handful of control
    /// replies. A runaway peer should fail with bounded retained state rather
    /// than grow this fixture indefinitely while an otherwise healthy stream
    /// defeats a timeout.
    const BUSY_HOST_OUTPUT_LIMIT: usize = 64 * 1024;
    const BUSY_HOST_REPLY_LIMIT: usize = 128;

    impl BusyHost {
        /// Establish post-replay typing, then saturate admission with real Stops.
        /// Setup assertions run with a separately retained fixture owner so their
        /// failure still closes and joins the connection before StateDir cleanup.
        async fn new() -> Self {
            let shared = Arc::new(tokio::sync::Mutex::new(Self::uninitialized().await));
            let setup = tokio::spawn({
                let shared = Arc::clone(&shared);
                async move { shared.lock().await.initialize().await }
            })
            .await;
            if let Err(error) = setup {
                let closed = shared.lock().await.finish().await;
                if let Err(cleanup) = closed {
                    eprintln!("busy-host setup cleanup also failed: {cleanup:#}");
                }
                if error.is_panic() {
                    std::panic::resume_unwind(error.into_panic());
                }
                panic!("busy-host setup task was cancelled: {error}");
            }
            Arc::try_unwrap(shared)
                .unwrap_or_else(|_| panic!("the settled setup must release its fixture reference"))
                .into_inner()
        }

        /// Construct resource ownership before protocol assertions can fail.
        /// Before the connection is spawned, the stand-in host and StateDir are
        /// the only resources; after spawn, there is no await before storing
        /// its JoinHandle.
        async fn uninitialized() -> Self {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .expect("supervisor");
            let id = uuid::Uuid::new_v4().to_string();
            let (host, agent_host) = crate::hosts::terminal::test_host::adopt_test_host(None).await;
            let mut entry = entry_with(Some(host), LastOutcome::Running);
            entry.info.id = id;
            sup.sessions
                .lock()
                .await
                .insert(entry.info.id.clone(), Arc::new(entry));
            let (client_side, server_side) = tokio::io::duplex(1 << 20);
            let server_sup = Arc::clone(&sup);
            let server = tokio::spawn(async move {
                super::super::connection::handle_connection(server_sup, server_side).await
            });
            let (read_half, write_half) = tokio::io::split(client_side);
            Self {
                sup,
                reader: FrameReader::new(read_half),
                writer: FrameWriter::new(write_half),
                server: Some(server),
                stop_claim: None,
                replies: Vec::new(),
                agent_host,
                output_bytes: 0,
                replay_complete: false,
                secondary_replayed: false,
                secondary_bytes: 0,
                contention: None,
                _state: state,
            }
        }

        /// Use this fixture's own post-replay attachment as the live typing
        /// path: input is typed only after this attachment's ReplayComplete
        /// boundary has arrived.
        async fn initialize(&mut self) {
            tokio::time::timeout(
                BUSY_HOST_WAIT,
                farhelm_proto::io::handshake(&mut self.reader, &mut self.writer, "helm"),
            )
            .await
            .expect("the owned supervisor must answer its handshake")
            .expect("handshake");
            let id = {
                let sessions = self.sup.sessions.lock().await;
                assert_eq!(
                    sessions.len(),
                    1,
                    "the echo session is the only initial session"
                );
                sessions.keys().next().unwrap().clone()
            };
            self.send(ControlMsg::Attach {
                req_id: 1,
                session_id: id,
                channel: 1,
                cols: 80,
                rows: 24,
                terminal: TerminalSelector::default(),
                lease: "busy-host".into(),
                if_unowned: false,
                stream: farhelm_proto::StreamKind::Grid,
            })
            .await;
            let attached = self.reply(1).await;
            assert!(
                matches!(attached, ControlMsg::Attached { channel: 1, .. }),
                "fixture premise: the agent's host attaches, got {attached:?}",
            );
            let replayed = tokio::time::timeout(BUSY_HOST_WAIT, async {
                while !self.replay_complete {
                    self.read_one("the echo attachment's initial ReplayComplete")
                        .await;
                }
            })
            .await;
            assert!(
                replayed.is_ok(),
                "initial replay did not settle: {}",
                self.premises()
            );
            self.type_and_see_received("before-saturation").await;
            self.stop_claim = Some(self.sup.lifecycle_locks.claim(BUSY_STOP_TARGET).await);
            for req_id in 1001..1001 + HANDLER_ADMISSION_PERMITS as u64 {
                self.send(ControlMsg::StopSession {
                    expected_agent: farhelm_proto::AgentTarget::Exact(None),
                    failed_run: None,
                    req_id,
                    session_id: BUSY_STOP_TARGET.into(),
                    refuse_if_tabs_open: false,
                    refuse_if_agent_running: false,
                    refuse_if_working: false,
                })
                .await;
            }
            tokio::time::timeout(
                BUSY_HOST_WAIT,
                self.sup.lifecycle_locks.claims_reached_for_test(
                    BUSY_STOP_TARGET,
                    1 + HANDLER_ADMISSION_PERMITS as u64,
                ),
            )
            .await
            .expect("every parked Stop must reach the fixture's held lifecycle claim");
            assert_eq!(self.sup.admission.available_permits(), 0);
        }

        /// Report live contention premises without acquiring any of their guards.
        fn premises(&self) -> String {
            let gates = match &self.contention {
                Some((target, intent)) => format!(
                    "; target lifecycle held={}, intent held={}, target request fence held={}, directory held={}",
                    self.sup.lifecycle_locks.claimed_for_test(target),
                    self.sup.intent_locks_for_test().claimed_for_test(intent),
                    self.sup.agent_request_locks.claimed_for_test(target),
                    self.sup.working_copy_operations.try_lock().is_err(),
                ),
                None => String::new(),
            };
            format!(
                "management slots free={}, list slots free={}, parked-Stop claim held={}, candidate replay={}, candidate bytes={}{}",
                self.sup.admission.available_permits(),
                self.sup.list_admission.available_permits(),
                self.sup.lifecycle_locks.claimed_for_test(BUSY_STOP_TARGET),
                self.secondary_replayed,
                self.secondary_bytes,
                gates,
            )
        }

        /// Refuse to write after the owned connection task has already ended.
        /// A subsequent I/O error still reports a race after this observation;
        /// the check avoids treating a known-dead fixture as a live peer.
        fn assert_peer_alive(&self) {
            assert!(
                self.server
                    .as_ref()
                    .is_some_and(|server| !server.is_finished()),
                "the owned supervisor connection ended before input: {}",
                self.premises(),
            );
        }

        /// Send a small control frame only while the owned connection is alive;
        /// its bounded write also turns a wedged reader into a fixture failure.
        async fn send(&mut self, message: ControlMsg) {
            self.assert_peer_alive();
            tokio::time::timeout(BUSY_HOST_WAIT, self.writer.write_control(&message))
                .await
                .expect("writing a small control frame must not park the fixture")
                .expect("write a control frame to the supervisor");
        }

        /// File one frame while bounding retained output and keeping replay state.
        /// Callers also bound their whole observation, so a continuous stream of
        /// unrelated frames cannot reset the failure deadline indefinitely.
        async fn read_one(&mut self, what: &str) {
            let frame = tokio::time::timeout(BUSY_HOST_WAIT, self.reader.read_frame())
                .await
                .unwrap_or_else(|_| panic!("silent while waiting for {what}: {}", self.premises()))
                .expect("read a frame")
                .unwrap_or_else(|| {
                    panic!("connection closed waiting for {what}: {}", self.premises())
                });
            match frame.kind {
                FrameKind::Data if frame.channel == 1 => {
                    self.output_bytes += frame.body.len();
                    assert!(self.output_bytes <= BUSY_HOST_OUTPUT_LIMIT);
                }
                FrameKind::Data if frame.channel == 2 => {
                    self.secondary_bytes = self
                        .secondary_bytes
                        .checked_add(frame.body.len() as u64)
                        .expect("candidate route byte count must not overflow");
                    assert!(
                        self.secondary_bytes <= farhelm_proto::UPLOAD_WINDOW_BYTES,
                        "candidate route exceeded its initial credit: {}",
                        self.premises(),
                    );
                }
                FrameKind::Data => {}
                FrameKind::Control => {
                    let message = parse_control(&frame).expect("decode a control frame");
                    if matches!(message, ControlMsg::ReplayComplete { channel: 1 }) {
                        self.replay_complete = true;
                    }
                    if matches!(message, ControlMsg::ReplayComplete { channel: 2 }) {
                        self.secondary_replayed = true;
                    }
                    assert!(self.replies.len() < BUSY_HOST_REPLY_LIMIT);
                    self.replies.push(message);
                }
            }
        }

        /// Correlate one reply under a total deadline while preserving other replies.
        async fn reply(&mut self, req_id: u64) -> ControlMsg {
            let result = tokio::time::timeout(BUSY_HOST_WAIT, async {
                loop {
                    if let Some(at) = self
                        .replies
                        .iter()
                        .position(|reply| reply.reply_req_id() == Some(req_id))
                    {
                        return self.replies.remove(at);
                    }
                    self.read_one(&format!("the reply to request {req_id}"))
                        .await;
                }
            })
            .await;
            result.unwrap_or_else(|_| panic!("no reply to {req_id}: {}", self.premises()))
        }

        /// Prove a following Data frame reached this fixture's post-replay
        /// terminal: the agent's host records the typed marker as written
        /// (`TestHost::received_contains`). Markers must be unique within
        /// this fixture so earlier input cannot pass a later observation. The
        /// progress channel is always channel 1.
        async fn type_and_see_received(&mut self, marker: &str) {
            assert!(
                self.replay_complete,
                "typing must follow this attachment's replay"
            );
            self.assert_peer_alive();
            assert!(
                !String::from_utf8_lossy(&self.agent_host.received()).contains(marker),
                "premise: {marker:?} is unique within this fixture"
            );
            let message = serde_json::json!({"t": "text", "data": format!("{marker}\r")});
            tokio::time::timeout(
                BUSY_HOST_WAIT,
                self.writer
                    .write_frame(&Frame::data(1, message.to_string().into_bytes())),
            )
            .await
            .unwrap_or_else(|_| panic!("writing {marker:?} stalled: {}", self.premises()))
            .expect("write terminal input");
            assert!(
                self.agent_host
                    .received_contains(marker.as_bytes(), BUSY_HOST_WAIT)
                    .await,
                "the host was not written {marker:?}: {}",
                self.premises()
            );
        }

        /// Release only management saturation, keeping the connection and input
        /// oracle available for a later admitted-contention observation. Repeated
        /// calls are harmless once these Stops have already been collected.
        async fn release_slots(&mut self) {
            let Some(claim) = self.stop_claim.take() else {
                return;
            };
            drop(claim);
            for req_id in 1001..1001 + HANDLER_ADMISSION_PERMITS as u64 {
                let reply = self.reply(req_id).await;
                assert!(
                    matches!(
                        reply,
                        ControlMsg::Error {
                            kind: ErrorKind::NotFound,
                            ..
                        }
                    ),
                    "a released saturation Stop must return NotFound, got {reply:?}",
                );
            }
            let permits = tokio::time::timeout(
                BUSY_HOST_WAIT,
                self.sup
                    .admission
                    .acquire_many(HANDLER_ADMISSION_PERMITS as u32),
            )
            .await
            .expect("all released management permits must return")
            .expect("admission remains open");
            drop(permits);
        }

        /// Finish the fixture after checking that its parked Stops settled.
        /// Conformance callers first release the target's independent gates; none
        /// of the saturation Stops names that target or the echo session.
        async fn release(&mut self) {
            self.release_slots().await;
            self.finish()
                .await
                .expect("the released fixture connection must settle");
        }

        /// Close input while continuing to drain output, then join the owned
        /// connection and settle its terminal clients before StateDir is dropped.
        /// This also runs after an assertion task panics. If graceful settlement
        /// fails, abort and await the owned task before reporting that failure.
        async fn finish(&mut self) -> anyhow::Result<()> {
            use anyhow::Context as _;
            drop(self.stop_claim.take());
            let Some(mut server) = self.server.take() else {
                return Ok(());
            };
            let mut joined = false;
            let drained = tokio::time::timeout(BUSY_HOST_WAIT, async {
                self.writer
                    .shutdown()
                    .await
                    .context("closing the fixture's input")?;
                loop {
                    tokio::select! {
                        result = &mut server => {
                            joined = true;
                            return result.context("joining the fixture connection")?;
                        }
                        frame = self.reader.read_frame() => {
                            if frame.context("draining the fixture connection")?.is_none() {
                                let result = (&mut server).await;
                                joined = true;
                                return result.context("joining after output EOF")?;
                            }
                        }
                    }
                }
            })
            .await;
            if !joined {
                server.abort();
                let _ = server.await;
            }
            let output_closed = self.sup.shutdown_output_clients(BUSY_HOST_WAIT).await;
            let result =
                drained.context("fixture connection did not settle before its cleanup deadline")?;
            result?;
            anyhow::ensure!(output_closed, "fixture terminal clients did not settle");
            Ok(())
        }
    }

    impl Drop for BusyHost {
        /// Last-resort cleanup for cancellation outside the awaited test path.
        /// Normal setup failures and body failures call finish and join first;
        /// The stand-in host and StateDir are dropped after this guard.
        fn drop(&mut self) {
            if let Some(server) = &self.server {
                server.abort();
            }
        }
    }

    // Classification-selected contention cases.

    use super::super::request_modes::{
        ConformanceContext, ExecutionClass, conformance_requests, execution_class,
    };

    /// Select the declaration's promises without executing anything by its class.
    /// The match is exhaustive so a new mode requires an explicit test decision.
    fn requires_reader_progress(class: ExecutionClass) -> bool {
        match class {
            ExecutionClass::InlineControl
            | ExecutionClass::InlineChannel
            | ExecutionClass::ConnectionTask
            | ExecutionClass::AdmittedConnectionTask
            | ExecutionClass::ListingTask
            | ExecutionClass::OwnedMutation
            | ExecutionClass::OwnedDelete
            | ExecutionClass::OwnedReplace
            | ExecutionClass::RenameHandoff => true,
            // Preview's brief scan is accepted inline by R-2N1JJ. The restricted
            // relay deliberately serializes its dedicated connection; its full-
            // authority denial cannot prove the restricted path is nonblocking.
            ExecutionClass::InlinePreview | ExecutionClass::RestrictedRelay => false,
            ExecutionClass::NotRequest => false,
        }
    }

    /// Enumerate declarations only; these scalar placeholders are never sent.
    /// Each selected message is reconstructed from a fresh real fixture below,
    /// so no channel reserved by an earlier request can short-circuit its branch.
    fn declared_progress_cases() -> Vec<(&'static str, ExecutionClass)> {
        let launch = farhelm_proto::SessionLaunch::plain_command("true");
        conformance_requests(&ConformanceContext {
            session_id: "enumeration-only",
            cwd: ".",
            file_path: "enumeration-only",
            tab_id: "enumeration-only",
            launch: &launch,
            channel: 2,
            req_id: 2,
            intent_key: "enumeration-only",
            relay_port: std::num::NonZeroU16::MIN,
        })
        .into_iter()
        .map(|message| (message.variant_name(), execution_class(&message)))
        .collect()
    }

    /// All blockers remain owned by the parent while its observation task runs.
    /// These probes make a marker timeout report the actual fixture premise,
    /// rather than infer contention from an empty reply queue or elapsed time.
    fn assert_conformance_gates(sup: &Supervisor, target: &str, intent: &str) {
        assert_eq!(sup.admission.available_permits(), 0);
        assert_eq!(sup.list_admission.available_permits(), 0);
        assert!(sup.lifecycle_locks.claimed_for_test(target));
        assert!(sup.intent_locks_for_test().claimed_for_test(intent));
        assert!(sup.agent_request_locks.claimed_for_test(target));
        assert!(sup.working_copy_operations.try_lock().is_err());
    }

    /// Every request promising reader progress must pass while management,
    /// lifecycle, intent, directory, agent-request and listing admission are held.
    /// A following post-replay echo on the same real connection distinguishes a
    /// worker's wait from an inline wait. Every declared reader-progress promise
    /// is exercised; no request has an exception from this contention check.
    #[farhelm_testtrace::test]
    async fn declared_nonblocking_requests_process_the_following_frame_under_contention() {
        let declared = declared_progress_cases();
        for (name, class) in declared {
            if !requires_reader_progress(class) {
                continue;
            }
            let shared = Arc::new(tokio::sync::Mutex::new(BusyHost::new().await));
            let sup = Arc::clone(&shared.lock().await.sup);
            let target = uuid::Uuid::new_v4().to_string();
            let intent = uuid::Uuid::new_v4().to_string();
            let prepared = tokio::spawn({
                let shared = Arc::clone(&shared);
                let sup = Arc::clone(&sup);
                let target = target.clone();
                let intent = intent.clone();
                async move {
                    let cwd = shared.lock().await._state.path().join("conformance");
                    std::fs::create_dir(&cwd).expect("create the fixture's own cwd");
                    let file = cwd.join("download.txt");
                    let download_size = farhelm_proto::UPLOAD_WINDOW_BYTES
                        + farhelm_proto::UPLOAD_CHUNK_BYTES as u64;
                    std::fs::File::create(&file)
                        .expect("create fixture download")
                        .set_len(download_size)
                        .expect("size the sparse fixture download past initial credit");
                    assert_eq!(std::fs::metadata(&file).unwrap().len(), download_size);
                    let launch = farhelm_proto::SessionLaunch::plain_command("true");
                    let _auth =
                        authenticated_parent_with(&sup, &cwd, &target, launch.clone()).await;
                    let terminal_control =
                        matches!(name, "Detach" | "Resize" | "PauseOutput" | "ResumeOutput");
                    // Terminal control needs a live terminal of the target's
                    // own: a stand-in host, ended when this case's scope does.
                    let (terminal, target_host) = if terminal_control {
                        let (host, test_host) =
                            crate::hosts::terminal::test_host::adopt_test_host(None).await;
                        (Some(host), Some(test_host))
                    } else {
                        (None, None)
                    };
                    let outcome = if terminal_control {
                        LastOutcome::Running
                    } else {
                        LastOutcome::Exited {
                            exit_code: None,
                            annotation: None,
                        }
                    };
                    let mut entry = entry_with(terminal, outcome);
                    entry.info.id = target.clone();
                    entry.info.cwd = cwd.to_str().expect("fixture cwd is UTF-8").into();
                    entry.info.launch = launch.clone();
                    entry.info.title = "conformance".into();
                    sup.sessions
                        .lock()
                        .await
                        .insert(target.clone(), Arc::new(entry));
                    assert!(sup.store.session(&target).await.unwrap().is_some());
                    assert!(sup.sessions.lock().await.contains_key(&target));
                    assert!(file.is_file());
                    // A listening socket is enough for the relay's connect; no detached
                    // accept loop is needed. Its listener stays owned through cleanup.
                    let listener =
                        tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
                            .await
                            .expect("fixture loopback listener");
                    let port =
                        std::num::NonZeroU16::new(listener.local_addr().unwrap().port()).unwrap();
                    let message = conformance_requests(&ConformanceContext {
                        session_id: &target,
                        cwd: cwd.to_str().unwrap(),
                        file_path: file.to_str().unwrap(),
                        tab_id: "conformance-tab",
                        launch: &launch,
                        channel: 2,
                        req_id: 2,
                        intent_key: &intent,
                        relay_port: port,
                    })
                    .into_iter()
                    .find(|message| message.variant_name() == name)
                    .expect("the selected declaration supplies its representative");
                    assert_eq!(execution_class(&message), class);
                    if terminal_control {
                        let mut host = shared.lock().await;
                        host.send(ControlMsg::Attach {
                            req_id: 10,
                            session_id: target.clone(),
                            channel: 2,
                            cols: 80,
                            rows: 24,
                            terminal: TerminalSelector::Agent,
                            lease: "conformance-target".into(),
                            if_unowned: false,
                            stream: farhelm_proto::StreamKind::Grid,
                        })
                        .await;
                        let attached = host.reply(10).await;
                        assert!(
                            matches!(attached, ControlMsg::Attached { channel: 2, .. }),
                            "target terminal must attach: {attached:?}"
                        );
                        let replayed = tokio::time::timeout(BUSY_HOST_WAIT, async {
                            while !host.secondary_replayed {
                                host.read_one("target channel 2 ReplayComplete").await;
                            }
                        })
                        .await;
                        assert!(
                            replayed.is_ok(),
                            "target replay did not settle: {}",
                            host.premises()
                        );
                        if matches!(&message, ControlMsg::ResumeOutput { .. }) {
                            host.send(ControlMsg::PauseOutput { channel: 2 }).await;
                            // The independent echo proves the preceding pause was dispatched.
                            host.type_and_see_received("target-paused-before-resume")
                                .await;
                        }
                    }
                    (message, listener, target_host)
                }
            })
            .await;
            // The prepared route needs its own host through the observation.
            let (message, listener, _target_host) = match prepared {
                Ok(prepared) => prepared,
                Err(error) => {
                    let closed = shared.lock().await.finish().await;
                    if let Err(cleanup) = closed {
                        eprintln!("{name} preparation cleanup also failed: {cleanup:#}");
                    }
                    if error.is_panic() {
                        std::panic::resume_unwind(error.into_panic());
                    }
                    panic!("{name} preparation was cancelled: {error}");
                }
            };
            let lifecycle = sup.lifecycle_locks.claim(&target).await;
            let intent_guard = sup.intent_locks_for_test().claim(&intent).await;
            let directory = Arc::clone(&sup.working_copy_operations).lock_owned().await;
            let agent_fence = sup.agent_request_locks.claim(&target).await;
            let lists = Arc::clone(&sup.list_admission)
                .acquire_many_owned(LIST_ADMISSION_PERMITS as u32)
                .await
                .expect("listing admission remains open");
            shared.lock().await.contention = Some((target.clone(), intent.clone()));
            let relay_port = listener.local_addr().unwrap().port();
            let observed = tokio::spawn({
                let shared = Arc::clone(&shared);
                let sup = Arc::clone(&sup);
                let target = target.clone();
                let intent = intent.clone();
                async move {
                    let mut host = shared.lock().await;
                    assert_conformance_gates(&sup, &target, &intent);
                    // Accepted-socket operations need a real pending socket,
                    // otherwise they could pass by taking only the absent-id
                    // refusal path. Keep its peer owned through observation.
                    let mut tunnel_peer = None;
                    if matches!(&message, ControlMsg::BeginAcceptedTcpRelay { .. } | ControlMsg::RejectTcpTunnel { .. }) {
                        let reservation = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
                        let port = reservation.local_addr().unwrap().port();
                        drop(reservation);
                        host.send(ControlMsg::ClaimTcpTunnelPorts { req_id: 11, ports: vec![port] }).await;
                        assert_eq!(host.reply(11).await, ControlMsg::TcpTunnelPortsClaimed { req_id: 11 });
                        tunnel_peer = Some(tokio::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port)).await.unwrap());
                        tokio::time::timeout(BUSY_HOST_WAIT, async {
                            while !host.replies.iter().any(|reply| matches!(reply,
                                ControlMsg::TcpTunnelAccepted { accepted: 1, port: actual } if *actual == port)) {
                                host.read_one("candidate's pending accepted tunnel socket").await;
                            }
                        }).await.expect("the claimed listener must publish its pending socket");
                        assert_eq!(sup.tcp_tunnel_budget.available_permits(), farhelm_proto::MAX_TCP_TUNNEL_CONNECTIONS - 1);
                    }
                    // Controls need a live route: an absent route would skip
                    // exactly the branch whose shared waits this test guards.
                    match &message {
                        ControlMsg::Detach { .. }
                        | ControlMsg::Resize { .. }
                        | ControlMsg::PauseOutput { .. }
                        | ControlMsg::ResumeOutput { .. } => {
                            assert!(host.secondary_replayed);
                            let attachments = sup.attachments.lock().await;
                            let key = AttachmentKey::new(&target, TerminalId::Agent);
                            let attachment = attachments
                                .get(&key)
                                .expect("terminal control needs its target attachment");
                            assert_eq!(attachment.channel, 2);
                            assert!(
                                !attachment.forwarder.is_finished(),
                                "target output owner must still be live"
                            );
                            assert_eq!(
                                attachment.pause.borrow().is_some(),
                                matches!(&message, ControlMsg::ResumeOutput { .. }),
                                "resume must start paused; other controls start live"
                            );
                        }
                        ControlMsg::CommitUpload { .. } | ControlMsg::AbortUpload { .. } => {
                            host.send(ControlMsg::BeginUpload {
                                req_id: 10,
                                session_id: target.clone(),
                                channel: 2,
                                filename: "conformance-pending.txt".into(),
                                size: 0,
                            })
                            .await;
                            tokio::time::timeout(
                                BUSY_HOST_WAIT,
                                sup.lifecycle_locks.claims_reached_for_test(&target, 2),
                            )
                            .await
                            .expect("registered live upload must reach held target lifecycle");
                            assert_eq!(
                                sup.uploads
                                    .lock()
                                    .await
                                    .values()
                                    .filter(|upload| upload.session == target)
                                    .count(),
                                1,
                                "pending upload must remain registered under the held claim"
                            );
                            // Staging is blocked, but inline begin has already installed its route.
                        }
                        ControlMsg::DownloadAck { .. } | ControlMsg::AbortDownload { .. } => {
                            let path = {
                                let sessions = sup.sessions.lock().await;
                                std::path::Path::new(&sessions.get(&target).unwrap().info.cwd)
                                    .join("download.txt")
                                    .to_str()
                                    .unwrap()
                                    .to_owned()
                            };
                            host.send(ControlMsg::BeginDownload {
                                req_id: 10,
                                session_id: target.clone(),
                                path,
                                channel: 2,
                            })
                            .await;
                            let started = host.reply(10).await;
                            assert!(
                                matches!(started, ControlMsg::DownloadStarted { channel: 2, .. }),
                                "download control needs a live producer: {started:?}"
                            );
                            let credited = tokio::time::timeout(BUSY_HOST_WAIT, async {
                                while host.secondary_bytes < farhelm_proto::UPLOAD_WINDOW_BYTES {
                                    assert!(
                                        !host.replies.iter().any(|reply| matches!(
                                            reply,
                                            ControlMsg::DownloadEnded { channel: 2, .. }
                                        )),
                                        "download ended before its credit-wait premise"
                                    );
                                    host.read_one("the candidate download's initial credit window")
                                        .await;
                                }
                            })
                            .await;
                            assert!(
                                credited.is_ok(),
                                "download did not reach its credit boundary: {}",
                                host.premises()
                            );
                            assert_eq!(host.secondary_bytes, farhelm_proto::UPLOAD_WINDOW_BYTES);
                            // The file exceeds the window; draining without ACK grants no credit.
                        }
                        ControlMsg::TcpRelayAck { .. } | ControlMsg::TcpRelayEof { .. }
                        | ControlMsg::CloseTcpRelay { .. } => {
                            host.send(ControlMsg::BeginTcpRelay {
                                req_id: 10,
                                session_id: target.clone(),
                                channel: 2,
                                address: Some(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)),
                                port: relay_port,
                            })
                            .await;
                            let started = host.reply(10).await;
                            assert!(
                                matches!(started, ControlMsg::TcpRelayStarted { channel: 2, .. }),
                                "relay control needs an established TCP route: {started:?}"
                            );
                        }
                        ControlMsg::SetBrowserForwarding { .. } => {}
                        ControlMsg::RejectTcpTunnel { .. } => {}
                        other => assert_ne!(
                            execution_class(other),
                            ExecutionClass::InlineControl,
                            "choose live-route setup for new control {}",
                            other.variant_name()
                        ),
                    }
                    assert_conformance_gates(&sup, &target, &intent);
                    host.send(message).await;
                    host.type_and_see_received(&format!("following-{name}")).await;
                    // Confirm the representatives whose target branch could
                    // otherwise be bypassed by a missing row or a malformed route.
                    if name == "Attach" {
                        let reply = host.reply(2).await;
                        assert!(matches!(reply, ControlMsg::Error {
                        kind: ErrorKind::Conflict, ref message, ..
                    } if message.contains("being stopped or deleted")));
                    }
                    if name == "BeginUpload" {
                        tokio::time::timeout(
                            BUSY_HOST_WAIT,
                            sup.lifecycle_locks.claims_reached_for_test(&target, 2),
                        )
                        .await
                        .expect("the registered upload must reach the held lifecycle claim");
                    }
                    if name == "BeginAcceptedTcpRelay" {
                        assert!(matches!(host.reply(2).await, ControlMsg::TcpRelayStarted { channel: 2, .. }));
                    }
                    // The representative must reach the credential file
                    // handler, not the unexpected-message arm, which answers
                    // nothing. This fixture's connection declares no helm, so
                    // the handler's own refusal for that is the proof (R-4FXJF).
                    if name == "SyncCredentialFile" {
                        assert_eq!(host.reply(2).await, ControlMsg::Error {
                            lasting_refusal: false,
                            create_unaccepted: false,
                            req_id: 2,
                            kind: ErrorKind::Unauthorized,
                            message: "credential files are accepted only on a helm's host connection".into(),
                        });
                    }
                    if name == "RejectTcpTunnel" {
                        let mut byte = [0];
                        let peer = tunnel_peer.as_mut().expect("the pending socket premise is owned");
                        let result = tokio::time::timeout(BUSY_HOST_WAIT, tokio::io::AsyncReadExt::read(peer, &mut byte)).await
                            .expect("refusal must close its pending socket");
                        assert!(matches!(result, Ok(0)) || result.is_err(), "refused socket received unexpected bytes");
                    }
                    if matches!(name, "DeleteSession" | "ReplaceAgent") {
                        tokio::time::timeout(
                            BUSY_HOST_WAIT,
                            sup.agent_request_locks.claims_reached_for_test(&target, 2),
                        )
                        .await
                        .expect("the owned mutation must reach the held request fence");
                    }
                    assert_conformance_gates(&sup, &target, &intent);
                }
            })
            .await;

            // The observation can panic without dropping either its fixture or
            // the held gates. Cleanup is separately joined before propagating that
            // panic, so failures retain live diagnostics and settle owned work.
            let cleaned = tokio::spawn({
                let shared = Arc::clone(&shared);
                let sup = Arc::clone(&sup);
                let target = target.clone();
                async move {
                    tokio::time::timeout(
                        BUSY_HOST_WAIT,
                        super::super::uploads::abort_session_uploads(
                            &sup,
                            &target,
                            "conformance fixture cleanup",
                        ),
                    )
                    .await
                    .expect("fixture uploads must settle while its lifecycle claim is held");
                    drop(lifecycle);
                    drop(intent_guard);
                    drop(directory);
                    drop(agent_fence);
                    drop(lists);
                    shared.lock().await.release().await;
                }
            })
            .await;
            let closed = shared.lock().await.finish().await;
            drop(listener);
            if let Err(error) = &cleaned {
                eprintln!("{name} cleanup failed: {error}");
            }
            if let Err(error) = &closed {
                eprintln!("{name} connection close failed: {error:#}");
            }
            if let Err(error) = observed {
                if error.is_panic() {
                    std::panic::resume_unwind(error.into_panic());
                }
                panic!("{name} observation was cancelled: {error}");
            }
            cleaned.expect("the conformance fixture's gate cleanup must settle");
            closed.expect("the conformance fixture's connection must settle");
        }
    }

    /// Spec (R-1QVQG, R-R9RPJ): the session
    /// list and terminal input keep working while every management slot is
    /// held.
    ///
    /// Why: the list used to take a management slot, waiting for it in the
    /// connection's read loop. Eight Stops sitting out their kill grace
    /// periods were enough to freeze that loop, so a routine list request
    /// stopped every keystroke to every session on the host until a Stop
    /// finished, and a long enough freeze made the helm drop the whole
    /// connection. The list now has its own limit, so here it is answered,
    /// and input typed after it reaches the terminal, while the Stops still
    /// hold every slot.
    #[farhelm_testtrace::test]
    async fn the_session_list_and_typing_work_while_management_slots_are_full() {
        let mut host = BusyHost::new().await;

        host.send(ControlMsg::ListSessions { req_id: 2 }).await;
        host.type_and_see_received("typed-after-the-list").await;
        let listed = host.reply(2).await;
        assert!(
            matches!(listed, ControlMsg::SessionList { .. }),
            "the list must be answered while management is saturated, got {listed:?}"
        );
        assert_eq!(
            host.sup.admission.available_permits(),
            0,
            "both observations must have happened while the Stops still held every slot"
        );

        host.release().await;
    }

    /// Spec: a list request that has to wait for the list's own limit waits
    /// in its own task, never in the connection's read loop, and is answered
    /// once a list permit frees.
    ///
    /// Why: the list's limit exists to bound the cost of building
    /// lists, and the easy way to take it, before spawning the task the way
    /// the management requests used to, would put every keystroke on the
    /// connection back behind a burst of lists. The test holds both list
    /// permits itself, so the only thing the request can wait on is that
    /// limit; the echo arriving while its reply has not is what tells the
    /// two shapes apart.
    #[farhelm_testtrace::test]
    async fn a_list_waiting_for_its_own_limit_does_not_hold_up_typing() {
        let mut host = BusyHost::new().await;
        let held = Arc::clone(&host.sup.list_admission)
            .acquire_many_owned(LIST_ADMISSION_PERMITS as u32)
            .await
            .expect("list admission semaphore is never closed");
        assert_eq!(
            host.sup.list_admission.available_permits(),
            0,
            "fixture premise: every list permit is held by the test"
        );

        host.send(ControlMsg::ListSessions { req_id: 3 }).await;
        host.type_and_see_received("typed-while-the-list-waits")
            .await;
        // Typing observes the terminal host, so it leaves the connection's
        // output unread. Give a premature list reply a chance to reach us.
        let early = tokio::time::timeout(Duration::from_secs(1), host.reply(3)).await;
        assert!(
            early.is_err(),
            "list finished with every permit held: {early:?}"
        );

        drop(held);
        let listed = host.reply(3).await;
        assert!(
            matches!(listed, ControlMsg::SessionList { .. }),
            "the waiting list must be answered once a list permit frees, got {listed:?}"
        );

        host.release().await;
    }

    /// Assert that `reply` is the busy-host refusal for `req_id`.
    fn assert_refused_as_busy(reply: &ControlMsg, req_id: u64) {
        assert_eq!(
            reply,
            &ControlMsg::Error {
                req_id,
                kind: ErrorKind::Unavailable,
                message: farhelm_proto::HOST_BUSY_REFUSAL.to_string(),
                lasting_refusal: false,
                create_unaccepted: false,
            },
            "a management request on a saturated host must be refused as busy"
        );
    }

    /// Spec: with every management slot held, a Stop is refused at once with
    /// a "try again" (`ErrorKind::Unavailable`), and typing on the same
    /// connection keeps reaching its terminal.
    ///
    /// Why: Stop used to wait for a slot in the connection's read loop, so
    /// one more Stop on a busy host froze every keystroke to every session
    /// on it until a running Stop or Delete finished its kill grace period.
    /// The refusal arriving while the parked Stops still hold every slot,
    /// followed by an echo of input typed after it, is what shows the loop
    /// never waited.
    #[farhelm_testtrace::test]
    async fn a_stop_on_a_saturated_host_is_refused_and_typing_continues() {
        let mut host = BusyHost::new().await;

        host.send(ControlMsg::StopSession {
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            failed_run: None,
            req_id: 2,
            session_id: "another-session".to_string(),
            refuse_if_tabs_open: false,
            refuse_if_agent_running: false,
            refuse_if_working: false,
        })
        .await;
        host.type_and_see_received("typed-after-the-stop").await;
        let reply = host.reply(2).await;
        assert_refused_as_busy(&reply, 2);
        assert_eq!(
            host.sup.admission.available_permits(),
            0,
            "the refusal must have come while the parked Stops still held every slot"
        );

        host.release().await;
    }

    /// Spec: the requests admitted through `spawn_admitted` (tab open and
    /// close and directory browse) are refused the same way
    /// on a saturated host, and typing continues.
    ///
    /// Why: `spawn_admitted` is the shared helper, and it waited for a slot
    /// in the read loop exactly as Stop did. Opening a tab stands in for all
    /// of them because it needs nothing but a session id.
    #[farhelm_testtrace::test]
    async fn a_tab_open_on_a_saturated_host_is_refused_and_typing_continues() {
        let mut host = BusyHost::new().await;

        host.send(ControlMsg::OpenTab {
            req_id: 2,
            session_id: "another-session".to_string(),
        })
        .await;
        host.type_and_see_received("typed-after-the-tab-open").await;
        let reply = host.reply(2).await;
        assert_refused_as_busy(&reply, 2);

        host.release().await;
    }

    /// Spec: with every management slot held, a Restart is refused at once
    /// with a "try again" (`ErrorKind::Unavailable`), and typing on the same
    /// connection keeps reaching its terminal.
    ///
    /// Why: Restart took its management slot in the connection's read loop
    /// on its own, apart from Stop and the shared helper, so fixing those
    /// left one more request that could freeze every keystroke on a busy
    /// host. The UI shows the refusal's text on the restart and
    /// "restart with" controls like any other restart error.
    #[farhelm_testtrace::test]
    async fn a_restart_on_a_saturated_host_is_refused_and_typing_continues() {
        let mut host = BusyHost::new().await;

        host.send(ControlMsg::RestartSession {
            expected_agent_instance: None,
            bulk: false,
            extra_instructions: None,
            setup_persistent_hooks: Default::default(),
            named_start: None,
            goal_consent: None,
            req_id: 2,
            session_id: "another-session".to_string(),
            stop_if_running: true,
            with: None,
            expected_launch: None,
        })
        .await;
        host.type_and_see_received("typed-after-the-restart").await;
        let reply = host.reply(2).await;
        assert_refused_as_busy(&reply, 2);
        assert_eq!(
            host.sup.admission.available_permits(),
            0,
            "the refusal must have come while the parked Stops still held every slot"
        );

        host.release().await;
    }

    /// Spec: with every management slot held, a Rename is refused at once
    /// with a "try again" (`ErrorKind::Unavailable`), and typing on the same
    /// connection keeps reaching its terminal.
    ///
    /// Why: Rename took its one admission slot in the connection's read loop
    /// before handing it through its commit and reply, separately from every
    /// other request, so even a title change could freeze every keystroke on
    /// a busy host. It now takes that slot without waiting; the single-slot
    /// handoff after admission is unchanged.
    #[farhelm_testtrace::test]
    async fn a_rename_on_a_saturated_host_is_refused_and_typing_continues() {
        let mut host = BusyHost::new().await;

        host.send(ControlMsg::RenameSession {
            req_id: 2,
            session_id: "another-session".to_string(),
            title: "renamed while busy".to_string(),
            expected_title: None,
        })
        .await;
        host.type_and_see_received("typed-after-the-rename").await;
        let reply = host.reply(2).await;
        assert_refused_as_busy(&reply, 2);
        assert_eq!(
            host.sup.admission.available_permits(),
            0,
            "the refusal must have come while the parked Stops still held every slot"
        );

        host.release().await;
    }
    /// Rename's detail reply must read cached failure state without reconciliation.
    /// Queued reports and launch artifacts belong to the timer; consuming them
    /// here would reintroduce request-driven work through the single-row path.
    #[farhelm_testtrace::test]
    async fn session_info_reads_cached_error_without_capture_or_cleanup() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = "cached-reply".into();
        *entry.run.launch_error.lock().unwrap() =
            Some(super::super::launch_artifacts::LaunchError {
                detail: "uncommitted failure".into(),
                inferred: false,
            });
        let entry = Arc::new(entry);
        sup.sessions
            .lock()
            .await
            .insert(entry.info.id.clone(), Arc::clone(&entry));
        let spec = crate::launch::spec_path_for_launch(state.path(), &entry.info.id, 0);
        std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
        std::fs::write(&spec, b"retained launch evidence").unwrap();
        let report_dir = crate::hook_report::session_dir(state.path(), &entry.info.id).unwrap();
        std::fs::create_dir_all(&report_dir).unwrap();
        let report = report_dir.join("latest.json");
        std::fs::write(&report, b"invalid report").unwrap();
        assert!(
            spec.exists() && report.exists(),
            "fixture evidence exists before reply"
        );
        let info = session_info_now(&sup, &entry).await.unwrap();
        assert_eq!(
            info.status,
            SessionStatus::Error {
                failed_run: None,
                detail: "uncommitted failure".into(),
                agent_ended: false,
            }
        );
        *entry.run.outcome.lock().unwrap() = LastOutcome::Error {
            detail: "durable failure".into(),
        };
        let settled = session_info_now(&sup, &entry).await.unwrap();
        assert_eq!(
            settled.status,
            SessionStatus::Error {
                failed_run: None,
                detail: "durable failure".into(),
                agent_ended: false,
            },
            "durable Error outranks a stale fallback cache"
        );
        assert!(spec.exists(), "info reply must not clean launch artifacts");
        assert!(
            report.exists(),
            "info reply must not apply or discard reports"
        );
        assert_eq!(
            *entry.run.outcome.lock().unwrap(),
            LastOutcome::Error {
                detail: "durable failure".into()
            }
        );
    }

    /// The environment Delete (`ControlMsg::DeleteSessionOrSeal`; R-HGZ4T), driven through the connection's
    /// dispatch as a helm's request would be. Sessions are planted as rows
    /// with no terminal (a session whose agent ended and whose host is
    /// gone), which an unconditional Delete tears down without any terminal
    /// or process fixture: what these tests are about is the count, the seal
    /// and its refusals, not the teardown they share with plain Delete.
    mod environment_seal {
        use super::super::super::core::tests::host_terminals::host_row;
        use super::*;

        /// Record session `id` the way a reload that found no terminal
        /// leaves one: a row in the store and an entry in the map.
        async fn plant(sup: &Arc<Supervisor>, id: &str) {
            plant_row(sup, id).await;
            sup.sessions.lock().await.insert(
                id.to_string(),
                Arc::new(entry_with(None, LastOutcome::Running)),
            );
        }

        /// Only the row, with no map entry: what a session looks like to
        /// the count while a Restart or a keyed retry's takeover has its
        /// entry off the map.
        async fn plant_row(sup: &Arc<Supervisor>, id: &str) {
            let socket = std::path::PathBuf::from(format!("/nonexistent/hosts/{id}"));
            sup.store
                .insert_session(host_row(id, &socket), None)
                .await
                .expect("insert the session's row");
        }

        fn seal_delete(req_id: u64, id: &str) -> ControlMsg {
            ControlMsg::DeleteSessionOrSeal {
                expected_agent_instance: None,
                failed_run: None,
                req_id,
                session_id: id.to_string(),
            }
        }

        /// Dispatch one request and return its one reply.
        async fn ask(sup: &Arc<Supervisor>, message: ControlMsg) -> ControlMsg {
            let (mut tasks, mut rx) = dispatch_for_test(sup, message).await;
            while tokio::time::timeout(Duration::from_secs(20), tasks.join_next())
                .await
                .expect("the request must finish")
                .is_some()
            {}
            serde_json::from_slice(&rx.try_recv().expect("one reply").body).expect("decode reply")
        }

        async fn listing_says_sealed(sup: &Arc<Supervisor>) -> bool {
            match ask(sup, ControlMsg::ListSessions { req_id: 90 }).await {
                ControlMsg::SessionList { sealed, .. } => sealed,
                other => panic!("expected a session list, got {other:?}"),
            }
        }

        /// A request can pass every check at the helm and still wait behind
        /// Replace at the supervisor. Publish an agent with the same settings
        /// while each request waits. Even force must leave the session and
        /// its environment alone.
        #[farhelm_testtrace::test]
        async fn requests_waiting_behind_replace_check_the_agent_under_the_lifecycle_claim() {
            use farhelm_proto::AgentTarget;
            let stop = |expected_agent| ControlMsg::StopSession {
                req_id: 1,
                session_id: "s1".into(),
                expected_agent,
                failed_run: None,
                refuse_if_tabs_open: false,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            };
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            plant(&sup, "s1").await;
            assert!(sup.may_record() && !listing_says_sealed(&sup).await);
            for request in [
                stop(AgentTarget::Exact(None)),
                ControlMsg::RestartSession {
                    req_id: 1,
                    session_id: "s1".into(),
                    expected_agent_instance: None,
                    bulk: false,
                    extra_instructions: None,
                    setup_persistent_hooks: Default::default(),
                    named_start: None,
                    goal_consent: None,
                    stop_if_running: true,
                    with: None,
                    expected_launch: None,
                },
                ControlMsg::DeleteSession {
                    req_id: 1,
                    session_id: "s1".into(),
                    expected_agent_instance: None,
                    force_damaged_records: true,
                    bulk_replace: false,
                    guard: farhelm_proto::DeleteGuard::Unconditional,
                    refuse_if_agent_request_in_flight: false,
                },
                seal_delete(1, "s1"),
                ControlMsg::PromptSession {
                    req_id: 1,
                    session_id: "s1".into(),
                    expected_agent_instance: None,
                    prompt: "continue".into(),
                },
            ] {
                let action = request.variant_name();
                let claim = sup.lifecycle_locks.claim("s1").await;
                let claims = sup.lifecycle_locks.claims_for_test("s1");
                let first = Arc::new(entry_with(None, LastOutcome::Running));
                assert_eq!(first.agent_instance, None);
                sup.sessions.lock().await.insert("s1".into(), first);
                // Only replace the published entry. The unchanged row
                // lets us check that neither Delete got as far as teardown.
                let publish = async {
                    tokio::time::timeout(
                        Duration::from_secs(5),
                        sup.lifecycle_locks
                            .claims_reached_for_test("s1", claims + 1),
                    )
                    .await
                    .unwrap_or_else(|_| {
                        panic!(
                            "{action} never reached the claim, held={}",
                            sup.lifecycle_locks.claimed_for_test("s1")
                        )
                    });
                    let mut next = entry_with(None, LastOutcome::Running);
                    next.agent_instance = Some("next".into());
                    next.info.agent_instance = next.agent_instance.clone();
                    let next = Arc::new(next);
                    sup.sessions
                        .lock()
                        .await
                        .insert("s1".into(), Arc::clone(&next));
                    drop(claim);
                    next
                };
                let (reply, next) = tokio::join!(ask(&sup, request), publish);
                assert!(
                    matches!(&reply, ControlMsg::Error { kind: ErrorKind::Conflict, req_id: 1, message, .. } if message.contains("agent was replaced")),
                    "{action}: {reply:?}"
                );
                assert!(Arc::ptr_eq(&sup.sessions.lock().await["s1"], &next));
                assert_eq!(*next.run.outcome.lock().unwrap(), LastOutcome::Running);
                assert!(sup.store.session("s1").await.unwrap().is_some());
                assert!(!listing_says_sealed(&sup).await);
            }

            // A Stop card without a description and one describing the
            // current agent both reach the ordinary Stop safeguards. A
            // card naming another replacement must fail the identity check.
            let current = sup.sessions.lock().await["s1"].clone();
            *current.run.outcome.lock().unwrap() = LastOutcome::Launching;
            assert!(terminal_less_launch_may_be_live(&current));
            for target in [
                AgentTarget::Unchecked,
                AgentTarget::Exact(Some("next".into())),
            ] {
                let reply = ask(&sup, stop(target)).await;
                assert!(
                    matches!(&reply, ControlMsg::Error { message, .. } if message == UNCONFIRMED_LAUNCH_STOP_REFUSAL),
                    "{reply:?}"
                );
            }
            let stale = ask(&sup, stop(AgentTarget::Exact(Some("previous".into())))).await;
            assert!(
                matches!(&stale, ControlMsg::Error { message, .. } if message.contains("agent was replaced")),
                "{stale:?}"
            );
        }

        /// The refusal kind a sealed supervisor gives, whatever the entry
        /// point; anything else fails with what came back.
        fn assert_sealed_refusal(reply: &ControlMsg, what: &str) {
            assert!(
                matches!(
                    reply,
                    ControlMsg::Error {
                        kind: ErrorKind::Sealed,
                        ..
                    }
                ),
                "{what} on a sealed supervisor must be refused as sealed, got {reply:?}"
            );
        }

        fn unkeyed_create(cwd: &std::path::Path) -> ControlMsg {
            let ControlMsg::CreateSession {
                prompt,
                named_start,
                goal_consent,
                cwd,
                launch,
                inherit_agent,
                title,
                cols,
                rows,
                confirm_yolo,
                github_checkout,
                key_lives_with_session,
                request_fingerprint,
                ..
            } = queued_create(cwd, "unused", false)
            else {
                unreachable!("queued_create builds a create");
            };
            ControlMsg::CreateSession {
                agent_replace: None,
                bulk_replace: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                req_id: 42,
                synthetic_prompt: false,
                prompt,
                named_start,
                goal_consent,
                cwd,
                launch,
                inherit_agent,
                title,
                cols,
                rows,
                intent_key: None,
                confirm_yolo,
                github_checkout,
                key_lives_with_session,
                request_fingerprint,
            }
        }

        /// The create half of a bulk Replace of the ended, tabless source
        /// these tests plant. The source can be gone by admission time.
        fn replacing_source(mut request: ControlMsg) -> ControlMsg {
            let ControlMsg::CreateSession { bulk_replace, .. } = &mut request else {
                unreachable!("the fixture builds a create");
            };
            *bulk_replace = Some(farhelm_proto::BulkReplace {
                session_id: "s1".into(),
                guard: farhelm_proto::DeleteGuard::NothingAlive,
            });
            request
        }

        /// A session can leave a checkout behind on either Delete route.
        /// Use an unresolved plan so the folder is preserved regardless of
        /// filesystem support for moving checkouts into the trash. Both
        /// replies must carry the exact path separately from the prose.
        #[farhelm_testtrace::test]
        async fn both_delete_replies_carry_the_unresolved_checkout_path() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            plant(&sup, "remaining").await;
            let ordinary = ControlMsg::DeleteSession {
                expected_agent_instance: None,
                force_damaged_records: false,
                bulk_replace: false,
                req_id: 1,
                session_id: "ordinary".into(),
                guard: farhelm_proto::DeleteGuard::Unconditional,
                refuse_if_agent_request_in_flight: false,
            };
            for (id, request) in [
                ("ordinary", ordinary),
                ("environment", seal_delete(2, "environment")),
            ] {
                plant(&sup, id).await;
                let root = state.path().join(id);
                let candidate = root.join("unfinished checkout");
                std::fs::create_dir_all(&candidate).unwrap();
                {
                    let conn = sup.store.conn.lock();
                    let plan = crate::working_copies::record_planned(
                        &conn,
                        &crate::working_copies::PlannedWorkingCopy {
                            id: uuid::Uuid::new_v4().to_string(),
                            canonical_root: root.to_str().unwrap().into(),
                            repo_owner: "acme".into(),
                            repo_name: "repo".into(),
                            original_basename: "unfinished checkout".into(),
                            origin_session_id: id.into(),
                            root_identity: None,
                            preparation_snapshot: None,
                        },
                    )
                    .unwrap();
                    assert!(plan.canonical_path.is_none());
                    crate::working_copies::add_member(&conn, id, &plan.id).unwrap();
                }
                assert!(candidate.is_dir());
                let (notice, paths) = match ask(&sup, request).await {
                    ControlMsg::SessionDeleted {
                        req_id: 1,
                        notice: Some(notice),
                        notice_paths,
                        ..
                    }
                    | ControlMsg::SessionDeletedOrSealed {
                        req_id: 2,
                        outcome: farhelm_proto::SealOutcome::Deleted { remaining: 1 },
                        notice: Some(notice),
                        notice_paths,
                    } => (notice, notice_paths),
                    other => panic!("expected a checkout notice for {id}, got {other:?}"),
                };
                let path = candidate.to_str().unwrap();
                assert!(notice.contains(path), "{notice}");
                assert_eq!(paths, [path]);
            }
        }

        /// Why: deleting a finished helper session must not destroy the
        /// environment the session that spawned it still works in (the
        /// maintainer's 2026-11-12 decision). Spec: with other sessions on
        /// the supervisor, the Delete removes only the chosen session,
        /// answers `Deleted` with how many others it counted, and leaves the
        /// supervisor unsealed: its listing says so and a create is not
        /// refused as sealed.
        #[farhelm_testtrace::test]
        async fn a_delete_with_other_sessions_left_removes_only_that_one_and_counts_the_rest() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            for id in ["s1", "s2", "s3"] {
                plant(&sup, id).await;
            }

            let reply = ask(&sup, seal_delete(1, "s1")).await;
            assert!(
                matches!(
                    reply,
                    ControlMsg::SessionDeletedOrSealed {
                        req_id: 1,
                        outcome: farhelm_proto::SealOutcome::Deleted { remaining: 2 },
                        ..
                    }
                ),
                "{reply:?}"
            );
            assert!(
                sup.store.session("s1").await.unwrap().is_none(),
                "s1's row is gone"
            );
            assert!(
                !sup.sessions.lock().await.contains_key("s1"),
                "s1's entry is gone"
            );
            for id in ["s2", "s3"] {
                assert!(sup.store.session(id).await.unwrap().is_some(), "{id} stays");
            }
            assert!(!sup.store.is_sealed().await.unwrap());
            assert!(!listing_says_sealed(&sup).await);
            let create = ask(&sup, unkeyed_create(state.path())).await;
            assert!(
                !matches!(
                    create,
                    ControlMsg::Error {
                        kind: ErrorKind::Sealed,
                        ..
                    }
                ),
                "an unsealed supervisor must not refuse a create as sealed: {create:?}"
            );
        }

        /// Why: once the environment's last session is gone the helm destroys
        /// the environment, and nothing may start inside it in the meantime,
        /// or a session (and for Tensorlake, its bill) would be destroyed
        /// unseen. Spec: the last session's Delete answers `Sealed`; the seal
        /// is durable, reported on every listing, and refuses a create with
        /// and without an intent key, a Restart, a Restart with and a tab
        /// open as `Sealed`; a repeat of the Delete, for any session, answers
        /// `Sealed` again. A bulk Replace must hear `Sealed` even though
        /// its source is gone, or the helm says the environment was kept.
        #[farhelm_testtrace::test]
        async fn the_last_sessions_delete_seals_and_refuses_every_new_session_or_run() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            plant(&sup, "s1").await;
            assert!(
                !listing_says_sealed(&sup).await,
                "premise: unsealed at first"
            );

            let reply = ask(&sup, seal_delete(1, "s1")).await;
            assert!(
                matches!(
                    reply,
                    ControlMsg::SessionDeletedOrSealed {
                        req_id: 1,
                        outcome: farhelm_proto::SealOutcome::Sealed,
                        notice: None,
                        ref notice_paths,
                    } if notice_paths.is_empty()
                ),
                "{reply:?}"
            );
            assert!(
                sup.store.session("s1").await.unwrap().is_none(),
                "s1's row is gone"
            );
            assert!(
                sup.store.is_sealed().await.unwrap(),
                "the seal is in the store"
            );
            assert!(
                listing_says_sealed(&sup).await,
                "the listing carries the seal"
            );

            assert_sealed_refusal(&ask(&sup, unkeyed_create(state.path())).await, "a create");
            assert_sealed_refusal(
                &ask(&sup, queued_create(state.path(), "after-the-seal", false)).await,
                "a keyed create",
            );
            assert!(!sup.sessions.lock().await.contains_key("s1"));
            for request in [
                unkeyed_create(state.path()),
                queued_create(state.path(), "bulk-after-the-seal", false),
            ] {
                let refused = ask(&sup, replacing_source(request)).await;
                assert_sealed_refusal(&refused, "bulk Replace after the source was deleted");
                assert!(
                    matches!(
                        refused,
                        ControlMsg::Error {
                            lasting_refusal: false,
                            create_unaccepted: false,
                            ..
                        }
                    ),
                    "a sealed refusal records nothing: {refused:?}"
                );
            }
            assert_sealed_refusal(
                &ask(
                    &sup,
                    ControlMsg::RestartSession {
                        expected_agent_instance: None,
                        bulk: false,
                        extra_instructions: None,
                        setup_persistent_hooks: Default::default(),
                        req_id: 3,
                        named_start: None,
                        goal_consent: None,
                        session_id: "s1".into(),
                        stop_if_running: true,
                        with: None,
                        expected_launch: None,
                    },
                )
                .await,
                "a Restart",
            );
            assert_sealed_refusal(
                &ask(
                    &sup,
                    ControlMsg::RestartSession {
                        expected_agent_instance: None,
                        bulk: false,
                        extra_instructions: None,
                        setup_persistent_hooks: Default::default(),
                        req_id: 4,
                        named_start: None,
                        goal_consent: None,
                        session_id: "s1".into(),
                        stop_if_running: true,
                        with: Some(SessionLaunch::plain_command("agent")),
                        expected_launch: None,
                    },
                )
                .await,
                "a Restart with",
            );
            let tab = sup.open_tab("s1").await;
            assert!(
                matches!(&tab, Err(error) if error.kind == ErrorKind::Sealed),
                "a tab open on a sealed supervisor must be refused as sealed"
            );
            for (req_id, id) in [(5, "s1"), (6, "never-existed")] {
                let again = ask(&sup, seal_delete(req_id, id)).await;
                assert!(
                    matches!(
                        again,
                        ControlMsg::SessionDeletedOrSealed {
                            outcome: farhelm_proto::SealOutcome::Sealed,
                            ..
                        }
                    ),
                    "a repeat for {id} must answer sealed: {again:?}"
                );
            }
        }

        /// Refusing a fresh key because the source is missing must spend
        /// the key for the usual refusal window. Otherwise a retry after
        /// the source returns could silently create a replacement.
        #[farhelm_testtrace::test]
        async fn a_bulk_replace_replays_the_missing_source_refusal() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            let key = "missing-source";
            let request = replacing_source(queued_create(state.path(), key, false));
            assert!(sup.store.reservation(key).await.unwrap().is_none());
            assert!(!sup.sessions.lock().await.contains_key("s1"));
            let refused = ask(&sup, request.clone()).await;
            assert!(
                matches!(&refused, ControlMsg::Error {
                    kind: ErrorKind::Conflict, message, create_unaccepted: true, ..
                } if message.contains("original session is no longer available")),
                "{refused:?}"
            );
            let recorded = sup
                .store
                .reservation(key)
                .await
                .unwrap()
                .expect("the refusal");
            assert!(
                sup.store
                    .session(&recorded.session_id)
                    .await
                    .unwrap()
                    .is_none()
            );

            plant(&sup, "s1").await;
            let source = sup.sessions.lock().await["s1"].clone();
            assert_eq!(
                entry_info(&source)
                    .bulk_replace_refusal(Some(farhelm_proto::DeleteGuard::NothingAlive)),
                None,
                "premise: a fresh request could now replace this session"
            );
            assert_eq!(ask(&sup, request).await, refused);
            assert_eq!(sup.store.reservation(key).await.unwrap(), Some(recorded));
        }

        /// The source can go after the approval card was answered. An
        /// agent can't see the app, so the refusal has to say that no
        /// second session started.
        #[farhelm_testtrace::test]
        async fn an_agent_replace_of_a_missing_source_says_nothing_started() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            assert!(!sup.sessions.lock().await.contains_key("s1"));
            let mut request = unkeyed_create(state.path());
            let ControlMsg::CreateSession { agent_replace, .. } = &mut request else {
                unreachable!("the fixture builds a create");
            };
            *agent_replace = Some(farhelm_proto::AgentReplace {
                session_id: "s1".into(),
                guard: farhelm_proto::DeleteGuard::NothingAlive,
                expected_launch: None,
            });
            let refused = ask(&sup, request).await;
            assert!(
                matches!(&refused, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
                    if message.starts_with("No replacement was started. ")
                        && message.contains("original session is no longer available")),
                "{refused:?}"
            );
            assert!(sup.sessions.lock().await.is_empty(), "nothing started");
        }

        /// A missing source prevents another launch. A retry asking only
        /// for the existing replacement's id must still get it, even after
        /// the environment seals, so the helm can tell what ran.
        #[farhelm_testtrace::test]
        async fn a_sealed_supervisor_still_answers_a_replayed_bulk_create() {
            let state = StateDir::new();
            let sup = host_supervisor(state.path(), dummy_exe()).await.unwrap();
            plant(&sup, "s1").await;
            let request = replacing_source(queued_create(state.path(), "replacement", false));
            let created = ask(&sup, request.clone()).await;
            let ControlMsg::SessionCreated {
                session: replacement,
                ..
            } = created
            else {
                panic!("premise: expected a replacement, got {created:?}");
            };
            assert_ne!(replacement.id, "s1");
            let deleted = ask(&sup, seal_delete(2, "s1")).await;
            assert!(
                matches!(
                    deleted,
                    ControlMsg::SessionDeletedOrSealed {
                        outcome: farhelm_proto::SealOutcome::Deleted { remaining: 1 },
                        ..
                    }
                ),
                "premise: only the replacement remains: {deleted:?}"
            );
            assert!(!sup.sessions.lock().await.contains_key("s1"));
            assert!(!listing_says_sealed(&sup).await);
            let fresh = ask(&sup, replacing_source(unkeyed_create(state.path()))).await;
            assert!(
                matches!(&fresh, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
                    if message.contains("original session is no longer available")),
                "a new launch needs its source: {fresh:?}"
            );

            // A second Delete can seal the environment and then fail
            // during teardown, leaving this session and its reservation.
            assert!(matches!(
                sup.store
                    .seal_unless_other_sessions(&replacement.id)
                    .await
                    .unwrap(),
                crate::store::SealCount::Sealed
            ));
            sup.sealed.store(true, Ordering::SeqCst);
            assert!(listing_says_sealed(&sup).await);
            let replay = ask(&sup, request).await;
            assert!(
                matches!(&replay, ControlMsg::SessionCreated { session, .. } if session.id == replacement.id),
                "a pure replay must answer with the existing replacement: {replay:?}"
            );
        }

        /// Why: a supervisor restart between the seal and the environment's
        /// destruction (an Update, a crash, the host rebooting the container)
        /// must not reopen the environment. Spec: a supervisor started again
        /// on a sealed state directory lists itself as sealed and refuses a
        /// create.
        #[farhelm_testtrace::test]
        async fn the_seal_outlives_a_supervisor_restart() {
            let state = StateDir::new();
            {
                let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                    .await
                    .unwrap();
                plant(&sup, "s1").await;
                let reply = ask(&sup, seal_delete(1, "s1")).await;
                assert!(
                    matches!(
                        reply,
                        ControlMsg::SessionDeletedOrSealed {
                            outcome: farhelm_proto::SealOutcome::Sealed,
                            ..
                        }
                    ),
                    "premise: sealed, got {reply:?}"
                );
            }
            let again = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            assert!(listing_says_sealed(&again).await);
            assert_sealed_refusal(&ask(&again, unkeyed_create(state.path())).await, "a create");
        }

        /// Plant a pending create reservation under `key` for session `id`,
        /// with no session row. That is the only shape a pending attempt can
        /// have on a sealed supervisor: an attempt that recorded its row is
        /// counted like any other session and keeps the supervisor unsealed.
        /// `scope` is the stored `dedup_scope` spelling, which decides whether
        /// resolving a retry relaunches the attempt (`permanent`) or prunes
        /// it as an orphan and starts fresh (`session_lifetime`).
        fn plant_pending_reservation(
            sup: &Arc<Supervisor>,
            key: &str,
            id: &str,
            fingerprint: &str,
            scope: &str,
        ) {
            sup.store
                .conn
                .lock()
                .execute(
                    "INSERT INTO create_reservations \
                     (intent_key, fingerprint, state, session_id, created_at, dedup_scope) \
                     VALUES (?1, ?2, 'pending', ?3, ?4, ?5)",
                    rusqlite::params![key, fingerprint, id, crate::store::now_unix(), scope],
                )
                .expect("plant the pending reservation");
        }

        /// Why: a create whose earlier attempt left a pending reservation but
        /// no session row is not counted by the seal (the maintainer's
        /// 2026-11-12 decision), so a retry under its key is a way to start a
        /// session inside an environment that is being destroyed unless the
        /// sealed supervisor refuses it. The check sits after reservation
        /// resolution, so that a pure replay still answers, which makes the
        /// retry a separate path from the fresh keyed create the test above
        /// covers. Spec: with only such an attempt beside it, the last
        /// session's Delete still seals; a retry of that attempt is then
        /// refused as `Sealed` both when resolution relaunches it (a
        /// permanent reservation, left as it was) and when resolution prunes
        /// it as an orphan and starts fresh (a session-lifetime one, pruned);
        /// the refusal is not marked `create_unaccepted` and launches nothing.
        #[farhelm_testtrace::test]
        async fn a_create_retry_after_the_seal_is_refused() {
            for scope in ["permanent", "session_lifetime"] {
                let state = StateDir::new();
                let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                    .await
                    .unwrap();
                plant(&sup, "s1").await;
                // An agent's create, because its fingerprint is the helm's
                // request digest and so can be planted without resolving
                // the launch the way the handler would.
                let digest = "a".repeat(64);
                let key = "earlier-attempt";
                plant_pending_reservation(
                    &sup,
                    key,
                    "never-recorded",
                    &super::super::super::core::agent_create_fingerprint(&digest, None),
                    scope,
                );
                let before = sup
                    .store
                    .reservation(key)
                    .await
                    .unwrap()
                    .expect("premise: the earlier attempt is recorded");
                assert_eq!(
                    before.outcome,
                    crate::store::ReservationOutcome::Pending,
                    "{scope}: premise: still pending"
                );
                assert!(
                    sup.store.session("never-recorded").await.unwrap().is_none(),
                    "{scope}: premise: the attempt recorded no row"
                );

                let reply = ask(&sup, seal_delete(1, "s1")).await;
                assert!(
                    matches!(
                        reply,
                        ControlMsg::SessionDeletedOrSealed {
                            outcome: farhelm_proto::SealOutcome::Sealed,
                            ..
                        }
                    ),
                    "{scope}: an attempt without a row is not counted: {reply:?}"
                );

                let mut retry = queued_create(state.path(), key, false);
                if let ControlMsg::CreateSession {
                    request_fingerprint,
                    ..
                } = &mut retry
                {
                    *request_fingerprint = Some(digest);
                }
                let refused = ask(&sup, retry).await;
                assert_sealed_refusal(&refused, &format!("a {scope} create retry"));
                assert!(
                    matches!(
                        refused,
                        ControlMsg::Error {
                            lasting_refusal: false,
                            create_unaccepted: false,
                            ..
                        }
                    ),
                    "{scope}: a sealed refusal records nothing to prove non-acceptance with"
                );
                let after = sup.store.reservation(key).await.unwrap();
                match scope {
                    "permanent" => assert_eq!(
                        after,
                        Some(before),
                        "resolution relaunched it, and the refusal left it as it was"
                    ),
                    _ => assert_eq!(after, None, "resolution pruned the orphan to start fresh"),
                }
                assert!(
                    sup.store.load_all().await.unwrap().is_empty(),
                    "{scope}: nothing was launched"
                );
            }
        }

        /// Why: after a lost reply the helm recovers an accepted
        /// managed-checkout launch by asking the supervisor to inspect it and
        /// then launch it behind a recovery card. On a sealed supervisor the
        /// inspection must not offer a card for a launch the create door
        /// would refuse, and the launch must be refused, or recovery would
        /// clone a checkout and start a session inside an environment that
        /// is being destroyed. Spec: an accepted checkout launch pending with
        /// no session row is offered for recovery while unsealed; after the
        /// last session's Delete seals, both an inspection and a
        /// launch-capable recovery of its key are refused as `Sealed`, the
        /// reservation is left as it was and no checkout is cloned.
        #[farhelm_testtrace::test]
        async fn recovering_an_accepted_checkout_launch_after_the_seal_is_refused() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            plant(&sup, "s1").await;
            let root = state.path().join("checkouts");
            std::fs::create_dir_all(&root).unwrap();
            let canonical_root = root.canonicalize().unwrap().to_string_lossy().into_owned();
            let checkout = farhelm_proto::ResolvedGithubCheckout {
                client_identity: "accepted-checkout-request".into(),
                agent_wrapper_supplied: false,
                wrapper_approved: false,
                repo: farhelm_proto::GithubRepo {
                    owner: "acme".into(),
                    name: "bar".into(),
                },
                root: canonical_root.clone(),
                post_clone: None,
                claude_trust: false,
                keep_spare: false,
                preview: farhelm_proto::CheckoutPreviewBinding {
                    canonical_root: canonical_root.clone(),
                    basename: "bar-1".into(),
                    cwd: format!("{canonical_root}/bar-1"),
                    config_revision: 1,
                },
            };
            let key = "accepted-checkout";
            let fingerprint = create_fingerprint(
                Some(&checkout),
                "",
                &SessionLaunch::plain_command("agent"),
                None,
                None,
            );
            plant_pending_reservation(&sup, key, "never-recorded", &fingerprint, "permanent");
            let before = sup.store.reservation(key).await.unwrap();
            let reconcile = |req_id, inspect_only: bool| ControlMsg::ReconcileGithubCheckout {
                req_id,
                intent_key: key.into(),
                client_identity: checkout.client_identity.clone(),
                cols: 80,
                rows: 24,
                refuse_unknown: false,
                inspect_only,
                expected_fingerprint: (!inspect_only).then(|| fingerprint.clone()),
                approve_wrapper_recovery: false,
            };
            let offered = ask(&sup, reconcile(1, true)).await;
            assert!(
                matches!(
                    offered,
                    ControlMsg::GithubCheckoutReconciled {
                        session: None,
                        snapshot: Some(_),
                        ..
                    }
                ),
                "premise: an unsealed supervisor offers the launch for recovery: {offered:?}"
            );

            let reply = ask(&sup, seal_delete(2, "s1")).await;
            assert!(
                matches!(
                    reply,
                    ControlMsg::SessionDeletedOrSealed {
                        outcome: farhelm_proto::SealOutcome::Sealed,
                        ..
                    }
                ),
                "premise: sealed, got {reply:?}"
            );
            for (req_id, inspect_only, what) in [
                (3, true, "a checkout recovery inspection"),
                (4, false, "a checkout recovery launch"),
            ] {
                assert_sealed_refusal(&ask(&sup, reconcile(req_id, inspect_only)).await, what);
                assert_eq!(
                    sup.store.reservation(key).await.unwrap(),
                    before,
                    "{what} leaves the reservation as it was"
                );
            }
            assert_eq!(
                std::fs::read_dir(&root).unwrap().count(),
                0,
                "no checkout was cloned"
            );
            assert!(sup.store.working_copy_rows().await.unwrap().is_empty());
            assert!(sup.store.load_all().await.unwrap().is_empty());
        }

        /// Why: a Restart takes its session off the in-memory map for the
        /// whole relaunch, so a count of the map would call the environment
        /// empty and seal it under a session that is about to run again.
        /// Spec: a session with a row but no map entry counts.
        #[farhelm_testtrace::test]
        async fn a_session_whose_entry_is_off_the_map_still_counts() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            plant(&sup, "s1").await;
            plant_row(&sup, "mid-restart").await;

            let reply = ask(&sup, seal_delete(1, "s1")).await;
            assert!(
                matches!(
                    reply,
                    ControlMsg::SessionDeletedOrSealed {
                        outcome: farhelm_proto::SealOutcome::Deleted { remaining: 1 },
                        ..
                    }
                ),
                "{reply:?}"
            );
            assert!(!sup.store.is_sealed().await.unwrap());
        }

        /// Why: an agent in the session being deleted may have a spawn in
        /// flight; deciding before it lands would seal the environment over
        /// the session it creates. Spec: the Delete waits for the session's
        /// agent-request fence (held here the way an approved spawn's relay
        /// holds it) without answering, and counts the session the spawn
        /// recorded meanwhile.
        #[farhelm_testtrace::test]
        async fn a_delete_waits_for_the_sessions_agent_request_and_counts_what_it_created() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            plant(&sup, "asker").await;
            let fence = sup.agent_request_locks.claim("asker").await;

            let (mut tasks, mut rx) = dispatch_for_test(&sup, seal_delete(1, "asker")).await;
            tokio::time::timeout(
                Duration::from_secs(5),
                sup.agent_request_locks.claims_reached_for_test("asker", 2),
            )
            .await
            .expect("the delete never reached the agent-request fence");
            assert!(
                matches!(
                    rx.try_recv(),
                    Err(tokio::sync::mpsc::error::TryRecvError::Empty)
                ),
                "the delete must not decide while the asker's request is in flight"
            );
            // The spawn's create records its row before its reply goes back
            // up the relay that holds the fence.
            plant(&sup, "spawned").await;
            drop(fence);
            while tasks.join_next().await.is_some() {}
            let reply: ControlMsg = serde_json::from_slice(&rx.try_recv().unwrap().body).unwrap();
            assert!(
                matches!(
                    reply,
                    ControlMsg::SessionDeletedOrSealed {
                        outcome: farhelm_proto::SealOutcome::Deleted { remaining: 1 },
                        ..
                    }
                ),
                "{reply:?}"
            );
        }

        /// Why: a create holds directory admission until its launch settles;
        /// a Delete deciding meanwhile could seal the environment over it.
        /// Spec: the Delete waits for directory admission (held here as a
        /// launching create holds it) and counts the session that create
        /// recorded.
        #[farhelm_testtrace::test]
        async fn a_delete_waits_for_a_create_holding_directory_admission_and_counts_it() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            plant(&sup, "s1").await;
            let admission = Arc::clone(&sup.working_copy_operations).lock_owned().await;

            let (mut tasks, mut rx) = dispatch_for_test(&sup, seal_delete(1, "s1")).await;
            // The delete is in flight once it holds the session's fence;
            // whether it then waits at the permit or at directory admission,
            // it cannot decide before the admission held here is released.
            // The outcome is the proof: deciding early would have sealed.
            tokio::time::timeout(Duration::from_secs(5), async {
                while !sup.agent_request_locks.claimed_for_test("s1") {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .expect("the delete never claimed the session's fence");
            plant(&sup, "launching").await;
            drop(admission);
            while tasks.join_next().await.is_some() {}
            let reply: ControlMsg = serde_json::from_slice(&rx.try_recv().unwrap().body).unwrap();
            assert!(
                matches!(
                    reply,
                    ControlMsg::SessionDeletedOrSealed {
                        outcome: farhelm_proto::SealOutcome::Deleted { remaining: 1 },
                        ..
                    }
                ),
                "{reply:?}"
            );
        }

        /// Why: two Deletes of an environment's last two sessions at once (the
        /// window's and an agent's, say) must end with the environment sealed
        /// and nothing left, never two "the environment stays" answers over an
        /// empty, unsealed environment that keeps running (and billing). Spec:
        /// two concurrent Deletes of the only two sessions answer one `Deleted
        /// { remaining: 1 }` and one `Sealed`.
        #[farhelm_testtrace::test]
        async fn two_deletes_of_the_last_two_sessions_end_with_one_deleted_and_one_sealed() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            plant(&sup, "s1").await;
            plant(&sup, "s2").await;

            let (first, second) = tokio::join!(
                ask(&sup, seal_delete(1, "s1")),
                ask(&sup, seal_delete(2, "s2"))
            );
            let outcomes: Vec<_> = [first, second]
                .into_iter()
                .map(|reply| match reply {
                    ControlMsg::SessionDeletedOrSealed { outcome, .. } => outcome,
                    other => panic!("expected an environment delete reply, got {other:?}"),
                })
                .collect();
            assert!(
                outcomes.contains(&farhelm_proto::SealOutcome::Deleted { remaining: 1 })
                    && outcomes.contains(&farhelm_proto::SealOutcome::Sealed),
                "{outcomes:?}"
            );
            assert!(sup.store.is_sealed().await.unwrap());
        }

        /// Delete refuses before sealing when its agent-request fence or directory admission stays held.
        /// Holding each lock on its own proves that the budget covers both, even when an unrecorded create
        /// holds directory admission and there is still only one stored session to count.
        #[farhelm_testtrace::test]
        async fn a_delete_that_cannot_get_its_locks_in_time_refuses_and_changes_nothing() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe_and_timeouts(
                state.path(),
                dummy_exe(),
                SupervisorTimeouts {
                    seal_delete_wait: Duration::from_millis(200),
                    ..SupervisorTimeouts::default()
                },
            )
            .await
            .unwrap();
            plant(&sup, "s1").await;
            let refused = |reply| {
                assert!(
                    matches!(&reply, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
                        if message.contains("nothing was deleted")),
                    "{reply:?}"
                );
            };
            let fence = sup.agent_request_locks.claim("s1").await;
            refused(ask(&sup, seal_delete(1, "s1")).await);
            drop(fence);

            let _directory = sup.working_copy_operations.lock().await;
            refused(ask(&sup, seal_delete(2, "s1")).await);
            assert!(sup.store.session("s1").await.unwrap().is_some(), "s1 stays");
            assert!(!sup.store.is_sealed().await.unwrap(), "nothing was sealed");
        }

        /// A previous launch's agent host can still need cleanup too.
        /// Keep both failures and the Podman warning without promising
        /// another chance to clean up a sealed environment.
        #[test]
        fn sealed_delete_reports_every_failed_agent_host() {
            let error = TeardownError::WithPodmanWarning(
                Box::new(TeardownError::AgentShutdown(
                    "first failure; second failure".into(),
                )),
                "Podman warning".into(),
            );
            let notice = delete_failure_message(error, CleanupAction::SealedDelete);
            assert!(
                notice.contains(
                    "agent processes ended (first failure; second failure). Podman warning"
                ) && !notice.contains("retry"),
                "{notice}"
            );
        }

        /// The manager can list a leftover tab scope and then fail to
        /// answer queries about it. The seal survives that failure, so the
        /// notice must name the scope and explain what ends its processes.
        /// A second Delete doesn't check the scope again.
        #[cfg(target_os = "linux")]
        #[farhelm_testtrace::test]
        async fn a_failed_scope_check_after_the_seal_does_not_suggest_retrying() {
            let state = StateDir::new();
            let id = uuid::Uuid::new_v4().to_string();
            let unit = crate::scope::tab_unit_name(&id, &uuid::Uuid::new_v4().to_string()).unwrap();
            let queries = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let count = Arc::clone(&queries);
            let scopes = crate::scope::ScopeManager::fake_with_matching_units(
                true,
                vec![unit.clone()],
                Arc::new(|_| {}),
            )
            .with_scope_answer(Box::new(move |_| {
                count.fetch_add(1, Ordering::SeqCst);
                anyhow::bail!("unit query failed")
            }));
            let sup = Supervisor::new_with_seams(
                state.path(),
                dummy_exe(),
                SupervisorTimeouts::default(),
                SupervisorSeams {
                    scopes: Arc::new(scopes),
                    ..SupervisorSeams::default()
                },
            )
            .await
            .unwrap();
            plant(&sup, &id).await;
            assert!(!sup.store.is_sealed().await.unwrap());

            let reply = ask(&sup, seal_delete(1, &id)).await;
            assert!(
                matches!(&reply, ControlMsg::SessionDeletedOrSealed {
                    outcome: farhelm_proto::SealOutcome::Sealed, notice: Some(notice), notice_paths, ..
                } if notice_paths.is_empty() && notice.contains("couldn't report whether processes remain")
                    && notice.contains("Deleting the sandbox or container")
                    && notice.contains(&unit)
                    && !notice.contains("session was kept")
                    && !notice.contains("Try again")),
                "{reply:?}"
            );
            let attempts = queries.load(Ordering::SeqCst);
            assert!(attempts > 0);
            let repeat = ask(&sup, seal_delete(2, &id)).await;
            assert!(
                matches!(
                    repeat,
                    ControlMsg::SessionDeletedOrSealed {
                        outcome: farhelm_proto::SealOutcome::Sealed,
                        notice: None,
                        ref notice_paths,
                        ..
                    } if notice_paths.is_empty()
                ),
                "{repeat:?}"
            );
            assert_eq!(queries.load(Ordering::SeqCst), attempts);
        }

        /// Why: once the seal is durable the environment is going to be
        /// destroyed whatever happens to this session's cleanup inside it,
        /// so the helm must still hear "sealed" (and destroy it), and the
        /// session left behind must not be restarted into a doomed
        /// environment. Spec: with the teardown failing after the seal (its
        /// attachment quarantine blocked by a file where the quarantine
        /// directory goes), the reply is `Sealed` with a notice, the row
        /// stays, and a Restart of it is refused as sealed.
        #[farhelm_testtrace::test]
        async fn a_teardown_failing_after_the_seal_still_answers_sealed() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            plant(&sup, "s1").await;
            let attachments = crate::attachments::attachments_root(state.path());
            std::fs::create_dir_all(attachments.join("s1")).expect("an attachment directory");
            std::fs::write(attachments.join(".quarantine"), b"not a directory")
                .expect("block the quarantine");

            let reply = ask(&sup, seal_delete(1, "s1")).await;
            assert!(
                matches!(
                    &reply,
                    ControlMsg::SessionDeletedOrSealed {
                        outcome: farhelm_proto::SealOutcome::Sealed,
                        notice: Some(notice),
                        ..
                    } if notice.contains("sealed for deletion")
                ),
                "{reply:?}"
            );
            assert!(
                sup.store.session("s1").await.unwrap().is_some(),
                "the row stays"
            );
            assert!(sup.store.is_sealed().await.unwrap());
            assert_sealed_refusal(
                &ask(
                    &sup,
                    ControlMsg::RestartSession {
                        expected_agent_instance: None,
                        bulk: false,
                        extra_instructions: None,
                        setup_persistent_hooks: Default::default(),
                        req_id: 2,
                        named_start: None,
                        goal_consent: None,
                        session_id: "s1".into(),
                        stop_if_running: true,
                        with: None,
                        expected_launch: None,
                    },
                )
                .await,
                "a Restart of the session left behind",
            );
        }

        /// A Restart keeps the session's lifecycle claim through its whole
        /// relaunch, so that claim must share Delete's admission bound. With only the
        /// session's lifecycle claim held past the bound, the Delete answers
        /// "nothing was deleted", and releasing the claim afterwards deletes
        /// and seals nothing.
        #[farhelm_testtrace::test]
        async fn a_held_lifecycle_claim_ends_in_a_refusal_not_a_late_decision() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe_and_timeouts(
                state.path(),
                dummy_exe(),
                SupervisorTimeouts {
                    seal_delete_wait: Duration::from_millis(200),
                    ..SupervisorTimeouts::default()
                },
            )
            .await
            .unwrap();
            plant(&sup, "s1").await;
            let lifecycle = sup.lifecycle_locks.claim("s1").await;

            let reply = ask(&sup, seal_delete(1, "s1")).await;
            assert!(
                matches!(
                    &reply,
                    ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
                        if message.contains("nothing was deleted")
                ),
                "{reply:?}"
            );
            drop(lifecycle);
            // `ask` joined every task the request started, so nothing of it
            // can act once the claim is free.
            assert!(sup.store.session("s1").await.unwrap().is_some(), "s1 stays");
            assert!(!sup.store.is_sealed().await.unwrap(), "nothing was sealed");
        }

        /// Why: the first Delete keeps its locks through cleanup that can be
        /// slow, and that cleanup is superseded by the environment's
        /// destruction; a repeat (the retry of a lost reply) must hear
        /// "sealed" at once, not "busy, nothing was deleted". Spec: with the
        /// sealing Delete held in its post-seal cleanup, a repeat for the
        /// same session answers `Sealed` while it is still held.
        #[farhelm_testtrace::test]
        async fn a_repeat_during_post_seal_cleanup_answers_sealed_at_once() {
            let state = StateDir::new();
            let reached = Arc::new(tokio::sync::Notify::new());
            let release = Arc::new(tokio::sync::Semaphore::new(0));
            let gate: super::super::super::core::DeletedSessionCleanupGate = {
                let reached = Arc::clone(&reached);
                let release = Arc::clone(&release);
                Arc::new(move || {
                    let reached = Arc::clone(&reached);
                    let release = Arc::clone(&release);
                    Box::pin(async move {
                        reached.notify_one();
                        release
                            .acquire()
                            .await
                            .expect("the gate is never closed")
                            .forget();
                    })
                })
            };
            let sup = Supervisor::new_with_seams(
                state.path(),
                dummy_exe(),
                SupervisorTimeouts::default(),
                SupervisorSeams {
                    faults: crate::service::FaultHooks {
                        deleted_session_cleanup_gate: Some(gate),
                        ..crate::service::FaultHooks::default()
                    },
                    ..SupervisorSeams::default()
                },
            )
            .await
            .unwrap();
            plant(&sup, "s1").await;

            let (mut first_tasks, mut first_rx) =
                dispatch_for_test(&sup, seal_delete(1, "s1")).await;
            tokio::time::timeout(Duration::from_secs(20), reached.notified())
                .await
                .expect("the sealing Delete never reached its post-seal cleanup");
            assert!(
                sup.store.is_sealed().await.unwrap(),
                "premise: sealed before cleanup"
            );

            let repeat =
                tokio::time::timeout(Duration::from_secs(5), ask(&sup, seal_delete(2, "s1")))
                    .await
                    .expect("a repeat must not wait behind the first Delete's cleanup");
            assert!(
                matches!(
                    repeat,
                    ControlMsg::SessionDeletedOrSealed {
                        req_id: 2,
                        outcome: farhelm_proto::SealOutcome::Sealed,
                        ..
                    }
                ),
                "{repeat:?}"
            );
            release.add_permits(1);
            while first_tasks.join_next().await.is_some() {}
            let first: ControlMsg =
                serde_json::from_slice(&first_rx.try_recv().unwrap().body).unwrap();
            assert!(
                matches!(
                    first,
                    ControlMsg::SessionDeletedOrSealed {
                        outcome: farhelm_proto::SealOutcome::Sealed,
                        ..
                    }
                ),
                "{first:?}"
            );
        }

        /// Why: the seal is what tells the helm to destroy the environment;
        /// if listing the sessions fails (a session whose teardown failed
        /// after the seal may no longer be describable) the helm must still
        /// learn of it. Spec: a sealed supervisor whose listing fails answers
        /// a listing with no sessions, marked cut short so no removal is
        /// inferred, and sealed; an unsealed one answers the error.
        #[farhelm_testtrace::test]
        fn a_sealed_supervisor_reports_the_seal_even_when_its_listing_fails() {
            let failed = || Err(anyhow::anyhow!("the checkout registry could not be read"));
            assert!(matches!(
                list_reply(1, failed(), false),
                ControlMsg::Error {
                    req_id: 1,
                    kind: ErrorKind::Internal,
                    ..
                }
            ));
            let sealed = list_reply(2, failed(), true);
            assert!(
                matches!(
                    &sealed,
                    ControlMsg::SessionList { req_id: 2, sessions, truncated: true, sealed: true }
                        if sessions.is_empty()
                ),
                "{sealed:?}"
            );
        }

        /// Why: the send replaces a listing too large for one frame with an
        /// error, which would take the seal with it; a session left behind by
        /// a teardown that failed after the seal can be that large. Spec:
        /// through the real call site (`handle_list_sessions`, `send_reply`),
        /// a sealed supervisor whose only session's title alone exceeds a
        /// frame answers the minimal sealed listing.
        #[farhelm_testtrace::test]
        async fn a_sealed_listing_too_large_for_a_frame_still_reports_the_seal() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            let mut entry = entry_with(None, LastOutcome::Running);
            entry.info.id = "s1".to_string();
            entry.info.title = "x".repeat(farhelm_proto::MAX_FRAME_LEN as usize);
            sup.sessions
                .lock()
                .await
                .insert("s1".to_string(), Arc::new(entry));
            sup.sealed.store(true, Ordering::SeqCst);

            let reply = ask(&sup, ControlMsg::ListSessions { req_id: 3 }).await;
            assert!(
                matches!(
                    &reply,
                    ControlMsg::SessionList { req_id: 3, sessions, truncated: true, sealed: true }
                        if sessions.is_empty()
                ),
                "{reply:?}"
            );
        }

        /// Why: a retry of a Delete whose reply was lost must not be read as
        /// a failure on an unsealed supervisor; the helm treats `NotFound`
        /// here as "that attempt deleted only this session". Spec: a
        /// session that does not exist on an unsealed supervisor answers
        /// `NotFound`, and nothing is sealed.
        #[farhelm_testtrace::test]
        async fn a_missing_session_on_an_unsealed_supervisor_is_not_found() {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .unwrap();
            plant(&sup, "s2").await;
            let reply = ask(&sup, seal_delete(1, "gone")).await;
            assert!(
                matches!(
                    reply,
                    ControlMsg::Error {
                        kind: ErrorKind::NotFound,
                        ..
                    }
                ),
                "{reply:?}"
            );
            assert!(!sup.store.is_sealed().await.unwrap());
        }
    }
}
