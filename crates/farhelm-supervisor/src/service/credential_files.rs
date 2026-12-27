//! The helm's delivery of Farhelm's own credential files into this supervisor's state directory
//! ([`ControlMsg::SyncCredentialFile`]).
//!
//! An ordinary SSH host gets the credentials the user chose for it as two private files the supervisor already
//! reads at every agent spawn, shell tab and managed clone: `<state_dir>/agent-credentials` and
//! `<state_dir>/github-token`. Environment hosts get the same files through provisioning; an ordinary host gets them
//! over the helm connection that is already open, so delivery needs no second SSH session (which an interactive
//! sign-in or a one-session server would refuse). This module is the supervisor's half: it validates the content,
//! installs or removes exactly one of those two files, and answers.
//!
//! What it never does is as important: it writes no path the request chooses (the request names a slot, never a
//! path; besides the slot's file it removes only that file's own leftover staged copies), it never touches a vendor's
//! configuration (`~/.claude*`, `~/.codex`, `~/.gitconfig`), and no reply or
//! log line it produces carries the content. Only filesystem errors add detail to a refusal (R-4FXJF).
//!
//! The connection's pre-dispatch spawns [`sync`] on its own task set, like a file stat, so the fsyncs never hold the
//! connection's reader. Two checks keep an older request from overwriting a newer one (R-4FXJF): a request counts
//! only until a helm connection admitted after its own has sent one, and each request carries the helm's order for
//! its slot, which [`CredentialFileWrites`] tries only above the last one tried there. Only full-authority
//! connections reach it; a session-authenticated peer is refused by the restricted dispatcher before anything here
//! runs.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use farhelm_proto::{ControlMsg, CredentialFileSlot, ErrorKind, Frame, SecretText};
use tokio::sync::mpsc;
use tracing::warn;

use super::connection::send_reply;
use super::core::Supervisor;

/// Validation uses literals. Only the file operation can supply an OS diagnostic.
struct Refusal {
    kind: ErrorKind,
    message: Cow<'static, str>,
}

/// The supervisor-wide state that keeps an older credential file delivery from overwriting a newer one in its slot
/// (R-4FXJF). Lives on [`Supervisor`] as `credential_files`.
///
/// The helm can give up on a delivery (its reply bound expires, or the connection's lease ends) while the supervisor
/// still holds it, and then send a newer one for the same slot, on the same connection or on a new one after a
/// reconnect. The abandoned request can be still unread on a stalled old connection, or already read and waiting for
/// this state's mutex (a std mutex, which wakes its waiters in no particular order), when the newer one is applied.
/// Neither read order nor the order the spawned tasks run in says which request is newer, so two rules decide:
///
/// - The fence: the greatest admission number ([`super::agent_relay::HelmLink::admission`]) of any connection that
///   has sent a request, raised as the connection's reader reads it ([`CredentialFileWrites::note_sender`]) and
///   again at the check. A request from a connection numbered below it is answered
///   [`ControlMsg::CredentialFileReplaced`] and writes nothing, whatever its order and whenever it was read. This is
///   what covers a reconnect, a restarted helm, a removed and re-added host and a take-over: each next delivers on a
///   connection admitted after every connection that could still hold a stale request, and its first request fences
///   them all out, those already read and waiting for the lock included. A stale request whose file work started
///   before that first request was read lands, and is then overwritten: the next pass on the new connection sends
///   the slot again, because the helm made the slot's stamp unknown before sending the stale request (and a new
///   owner makes both slots unknown before taking over, or on the local host sends removals of both files
///   until they are confirmed, R-VFXDK), resending above the slot's order if it is answered Behind.
///
///   Fenced on use, never on admission alone: a connection that is admitted and never sends (a duplicate host
///   entry's, dropped right after its hello, or an attempt the helm abandoned) must not lock out the connection the
///   helm actually delivers on. And the fence never moves back when its connection ends: falling back to an older
///   connection would let a stale request still queued there land after the newer connection's delivery (say a helm
///   restarted with its clock behind, whose new connection sent and then died while an older half-open one still
///   holds a higher-ordered request). An older connection the helm hands deliveries back to stays fenced; the helm
///   reports that delivery as failed (R-0FYHC, R-XVWGW).
/// - Past the fence, the helm's order (`SyncCredentialFile::order`) decides: the file work applies a request only
///   when its order is greater than the last order tried on its slot, and answers any other `CredentialFileBehind`
///   with that order as `tried`, leaving the file alone. A slot's order outlives the connection that set it, so a
///   new owner whose orders start below it is told where to resume (R-0FYHC on the helm's side). The two slots are
///   not ordered against each other.
///
/// Both checks and the file work run under one mutex taken inside the blocking task: holding it there, not in the
/// async handler, means cancelling the handler with its connection can neither release it early nor stop a write
/// halfway. It is a leaf in the supervisor's lock order: nothing else is taken while it is held. The fence itself is
/// an atomic outside it, so the reader can raise it without waiting for a write in progress.
pub(crate) struct CredentialFileWrites {
    /// The fence: the greatest admission number of any connection that has sent a request; 0 before any. Only ever
    /// raised.
    fence: std::sync::atomic::AtomicU64,
    /// Per slot, the order of the last delivery whose file operation was attempted, successful or not. A std
    /// mutex, held across the blocking file work.
    tried: std::sync::Mutex<TriedOrders>,
}

impl CredentialFileWrites {
    /// A supervisor's starting state: no fence and nothing tried, so the first declared connection's first request
    /// with any valid order applies.
    ///
    /// Kept in memory only, never persisted, as are the admission numbers the fence compares. A stale request lives
    /// on a connection, and every connection ends with the supervisor process that holds it, so no request sent to
    /// an earlier process can reach a restarted one: there is nothing older left for a stored order or fence to
    /// guard against.
    pub(crate) fn new() -> Self {
        Self {
            fence: std::sync::atomic::AtomicU64::new(0),
            tried: std::sync::Mutex::new(TriedOrders::default()),
        }
    }

    /// Raise the fence to `admission`, the number of a connection whose reader has just read a credential file
    /// request, before its file work is spawned.
    ///
    /// Raising it at the read, not only once the request gets the lock, is what makes the fence follow the order
    /// the requests were sent in: a request an older connection read earlier but that is still waiting for the
    /// lock (which wakes its waiters in no particular order) is refused whichever of the two runs first, instead of
    /// landing and having to be overwritten by the newer connection's resend.
    pub(crate) fn note_sender(&self, admission: u64) {
        self.fence
            .fetch_max(admission, std::sync::atomic::Ordering::SeqCst);
    }
}

/// The order each slot last tried, or 0 (an order no request carries) for a slot nothing has been tried on.
///
/// "Tried", not "applied": the order moves when the file operation is attempted, whether or not it succeeds (see
/// [`apply`]), so it can name a delivery that failed.
#[derive(Default)]
struct TriedOrders {
    agent_credentials: u64,
    github_token: u64,
}

impl TriedOrders {
    fn slot(&mut self, slot: CredentialFileSlot) -> &mut u64 {
        match slot {
            CredentialFileSlot::AgentCredentials => &mut self.agent_credentials,
            CredentialFileSlot::GithubToken => &mut self.github_token,
        }
    }
}

/// What the file work did with a request that passed validation.
enum Applied {
    /// The slot's file now holds the request's content, or is gone for a removal.
    Done,
    /// Not applied: the request's order is not above `tried`, the slot's last tried order.
    Behind { tried: u64 },
    /// Not applied: a connection admitted after the request's own has sent a request (the fence is above it).
    Replaced,
}

/// The refusal for a request on a connection that never declared itself a helm (no hello `helm`, or one that does
/// not answer agent requests): the helm sends these files only on its declared host connection, so nothing else may.
const UNDECLARED: Refusal = Refusal {
    kind: ErrorKind::Unauthorized,
    message: Cow::Borrowed("credential files are accepted only on a helm's host connection"),
};

/// Apply one [`ControlMsg::SyncCredentialFile`] request and answer it on `tx`.
///
/// `admission` is the admission number of the connection the request came on, `None` for a connection that never
/// declared itself a helm. The reply is [`ControlMsg::CredentialFileSynced`] once the file is durably in place or
/// gone, [`ControlMsg::CredentialFileBehind`] (file untouched) when `order` is not above the slot's last tried
/// order, [`ControlMsg::CredentialFileReplaced`] (file untouched) when the fence is above `admission`, or an `Error`
/// with a content-free message. Cancelling this task (its connection closing) cannot tear a write or reorder it against
/// another connection's request: the checks and the file work run to completion on the blocking pool, which the
/// server owns (R-S6GA7). Only this connection-owned wait for them is cancelled, losing the reply.
pub(crate) async fn sync(
    sup: Arc<Supervisor>,
    tx: mpsc::Sender<Frame>,
    req_id: u64,
    admission: Option<u64>,
    slot: CredentialFileSlot,
    order: u64,
    content: Option<SecretText>,
) {
    let reply = match apply(sup, admission, slot, order, content).await {
        Ok(Applied::Done) => ControlMsg::CredentialFileSynced { req_id },
        Ok(Applied::Behind { tried }) => ControlMsg::CredentialFileBehind { req_id, tried },
        Ok(Applied::Replaced) => ControlMsg::CredentialFileReplaced { req_id },
        Err(refusal) => ControlMsg::Error {
            lasting_refusal: false,
            create_unaccepted: false,
            req_id,
            kind: refusal.kind,
            message: refusal.message.into_owned(),
        },
    };
    send_reply(&tx, &reply).await;
}

/// The slot's file in this supervisor's own state directory: the same path its spawn path reads.
fn slot_path(state_dir: &std::path::Path, slot: CredentialFileSlot) -> PathBuf {
    match slot {
        CredentialFileSlot::AgentCredentials => crate::recipe_credentials::host_file(state_dir),
        CredentialFileSlot::GithubToken => crate::github_token::host_file(state_dir),
    }
}

/// Refuse content this supervisor's own reader of the slot's file would refuse at the next spawn.
///
/// Installing such a file would turn a delivery the helm saw succeed into launches that fail later, far from the
/// cause. The size bound comes first so an oversized request is never parsed.
fn validate(slot: CredentialFileSlot, content: &str) -> Result<(), Refusal> {
    if content.len() > slot.max_bytes() {
        return Err(Refusal {
            kind: ErrorKind::InvalidRequest,
            message: "the credential file content is larger than its limit".into(),
        });
    }
    match slot {
        CredentialFileSlot::AgentCredentials => {
            crate::recipe_credentials::RecipeCredentials::parse(content.as_bytes())
                .map(drop)
                .map_err(|_| Refusal {
                    kind: ErrorKind::InvalidRequest,
                    message: "the managed launch credentials content is invalid".into(),
                })
        }
        CredentialFileSlot::GithubToken => {
            crate::github_token::parse(content)
                .map(drop)
                .map_err(|_| Refusal {
                    kind: ErrorKind::InvalidRequest,
                    message: "the GitHub token content is invalid".into(),
                })
        }
    }
}

/// Remove `path`, a file directly in `state_dir`, so that a crash cannot bring back a credential the helm has recorded
/// as withdrawn (R-4FXJF). A file that is already absent is a success.
///
/// The directory is synced in that case too. The file can be absent because an earlier attempt unlinked it and then
/// failed or was killed before its own sync, and that unlink is still undone by a power loss. The helm stops
/// repeating the removal once this one is reported done, so nothing later would make it durable.
fn remove_durably(
    path: &Path,
    state_dir: &Path,
    seam: &dyn crate::files::FaultSeam,
) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    seam.fsync_dir(&std::fs::File::open(state_dir)?)
}

/// Validate, then write or remove the slot's file under the supervisor-wide credential file lock, unless the fence
/// is above the request's connection or the slot has already tried an order at least as great.
///
/// Order 0 is refused: no helm issues it, and it is the value an untouched slot holds, so accepting it would let a
/// request that names no order compete with real ones.
async fn apply(
    sup: Arc<Supervisor>,
    admission: Option<u64>,
    slot: CredentialFileSlot,
    order: u64,
    content: Option<SecretText>,
) -> Result<Applied, Refusal> {
    let Some(admission) = admission else {
        return Err(UNDECLARED);
    };
    if order == 0 {
        return Err(Refusal {
            kind: ErrorKind::InvalidRequest,
            message: "the credential file delivery carries no order".into(),
        });
    }
    if let Some(SecretText(text)) = &content {
        validate(slot, text)?;
    }
    let path = slot_path(&sup.state_dir, slot);
    let state_dir = sup.state_dir.clone();
    let removing = content.is_none();
    let worker = tokio::task::spawn_blocking(move || {
        // Taken here, inside the blocking task, rather than in the async caller: a cancelled caller must neither
        // release the lock while the write it covers is still running nor leave a write half done. Each file
        // operation is atomic on its own, so a poisoned lock protects nothing broken.
        let mut tried = sup
            .credential_files
            .tried
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Under the lock, so the check and the write it allows are one step against every other request: once a
        // newer connection's request has been read, a request from an older one that has not reached this point
        // writes nothing, even one read long before (R-4FXJF). Raised here too, before the order check, for a
        // caller whose reader did not note it; on a real connection `note_sender` has already raised it at read
        // time, which is what makes a request answered Behind fence the older connections.
        let fence = &sup.credential_files.fence;
        if admission < fence.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(Ok(Applied::Replaced));
        }
        fence.fetch_max(admission, std::sync::atomic::Ordering::SeqCst);
        let last = tried.slot(slot);
        if order <= *last {
            return Ok(Ok(Applied::Behind { tried: *last }));
        }
        // The slot moves to this order once the operation is attempted, whether or not it succeeds: a write can
        // fail after its rename, or a removal at the directory fsync, and so take effect anyway. Had the order stayed
        // behind, an older request could then land over it. The helm's retry carries a higher order, and a new
        // owner's lower one gets Behind and resends above it, so nothing is lost by moving early.
        *last = order;
        // A write killed halfway leaves the credential it carried in a staged copy beside the file, where a removal
        // of the file alone would miss it. Writes clear such copies too, since a removal may never come. No write can
        // be in progress here: every one for this slot runs under the lock held above. The directory sync that ends
        // the operation below covers these removals. A failure is kept until after it, so the slot still gets what
        // the user chose, and then fails the request, which makes the helm send again. The reply does not say that it
        // was a copy, so the log does.
        let swept =
            crate::files::remove_staged_copies(&path, &crate::files::RealFs).inspect_err(|error| {
                let error = farhelm_proto::text::escaped(&error.to_string());
                warn!(?slot, %error, "could not remove an interrupted write's copy");
            });
        let done = match content {
            Some(SecretText(text)) => {
                crate::files::write_durable_sync(&path, text.as_bytes(), &crate::files::RealFs)
            }
            None => remove_durably(&path, &state_dir, &crate::files::RealFs),
        };
        done.and(swept).map(|()| Ok(Applied::Done))
    });
    // The OS error carries no credential bytes. A panic payload has no
    // such guarantee, so keep it out of both the reply and this log.
    let error = match worker.await {
        Ok(Ok(outcome)) => return outcome,
        Ok(Err(error)) => farhelm_proto::text::escaped(&error.to_string()),
        Err(_) => "the file operation stopped unexpectedly".into(),
    };
    warn!(?slot, %error, "could not apply a managed credential file delivery");
    let action = if removing { "remove" } else { "write" };
    Err(Refusal {
        kind: ErrorKind::Internal,
        message: format!("could not {action} the managed credential file: {error}").into(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::connection::CONNECTION_WRITER_QUEUE;
    use super::super::core::tests::{StateDir, dummy_exe};
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::Ordering;

    /// A valid managed launch environment, shaped as the helm writes it for a Claude API endpoint.
    const AGENT_FILE: &str = r#"{"env":{"ANTHROPIC_BASE_URL":"http://127.0.0.1:1234","ANTHROPIC_AUTH_TOKEN":"fictional-bearer"}}"#;

    /// A real supervisor on a private state directory of its own, with one synthetic helm link registered, so that
    /// a request run through [`sync`] directly can stand for one on a declared helm connection
    /// ([`last_admission`]). Tests over real connections admit their own, numbered after it.
    async fn fixture() -> (StateDir, Arc<Supervisor>) {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        // Nothing is ever sent on this link, so both receivers can go.
        let (notify, _) = mpsc::channel(1);
        let (shutdown, _) = tokio::sync::watch::channel(false);
        sup.register_helm_link(notify, shutdown).await;
        (state, sup)
    }

    /// The admission number of the helm connection `sup` admitted last: what a request on that connection carries.
    fn last_admission(sup: &Supervisor) -> Option<u64> {
        Some(sup.last_helm_admission.load(Ordering::SeqCst))
    }

    /// Run one request through [`sync`] with its request id as its order, and return its decoded reply. Tests
    /// that use this number their requests to each slot in increasing order, as a helm's orders grow, so every
    /// request is newer than the last one tried there.
    async fn request(
        sup: &Arc<Supervisor>,
        req_id: u64,
        slot: CredentialFileSlot,
        content: Option<&str>,
    ) -> ControlMsg {
        request_with_order(sup, req_id, req_id, slot, content).await
    }

    /// Run one request through [`sync`] with an order the test chooses, which is how a test stands in for a
    /// request the helm sent before (or after) others but that reaches the file work in another order. The request
    /// comes from the helm connection admitted last.
    async fn request_with_order(
        sup: &Arc<Supervisor>,
        req_id: u64,
        order: u64,
        slot: CredentialFileSlot,
        content: Option<&str>,
    ) -> ControlMsg {
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        sync(
            Arc::clone(sup),
            tx,
            req_id,
            last_admission(sup),
            slot,
            order,
            content.map(|text| SecretText(text.to_string())),
        )
        .await;
        let frame = rx.recv().await.expect("every request is answered");
        serde_json::from_slice(&frame.body).expect("the reply decodes")
    }

    /// Names of staging files the atomic write left in the state directory.
    fn staged_leftovers(state_dir: &std::path::Path) -> Vec<String> {
        std::fs::read_dir(state_dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| crate::files::is_staged_temp_name(name))
            .collect()
    }

    fn mode(path: &std::path::Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    /// The protocol's bound for the agent file is the supervisor reader's own cap; if they drift, the helm could
    /// send a file this supervisor installs and then refuses at every spawn (or the reverse). The proto crate
    /// cannot see `farhelm-common`, so the equality is pinned here. Specified: the two constants are equal.
    #[farhelm_testtrace::test]
    fn the_synced_agent_file_bound_is_the_readers_cap() {
        assert_eq!(
            farhelm_proto::MAX_SYNCED_AGENT_CREDENTIALS_BYTES,
            crate::recipe_credentials::MAX_FILE_BYTES
        );
    }

    /// Delivery to an ordinary SSH host must leave exactly the file the spawn path reads, private and complete,
    /// and a later delivery must replace it rather than append or leave the old value.
    ///
    /// Specified: for each slot, `Some` installs the exact bytes at the slot's path in the state directory with
    /// mode 0600 and answers `CredentialFileSynced` with the request's id; a second `Some` replaces the content;
    /// the spawn path's reader accepts what was installed; no staging file is left beside it.
    #[farhelm_testtrace::test]
    async fn a_delivery_installs_and_replaces_the_exact_private_file() {
        let (state, sup) = fixture().await;
        for (slot, first, second) in [
            (
                CredentialFileSlot::GithubToken,
                "fictional-first-token\n",
                "fictional-second-token",
            ),
            (
                CredentialFileSlot::AgentCredentials,
                AGENT_FILE,
                r#"{"env":{}}"#,
            ),
        ] {
            let path = slot_path(state.path(), slot);
            assert!(!path.exists(), "the fixture starts with no {slot:?} file");
            for (req_id, content) in [(1, first), (2, second)] {
                assert_eq!(
                    request(&sup, req_id, slot, Some(content)).await,
                    ControlMsg::CredentialFileSynced { req_id }
                );
                assert_eq!(std::fs::read_to_string(&path).unwrap(), content);
                assert_eq!(mode(&path), 0o600, "{slot:?} must be private");
            }
        }
        assert_eq!(
            crate::github_token::read_file(&crate::github_token::host_file(state.path()))
                .unwrap()
                .as_deref(),
            Some("fictional-second-token")
        );
        crate::recipe_credentials::RecipeCredentials::read(&crate::recipe_credentials::host_file(
            state.path(),
        ))
        .await
        .expect("the spawn path accepts the installed agent file");
        let leftovers = staged_leftovers(state.path());
        assert!(leftovers.is_empty(), "staging files left: {leftovers:?}");
    }

    /// The helm can give up on a delivery while the supervisor still holds it and then send a newer one for the
    /// same slot (R-4FXJF). If the abandoned request reached the file work last and wrote anyway, the host would
    /// keep the old credential while the helm records the newer one as delivered, and nothing would correct it
    /// until the user changed the choice again. The helm's order is what tells the two apart.
    ///
    /// Premise: the slot's newer content is applied first, at order 20, which is the interleaving a late read
    /// produces. Specified: an older write (order 10), an older removal (order 15) and a request at the same order
    /// (20) are each answered `CredentialFileBehind` with `tried` 20 and leave the newer content in place; the
    /// order is per slot, so the other slot still applies a request at order 5; and a later order (21) applies
    /// as usual.
    #[farhelm_testtrace::test]
    async fn a_request_ordered_before_an_applied_one_is_behind_and_leaves_the_file() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        let agent = slot_path(state.path(), CredentialFileSlot::AgentCredentials);
        assert!(
            !token.exists() && !agent.exists(),
            "the fixture starts with no files"
        );

        assert_eq!(
            request_with_order(
                &sup,
                1,
                20,
                CredentialFileSlot::GithubToken,
                Some("fictional-newer-token")
            )
            .await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );
        for (req_id, order, content) in [
            (2, 10, Some("fictional-older-token")),
            (3, 15, None),
            (4, 20, Some("fictional-same-order-token")),
        ] {
            assert_eq!(
                request_with_order(
                    &sup,
                    req_id,
                    order,
                    CredentialFileSlot::GithubToken,
                    content
                )
                .await,
                ControlMsg::CredentialFileBehind { req_id, tried: 20 },
                "order {order}"
            );
            assert_eq!(
                std::fs::read_to_string(&token).unwrap(),
                "fictional-newer-token",
                "order {order} must leave the newer token"
            );
        }

        assert_eq!(
            request_with_order(
                &sup,
                5,
                5,
                CredentialFileSlot::AgentCredentials,
                Some(AGENT_FILE)
            )
            .await,
            ControlMsg::CredentialFileSynced { req_id: 5 }
        );
        assert_eq!(std::fs::read_to_string(&agent).unwrap(), AGENT_FILE);

        assert_eq!(
            request_with_order(&sup, 6, 21, CredentialFileSlot::GithubToken, None).await,
            ControlMsg::CredentialFileSynced { req_id: 6 }
        );
        assert!(!token.exists(), "a later order must still apply");
    }

    /// Order 0 is what an untouched slot holds and no helm sends; accepting it would let a request that names no
    /// order land as if it were the first, and the order is what the whole stale-request guard rests on.
    ///
    /// Specified: a write with order 0 is refused `InvalidRequest` with fixed text that carries no content, writes
    /// nothing, and leaves the slot's order where it was, so the next request at order 1 applies.
    #[farhelm_testtrace::test]
    async fn order_zero_is_refused_with_fixed_text() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        assert!(!token.exists(), "the fixture starts with no token file");
        assert_eq!(
            request_with_order(
                &sup,
                1,
                0,
                CredentialFileSlot::GithubToken,
                Some("fictional-unordered-token")
            )
            .await,
            ControlMsg::Error {
                lasting_refusal: false,
                create_unaccepted: false,
                req_id: 1,
                kind: ErrorKind::InvalidRequest,
                message: "the credential file delivery carries no order".into(),
            }
        );
        assert!(!token.exists(), "a refused request must write nothing");
        assert_eq!(
            request_with_order(
                &sup,
                2,
                1,
                CredentialFileSlot::GithubToken,
                Some("fictional-first-token")
            )
            .await,
            ControlMsg::CredentialFileSynced { req_id: 2 }
        );
        assert_eq!(
            std::fs::read_to_string(&token).unwrap(),
            "fictional-first-token"
        );
    }

    /// A file operation that fails can still have taken effect: a write can fail after its rename, a removal at
    /// the directory fsync. If such a failure left the slot's order where it was, an older request could then land
    /// over content that is on disk (R-4FXJF). So the order moves once the operation is attempted, and a helm that
    /// wants the slot again retries with a higher order, which it issues anyway.
    ///
    /// Premise: order 3 installed the token; then a directory stands at the token's path, so the atomic rename
    /// fails. Specified: a write at order 10 answers `Internal` and leaves the directory; once the directory is
    /// gone, a write at order 5 (below the failed one, above the last one that succeeded) answers
    /// `CredentialFileBehind` with `tried` 10 and writes nothing, and a retry at order 11 answers
    /// `CredentialFileSynced` and installs its content.
    #[farhelm_testtrace::test]
    async fn a_failed_write_still_advances_the_slots_order() {
        let (state, sup) = fixture().await;
        let path = slot_path(state.path(), CredentialFileSlot::GithubToken);
        assert_eq!(
            request_with_order(
                &sup,
                1,
                3,
                CredentialFileSlot::GithubToken,
                Some("fictional-first-token")
            )
            .await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("occupant"), b"x").unwrap();
        assert!(path.is_dir(), "premise: a directory blocks the write");

        let failed = request_with_order(
            &sup,
            2,
            10,
            CredentialFileSlot::GithubToken,
            Some("fictional-failed-token"),
        )
        .await;
        assert!(
            matches!(
                failed,
                ControlMsg::Error {
                    req_id: 2,
                    kind: ErrorKind::Internal,
                    ..
                }
            ),
            "{failed:?}"
        );
        assert!(path.is_dir(), "the occupant must be left alone");

        std::fs::remove_dir_all(&path).unwrap();
        assert_eq!(
            request_with_order(
                &sup,
                3,
                5,
                CredentialFileSlot::GithubToken,
                Some("fictional-older-token")
            )
            .await,
            ControlMsg::CredentialFileBehind {
                req_id: 3,
                tried: 10
            }
        );
        assert!(!path.exists(), "a request behind must write nothing");
        assert_eq!(
            request_with_order(
                &sup,
                4,
                11,
                CredentialFileSlot::GithubToken,
                Some("fictional-retried-token")
            )
            .await,
            ControlMsg::CredentialFileSynced { req_id: 4 }
        );
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "fictional-retried-token"
        );
    }

    /// Choosing `None` for a host's credential must stop the next spawn from using the old one, and the helm
    /// repeats removals on reconnect, so removing an absent file is an ordinary success.
    ///
    /// Specified: `None` unlinks only the slot's file (the other slot's file stays) and answers
    /// `CredentialFileSynced`; a second `None` with no file also answers `CredentialFileSynced`.
    #[farhelm_testtrace::test]
    async fn a_removal_unlinks_only_its_slot_and_tolerates_absence() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        let agent = slot_path(state.path(), CredentialFileSlot::AgentCredentials);
        assert_eq!(
            request(
                &sup,
                1,
                CredentialFileSlot::GithubToken,
                Some("fictional-token")
            )
            .await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );
        assert_eq!(
            request(
                &sup,
                2,
                CredentialFileSlot::AgentCredentials,
                Some(AGENT_FILE)
            )
            .await,
            ControlMsg::CredentialFileSynced { req_id: 2 }
        );
        assert!(token.is_file() && agent.is_file());

        assert_eq!(
            request(&sup, 3, CredentialFileSlot::GithubToken, None).await,
            ControlMsg::CredentialFileSynced { req_id: 3 }
        );
        assert!(!token.exists(), "the token file must be gone");
        assert_eq!(std::fs::read_to_string(&agent).unwrap(), AGENT_FILE);

        assert_eq!(
            request(&sup, 4, CredentialFileSlot::GithubToken, None).await,
            ControlMsg::CredentialFileSynced { req_id: 4 }
        );
        assert!(!token.exists());
    }

    /// Plant a staged copy of `slot`'s file, as a write killed before its rename leaves it.
    fn plant_staged_copy(state_dir: &std::path::Path, slot: CredentialFileSlot) -> PathBuf {
        let name = slot_path(state_dir, slot);
        let name = name.file_name().unwrap().to_str().unwrap();
        let copy = state_dir.join(format!(".{name}.tmp-{}", uuid::Uuid::new_v4()));
        std::fs::write(&copy, "fictional-interrupted").unwrap();
        copy
    }

    /// A write killed halfway leaves its credential in a staged copy. Without a sweep, withdrawing the credential
    /// would report success while the secret stayed in the state directory (R-4FXJF).
    ///
    /// Specified: for each slot, a removal and then a write each remove that slot's staged copy and answer
    /// `CredentialFileSynced`, while the other slot's copy and an unrelated dotfile stay.
    #[farhelm_testtrace::test]
    async fn a_request_removes_its_slots_staged_copies() {
        for (slot, other, content) in [
            (
                CredentialFileSlot::GithubToken,
                CredentialFileSlot::AgentCredentials,
                "fictional-token",
            ),
            (
                CredentialFileSlot::AgentCredentials,
                CredentialFileSlot::GithubToken,
                AGENT_FILE,
            ),
        ] {
            let (state, sup) = fixture().await;
            let others = plant_staged_copy(state.path(), other);
            let unrelated = state.path().join(".unrelated.tmp-file");
            std::fs::write(&unrelated, b"keep").unwrap();
            for (req_id, content) in [(1, None), (2, Some(content))] {
                let copy = plant_staged_copy(state.path(), slot);
                assert!(copy.is_file(), "premise: {slot:?} has a staged copy");
                assert_eq!(
                    request(&sup, req_id, slot, content).await,
                    ControlMsg::CredentialFileSynced { req_id }
                );
                assert!(!copy.exists(), "{slot:?} request {req_id} left the copy");
                assert_eq!(slot_path(state.path(), slot).exists(), content.is_some());
            }
            assert!(
                others.is_file(),
                "{other:?}'s copy is not {slot:?}'s to remove"
            );
            assert!(unrelated.is_file());
        }
    }

    /// A request that must not touch the slot's file has no business deleting beside it either: the newer request
    /// that beat it already cleared the slot.
    ///
    /// Specified: a removal answered `CredentialFileBehind`, and one answered `CredentialFileReplaced`, each leave a
    /// staged copy of the slot's file in place.
    #[farhelm_testtrace::test]
    async fn a_request_that_is_not_tried_leaves_staged_copies() {
        let slot = CredentialFileSlot::GithubToken;
        let (state, sup) = fixture().await;
        let mut old = connect(&sup, Some(helm('a'))).await;
        let mut new = connect(&sup, Some(helm('a'))).await;
        let (mut old_filed, mut new_filed) = (Vec::new(), Vec::new());
        new.deliver(1, 10, Some("fictional-token")).await;
        assert_eq!(
            reply_to(&mut new.reader, &mut new_filed, 1).await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );
        let copy = plant_staged_copy(state.path(), slot);

        new.deliver(3, 10, None).await;
        assert_eq!(
            reply_to(&mut new.reader, &mut new_filed, 3).await,
            ControlMsg::CredentialFileBehind {
                req_id: 3,
                tried: 10
            }
        );
        assert!(copy.is_file(), "a request behind must remove nothing");
        old.deliver(1, 11, None).await;
        assert_eq!(
            reply_to(&mut old.reader, &mut old_filed, 1).await,
            replaced(1)
        );
        assert!(
            copy.is_file(),
            "a replaced connection's must remove nothing"
        );
        assert!(slot_path(state.path(), slot).is_file());
        old.close().await.expect("a clean client close");
        new.close().await.expect("a clean client close");
    }

    /// The helm stops repeating a removal once it is reported done, so a copy that could not be removed has to fail
    /// the request, or the secret would stay for good.
    ///
    /// Premise: the token file is absent and a staged copy sits in a state directory that refuses unlinks.
    /// Specified: a removal at order 10 answers `Internal` with the OS error and the copy stays; once the directory
    /// allows it, order 10 is answered `CredentialFileBehind` (the failed request counted as tried), and order 11
    /// answers `CredentialFileSynced` with the copy gone.
    #[farhelm_testtrace::test]
    async fn a_staged_copy_that_cannot_be_removed_fails_the_request() {
        let slot = CredentialFileSlot::GithubToken;
        let (state, sup) = fixture().await;
        let copy = plant_staged_copy(state.path(), slot);
        assert!(!slot_path(state.path(), slot).exists());
        let permissions = std::fs::metadata(state.path()).unwrap().permissions();
        std::fs::set_permissions(state.path(), std::fs::Permissions::from_mode(0o500)).unwrap();
        assert!(
            std::fs::remove_file(&copy).is_err(),
            "premise: the directory refuses unlinks (not running as root)"
        );

        let reply = request_with_order(&sup, 1, 10, slot, None).await;
        std::fs::set_permissions(state.path(), permissions).unwrap();
        let ControlMsg::Error {
            req_id: 1,
            kind: ErrorKind::Internal,
            message,
            ..
        } = reply
        else {
            panic!("unexpected reply: {reply:?}");
        };
        assert!(
            message.contains("could not remove the managed credential file")
                && message.contains("os error"),
            "{message}"
        );
        assert!(copy.is_file());

        assert_eq!(
            request_with_order(&sup, 2, 10, slot, None).await,
            ControlMsg::CredentialFileBehind {
                req_id: 2,
                tried: 10
            }
        );
        assert_eq!(
            request_with_order(&sup, 3, 11, slot, None).await,
            ControlMsg::CredentialFileSynced { req_id: 3 }
        );
        assert!(!copy.exists());
    }

    /// A retried removal finds the file already unlinked, yet the unlink may not be on disk: the first attempt can
    /// have failed or died before its directory sync. The helm records this answer as final, so a success without a
    /// sync would let a power loss bring the withdrawn credential back for good.
    ///
    /// Specified: removing an absent file syncs the state directory once, and a failure of that sync is the
    /// removal's result rather than a success.
    #[farhelm_testtrace::test]
    fn removing_an_absent_file_still_syncs_the_directory() {
        use std::os::unix::fs::MetadataExt;

        /// Fails the directory sync after recording which directory it was given. A missing file looks the same
        /// with or without a sync, so only the seam can tell the two apart.
        #[derive(Default)]
        struct FailingSync(std::cell::RefCell<Vec<u64>>);
        impl crate::files::FaultSeam for FailingSync {
            fn fsync_dir(&self, dir: &std::fs::File) -> std::io::Result<()> {
                self.0.borrow_mut().push(dir.metadata()?.ino());
                Err(std::io::Error::other("fictional sync failure"))
            }
        }

        let state = StateDir::new();
        let path = slot_path(state.path(), CredentialFileSlot::GithubToken);
        assert!(!path.exists(), "premise: there is nothing to unlink");
        let seam = FailingSync::default();
        let error = remove_durably(&path, state.path(), &seam).expect_err("the sync failed");
        assert_eq!(error.to_string(), "fictional sync failure");
        let synced = std::fs::metadata(state.path()).unwrap().ino();
        assert_eq!(*seam.0.borrow(), [synced]);

        remove_durably(&path, state.path(), &crate::files::RealFs).expect("absence is a success");
    }

    /// A refused delivery must leave the host's working credentials alone and must not echo the secret into an
    /// error the helm shows or logs (R-TD045).
    ///
    /// Specified: content over the slot's bound is refused `InvalidRequest` before parsing; a GitHub token the
    /// reader would refuse (blank, or containing NUL) and an agent file the reader would refuse (malformed JSON,
    /// an invalid environment entry) are refused `InvalidRequest`; each refusal leaves the previously installed
    /// file byte for byte, and no refusal message contains any part of the content.
    #[farhelm_testtrace::test]
    async fn refused_content_leaves_the_installed_file_and_is_never_echoed() {
        let (state, sup) = fixture().await;
        let marker = "fictional-private-marker";
        let token_path = slot_path(state.path(), CredentialFileSlot::GithubToken);
        let agent_path = slot_path(state.path(), CredentialFileSlot::AgentCredentials);
        assert_eq!(
            request(
                &sup,
                1,
                CredentialFileSlot::GithubToken,
                Some("fictional-kept-token")
            )
            .await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );
        assert_eq!(
            request(
                &sup,
                2,
                CredentialFileSlot::AgentCredentials,
                Some(AGENT_FILE)
            )
            .await,
            ControlMsg::CredentialFileSynced { req_id: 2 }
        );

        let oversized_token =
            marker.repeat(farhelm_proto::MAX_SYNCED_GITHUB_TOKEN_BYTES / marker.len() + 1);
        assert!(oversized_token.len() > farhelm_proto::MAX_SYNCED_GITHUB_TOKEN_BYTES);
        // Valid JSON in every other respect, so only the bound can refuse it.
        let oversized_agent = format!(
            r#"{{"env":{{"PAD":"{}"}}}}"#,
            marker.repeat(farhelm_proto::MAX_SYNCED_AGENT_CREDENTIALS_BYTES / marker.len() + 1)
        );
        assert!(oversized_agent.len() > farhelm_proto::MAX_SYNCED_AGENT_CREDENTIALS_BYTES);
        let cases = [
            (CredentialFileSlot::GithubToken, oversized_token),
            (CredentialFileSlot::GithubToken, " \n\t".to_string()),
            (CredentialFileSlot::GithubToken, format!("{marker}\0tail")),
            (CredentialFileSlot::AgentCredentials, oversized_agent),
            (
                CredentialFileSlot::AgentCredentials,
                format!("{{\"env\":\"{marker}"),
            ),
            (
                CredentialFileSlot::AgentCredentials,
                format!(r#"{{"env":{{"BAD=NAME":"{marker}"}}}}"#),
            ),
        ];
        for (index, (slot, content)) in cases.into_iter().enumerate() {
            let req_id = 10 + index as u64;
            let reply = request(&sup, req_id, slot, Some(&content)).await;
            let ControlMsg::Error {
                req_id: replied,
                kind,
                message,
                ..
            } = reply
            else {
                panic!("case {index} ({slot:?}) was accepted: {reply:?}");
            };
            assert_eq!(replied, req_id);
            assert_eq!(kind, ErrorKind::InvalidRequest, "case {index}");
            assert!(
                !message.contains("fictional"),
                "case {index} echoed: {message}"
            );
            assert_eq!(
                std::fs::read_to_string(&token_path).unwrap(),
                "fictional-kept-token",
                "case {index} disturbed the token file"
            );
            assert_eq!(
                std::fs::read_to_string(&agent_path).unwrap(),
                AGENT_FILE,
                "case {index} disturbed the agent file"
            );
        }
    }

    /// A directory at the token path blocks both rename and unlink. The helm
    /// needs the OS cause to explain the failure, without receiving any of
    /// the token back. Even a failed write must remove its private staging file.
    #[farhelm_testtrace::test]
    async fn failed_file_operations_report_the_os_error_without_the_token() {
        let (state, sup) = fixture().await;
        let path = slot_path(state.path(), CredentialFileSlot::GithubToken);
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("occupant"), b"x").unwrap();
        assert!(path.is_dir());
        for (id, content, action) in [
            (5, Some("fictional-private-token"), "write"),
            (6, None, "remove"),
        ] {
            let reply = request(&sup, id, CredentialFileSlot::GithubToken, content).await;
            let ControlMsg::Error {
                req_id,
                kind: ErrorKind::Internal,
                message,
                lasting_refusal: false,
                create_unaccepted: false,
            } = reply
            else {
                panic!("unexpected reply: {reply:?}");
            };
            assert_eq!(req_id, id);
            assert!(
                message.contains(action) && message.contains("os error"),
                "{message}"
            );
            assert!(!message.contains("fictional-private-token"));
        }
        assert!(path.is_dir(), "the occupant must be left alone");
        let leftovers = staged_leftovers(state.path());
        assert!(leftovers.is_empty(), "staging files left: {leftovers:?}");
    }

    /// Writing a host's credential files is the helm's alone; an agent inside a session holding only its session
    /// credential must not be able to plant or erase them.
    ///
    /// Specified: the restricted dispatcher answers `SyncCredentialFile` with `Unauthorized`, correlated with the
    /// request's id, and neither writes nor removes the slot's file.
    #[farhelm_testtrace::test]
    async fn a_session_authenticated_peer_is_refused() {
        let (state, sup) = fixture().await;
        let token_path = slot_path(state.path(), CredentialFileSlot::GithubToken);
        let agent_path = slot_path(state.path(), CredentialFileSlot::AgentCredentials);
        std::fs::write(&agent_path, AGENT_FILE).unwrap();
        // The restricted dispatcher refuses off-list messages before it looks at the credential, so a
        // made-up one is enough to select that path.
        let auth = farhelm_proto::SessionAuth {
            session_id: "fictional-session".into(),
            token: "fictional-session-token".into(),
        };
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        for (req_id, slot, content) in [
            (
                21,
                CredentialFileSlot::GithubToken,
                Some(SecretText("fictional-planted-token".into())),
            ),
            (22, CredentialFileSlot::AgentCredentials, None),
        ] {
            super::super::handlers::handle_restricted_control(
                &sup,
                ControlMsg::SyncCredentialFile {
                    req_id,
                    slot,
                    order: req_id,
                    content,
                },
                &tx,
                &auth,
            )
            .await;
            let reply: ControlMsg =
                serde_json::from_slice(&rx.recv().await.expect("a refusal").body).unwrap();
            assert!(
                matches!(
                    reply,
                    ControlMsg::Error { req_id: id, kind: ErrorKind::Unauthorized, .. } if id == req_id
                ),
                "{reply:?}"
            );
        }
        assert!(!token_path.exists(), "a session planted a GitHub token");
        assert_eq!(std::fs::read_to_string(&agent_path).unwrap(), AGENT_FILE);
    }

    // ---------------------------------------------------------------------
    // Off the reader: a delivery waiting for the lock on a real connection
    // ---------------------------------------------------------------------

    /// Bounds each wait on the real connection below so a wedged reader fails the test instead of hanging it. It
    /// is never a readiness signal: every wait ends on a named reply.
    const CONNECTION_WAIT: std::time::Duration = std::time::Duration::from_secs(20);

    /// Read frames from the connection until the reply to `req_id` arrives, filing other control replies in
    /// `filed` so a later call can still find them. Data frames are dropped: nothing in this fixture attaches a
    /// terminal. One `CONNECTION_WAIT` deadline covers the whole wait, so unrelated frames cannot stretch it.
    async fn reply_to<R: tokio::io::AsyncRead + Unpin>(
        reader: &mut farhelm_proto::io::FrameReader<R>,
        filed: &mut Vec<ControlMsg>,
        req_id: u64,
    ) -> ControlMsg {
        let deadline = tokio::time::Instant::now() + CONNECTION_WAIT;
        loop {
            if let Some(at) = filed
                .iter()
                .position(|reply| reply.reply_req_id() == Some(req_id))
            {
                return filed.remove(at);
            }
            let frame = tokio::time::timeout_at(deadline, reader.read_frame())
                .await
                .unwrap_or_else(|_| {
                    panic!("no reply to request {req_id}; replies so far: {filed:?}")
                })
                .expect("read a frame")
                .unwrap_or_else(|| panic!("the connection closed before the reply to {req_id}"));
            if frame.kind == farhelm_proto::FrameKind::Control {
                filed.push(
                    farhelm_proto::io::parse_control(&frame).expect("decode a control frame"),
                );
            }
        }
    }

    /// The client half of a real full-authority connection to the supervisor, after its handshake, and the task
    /// serving the supervisor's half.
    struct Connection {
        reader: farhelm_proto::io::FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        writer: farhelm_proto::io::FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
        server: tokio::task::JoinHandle<anyhow::Result<()>>,
    }

    impl Connection {
        /// Send a delivery of `content` (`None` to remove) to the GitHub token slot at `order`, without waiting for
        /// its reply.
        async fn deliver(&mut self, req_id: u64, order: u64, content: Option<&str>) {
            self.writer
                .write_control(&ControlMsg::SyncCredentialFile {
                    req_id,
                    slot: CredentialFileSlot::GithubToken,
                    order,
                    content: content.map(|text| SecretText(text.into())),
                })
                .await
                .expect("send the delivery");
        }

        /// Make sure the connection's reader has read everything sent so far: send a request the reader answers
        /// inline and wait for its reply. A delivery sent before it has then been read and handed to its own task.
        async fn read_past(&mut self, filed: &mut Vec<ControlMsg>, req_id: u64) {
            self.writer
                .write_control(&ControlMsg::SetBrowserForwarding {
                    req_id,
                    enabled: false,
                })
                .await
                .expect("send the following request");
            assert_eq!(
                reply_to(&mut self.reader, filed, req_id).await,
                ControlMsg::BrowserForwardingSet { req_id },
                "the reader must answer the request after a delivery"
            );
        }

        /// Close the client half and wait for the supervisor to stop serving it. `Err` is how a connection that a
        /// take-over retired ends.
        async fn close(self) -> anyhow::Result<()> {
            drop(self.writer);
            drop(self.reader);
            tokio::time::timeout(CONNECTION_WAIT, self.server)
                .await
                .expect("the connection must end once the client closes")
                .expect("the connection task must not panic")
        }
    }

    /// The hello of the helm whose identity id is `id` repeated, declaring the connection its host connection
    /// (one that answers agent requests), as the helm's own host connection does.
    fn helm(id: char) -> farhelm_proto::HelmHello {
        farhelm_proto::HelmHello {
            identity: farhelm_proto::HelmIdentity {
                id: id.to_string().repeat(64),
                tag: "ab12".into(),
            },
            answers_agent_requests: true,
            expected_host_identity: None,
            take_over: None,
        }
    }

    /// Open a [`Connection`] to `sup` through the supervisor's own connection handler, as a helm's connection is
    /// served. With `hello`, the handshake declares that helm and must be admitted, which gives the connection the
    /// next admission number; without one, it is a plain full-authority connection that declares nothing.
    async fn connect(sup: &Arc<Supervisor>, hello: Option<farhelm_proto::HelmHello>) -> Connection {
        let (client_side, server_side) = tokio::io::duplex(64 * 1024);
        let server = tokio::spawn(super::super::connection::handle_connection(
            Arc::clone(sup),
            server_side,
        ));
        let (read_half, write_half) = tokio::io::split(client_side);
        let mut reader = farhelm_proto::io::FrameReader::new(read_half);
        let mut writer = farhelm_proto::io::FrameWriter::new(write_half);
        let reply = tokio::time::timeout(CONNECTION_WAIT, async {
            match hello {
                Some(hello) => {
                    farhelm_proto::io::handshake_as_helm(&mut reader, &mut writer, hello).await
                }
                None => farhelm_proto::io::handshake(&mut reader, &mut writer, "helm").await,
            }
        })
        .await
        .expect("the supervisor must answer its handshake")
        .expect("handshake");
        let ControlMsg::Hello {
            helm_owner_refusal, ..
        } = &reply
        else {
            panic!("expected a hello, got {reply:?}");
        };
        assert!(
            helm_owner_refusal.is_none(),
            "the fixture's helm must be admitted: {reply:?}"
        );
        Connection {
            reader,
            writer,
            server,
        }
    }

    /// The supervisor-wide credential file lock, held by a plain thread until [`Self::release`], so a test can
    /// queue deliveries at it.
    ///
    /// A plain thread rather than the test's task: the lock is a std mutex, and holding its guard across the test's
    /// awaits would block whichever runtime thread polls them. Dropping this (a failed assertion included) also
    /// releases the lock, so blocked file work can finish while the test unwinds.
    struct HeldLock {
        release: std::sync::mpsc::Sender<()>,
        holder: std::thread::JoinHandle<()>,
    }

    impl HeldLock {
        /// Take the lock on a new thread and return once that thread holds it.
        async fn take(sup: &Arc<Supervisor>) -> Self {
            let (held_tx, held_rx) = tokio::sync::oneshot::channel::<()>();
            let (release, release_rx) = std::sync::mpsc::channel::<()>();
            let holder = std::thread::spawn({
                let sup = Arc::clone(sup);
                move || {
                    let _tried = sup
                        .credential_files
                        .tried
                        .lock()
                        .expect("the credential file lock is not poisoned");
                    held_tx.send(()).expect("the test waits for the lock");
                    let _ = release_rx.recv();
                }
            });
            tokio::time::timeout(CONNECTION_WAIT, held_rx)
                .await
                .expect("the holder thread must take the lock")
                .expect("the holder thread signals once it holds the lock");
            Self { release, holder }
        }

        /// Let the deliveries waiting at the lock run.
        fn release(self) {
            self.release
                .send(())
                .expect("the holder thread waits for the release");
            self.holder
                .join()
                .expect("the holder thread releases the lock");
        }
    }

    /// The answer a delivery from a connection behind the fence gets.
    fn replaced(req_id: u64) -> ControlMsg {
        ControlMsg::CredentialFileReplaced { req_id }
    }

    /// R-4FXJF promises that `SyncCredentialFile` runs off the connection's reader. The helm's one connection to
    /// a host carries every keystroke and every other request, so a delivery waiting for the credential file lock
    /// (another connection's write, its fsyncs) must not stall them. The connection-wide contention case in
    /// `handlers.rs` cannot show this: the locks it holds are ones this handler never takes, so an inline handler
    /// would pass it too. This test holds the one lock the handler does take.
    ///
    /// Premise: a plain thread holds the supervisor-wide credential file lock before anything is sent, and keeps
    /// it until the test signals. Specified: on one real, admitted helm connection, a `SyncCredentialFile`
    /// followed by a `SetBrowserForwarding` gets `BrowserForwardingSet` while the lock is still held, with no
    /// `CredentialFileSynced` yet and no token file on disk; once the lock is released, `CredentialFileSynced`
    /// arrives and the file holds the delivered token.
    #[farhelm_testtrace::test]
    async fn a_delivery_waiting_for_the_lock_does_not_hold_up_the_connections_reader() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        assert!(!token.exists(), "the fixture starts with no token file");
        let held = HeldLock::take(&sup).await;
        let mut connection = connect(&sup, Some(helm('a'))).await;

        let content = "fictional-held-token";
        connection.deliver(1, 1, Some(content)).await;
        let mut filed = Vec::new();
        // Answered inline by the reader itself, so its reply arriving shows the reader moved past the delivery.
        connection.read_past(&mut filed, 2).await;
        // The lock is still held here by construction: the holder thread waits for `release`, which comes only
        // below. What decides the test is that reply 2 arrived at all (an inline handler would sit at the lock
        // until `CONNECTION_WAIT` fails the read) and that the delivery has neither answered nor written.
        assert!(
            filed.iter().all(|reply| reply.reply_req_id() != Some(1)),
            "the delivery must still be held at the lock: {filed:?}"
        );
        assert!(
            !token.exists(),
            "the held delivery must not have written yet"
        );

        held.release();
        assert_eq!(
            reply_to(&mut connection.reader, &mut filed, 1).await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );
        assert_eq!(std::fs::read_to_string(&token).unwrap(), content);
        connection.close().await.expect("a clean client close");
    }

    /// The race R-4FXJF's fence closes. A delivery the old connection's reader already read can still be on its
    /// way to the check (on the blocking pool, or waiting for the credential file lock) while a newer connection is
    /// admitted and sends its own, and the old one can run last. Its order cannot be trusted to lose: a helm
    /// restarted with its clock behind, or a new owner, orders below what an older connection sent. If it ran after
    /// the newer one, the host would keep a credential the newer connection replaced (or one a new owner never
    /// chose) while the newer side records its own as delivered.
    ///
    /// This pins the read-time raise ([`CredentialFileWrites::note_sender`]): both writes are read while the lock
    /// is held, so the fence must already be on the newer connection before either reaches the check. Raised only
    /// at the check, the outcome would depend on which write took the lock first, and the old one could land.
    ///
    /// Premise: while a plain thread holds the lock, an admitted helm connection's write at order 10 has been read
    /// (its reader has answered the request sent after it) and has not been answered; then a newer connection,
    /// `newer`, is admitted and its write at order 6 has been read the same way. Specified: once the lock is
    /// released, the newer write answers `CredentialFileSynced`, the old one `CredentialFileReplaced`, and the token
    /// file holds the newer content. With `late_old_write` (an old connection that is still served), a later write
    /// from the old connection, at order 12, also answers `CredentialFileReplaced` and leaves it. Returns the newer
    /// connection, still open, for the caller to close.
    async fn a_queued_request_loses_to_a_newer_connection(
        sup: &Arc<Supervisor>,
        token: &std::path::Path,
        old: &mut Connection,
        newer: farhelm_proto::HelmHello,
        late_old_write: bool,
    ) -> Connection {
        const OLD: &str = "fictional-old-connection-token";
        const NEW: &str = "fictional-new-connection-token";
        let held = HeldLock::take(sup).await;
        let (mut old_filed, mut new_filed) = (Vec::new(), Vec::new());
        old.deliver(1, 10, Some(OLD)).await;
        old.read_past(&mut old_filed, 2).await;
        assert!(
            old_filed
                .iter()
                .all(|reply| reply.reply_req_id() != Some(1)),
            "premise: the old delivery is read and not yet answered: {old_filed:?}"
        );

        let mut new = connect(sup, Some(newer)).await;
        new.deliver(1, 6, Some(NEW)).await;
        new.read_past(&mut new_filed, 2).await;
        held.release();

        assert_eq!(
            reply_to(&mut new.reader, &mut new_filed, 1).await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );
        assert_eq!(
            reply_to(&mut old.reader, &mut old_filed, 1).await,
            replaced(1)
        );
        assert_eq!(
            std::fs::read_to_string(token).unwrap(),
            NEW,
            "the old connection's queued write must not land"
        );

        if late_old_write {
            old.deliver(3, 12, Some(OLD)).await;
            assert_eq!(
                reply_to(&mut old.reader, &mut old_filed, 3).await,
                replaced(3)
            );
            assert_eq!(std::fs::read_to_string(token).unwrap(), NEW);
        }
        new
    }

    /// [`a_queued_request_loses_to_a_newer_connection`] as a same-owner reconnect: the helm restarted (or its
    /// connection stalled) and its new connection orders below the old one's queued write. Specified as there,
    /// with the late write from the old connection; both connections stay open and close cleanly.
    #[farhelm_testtrace::test]
    async fn a_queued_request_from_an_old_connection_is_refused_after_a_reconnect() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        let mut old = connect(&sup, Some(helm('a'))).await;
        let new =
            a_queued_request_loses_to_a_newer_connection(&sup, &token, &mut old, helm('a'), true)
                .await;
        old.close().await.expect("the old connection stays open");
        new.close().await.expect("a clean client close");
    }

    /// [`a_queued_request_loses_to_a_newer_connection`] as a take-over: a different helm, approved to take the
    /// supervisor over, connects while the previous owner's write (ordered above the new owner's) waits at the lock.
    /// Specified as there, without the late write: the take-over retires the old connection, which answers the
    /// writes it had already read but need not read another.
    #[farhelm_testtrace::test]
    async fn a_queued_request_from_the_previous_owner_is_refused_after_a_take_over() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        let mut old = connect(&sup, Some(helm('a'))).await;
        let owner = sup
            .store
            .read_helm_owner()
            .await
            .unwrap()
            .expect("the first helm owns the supervisor");
        let take_over = farhelm_proto::HelmHello {
            take_over: Some(owner.revision),
            expected_host_identity: sup.host_identity.clone(),
            ..helm('b')
        };
        let new =
            a_queued_request_loses_to_a_newer_connection(&sup, &token, &mut old, take_over, false)
                .await;
        assert!(
            old.close().await.is_err(),
            "the take-over must retire the old connection"
        );
        new.close().await.expect("a clean client close");
    }

    /// The other half of the race: a delivery the old connection's reader reads only after a newer connection has
    /// delivered, the case of a stalled transport. Its order would win if it were trusted (a helm restarted with its
    /// clock behind orders below its previous process), so only the fence can decide.
    ///
    /// Premise: two admitted connections of the same helm, the second admitted last, and no token file yet.
    /// Specified: a write at order 6 over the newer connection answers `CredentialFileSynced` and installs its token;
    /// a write at order 10, then a removal at order 11, read afterwards from the older connection each answer
    /// `CredentialFileReplaced`, and the newer token stays on disk.
    #[farhelm_testtrace::test]
    async fn a_request_read_on_a_replaced_connection_is_refused() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        assert!(!token.exists(), "the fixture starts with no token file");
        let mut old = connect(&sup, Some(helm('a'))).await;
        let mut new = connect(&sup, Some(helm('a'))).await;
        let (mut old_filed, mut new_filed) = (Vec::new(), Vec::new());

        new.deliver(1, 6, Some("fictional-newer-token")).await;
        assert_eq!(
            reply_to(&mut new.reader, &mut new_filed, 1).await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );
        assert_eq!(
            std::fs::read_to_string(&token).unwrap(),
            "fictional-newer-token"
        );

        for (req_id, order, content) in [(1, 10, Some("fictional-older-token")), (2, 11, None)] {
            old.deliver(req_id, order, content).await;
            assert_eq!(
                reply_to(&mut old.reader, &mut old_filed, req_id).await,
                replaced(req_id),
                "order {order}"
            );
            assert_eq!(
                std::fs::read_to_string(&token).unwrap(),
                "fictional-newer-token",
                "the replaced connection's order {order} must leave the newer token"
            );
        }
        old.close().await.expect("a clean client close");
        new.close().await.expect("a clean client close");
    }

    /// Why the fence is raised on use and not on admission: a connection the supervisor admits but the helm never
    /// delivers on must not lock out the one it does. A duplicate host entry's connection is admitted and dropped
    /// right after its hello, and an attempt the helm gave up on can be admitted late; fenced on admission, every
    /// later delivery on the helm's live connection was refused while the host kept whatever it had (R-4FXJF).
    ///
    /// Premise: the live helm connection installed a token at order 1, then a second connection of the same helm
    /// was admitted and sends nothing. Specified: a write at order 2 on the live connection answers
    /// `CredentialFileSynced` and installs its token while the idle connection is open, and a removal at order 3
    /// answers `CredentialFileSynced` and removes the file once the idle connection has closed.
    #[farhelm_testtrace::test]
    async fn a_connection_admitted_later_that_never_sends_fences_nothing() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        let mut live = connect(&sup, Some(helm('a'))).await;
        let mut filed = Vec::new();
        live.deliver(1, 1, Some("fictional-first-token")).await;
        assert_eq!(
            reply_to(&mut live.reader, &mut filed, 1).await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );

        let idle = connect(&sup, Some(helm('a'))).await;
        live.deliver(2, 2, Some("fictional-second-token")).await;
        assert_eq!(
            reply_to(&mut live.reader, &mut filed, 2).await,
            ControlMsg::CredentialFileSynced { req_id: 2 },
            "an admitted connection that never sent fences nothing"
        );
        assert_eq!(
            std::fs::read_to_string(&token).unwrap(),
            "fictional-second-token"
        );

        idle.close().await.expect("a clean client close");
        live.deliver(3, 3, None).await;
        assert_eq!(
            reply_to(&mut live.reader, &mut filed, 3).await,
            ControlMsg::CredentialFileSynced { req_id: 3 },
            "nor once it has closed"
        );
        assert!(!token.exists(), "the removal applied");
        live.close().await.expect("a clean client close");
    }

    /// Why the fence never moves back: when the newer connection ends first, falling back to the older one would
    /// let a stale request still waiting there land after the newer connection's delivery (a helm restarted with
    /// its clock behind orders below its previous process, so the order check cannot stop it). The older
    /// connection stays fenced, and the helm reports what it hands back to it as failed (R-4FXJF, R-0FYHC).
    ///
    /// Premise: two admitted connections of the same helm, the second admitted last. Specified: a write at order 6
    /// on the newer connection answers `CredentialFileSynced`; once the newer connection has closed, a write at order
    /// 10 on the older one answers `CredentialFileReplaced` and the newer token stays on disk.
    #[farhelm_testtrace::test]
    async fn the_fence_stays_when_the_connection_that_set_it_closes() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        let mut old = connect(&sup, Some(helm('a'))).await;
        let mut new = connect(&sup, Some(helm('a'))).await;
        let (mut old_filed, mut new_filed) = (Vec::new(), Vec::new());
        new.deliver(1, 6, Some("fictional-newer-token")).await;
        assert_eq!(
            reply_to(&mut new.reader, &mut new_filed, 1).await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );
        new.close().await.expect("a clean client close");

        old.deliver(1, 10, Some("fictional-older-token")).await;
        assert_eq!(
            reply_to(&mut old.reader, &mut old_filed, 1).await,
            replaced(1)
        );
        assert_eq!(
            std::fs::read_to_string(&token).unwrap(),
            "fictional-newer-token"
        );
        old.close().await.expect("a clean client close");
    }

    /// A newer connection's first request can be answered Behind: that is how a new owner, or a helm restarted
    /// with its clock behind, learns where to resume, and its resend comes next. That request must fence the older
    /// connections all the same (R-4FXJF). Otherwise a stale request still on an older connection, ordered above
    /// the slot, could land between the Behind and the resend; the resend would then be answered Behind again and
    /// fail, leaving the stale content on the host.
    ///
    /// Premise: two admitted connections of the same helm, the second admitted last; the older one installed a
    /// token at order 10. Specified: a write at order 5 on the newer connection answers `CredentialFileBehind` with
    /// `tried` 10 and leaves the token; a write at order 11 on the older connection then answers
    /// `CredentialFileReplaced` and leaves it too; and the newer connection's resend at order 11 answers
    /// `CredentialFileSynced` and installs its own token.
    #[farhelm_testtrace::test]
    async fn a_newer_connections_request_answered_behind_still_fences_older_ones() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        let mut old = connect(&sup, Some(helm('a'))).await;
        let mut new = connect(&sup, Some(helm('a'))).await;
        let (mut old_filed, mut new_filed) = (Vec::new(), Vec::new());
        old.deliver(1, 10, Some("fictional-older-token")).await;
        assert_eq!(
            reply_to(&mut old.reader, &mut old_filed, 1).await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );

        new.deliver(1, 5, Some("fictional-newer-token")).await;
        assert_eq!(
            reply_to(&mut new.reader, &mut new_filed, 1).await,
            ControlMsg::CredentialFileBehind {
                req_id: 1,
                tried: 10
            }
        );
        assert_eq!(
            std::fs::read_to_string(&token).unwrap(),
            "fictional-older-token"
        );

        old.deliver(3, 11, Some("fictional-stale-token")).await;
        assert_eq!(
            reply_to(&mut old.reader, &mut old_filed, 3).await,
            replaced(3),
            "the newer connection's request fenced the older one although it was answered Behind"
        );
        assert_eq!(
            std::fs::read_to_string(&token).unwrap(),
            "fictional-older-token"
        );

        new.deliver(3, 11, Some("fictional-newer-token")).await;
        assert_eq!(
            reply_to(&mut new.reader, &mut new_filed, 3).await,
            ControlMsg::CredentialFileSynced { req_id: 3 }
        );
        assert_eq!(
            std::fs::read_to_string(&token).unwrap(),
            "fictional-newer-token"
        );
        old.close().await.expect("a clean client close");
        new.close().await.expect("a clean client close");
    }

    /// The helm sends credential files only on its declared host connection, so the fence needs every legitimate
    /// sender to have an admission number. A full-authority connection that declares no helm (a tool, a test
    /// client) has none, and must not be a way around the fence.
    ///
    /// Premise: a declared helm connection installed a token at order 1. Specified: on a plain full-authority
    /// connection, a write at order 50 and a removal at order 51 each answer `Unauthorized` with fixed text, and
    /// the installed token stays.
    #[farhelm_testtrace::test]
    async fn a_request_on_an_undeclared_connection_is_refused() {
        let (state, sup) = fixture().await;
        let token = slot_path(state.path(), CredentialFileSlot::GithubToken);
        assert_eq!(
            request(
                &sup,
                1,
                CredentialFileSlot::GithubToken,
                Some("fictional-kept-token")
            )
            .await,
            ControlMsg::CredentialFileSynced { req_id: 1 }
        );
        let mut plain = connect(&sup, None).await;
        let mut filed = Vec::new();
        for (req_id, order, content) in [(1, 50, Some("fictional-planted-token")), (2, 51, None)] {
            plain.deliver(req_id, order, content).await;
            assert_eq!(
                reply_to(&mut plain.reader, &mut filed, req_id).await,
                ControlMsg::Error {
                    lasting_refusal: false,
                    create_unaccepted: false,
                    req_id,
                    kind: ErrorKind::Unauthorized,
                    message: "credential files are accepted only on a helm's host connection"
                        .into(),
                },
                "order {order}"
            );
            assert_eq!(
                std::fs::read_to_string(&token).unwrap(),
                "fictional-kept-token",
                "an undeclared connection's order {order} must leave the token"
            );
        }
        plain.close().await.expect("a clean client close");
    }
}
