//! The helm asks the user before it carries out an acting `farhelm` command
//! from inside a session (R-RS4TZ).
//!
//! # Where the decision lives, and why there
//!
//! Every acting agent verb reaches the helm through the agent relay
//! (`agent_requests`), and the helm is the one party the threat model lets
//! decide: the requesting host and its supervisor are untrusted, so the
//! per-host setting, the GUI check and the wait for the user's answer all
//! live here, keyed by the host connection the request arrived on
//! ([`crate::agent_requests::AgentOrigin`]) and never by anything the request
//! claims. Within that host, the supervisor identifies which session and
//! which agent asked. Those IDs can disqualify a stale request but can
//! never move it onto another host. The verb handlers call [`ask`] after
//! they have resolved what they are about to do and before they do any
//! of it, so the card shows exactly what an approval lets happen.
//! A goal check itself runs the command,
//! so command approval precedes the check. A second card, when needed,
//! asks only about resuming and shares the first card's deadline.
//! The card's host-local grant offer is the same resolved fact used by the
//! decision, with direct-Allow and browser actions excluded. Answers read that
//! stored offer rather than reconstructing authority from the card's labels.
//!
//! # What a pending approval is
//!
//! A request waiting for the user is an entry in an in-memory table
//! ([`Approvals`]) holding what the card shows and the sender half of a
//! oneshot the verb handler is parked on. Nothing is persisted: a helm
//! restart drops the table, and the parked handlers go with the process, so
//! the asking CLI gets the relay's ordinary "helm went away" ending. The GUI
//! gets the table as the UI channel's approvals collection, which the channel
//! re-reads from `GET /api/approvals` whenever the fleet invalidation feed is
//! bumped, as every insert and removal does, so no event channel of its own is
//! needed.
//!
//! An entry leaves the table exactly once, by whichever comes first: the
//! user's answer (`POST /api/approvals/{id}`), the asking session's deletion
//! ([`Approvals::deny_session`]), replacement of the asking agent, loss of
//! its host connection, or expiry. A drop guard in [`ask`] removes any entry
//! still present when the wait ends, even at helm shutdown.
//!
//! The connection has to be watched rather than left to cancellation: every
//! command mutation that asks must retain its answer task during teardown;
//! the helm deliberately never aborts a started mutation's answer task
//! (`SupervisorClient::spawn_agent_answer`). Without the watch, a card would
//! outlive its connection by up to the whole wait, and "Always allow" on it
//! could grant the setting to whatever install held the host row by then.
//!
//! # Bounds
//!
//! There is no cap here. Each pending entry is one parked agent answer task on
//! a live connection, and the helm admits at most `client::AGENT_ANSWER_SLOTS`
//! of those per connection; because a wait ends when its connection does, a
//! host has at most that many cards up at once. While it does, every other
//! agent request from that host, listings included, is refused with the slots'
//! ordinary "too many in flight" message; R-5G46G records that as
//! accepted.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::time::Duration;

use axum::extract::{Path as AxPath, State};
use axum::response::IntoResponse;
use farhelm_proto::approvals::{
    ApprovalAction, ApprovalAnswer, ApprovalAnswerRequest, ApprovalLaunchKind, ApprovalSession,
    PendingApproval, PendingApprovals, StopFacts, StopGuard, StopStatus,
};
use farhelm_proto::{ErrorKind, SessionInfo};
use tokio::sync::{oneshot, watch};

use crate::agent_requests::{AgentOrigin, AgentSource};
use crate::store::SessionKey;
use crate::{AppState, http_error};
use farhelm_proto::SessionRef;

/// The refusal when no GUI is connected to ask in.
#[cfg(test)]
pub(crate) const NO_GUI_REFUSAL: &str = "no Farhelm window is open to ask the user for approval, \
     so nothing was done. Open Farhelm and retry";

/// The refusal when the asking session is being deleted. Worded as the
/// request rather than the outcome: a guarded delete can still be refused by
/// the supervisor after this, and the session would then still exist.
#[cfg(test)]
const DELETING_REFUSAL: &str = "a delete of the asking session was requested, so nothing was done";

/// The refusal when the requesting host's connection went away during the
/// wait.
pub(crate) const ORIGIN_GONE_REFUSAL: &str = "the requesting host's connection was replaced or \
     removed while this request waited for approval, so nothing was done. Retry";

/// An earlier card may have authorized inspection. Describe only the
/// action this particular refusal prevents.
pub(crate) fn refusal_effect(action: &ApprovalAction) -> &'static str {
    match action {
        ApprovalAction::LaunchWithGoal { .. } => "the session was not started",
        ApprovalAction::RestartWithGoal { .. } => "the session was not restarted",
        _ => "nothing was done",
    }
}

/// The connection can disappear during the wait or just after the answer.
/// Both outcomes leave the same operation unapproved.
fn origin_gone(effect: &str) -> anyhow::Error {
    refusal(
        ErrorKind::Unavailable,
        format!(
            "the requesting host's connection was replaced or removed while \
             this request waited for approval, so {effect}. Retry"
        ),
    )
}

/// While no card is visible (in particular during inspection), there is
/// no pending entry for Delete to deny or for a disconnect to withdraw.
/// Recheck both before acting on an answer.
pub(crate) fn check_asking_session(
    state: &AppState,
    origin: AgentOrigin<'_>,
    asking: &str,
    effect: &str,
) -> anyhow::Result<()> {
    if !crate::agent_requests::origin_is_live(state, origin) {
        return Err(origin_gone(effect));
    }
    if state
        .approvals
        .agent_is_being_deleted(&SessionKey::new(origin.host, asking), origin.agent_instance)
    {
        return Err(deleting_refusal(effect));
    }
    Ok(())
}

/// A pending deletion can still fail. State only what happened to this request.
fn deleting_refusal(effect: &str) -> anyhow::Error {
    refusal(
        ErrorKind::Unauthorized,
        format!("a delete of the asking session was requested, so {effect}"),
    )
}

/// How often to recheck the connection and asking agent on a quiet feed.
/// Normally the feed wakes the wait on a connection or listing change.
const ORIGIN_RECHECK: Duration = Duration::from_secs(5);

/// A waiting handler acknowledges an ordinary answer when it takes it.
/// Host Add carries the receipt through its final origin check.
#[derive(Debug)]
enum Verdict {
    Allow {
        stop_guard: Option<StopGuard>,
        receipt: oneshot::Sender<()>,
    },
    HostAdd {
        destination: String,
        tailscale: bool,
        receipt: oneshot::Sender<()>,
    },
    TunnelAndOpen(oneshot::Sender<()>),
    Deny(oneshot::Sender<()>),
    /// The asking session is being deleted.
    SessionDeleted,
    /// A newer listing or a failed read prevented us from authorizing
    /// the answer. Return the same refusal as at card creation.
    Withdrawn(anyhow::Error),
}

/// One waiting request.
struct Entry {
    /// A card can come and go between two timer wakes. Keep the asking
    /// host busy until the answer or cancellation has settled, even then.
    _activity: crate::manager::activity::MutationGuard,
    view: PendingApproval,
    /// A later agent can ask on the very same connection. Both identities
    /// have to survive until the answer, even for a link with no request fence.
    origin: AgentSource<String>,
    /// The install identity the registry held for the origin's row when the
    /// request arrived. "Always allow" writes the setting only while the row
    /// still holds it (see `HelmStore::allow_commands_for_identity`).
    identity: Option<String>,
    /// The asking session, for [`Approvals::deny_session`]. Kept beside the
    /// view rather than read back out of it so the lookup does not depend on
    /// the card's shape. The origin's entry is part of the key: another host
    /// may authenticate the same bare suffix without sharing this request.
    asking_session: SessionKey,
    answer: oneshot::Sender<Verdict>,
}

/// A pending card's immutable grant context, copied without settling its wait.
/// Eligibility comes from the stored view; the answer must not recover host
/// ownership from display labels or maintain a second eligibility value.
struct WaitingOrigin {
    origin: AgentSource<String>,
    identity: Option<String>,
    action: ApprovalAction,
    asking_session: SessionKey,
    own_host_session_action: bool,
}

/// The helm's table of requests waiting for the user. One per helm, in
/// [`AppState`].
pub(crate) struct Approvals {
    /// How long a request waits before it is refused as not answered:
    /// [`farhelm_proto::approvals::APPROVAL_WAIT`] in production, shorter in
    /// tests that observe the expiry (`rest_harness::FleetBuilder::approval_wait`).
    wait: Duration,
    inner: Mutex<Inner>,
    /// Fires after a mark that ends launch waits is added to
    /// [`Inner::deleting`]. It carries no value: a waiter reads the table
    /// itself, which stays the one record of what is being deleted.
    launch_waits_ended: watch::Sender<()>,
    /// Where a test parks an approved request; see [`HostWriteGate`].
    #[cfg(test)]
    host_write_gate: Mutex<Option<std::sync::Arc<HostWriteGate>>>,
}

#[derive(Default)]
struct Inner {
    /// Arrival order. Ids handed to clients are random (`Entry::view.id`), so
    /// an answer from a client that outlived a helm restart can never name a
    /// request of the new process; this only orders the listing.
    next_seq: u64,
    pending: BTreeMap<u64, Entry>,
    /// A stale Delete sent for a previous agent can overlap a new agent's
    /// first request. Only the agent the user saw loses its waiting cards.
    deleting: HashMap<(SessionKey, Option<String>), DeletesInFlight>,
}

/// The deletes of one session in flight, counted because two can overlap: the
/// session stays marked until the last of them ends.
#[derive(Default)]
struct DeletesInFlight {
    all: usize,
    /// How many of them were marked with [`LaunchWaits::End`].
    ending_launch_waits: usize,
}

/// What a delete does to the helm's wait for an environment launch that the
/// session it deletes asked for ([`Approvals::launch_wait_ended`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LaunchWaits {
    /// The user's delete, or a Replace's removal of its source. Its supervisor
    /// request waits for the asking session's request fence, which the helm's
    /// answer to the launch releases, so the helm answers at once (R-XMMNT).
    End,
    /// A delete that needs no such help. An agent's delete is refused while
    /// the fence is held instead of waiting for it (R-3GFG3), so ending the
    /// wait would only cost the asking agent its launch's result and make the
    /// refusal a race. A session inside a disposable environment never has a
    /// launch to wait for.
    Keep,
}

/// Keep wall-clock time for the GUI, but enforce the shared deadline
/// on the monotonic clock (R-657YV).
#[derive(Clone, Copy)]
pub(crate) struct ApprovalDeadline {
    until: tokio::time::Instant,
    expires_at_ms: i64,
}

impl Approvals {
    /// Take this once before asking about the command, even if a standing
    /// grant ends up waiving that card. Inspection consumes time too.
    pub(crate) fn deadline(&self) -> ApprovalDeadline {
        ApprovalDeadline {
            until: tokio::time::Instant::now() + self.wait,
            expires_at_ms: unix_now_ms().saturating_add(self.wait.as_millis() as i64),
        }
    }

    pub(crate) fn new(wait: Duration) -> Approvals {
        Approvals {
            wait,
            inner: Mutex::new(Inner::default()),
            launch_waits_ended: watch::Sender::new(()),
            #[cfg(test)]
            host_write_gate: Mutex::new(None),
        }
    }

    /// Park the next approved request that reaches a gate for `host`: see [`HostWriteGate`]. One-shot, so the competing
    /// write the test then sends through the GUI's route does not stop at it too.
    #[cfg(test)]
    pub(crate) fn install_host_write_gate(
        &self,
        host: crate::store::HostId,
    ) -> std::sync::Arc<HostWriteGate> {
        let gate = std::sync::Arc::new(HostWriteGate {
            host,
            reached: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        });
        *self
            .host_write_gate
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) =
            Some(std::sync::Arc::clone(&gate));
        gate
    }

    /// Stop at the installed [`HostWriteGate`], if it is for `host`, until the test releases it. Its docs list the
    /// places that call this and which host each one passes.
    #[cfg(test)]
    pub(crate) async fn hold_at_host_write_gate(&self, host: crate::store::HostId) {
        let gate = self
            .host_write_gate
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take_if(|gate| gate.host == host);
        let Some(gate) = gate else { return };
        gate.reached.notify_one();
        gate.release.notified().await;
    }

    /// Only the host that asked waits on this decision. A target named
    /// in the request acquires its own guard if dispatch actually runs.
    /// The idle timer checks the table directly as well as counting the
    /// guard. The guard also catches a card that came and went between
    /// checks, so even a quick answer starts a full idle interval.
    pub(crate) fn has_pending_for_host(&self, host: crate::store::HostId) -> bool {
        self.lock()
            .pending
            .values()
            .any(|entry| entry.origin.host == host)
    }

    /// Every waiting request, oldest first.
    pub(crate) fn list(&self) -> Vec<PendingApproval> {
        self.lock()
            .pending
            .values()
            .map(|entry| entry.view.clone())
            .collect()
    }

    /// Take the entry whose client-facing id is `id` out of the table, if it
    /// is still waiting.
    fn take(&self, id: &str) -> Option<Entry> {
        let mut inner = self.lock();
        let seq = inner
            .pending
            .iter()
            .find(|(_, entry)| entry.view.id == id)
            .map(|(seq, _)| *seq)?;
        inner.pending.remove(&seq)
    }

    /// Read the recorded grant context of `id` without settling its wait.
    /// The copied offer and identity remain those of the original request.
    fn origin_of(&self, id: &str) -> Option<WaitingOrigin> {
        self.lock()
            .pending
            .values()
            .find(|entry| entry.view.id == id)
            .map(|entry| WaitingOrigin {
                origin: entry.origin.clone(),
                identity: entry.identity.clone(),
                action: entry.view.action.clone(),
                asking_session: entry.asking_session.clone(),
                own_host_session_action: entry.view.own_host_session_action,
            })
    }

    /// Deny waiting requests from this agent and refuse new ones for
    /// as long as the returned mark lives: the caller holds it across the
    /// delete it is about to send.
    ///
    /// Called before a delete is forwarded to the supervisor. The supervisor
    /// holds the asking session's request fence for the whole of a mutating
    /// request (`agent_request_locks`), from before it reaches the helm, and its
    /// delete waits on that fence. Denying only the cards already up would
    /// miss a request still on its way into [`ask`] (resolving its launch,
    /// reading a clone's source), which would then put up a card and hold the
    /// delete for the whole wait; the mark is what makes that request refuse
    /// at once instead.
    ///
    /// The same fence is held while an environment launch the session asked
    /// for is being set up, long after its card was allowed. `launch_waits`
    /// says whether this delete ends the helm's wait for that launch too
    /// ([`Approvals::launch_wait_ended`]). The launch itself carries on.
    pub(crate) fn deny_session(
        &self,
        key: &SessionKey,
        agent_instance: Option<&str>,
        launch_waits: LaunchWaits,
    ) -> DeleteMark<'_> {
        let agent = (key.clone(), agent_instance.map(str::to_owned));
        let settled: Vec<Entry> = {
            let mut inner = self.lock();
            let deletes = inner.deleting.entry(agent.clone()).or_default();
            deletes.all += 1;
            if launch_waits == LaunchWaits::End {
                deletes.ending_launch_waits += 1;
            }
            let seqs: Vec<u64> = inner
                .pending
                .iter()
                .filter(|(_, entry)| {
                    &entry.asking_session == key
                        && entry.origin.agent_instance.as_deref() == agent_instance
                })
                .map(|(seq, _)| *seq)
                .collect();
            seqs.into_iter()
                .filter_map(|seq| inner.pending.remove(&seq))
                .collect()
        };
        for entry in settled {
            let _ = entry.answer.send(Verdict::SessionDeleted);
        }
        if launch_waits == LaunchWaits::End {
            self.launch_waits_ended.send_replace(());
        }
        DeleteMark {
            approvals: self,
            key: agent,
            launch_waits,
        }
    }

    /// Resolves once a delete marked [`LaunchWaits::End`] is in flight for
    /// `key`, at once if one already is: the helm must then stop waiting for
    /// an environment launch that session asked for and answer the request,
    /// which releases the fence the delete waits behind (R-GX2TV).
    ///
    /// A delete that begins and ends before this is polled again can go
    /// unseen. That costs nothing. Either no request was sent, or its supervisor
    /// answered it, so nothing waits for the fence, or the host's connection
    /// was lost, which releases the fence as well (R-XMMNT).
    pub(crate) async fn launch_wait_ended(&self, key: &SessionKey, agent_instance: Option<&str>) {
        let agent = (key.clone(), agent_instance.map(str::to_owned));
        // Subscribed before the table is read, so a mark added between the
        // read and the wait still wakes this.
        let mut marks = self.launch_waits_ended.subscribe();
        loop {
            let ended = self
                .lock()
                .deleting
                .get(&agent)
                .is_some_and(|deletes| deletes.ending_launch_waits > 0);
            if ended {
                return;
            }
            // Never fails: `self` owns the sender.
            let _ = marks.changed().await;
        }
    }

    /// A card or launch wait belongs to an agent. Viewer writes below
    /// belong to the whole session, independent of who currently runs in it.
    fn agent_is_being_deleted(&self, key: &SessionKey, agent_instance: Option<&str>) -> bool {
        self.lock()
            .deleting
            .contains_key(&(key.clone(), agent_instance.map(str::to_owned)))
    }

    /// A marked source is being removed. A viewer write must not succeed
    /// after Replace has carried the source's state to its replacement.
    pub(crate) fn session_is_being_deleted(&self, key: &SessionKey) -> bool {
        self.lock()
            .deleting
            .keys()
            .any(|(session, _)| session == key)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        // Nothing done while this lock is held can panic (map inserts,
        // removals and counter updates), so a poisoned lock cannot hide a
        // half-made change and is safe to keep using.
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// Test-only gate at the boundaries between an Allow and what it permits. Tests can settle a competing operation or
/// replace a connection there without a scheduling sleep.
///
/// The gate is for one host and holds one request, at the first of these places that the request reaches for that host:
///
/// - Before the check that the asking host is still connected, for the asking host. Every approved request stops here
///   except opening a link, which makes that check itself.
/// - Before taking the host's write locks, for the host that an edit or a removal changes.
/// - Before dispatch resolves its target, for the target of a Restart or create. A create that makes a managed
///   checkout or starts a new environment goes another way and never stops here.
///
/// So a test of the window before a host write asks from another host than the one it changes. Asked from the same
/// host, an edit would be held at the first place instead, with the locks and the comparison still ahead of it.
///
/// The window before a host write is where an unprotected comparison of the host against its card used to sit: a check
/// made there passed, and a GUI retarget or appearance change could still land before the write. Timing alone cannot
/// place an event in any of these windows reliably, and production has no reason to pause, so the gate exists only in
/// tests, per helm rather than process-wide so concurrently running fixtures cannot see each other's gate (the same
/// shape as the manager's publication gates).
#[cfg(test)]
pub(crate) struct HostWriteGate {
    host: crate::store::HostId,
    /// Notified when the request reaches the gate.
    pub(crate) reached: tokio::sync::Notify,
    /// Notified by the test to let the request go on.
    pub(crate) release: tokio::sync::Notify,
}

/// A delete of one session in flight; see [`Approvals::deny_session`].
#[must_use = "the mark refuses the session's new requests only while it is held"]
pub(crate) struct DeleteMark<'a> {
    approvals: &'a Approvals,
    key: (SessionKey, Option<String>),
    /// What this mark was counted under, so dropping it takes back exactly
    /// what taking it added.
    launch_waits: LaunchWaits,
}

impl Drop for DeleteMark<'_> {
    fn drop(&mut self) {
        let mut inner = self.approvals.lock();
        if let Some(deletes) = inner.deleting.get_mut(&self.key) {
            deletes.all -= 1;
            if self.launch_waits == LaunchWaits::End {
                deletes.ending_launch_waits -= 1;
            }
            if deletes.all == 0 {
                inner.deleting.remove(&self.key);
            }
        }
    }
}

/// Removes an entry from the table when its parked handler stops waiting
/// for any reason, and announces the change.
///
/// Expiry, a dead connection, a newer agent in the listing and a dropped
/// handler all leave the scope that holds this guard. An answer or a
/// deletion has already removed the entry, but clients still need the
/// feed bump to know to drop the card.
struct PendingGuard<'a> {
    state: &'a AppState,
    seq: u64,
}

impl Drop for PendingGuard<'_> {
    fn drop(&mut self) {
        self.state.approvals.lock().pending.remove(&self.seq);
        self.state.manager.events().bump();
    }
}

/// Whether a GUI that would show the card is connected: a UI channel holds
/// the helm's seat (R-HCTK3).
///
/// The seat is what a GUI holds for its whole life, and the channel is what
/// pushes the card to it. A displaced or disconnected window gives the seat
/// up, so its requests are refused as having no window to ask in rather than
/// left waiting on a card nobody can see. The helm's own subscriptions to the
/// fleet feed (approval waits, automatic updates) never count.
pub(crate) fn gui_connected(state: &AppState) -> bool {
    state.manager.ui_seat().is_held()
}

/// Preserve action-specific consent through the shared approval wait.
#[derive(Debug)]
pub(crate) enum Allowed {
    /// Includes standing grants. No card means no displayed zero (R-98CDX).
    Raw,
    GuardedStop(StopGuard),
    Tunnel,
    /// The answer POST waits on this receipt. Only the host-add handler,
    /// after its final origin check, may release the GUI's discovery step.
    /// `destination` and `tailscale` are the user's answered values, which
    /// the dialog will probe, not the agent's request.
    HostAdd {
        destination: String,
        tailscale: bool,
        receipt: oneshot::Sender<()>,
    },
}

/// Links and Host Add have only one question, so they start a fresh
/// deadline. The origin recheck and refusal rules of [`ask`] still apply.
pub(crate) async fn ask_with_answer(
    state: &AppState,
    origin: AgentOrigin<'_>,
    asking_session: &str,
    own_host_session_action: bool,
    action: ApprovalAction,
) -> anyhow::Result<Allowed> {
    ask(
        state,
        origin,
        asking_session,
        own_host_session_action,
        action,
        state.approvals.deadline(),
    )
    .await
}

/// Ask the user to approve `action`, requested by `asking_session` over the
/// host connection `origin`, and wait for the answer.
///
/// An `Ok` authorizes the action subject to the conditions in [`Allowed`].
/// Approval can come from the card or a standing grant. Public links,
/// local-network links and commands have independent grants.
/// A trusted web link still waits for an Open click; a trusted native link does not.
/// Every `Err` refuses the action. Its message goes to the asking CLI.
///
/// - no GUI connected: `Unavailable`, at once (see [`gui_connected`]);
/// - the asking session being deleted: `Unauthorized`, at once or during the
///   wait;
/// - a listing showing a successor to the asking agent: `Unauthorized`,
///   even if the connection stayed up and nobody answered the card;
/// - the requesting connection gone during the wait: `Unavailable`;
/// - not answered within the wait: `Unavailable`, the action is refused;
/// - denied: `Unauthorized`.
///
/// The caller must still recheck that `origin` is live after an `Ok`, before
/// acting: the connection can go between the answer and the action.
/// An action whose [`ApprovalAction::requires_direct_allow`] is true
/// always waits for one visible answer, whatever the host's ordinary
/// command setting says. This includes resuming an active or unknown goal.
/// `own_host_session_action` is a fact established by the verb handler from
/// resolved host IDs, including a clone's source. Display labels cannot prove it.
/// Each question gets a new pending entry and a fresh check of the asking
/// session. Only the time budget carries over from an earlier question.
pub(crate) async fn ask(
    state: &AppState,
    origin: AgentOrigin<'_>,
    asking_session: &str,
    own_host_session_action: bool,
    mut action: ApprovalAction,
    deadline: ApprovalDeadline,
) -> anyhow::Result<Allowed> {
    // A goal refusal comes after running the approved command for inspection.
    // An Always allow from the first card may also have changed a setting.
    let effect = refusal_effect(&action);
    let expired = || {
        refusal(
            ErrorKind::Unavailable,
            format!(
                "nobody answered this request in Farhelm within {}, so {effect}. \
                 Retry when someone can approve it",
                describe_wait(state.approvals.wait)
            ),
        )
    };
    let hosts = state.store.list_hosts().await?;
    let Some(row) = hosts.iter().find(|row| row.id == origin.host) else {
        return Err(crate::sessions::no_such_host(origin.host));
    };
    // The key carries the authenticated origin, never an owner inferred from
    // the asking suffix. Equal suffixes on other entries are unrelated cards.
    let asking_key = SessionKey::new(origin.host, asking_session);
    let asking_full_id = SessionRef::new(&row.entry_uuid, asking_session)?.to_string();
    // Resolve names before checking the mark. A Replace can finish while
    // these reads are in flight. Standing grants use the same check.
    let title = asking_session_title(state, origin, asking_session, effect).await?;
    if state
        .approvals
        .agent_is_being_deleted(&asking_key, origin.agent_instance)
    {
        return Err(deleting_refusal(effect));
    }
    let direct_allow = action.requires_direct_allow();
    // Direct-Allow actions cannot offer a persistent shortcut. Browser
    // actions keep their separate URL-category permissions, even if an
    // internal caller ever passes a same-host fact for one of those cards.
    let own_host_session_action = own_host_session_action
        && !direct_allow
        && !matches!(&action, ApprovalAction::OpenUrl { .. });
    match &mut action {
        ApprovalAction::OpenUrl {
            url,
            local_network,
            preapproved,
            tunnel_available,
        } => {
            *tunnel_available = state.link_opener.is_some()
                && row.kind.is_remote()
                && crate::tunnels::classify_url(url).is_ok();
            let allowed = if *local_network {
                row.local_links_without_asking
            } else {
                row.links_without_asking
            };
            if allowed && state.link_opener.is_some() {
                return Ok(Allowed::Raw);
            }
            // Without the native opener, a granted link still waits for a click: the old browser client
            // needed one to open it. This reduced card waives the trust question, never the click.
            *preapproved = allowed;
        }
        _ if !direct_allow
            && (row.commands_without_asking
                || (row.own_sessions_without_asking && own_host_session_action)) =>
        {
            return Ok(Allowed::Raw);
        }
        _ => {}
    }
    if !gui_connected(state) {
        return Err(refusal(
            ErrorKind::Unavailable,
            format!(
                "no Farhelm window is open to ask the user for approval, \
                 so {effect}. Open Farhelm and retry"
            ),
        ));
    }
    let host_name = row.display_name();
    if tokio::time::Instant::now() >= deadline.until {
        return Err(expired());
    }
    let (tx, rx) = oneshot::channel();
    // Subscribed before the entry exists, so a connection change published
    // between the insert and the first wait is not missed.
    let mut changes = state.manager.events().subscribe();
    let seq = {
        let mut inner = state.approvals.lock();
        // Another thread can start a delete just after the standing grant
        // check. Hold the mark's lock through insertion this time.
        if inner
            .deleting
            .contains_key(&(asking_key.clone(), origin.agent_instance.map(str::to_owned)))
        {
            return Err(deleting_refusal(effect));
        }
        inner.next_seq += 1;
        let seq = inner.next_seq;
        inner.pending.insert(
            seq,
            Entry {
                _activity: state.manager.activity().mutation(origin.host),
                view: PendingApproval {
                    id: uuid::Uuid::new_v4().to_string(),
                    host_id: origin.host,
                    host_name: host_name.clone(),
                    session: ApprovalSession {
                        agent_instance: origin.agent_instance.map(str::to_owned),
                        id: asking_full_id,
                        title,
                        host_name: Some(host_name),
                        launch_kind: None,
                    },
                    action,
                    own_host_session_action,
                    expires_at_ms: deadline.expires_at_ms,
                },
                origin: origin.into_owned(),
                identity: row.host_identity.clone(),
                asking_session: asking_key,
                answer: tx,
            },
        );
        seq
    };
    let _guard = PendingGuard { state, seq };
    state.manager.events().bump();
    tracing::info!(
        approval = seq,
        host = origin.host,
        asking = crate::agent_requests::escape_for_log(asking_session).as_str(),
        "an agent request is waiting for the user's approval"
    );
    // A link request doesn't fence Replace. If the reply to Replace is
    // lost, a listing can be the only evidence the asking agent changed.
    // Our own insertion bump also covers a listing that raced the title read.
    let watch_origin = async {
        loop {
            tokio::select! {
                _ = changes.changed() => {}
                () = tokio::time::sleep(ORIGIN_RECHECK) => {}
            }
            if !crate::agent_requests::origin_is_live(state, origin) {
                break origin_gone(effect);
            }
            if let Err(error) = asking_session_title(state, origin, asking_session, effect).await {
                break error;
            }
        }
    };
    // A cache read in flight mustn't delay expiry or an answer.
    let ending = tokio::select! {
        biased;
        () = tokio::time::sleep_until(deadline.until) => Ending::Expired,
        verdict = rx => Ending::Answered(verdict.ok()),
        error = watch_origin => Ending::Withdrawn(error),
    };
    tracing::info!(approval = seq, outcome = ?ending, "an agent approval request ended");
    match ending {
        Ending::Answered(Some(Verdict::Allow {
            stop_guard,
            receipt,
        })) => {
            let _ = receipt.send(());
            Ok(stop_guard.map_or(Allowed::Raw, Allowed::GuardedStop))
        }
        Ending::Answered(Some(Verdict::HostAdd {
            destination,
            tailscale,
            receipt,
        })) => Ok(Allowed::HostAdd {
            destination,
            tailscale,
            receipt,
        }),
        Ending::Answered(Some(Verdict::TunnelAndOpen(receipt))) => {
            let _ = receipt.send(());
            Ok(Allowed::Tunnel)
        }
        Ending::Answered(Some(Verdict::Deny(receipt))) => {
            let _ = receipt.send(());
            Err(refusal(
                ErrorKind::Unauthorized,
                format!("the user declined this request in Farhelm, so {effect}"),
            ))
        }
        Ending::Answered(Some(Verdict::SessionDeleted)) => Err(deleting_refusal(effect)),
        Ending::Answered(Some(Verdict::Withdrawn(error))) | Ending::Withdrawn(error) => Err(error),
        // The sender is dropped only with the entry, and every path that
        // removes an entry sends first; this arm is defensive.
        Ending::Answered(None) => Err(refusal(
            ErrorKind::Unavailable,
            format!("the approval request was withdrawn, so {effect}"),
        )),
        Ending::Expired => Err(expired()),
    }
}

/// How a wait in [`ask`] ended.
#[derive(Debug)]
enum Ending {
    Answered(Option<Verdict>),
    Withdrawn(anyhow::Error),
    Expired,
}

/// "9 minutes", or seconds for a wait under a minute (tests).
fn describe_wait(wait: Duration) -> String {
    match wait.as_secs() {
        seconds if seconds >= 60 => format!("{} minutes", seconds / 60),
        seconds => format!("{seconds} seconds"),
    }
}

/// The asking session's title as the ORIGIN host's cache knows it. Refuse
/// the request if that host has already reported a successor. The new
/// agent can ask before its first listing, so a different ID alone proves
/// nothing. Neither does a disputed generation or a restart of this agent.
///
/// Looked up on that host only. The session id is the requesting
/// supervisor's claim, believed about its own host and nothing else
/// (`agent_requests`' module docs); resolving it fleet-wide would let a
/// compromised host present its request as coming from another host's session,
/// with that session's title on the card.
async fn asking_session_title(
    state: &AppState,
    origin: AgentOrigin<'_>,
    session_id: &str,
    effect: &str,
) -> anyhow::Result<Option<String>> {
    // Identity-less hosts publish only an in-memory listing. A missing
    // row on either path is normal for a session that just started.
    let info = match state
        .manager
        .status(origin.host)
        .and_then(|status| status.live_sessions)
    {
        Some(live) => live.iter().find(|info| info.id == session_id).cloned(),
        None => state.store.cached_session(origin.host, session_id).await?,
    };
    let Some(info) = info else { return Ok(None) };
    if info.agent_instance.as_deref() != origin.agent_instance
        && matches!(info.launch_order, farhelm_proto::LaunchOrder::Known(generation) if generation > origin.generation)
    {
        return Err(replaced_refusal(effect));
    }
    Ok(Some(info.title))
}

/// The session still exists, but its new agent didn't ask for this action.
fn replaced_refusal(effect: &str) -> anyhow::Error {
    refusal(
        ErrorKind::Unauthorized,
        format!("the agent that asked was replaced, so {effect}"),
    )
}

/// Describe the already resolved target without searching for its bare ID.
///
/// The route's captured UUID remains truthful after entry removal. Cache and
/// registry reads only enrich the card; disappearance must not substitute a
/// different entry or erase the identity the user is being asked to approve.
pub(crate) async fn describe_session(
    state: &AppState,
    key: &SessionKey,
    entry_uuid: &str,
) -> ApprovalSession {
    let info = state
        .store
        .cached_session(key.host, &key.session_id)
        .await
        .ok()
        .flatten();
    describe_session_with_info(state, key, entry_uuid, info.as_ref()).await
}

/// Describe the exact target snapshot supplied by a lifecycle caller.
/// Delete and Replace use that snapshot for the guard as well, so the
/// card can't describe a different program from the one the guard covers.
pub(crate) async fn describe_session_with_info(
    state: &AppState,
    key: &SessionKey,
    entry_uuid: &str,
    info: Option<&SessionInfo>,
) -> ApprovalSession {
    let mut described = ApprovalSession {
        agent_instance: info.and_then(|info| info.agent_instance.clone()),
        id: SessionRef::new(entry_uuid, &key.session_id)
            .expect("a routed target has an admitted ID and validated entry UUID")
            .to_string(),
        title: info.map(|info| info.title.clone()),
        host_name: None,
        launch_kind: info.map(|info| ApprovalLaunchKind::of(&info.launch)),
    };
    if let Ok(rows) = state.store.list_hosts().await
        && let Some(row) = rows.iter().find(|row| row.id == key.host)
    {
        described.host_name = Some(row.display_name());
    }
    described
}

fn refusal(kind: ErrorKind, message: String) -> anyhow::Error {
    anyhow::Error::new(crate::SupervisorError::helm(kind, message))
}

/// Wall-clock now in Unix milliseconds, for the card's expiry stamp only;
/// the wait itself runs on tokio's monotonic clock.
fn unix_now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// REST
// ---------------------------------------------------------------------------

/// `GET /api/approvals` — every request waiting for the user, oldest first.
///
/// The UI channel reads this again on every fleet bump (R-98CDX). Only
/// enrich the copies, so the table lock never spans a listing read and
/// nothing about the request or its deadline changes as the facts change.
pub(crate) async fn list_approvals(
    State(state): State<std::sync::Arc<AppState>>,
) -> impl IntoResponse {
    let mut approvals = state.approvals.list();
    for card in &mut approvals {
        if let ApprovalAction::Stop { target, facts } = &mut card.action {
            *facts = stop_facts(&state, &target.id).await;
        }
    }
    axum::Json(PendingApprovals { approvals })
}

/// Use the same local, single-session read as an open session outside
/// the query (R-4J40Y). A cut host list can still contain the target.
/// A miss or a failed read leaves the card answerable without a tab count.
async fn stop_facts(state: &AppState, target: &str) -> Option<StopFacts> {
    use crate::store::{ListSort, SessionFilter};
    use farhelm_proto::SessionStatus;

    let key = crate::sessions::resolve_session_ref(state, target)
        .await
        .ok()?;
    let filter = SessionFilter::default().session(&key);
    let list =
        crate::aggregate::session_list(&state.manager, &state.store, &filter, ListSort::default())
            .await
            .ok()?;
    // The listing has its own snapshot. Check its captured entry and
    // opaque suffix together against the reference on the card (R-CD77R).
    let row = list.sessions.into_iter().next()?;
    let listed = SessionRef::new(&row.entry_uuid, &row.info.id).ok()?;
    if listed.to_string() != target {
        return None;
    }

    // Apply Blocked even to an unclassified row (R-ZXCRA). Keep the
    // display independent of error details and launch identity (R-1K60C).
    let status = match row.info.status {
        _ if row.effectively_waiting() => Some(StopStatus::Waiting),
        SessionStatus::Unknown => None,
        SessionStatus::Running => Some(StopStatus::Running),
        SessionStatus::Waiting => Some(StopStatus::Waiting),
        SessionStatus::Idle => Some(StopStatus::Idle),
        SessionStatus::Interrupted => Some(StopStatus::Interrupted),
        SessionStatus::Error { .. } => Some(StopStatus::Error),
        SessionStatus::Exited { exit_code } => Some(StopStatus::Exited {
            exit_code,
            annotation: row.info.annotation,
        }),
    };
    Some(StopFacts {
        status,
        open_tabs: u32::try_from(row.info.tabs.len()).ok(),
        stale: row.stale,
    })
}

/// `POST /api/approvals/{id}` — the user's answer to one card.
///
/// A 204 means the waiter took the answer. For Host Add Allow, the receipt
/// also confirms the final origin check. A 410 tells the client to drop the
/// card because the request was answered elsewhere, expired or was withdrawn.
/// A misplaced Stop guard returns 400 without changing the card or grants
/// (R-98CDX). A Host Add Allow whose edited destination is out of bounds, or that
/// chooses Tailscale for a destination Tailscale mode refuses, is a 400 that
/// leaves the card waiting.
///
/// Each "Always allow" choice first stores its selected host permission, then
/// approves this request. It is refused (409, the card keeps waiting with
/// the reason) when the request's connection is no longer live, or when the
/// host row no longer holds the install the request came from: the card was
/// raised by that install, and an adoption in between resets the setting so
/// that a new install is judged afresh (R-NQMYN). One window stays
/// open: the request can expire in the instant between the setting being
/// stored and the approval, leaving the setting on with the request refused
/// as not answered. That is accepted; the user did ask for the setting.
/// TunnelAndOpen grants no host setting. Native capability, the narrow URL
/// target, the requesting connection/session ownership and recorded consent
/// must all still hold before that answer removes the pending entry.
/// The authenticated router owns persistence through answer delivery, so a
/// disconnected client cannot strand an accepted setting before its answer.
pub(crate) async fn answer_approval(
    State(state): State<std::sync::Arc<AppState>>,
    AxPath(id): AxPath<String>,
    axum::Json(request): axum::Json<ApprovalAnswerRequest>,
) -> impl IntoResponse {
    let Some(WaitingOrigin {
        action,
        origin,
        asking_session,
        identity,
        own_host_session_action,
    }) = state.approvals.origin_of(&id)
    else {
        return gone(&id);
    };
    // The answer carries what this window showed (R-98CDX). The stored
    // action identifies the verb, but no later listing can tell us what
    // the user saw. Check the combination before either grant can stick.
    if request.stop_guard.is_some()
        && !matches!(
            (&action, request.answer),
            (
                ApprovalAction::Stop { .. },
                ApprovalAnswer::Allow
                    | ApprovalAnswer::AlwaysAllow
                    | ApprovalAnswer::AlwaysAllowOwnHost
            )
        )
    {
        return http_error(refusal(
            ErrorKind::InvalidRequest,
            "Only an approval to stop a session can require no open terminal tabs.".into(),
        ));
    }
    // Validate the edited payload before taking the sole pending entry. A
    // malformed or foreign payload must not spend another card's answer.
    let host_add_allow =
        matches!(action, ApprovalAction::HostAdd { .. }) && request.answer == ApprovalAnswer::Allow;
    if host_add_allow != request.host_add.is_some() {
        return http_error(refusal(
            ErrorKind::InvalidRequest,
            "an edited destination is required only for host add Allow".into(),
        ));
    }
    if let Some(edited) = &request.host_add
        && let Err(message) =
            farhelm_proto::approvals::validate_host_add_destination(&edited.destination)
    {
        return http_error(refusal(ErrorKind::InvalidRequest, message));
    }
    // The same Tailscale shape check the agent's request passed, now on the
    // user's edit: the destination or the checkbox may have changed in the
    // dialog, and the helm does not take the client's word that the pair is
    // usable. Refused here, the card stays answerable for a corrected edit.
    if let Some(edited) = &request.host_add
        && edited.tailscale
        && let Err(error) = crate::ssh::tailscale::destination_host(&edited.destination)
    {
        return http_error(refusal(ErrorKind::InvalidRequest, error.to_string()));
    }
    let (receipt_tx, receipt_rx) = oneshot::channel();
    let verdict = match request.answer {
        ApprovalAnswer::Allow => match request.host_add {
            Some(edited) => Verdict::HostAdd {
                destination: edited.destination,
                tailscale: edited.tailscale,
                receipt: receipt_tx,
            },
            None => Verdict::Allow {
                stop_guard: request.stop_guard,
                receipt: receipt_tx,
            },
        },
        ApprovalAnswer::Deny => Verdict::Deny(receipt_tx),
        ApprovalAnswer::TunnelAndOpen => {
            // Validate before taking the entry: an invalid answer must leave the
            // request answerable. The manager repeats consent/ownership checks
            // when opening, so revocation cannot race into a new listener.
            let eligible = match &action {
                ApprovalAction::OpenUrl { url, .. } => {
                    state.link_opener.is_some()
                        && crate::tunnels::classify_url(url).is_ok()
                        && crate::agent_requests::origin_is_live(&state, origin.as_origin())
                        && match state.store.list_hosts().await {
                            Ok(rows) => rows
                                .iter()
                                .any(|row| row.id == origin.host && row.kind.is_remote()),
                            Err(error) => return http_error(error),
                        }
                }
                _ => false,
            };
            if !eligible {
                return http_error(refusal(
                    ErrorKind::Conflict,
                    "this request cannot open through a tunnel".into(),
                ));
            }
            match crate::browser::tunnel_origin_matches(&state, origin.as_origin(), &asking_session)
                .await
            {
                Ok(true) => {}
                Ok(false) => {
                    return http_error(refusal(
                        ErrorKind::Conflict,
                        "the requesting session no longer belongs to this host connection".into(),
                    ));
                }
                Err(error) => return http_error(error),
            }
            match state.store.preferences().await {
                Ok(preferences) if preferences.tunnel_consent == Some(true) => {}
                Ok(_) => {
                    return http_error(refusal(
                        ErrorKind::Conflict,
                        "allow tunnels in Farhelm before opening this link".into(),
                    ));
                }
                Err(error) => return http_error(error),
            }
            Verdict::TunnelAndOpen(receipt_tx)
        }
        ApprovalAnswer::AlwaysAllow | ApprovalAnswer::AlwaysAllowOwnHost => {
            let own_host_only = request.answer == ApprovalAnswer::AlwaysAllowOwnHost;
            // Worded for every kind that needs a direct Allow (an agent's
            // wrapper, a host change), so no card is answered with a reason
            // that belongs to another kind.
            if action.requires_direct_allow() {
                return http_error(refusal(
                    ErrorKind::Conflict,
                    "this request can only be approved with Allow, each time; Always allow \
                     cannot approve it"
                        .into(),
                ));
            }
            // The stored fact is the offer shown on this card, including the
            // exclusions applied before the pending view was published.
            if own_host_only && !own_host_session_action {
                return http_error(refusal(
                    ErrorKind::Conflict,
                    "this request cannot grant permission to manage sessions on the requesting host".into(),
                ));
            }
            if !crate::agent_requests::origin_is_live(&state, origin.as_origin()) {
                return http_error(refusal(
                    ErrorKind::Conflict,
                    ORIGIN_GONE_REFUSAL.to_string(),
                ));
            }
            let serialized = state.manager.host_write_lock(origin.host).await;
            // A stale Always allow mustn't save a host permission.
            if !asking_agent_still_current(&state, &id, &origin, &asking_session, &action).await {
                return gone(&id);
            }
            let allowed = match action {
                ApprovalAction::OpenUrl { local_network, .. } => {
                    let permission = if local_network {
                        crate::store::BrowserPermission::LocalNetwork
                    } else {
                        crate::store::BrowserPermission::Public
                    };
                    state
                        .store
                        .allow_browser_for_identity(origin.host, identity, permission)
                        .await
                }
                _ => {
                    let permission = if own_host_only {
                        crate::store::CommandPermission::OwnHost
                    } else {
                        crate::store::CommandPermission::Fleet
                    };
                    state
                        .store
                        .allow_commands_for_identity(origin.host, identity, permission)
                        .await
                }
            };
            drop(serialized);
            match allowed {
                Ok(true) => {
                    state.manager.events().bump();
                    tracing::info!(
                        host = origin.host,
                        "host request permission turned on from an approval card"
                    );
                }
                Ok(false) => {
                    return http_error(refusal(
                        ErrorKind::Conflict,
                        "the requesting host now reports a different install than the one \
                             that asked, so its setting was not changed; answer this request \
                             with allow or deny"
                            .to_string(),
                    ));
                }
                Err(error) => return http_error(error),
            }
            Verdict::Allow {
                stop_guard: request.stop_guard,
                receipt: receipt_tx,
            }
        }
    };
    // An answer can beat the waiter's next listing check. Recheck even
    // for a plain Allow, and again if writing a grant took time.
    if !asking_agent_still_current(&state, &id, &origin, &asking_session, &action).await {
        return gone(&id);
    }
    match state.approvals.take(&id) {
        Some(entry) => {
            // Expiry can win after the entry leaves the table. A receipt
            // confirms the actual outcome even if the answer was enqueued.
            if entry.answer.send(verdict).is_err() || receipt_rx.await.is_err() {
                return gone(&id);
            }
            axum::http::StatusCode::NO_CONTENT.into_response()
        }
        None => gone(&id),
    }
}

/// A replaced agent's request can no longer be answered. A concurrent
/// denial or expiry also wins if it removed the card during the read.
async fn asking_agent_still_current(
    state: &AppState,
    id: &str,
    origin: &AgentSource<String>,
    key: &SessionKey,
    action: &ApprovalAction,
) -> bool {
    if let Err(error) = asking_session_title(
        state,
        origin.as_origin(),
        &key.session_id,
        refusal_effect(action),
    )
    .await
    {
        if let Some(entry) = state.approvals.take(id) {
            let _ = entry.answer.send(Verdict::Withdrawn(error));
        }
        return false;
    }
    state
        .approvals
        .lock()
        .pending
        .values()
        .any(|entry| entry.view.id == id)
}

/// The answer to an answer that arrived after its request stopped waiting.
fn gone(id: &str) -> axum::response::Response {
    (
        axum::http::StatusCode::GONE,
        format!("approval request {id} is no longer waiting"),
    )
        .into_response()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::rest_harness;
    use std::sync::Arc;
    use tower::ServiceExt;

    /// Most table tests exercise one question in isolation, with the full
    /// interval configured by the harness.
    async fn ask(
        state: &AppState,
        origin: AgentOrigin<'_>,
        asking_session: &str,
        own_host_session_action: bool,
        action: ApprovalAction,
    ) -> anyhow::Result<()> {
        super::ask(
            state,
            origin,
            asking_session,
            own_host_session_action,
            action,
            state.approvals.deadline(),
        )
        .await
        .map(|_| ())
    }

    /// How long any one step of these tests may take before it fails with a
    /// diagnosis rather than hanging until the runner kills it.
    const STEP: Duration = Duration::from_secs(20);

    /// One request against the real router: its status and body as text.
    pub(crate) async fn request(
        harness: &rest_harness::Harness,
        method: &str,
        uri: &str,
        body: Option<serde_json::Value>,
    ) -> (axum::http::StatusCode, String) {
        let request = axum::http::Request::builder()
            .method(method)
            .uri(uri)
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(
                body.map(|body| body.to_string()).unwrap_or_default(),
            ))
            .unwrap();
        let response = harness.router().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    async fn answer(
        harness: &rest_harness::Harness,
        id: &str,
        answer: &str,
    ) -> (axum::http::StatusCode, String) {
        request(
            harness,
            "POST",
            &format!("/api/approvals/{id}"),
            Some(serde_json::json!({ "answer": answer })),
        )
        .await
    }

    /// A guard on Deny or another action cannot spend the card or
    /// switch on a permission. Use an eligible Rename so both grants
    /// would succeed if the handler checked the payload too late (R-98CDX).
    #[farhelm_testtrace::test]
    async fn misplaced_stop_guards_leave_cards_and_grants_untouched() {
        use axum::http::StatusCode;
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let rename = ApprovalAction::Rename {
            target: approval_target(),
            title: "new name".into(),
        };
        for (action, answers) in [
            (stop_action(), &["deny", "tunnel_and_open"][..]),
            (
                rename,
                &["allow", "always_allow", "always_allow_own_host"][..],
            ),
        ] {
            let (task, id) =
                waiting_for_scoped_action(&harness, origin, "asker", true, action).await;
            assert!(harness.state.approvals.list()[0].own_host_session_action);
            for choice in answers {
                let (status, body) = request(
                    &harness,
                    "POST",
                    &format!("/api/approvals/{id}"),
                    Some(
                        serde_json::json!({"answer": choice, "stop_guard": StopGuard::NoOpenTabs}),
                    ),
                )
                .await;
                assert_eq!(status, StatusCode::BAD_REQUEST, "{choice}: {body}");
                assert_eq!(harness.state.approvals.list()[0].id, id);
                assert!(!task.is_finished());
                let row = local_row(&harness).await;
                assert!(!row.own_sessions_without_asking && !row.commands_without_asking);
            }
            assert_eq!(
                answer(&harness, &id, "deny").await.0,
                StatusCode::NO_CONTENT
            );
            assert_eq!(refusal_of(ended(task).await).kind, ErrorKind::Unauthorized);
        }
    }

    /// A HostAdd payload cannot approve a different card. The request must
    /// stay waiting so the user's ordinary Allow or Deny remains available.
    #[farhelm_testtrace::test]
    async fn foreign_host_add_payload_preserves_other_cards() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (task, id) = waiting(&harness, origin, "asker").await;
        let (status, _) = request(
            &harness,
            "POST",
            &format!("/api/approvals/{id}"),
            Some(serde_json::json!({"answer":"allow", "host_add":{"destination":"user@edited", "tailscale":false}})),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
        assert_eq!(harness.state.approvals.list()[0].id, id);
        assert!(!task.is_finished());
        assert_eq!(
            answer(&harness, &id, "deny").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        assert!(ended(task).await.is_err());
    }

    /// Neither a dead verdict receiver nor a dropped acceptance receipt
    /// licenses the GUI to probe. These explicit channel endings exercise
    /// both failure boundaries without relying on a scheduler race.
    #[farhelm_testtrace::test]
    async fn host_add_failed_send_and_dropped_receipt_are_gone() {
        for failed_send in [false, true] {
            let harness = rest_harness::idle_helm().await;
            let _gui = harness.state.manager.ui_seat().hold();
            let origin = local_origin(&harness).await;
            let (task, id) = waiting_for_action(
                &harness,
                origin,
                "asker",
                ApprovalAction::HostAdd {
                    destination: "user@original".into(),
                    alias: None,
                    tailscale: false,
                },
            )
            .await;
            let mut task = Some(task);
            if failed_send {
                // Preserve the entry while dropping its actual receiver. The
                // ordinary guard would remove it, so take it across that drop
                // and restore only this synthetic dead-delivery premise.
                let entry = harness.state.approvals.take(&id).unwrap();
                let task = task.take().unwrap();
                task.abort();
                assert!(task.await.unwrap_err().is_cancelled());
                let mut inner = harness.state.approvals.lock();
                inner.next_seq += 1;
                let seq = inner.next_seq;
                inner.pending.insert(seq, entry);
            }
            let (status, _) = request(
                &harness,
                "POST",
                &format!("/api/approvals/{id}"),
                Some(
                    serde_json::json!({"answer":"allow", "host_add":{"destination":"user@edited", "tailscale":false}}),
                ),
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::GONE);
            // In the receipt-drop case the test waiter ignores Allowed's
            // payload, representing a handler that ended without accepting.
            assert!(harness.state.approvals.list().is_empty());
            if let Some(task) = task {
                ended(task).await.unwrap();
            }
        }
    }

    /// Expiry remains the held wait's authority. A later complete edited
    /// answer is Gone, rather than a false successful continuation in the client.
    #[farhelm_testtrace::test]
    async fn expired_host_add_cannot_acknowledge_a_late_answer() {
        let harness = rest_harness::FleetBuilder::new()
            .await
            .approval_wait(Duration::from_millis(300))
            .local(rest_harness::HostScript {
                identity: Some("local-identity".into()),
                ..Default::default()
            })
            .await
            .start()
            .await;
        let local = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(local).await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = live_origin(&harness, local);
        let (task, id) = waiting_for_action(
            &harness,
            origin,
            "asker",
            ApprovalAction::HostAdd {
                destination: "user@original".into(),
                alias: None,
                tailscale: false,
            },
        )
        .await;
        let error = refusal_of(ended(task).await);
        assert_eq!(error.kind, ErrorKind::Unavailable);
        assert!(error.message.contains("nobody answered"));
        assert!(harness.state.approvals.list().is_empty());
        assert_eq!(
            request(
                &harness,
                "POST",
                &format!("/api/approvals/{id}"),
                Some(
                    serde_json::json!({"answer":"allow", "host_add":{"destination":"user@edited", "tailscale":false}})
                )
            )
            .await
            .0,
            axum::http::StatusCode::GONE
        );
    }

    /// The local host's LIVE connection as a request's origin, the way the
    /// relay hands it to a verb handler. The premise every waiting test
    /// rests on: `ask` ends a wait whose connection is not live.
    fn live_origin(
        harness: &rest_harness::Harness,
        host: crate::store::HostId,
    ) -> AgentOrigin<'static> {
        let client = harness
            .manager
            .status(host)
            .expect("an actor runs for the host")
            .client
            .expect("premise: the host is connected");
        let origin = AgentOrigin {
            agent_instance: None,
            generation: 0,
            host,
            connection: client.connection_id(),
        };
        assert!(
            crate::agent_requests::origin_is_live(&harness.state, origin),
            "premise: the origin is live"
        );
        origin
    }

    pub(crate) async fn local_origin(harness: &rest_harness::Harness) -> AgentOrigin<'static> {
        let host = rest_harness::local_id(&harness.store).await;
        live_origin(harness, host)
    }

    /// Capture a complete display ID without a bare fleet lookup.
    fn full_id(harness: &rest_harness::Harness, host: crate::store::HostId, bare: &str) -> String {
        SessionRef::new(
            &harness
                .manager
                .status(host)
                .expect("premise: entry actor exists")
                .entry_uuid,
            bare,
        )
        .expect("fixture IDs are admitted")
        .to_string()
    }

    /// A syntactically valid target for table tests. Only the verb handler
    /// routes it, so these fixtures need no corresponding live session.
    fn approval_target() -> ApprovalSession {
        ApprovalSession {
            agent_instance: None,
            id: "00000001-0000-4000-8000-000000000000:target".to_string(),
            title: None,
            host_name: None,
            launch_kind: None,
        }
    }

    /// Pending entries never store the facts added at collection read time.
    fn stop_action() -> ApprovalAction {
        ApprovalAction::Stop {
            facts: None,
            target: approval_target(),
        }
    }

    /// Start `ask` for a stop on a task, as a verb handler would, and wait
    /// (bounded) until a card from `asking` is listed. Returns the task and
    /// the card's id. A request refused before it put up a card fails here
    /// with that refusal, rather than as a timeout with no cause.
    pub(crate) async fn waiting(
        harness: &rest_harness::Harness,
        origin: AgentOrigin<'static>,
        asking: &str,
    ) -> (tokio::task::JoinHandle<anyhow::Result<()>>, String) {
        waiting_for_action(harness, origin, asking, stop_action()).await
    }

    /// Wait for the stored request, before any UI projection. This lets
    /// channel tests compare each push to the original card. A link waits
    /// without a session mutation fence but follows the same lifecycle.
    pub(crate) async fn waiting_for_action(
        harness: &rest_harness::Harness,
        origin: AgentOrigin<'static>,
        asking: &str,
        action: ApprovalAction,
    ) -> (tokio::task::JoinHandle<anyhow::Result<()>>, String) {
        waiting_for_scoped_action(harness, origin, asking, false, action).await
    }

    /// Exercise the ordinary wait with the same-host fact supplied by a verb
    /// handler. Card observation and task ending keep their existing bounded
    /// helpers; only the trusted fact differs from other approval tests.
    async fn waiting_for_scoped_action(
        harness: &rest_harness::Harness,
        origin: AgentOrigin<'static>,
        asking: &str,
        own_host_session_action: bool,
        action: ApprovalAction,
    ) -> (tokio::task::JoinHandle<anyhow::Result<()>>, String) {
        waiting_until(
            harness,
            origin,
            asking,
            own_host_session_action,
            action,
            harness.state.approvals.deadline(),
        )
        .await
    }

    /// Observe the pending entry itself before advancing the approval clock.
    /// A second question must keep the deadline of the first.
    async fn waiting_until(
        harness: &rest_harness::Harness,
        origin: AgentOrigin<'static>,
        asking: &str,
        own_host_session_action: bool,
        action: ApprovalAction,
        deadline: ApprovalDeadline,
    ) -> (tokio::task::JoinHandle<anyhow::Result<()>>, String) {
        let state = Arc::clone(&harness.state);
        let asker = asking.to_string();
        let task = tokio::spawn(async move {
            super::ask(
                &state,
                origin,
                &asker,
                own_host_session_action,
                action,
                deadline,
            )
            .await
            .map(|_| ())
        });
        let mut changes = harness.state.manager.events().subscribe();
        let found = tokio::time::timeout(STEP, async {
            loop {
                if let Some(card) = harness.state.approvals.list().into_iter().find(|card| {
                    card.session.id == full_id(harness, origin.host, asking)
                        && card.session.agent_instance.as_deref() == origin.agent_instance
                }) {
                    return card.id;
                }
                if task.is_finished() {
                    return String::new();
                }
                // The feed wakes this when a card appears; the tick only notices
                // a request that ended without one, which bumps nothing.
                tokio::select! {
                    _ = changes.changed() => {}
                    // sleep-ok: polling interval for the task's own ending, beside the feed wake-up.
                    () = tokio::time::sleep(Duration::from_millis(50)) => {}
                }
            }
        })
        .await;
        match found {
            Ok(id) if !id.is_empty() => (task, id),
            Ok(_) => panic!(
                "the request ended before it put up a card: {:?}",
                task.await.unwrap().map_err(|error| format!("{error:#}"))
            ),
            Err(_) => panic!(
                "no card within {STEP:?}; a GUI holds the seat: {}",
                harness.state.manager.ui_seat().is_held()
            ),
        }
    }

    /// The ask task's result, bounded.
    async fn ended(task: tokio::task::JoinHandle<anyhow::Result<()>>) -> anyhow::Result<()> {
        tokio::time::timeout(STEP, task)
            .await
            .expect("the request ended within the step bound")
            .expect("the ask task did not panic")
    }

    /// Observe the actual browser handler's pending card before answering it.
    /// A feed subscription installed first makes readiness independent of scheduling.
    async fn pending_browser(
        harness: &rest_harness::Harness,
        origin: AgentOrigin<'static>,
        url: String,
    ) -> (
        tokio::task::JoinHandle<anyhow::Result<farhelm_proto::AgentReply>>,
        String,
    ) {
        let mut changes = harness.state.manager.events().subscribe();
        let state = Arc::clone(&harness.state);
        let task = tokio::spawn(async move {
            crate::browser::open_url(&state, origin, "remote-session", url).await
        });
        let id = tokio::time::timeout(STEP, async {
            loop {
                if let Some(card) = harness.state.approvals.list().first() {
                    break card.id.clone();
                }
                assert!(
                    !task.is_finished(),
                    "browser handler ended before showing its card"
                );
                changes
                    .changed()
                    .await
                    .expect("approval feed remains alive");
            }
        })
        .await
        .expect("browser card did not become ready");
        (task, id)
    }

    /// Tunnel answers cannot approve other operations or bypass consent. A refusal
    /// must preserve the pending card so the user can still choose Open or Deny.
    #[farhelm_testtrace::test]
    async fn tunnel_answers_leave_ineligible_and_unconsented_cards_pending() {
        let opened = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let seen = opened.clone();
        let (builder, remote) = rest_harness::FleetBuilder::new()
            .await
            .link_opener(Arc::new(move |_| {
                seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            }))
            .local(rest_harness::HostScript {
                sessions: vec![rest_harness::session("local-session", 1_700_000_000)],
                ..rest_harness::HostScript::default()
            })
            .await
            .ssh(
                "remote.example",
                rest_harness::HostScript {
                    sessions: vec![rest_harness::session("remote-session", 1_700_000_000)],
                    ..rest_harness::HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed(remote).await;
        let local = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(local).await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = live_origin(&harness, remote);
        assert!(
            crate::browser::tunnel_origin_matches(
                &harness.state,
                origin,
                &SessionKey::new(remote, "remote-session")
            )
            .await
            .unwrap(),
            "premise: the real remote session belongs to this connection"
        );
        assert_eq!(
            harness.store.preferences().await.unwrap().tunnel_consent,
            None
        );
        for (action, reason) in [
            (stop_action(), "this request cannot open through a tunnel"),
            (
                ApprovalAction::OpenUrl {
                    url: "https://example.test/".into(),
                    local_network: false,
                    preapproved: false,
                    tunnel_available: true,
                },
                "this request cannot open through a tunnel",
            ),
            (
                ApprovalAction::OpenUrl {
                    url: "http://localhost:5173/".into(),
                    local_network: true,
                    preapproved: false,
                    tunnel_available: true,
                },
                "allow tunnels in Farhelm before opening this link",
            ),
        ] {
            let (task, id) = waiting_for_action(&harness, origin, "remote-session", action).await;
            let (status, body) = answer(&harness, &id, "tunnel_and_open").await;
            assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
            assert!(
                body.contains(reason),
                "this case must reach its own eligibility/consent refusal: {body}"
            );
            assert!(
                harness
                    .state
                    .approvals
                    .list()
                    .iter()
                    .any(|card| card.id == id)
            );
            assert!(
                !task.is_finished(),
                "refusal must not settle the parked handler"
            );
            assert_eq!(
                answer(&harness, &id, "deny").await.0,
                axum::http::StatusCode::NO_CONTENT
            );
            assert!(ended(task).await.is_err());
        }
        assert_eq!(opened.load(std::sync::atomic::Ordering::SeqCst), 0);
        // Consent cannot turn a local session or another host's asking id into
        // a remote authority grant. The valid native/remote URL above remains
        // separately covered by the unconsented case before this write.
        assert_eq!(
            request(
                &harness,
                "PUT",
                "/api/preferences",
                Some(serde_json::json!({"tunnel_consent": true}))
            )
            .await
            .0,
            axum::http::StatusCode::NO_CONTENT
        );
        // With full references, the forged remote asking pair is absent on
        // that entry. It must stay absent: borrowing local membership would
        // turn a host's claim about its own sessions into fleet authority.
        assert!(
            crate::sessions::route_session(
                &harness.state,
                &SessionKey::new(local, "local-session")
            )
            .await
            .is_ok(),
            "premise: the local entry really owns the suffix"
        );
        let foreign_pair = crate::sessions::route_session(
            &harness.state,
            &SessionKey::new(remote, "local-session"),
        )
        .await
        .err()
        .expect("premise: the requesting remote entry does not own this suffix");
        assert_eq!(crate::error_kind(&foreign_pair), ErrorKind::NotFound);
        for (asking_origin, expected_status, reason) in [
            (
                origin,
                axum::http::StatusCode::NOT_FOUND,
                "Session not found. The session or its host may have been removed.",
            ),
            (
                live_origin(&harness, local),
                axum::http::StatusCode::CONFLICT,
                "this request cannot open through a tunnel",
            ),
        ] {
            let (task, id) = waiting_for_action(
                &harness,
                asking_origin,
                "local-session",
                ApprovalAction::OpenUrl {
                    url: "http://localhost:5173/".into(),
                    local_network: true,
                    preapproved: false,
                    tunnel_available: true,
                },
            )
            .await;
            let (status, body) = answer(&harness, &id, "tunnel_and_open").await;
            assert_eq!(status, expected_status, "{body}");
            assert!(
                body.contains(reason),
                "the original entry decides which eligibility check refuses: {body}"
            );
            assert!(
                harness
                    .state
                    .approvals
                    .list()
                    .iter()
                    .any(|card| card.id == id)
            );
            assert!(!task.is_finished());
            assert_eq!(
                answer(&harness, &id, "deny").await.0,
                axum::http::StatusCode::NO_CONTENT
            );
            assert!(ended(task).await.is_err());
        }
        assert_eq!(opened.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    /// Ordinary Open and TunnelAndOpen must select mutually exclusive native sinks.
    /// Reserving the service port forces fallback and distinguishes the rewritten URL
    /// from both the raw address and an incorrectly assumed same-port listener.
    #[farhelm_testtrace::test]
    async fn tunnel_and_raw_approval_open_exactly_the_chosen_target_once() {
        let service = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
            .await
            .unwrap();
        let port = service.local_addr().unwrap().port();
        let opened = Arc::new(Mutex::new(Vec::<String>::new()));
        let seen = opened.clone();
        let (builder, remote) = rest_harness::FleetBuilder::new()
            .await
            .link_opener(Arc::new(move |url| {
                seen.lock().unwrap().push(url.to_string());
                Ok(())
            }))
            .ssh(
                "remote.example",
                rest_harness::HostScript {
                    sessions: vec![rest_harness::session("remote-session", 1_700_000_000)],
                    ..rest_harness::HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed(remote).await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = live_origin(&harness, remote);
        assert_eq!(
            request(
                &harness,
                "PUT",
                "/api/preferences",
                Some(serde_json::json!({"tunnel_consent": true}))
            )
            .await
            .0,
            axum::http::StatusCode::NO_CONTENT
        );
        let raw = format!("http://localhost:{port}/path?q=1#part");
        let (task, id) = pending_browser(&harness, origin, raw.clone()).await;
        assert_eq!(
            answer(&harness, &id, "allow").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        tokio::time::timeout(STEP, task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(*opened.lock().unwrap(), vec![raw.clone()]);
        let (task, id) = pending_browser(&harness, origin, raw.clone()).await;
        assert!(matches!(
            harness.state.approvals.list()[0].action,
            ApprovalAction::OpenUrl {
                tunnel_available: true,
                ..
            }
        ));
        assert_eq!(
            answer(&harness, &id, "tunnel_and_open").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        tokio::time::timeout(STEP, task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let targets = opened.lock().unwrap().clone();
        assert_eq!(
            targets.len(),
            2,
            "tunneling must not also invoke the raw opener"
        );
        assert_eq!(targets[0], raw);
        let tunneled = url::Url::parse(&targets[1]).unwrap();
        assert_eq!(tunneled.host_str(), Some("127.0.0.1"));
        assert_ne!(tunneled.port_or_known_default(), Some(port));
        assert_eq!(tunneled.path(), "/path");
        assert_eq!(tunneled.query(), Some("q=1"));
        assert_eq!(tunneled.fragment(), Some("part"));
    }

    /// A helm started without native capabilities (no link opener, which only
    /// tests do now that the standalone helm is gone) cannot gain one through
    /// an answer payload.
    /// The rejected answer leaves the original browser card available to answer normally.
    #[farhelm_testtrace::test]
    async fn standalone_tunnel_answer_keeps_the_browser_card_waiting() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (task, id) = waiting_for_action(
            &harness,
            origin,
            "sess-1",
            ApprovalAction::OpenUrl {
                url: "http://localhost/".into(),
                local_network: true,
                preapproved: false,
                tunnel_available: true,
            },
        )
        .await;
        assert!(matches!(
            harness.state.approvals.list()[0].action,
            ApprovalAction::OpenUrl {
                tunnel_available: false,
                ..
            }
        ));
        assert_eq!(
            answer(&harness, &id, "tunnel_and_open").await.0,
            axum::http::StatusCode::CONFLICT
        );
        assert!(
            harness
                .state
                .approvals
                .list()
                .iter()
                .any(|card| card.id == id)
        );
        assert!(!task.is_finished());
        assert_eq!(
            answer(&harness, &id, "deny").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        assert!(ended(task).await.is_err());
    }

    /// The kind and message of a refusal `ask` made itself.
    struct Refusal {
        kind: ErrorKind,
        message: String,
    }

    fn refusal_of(result: anyhow::Result<()>) -> Refusal {
        let error = result.expect_err("refused");
        let refusal = error
            .downcast_ref::<crate::SupervisorError>()
            .unwrap_or_else(|| panic!("refused with the helm's own error, got {error:#}"));
        Refusal {
            kind: refusal.kind(),
            message: refusal.message().to_owned(),
        }
    }

    async fn local_row(harness: &rest_harness::Harness) -> crate::store::HostRow {
        let local = rest_harness::local_id(&harness.store).await;
        harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == local)
            .unwrap()
    }

    /// Spec: with no GUI holding the helm's seat, a request that needs
    /// approval is refused at once as Unavailable, saying there is no Farhelm
    /// window to ask in, and no card is created.
    ///
    /// Why: R-6AHKM has the request fail fast rather than sit nine minutes
    /// waiting for an answer nobody can give; an agent that waited would hit
    /// its own tool timeout and learn nothing.
    #[farhelm_testtrace::test]
    async fn with_no_gui_a_request_is_refused_at_once() {
        let harness = rest_harness::idle_helm().await;
        assert!(!harness.state.manager.ui_seat().is_held());
        let origin = local_origin(&harness).await;
        let refused = refusal_of(ask(&harness.state, origin, "asker", false, stop_action()).await);
        assert_eq!(refused.kind, ErrorKind::Unavailable);
        assert_eq!(refused.message, NO_GUI_REFUSAL);
        assert!(harness.state.approvals.list().is_empty());
    }

    /// Native links consult only their matching browser grant, never command permission.
    /// Without a grant and GUI, refusal must leave the native callback untouched; with the
    /// grant, the exact admitted URL reaches it. Browser grants must not waive command approval.
    #[farhelm_testtrace::test]
    async fn browser_native_opening_uses_only_the_matching_host_permission() {
        let opened = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let observed = Arc::clone(&opened);
        let harness = rest_harness::idle_helm_with_link_opener(Arc::new(move |url: &str| {
            observed.lock().unwrap().push(url.to_string());
            Ok(())
        }))
        .await;
        let origin = local_origin(&harness).await;
        assert!(
            !harness.state.manager.ui_seat().is_held(),
            "premise: no GUI is connected"
        );
        harness
            .store
            .set_commands_without_asking(origin.host, true)
            .await
            .unwrap();
        for url in ["https://example.test/path?q=1", "http://127.0.0.1:8765/"] {
            assert!(
                crate::browser::open_url(&harness.state, origin, "sess-1", url.into())
                    .await
                    .is_err()
            );
        }
        assert!(
            opened.lock().unwrap().is_empty(),
            "command permission must open neither category"
        );
        harness
            .store
            .set_browser_permission(origin.host, crate::store::BrowserPermission::Public, true)
            .await
            .unwrap();
        crate::browser::open_url(
            &harness.state,
            origin,
            "sess-1",
            "https://example.test/path?q=1".into(),
        )
        .await
        .unwrap();
        assert_eq!(
            *opened.lock().unwrap(),
            vec!["https://example.test/path?q=1"]
        );
        assert!(
            crate::browser::open_url(
                &harness.state,
                origin,
                "sess-1",
                "http://127.0.0.1:8765/".into()
            )
            .await
            .is_err()
        );
        assert_eq!(
            opened.lock().unwrap().len(),
            1,
            "public trust must not open a local-network link"
        );
        harness
            .store
            .set_browser_permission(
                origin.host,
                crate::store::BrowserPermission::LocalNetwork,
                true,
            )
            .await
            .unwrap();
        crate::browser::open_url(
            &harness.state,
            origin,
            "sess-1",
            "http://127.0.0.1:8765/".into(),
        )
        .await
        .unwrap();
        assert_eq!(opened.lock().unwrap().len(), 2);
        harness
            .store
            .set_commands_without_asking(origin.host, false)
            .await
            .unwrap();
        assert_eq!(
            refusal_of(ask(&harness.state, origin, "sess-1", false, stop_action()).await).message,
            NO_GUI_REFUSAL,
            "neither browser grant grants command authority"
        );
        assert!(harness.state.approvals.list().is_empty());
    }

    /// Web permission removes the trust question but still produces a one-click card.
    /// AlwaysAllow grants only the card's category; a denied preapproved request still fails.
    #[farhelm_testtrace::test]
    async fn browser_web_cards_keep_category_grants_independent_and_wait_for_a_click() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let action = |local_network| ApprovalAction::OpenUrl {
            url: if local_network {
                "http://127.0.0.1/"
            } else {
                "https://example.test/"
            }
            .into(),
            local_network,
            preapproved: false,
            tunnel_available: false,
        };
        let (task, id) = waiting_for_action(&harness, origin, "sess-1", action(false)).await;
        assert!(
            !task.is_finished(),
            "premise: the public request waits for its card"
        );
        assert!(matches!(
            harness.state.approvals.list()[0].action,
            ApprovalAction::OpenUrl {
                preapproved: false,
                ..
            }
        ));
        assert_eq!(
            answer(&harness, &id, "always_allow").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        ended(task).await.unwrap();
        let row = local_row(&harness).await;
        assert!(
            row.links_without_asking
                && !row.local_links_without_asking
                && !row.commands_without_asking
        );
        let (task, id) = waiting_for_action(&harness, origin, "sess-1", action(true)).await;
        assert!(matches!(
            harness.state.approvals.list()[0].action,
            ApprovalAction::OpenUrl {
                local_network: true,
                preapproved: false,
                ..
            }
        ));
        assert_eq!(
            answer(&harness, &id, "deny").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        assert_eq!(refusal_of(ended(task).await).kind, ErrorKind::Unauthorized);
        assert!(!local_row(&harness).await.local_links_without_asking);
        let (task, id) = waiting_for_action(&harness, origin, "sess-1", action(false)).await;
        assert!(
            !task.is_finished(),
            "preapproved web links still wait for a real Open click"
        );
        assert!(matches!(
            harness.state.approvals.list()[0].action,
            ApprovalAction::OpenUrl {
                preapproved: true,
                ..
            }
        ));
        assert_eq!(
            answer(&harness, &id, "deny").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        assert_eq!(refusal_of(ended(task).await).kind, ErrorKind::Unauthorized);
    }

    /// A link card cannot grant trust to a replacement install even while its old
    /// connection is still live. Refusing AlwaysAllow keeps the card answerable by Deny.
    #[farhelm_testtrace::test]
    async fn browser_always_allow_refuses_a_changed_identity_for_either_category() {
        for local_network in [false, true] {
            let harness = rest_harness::idle_helm().await;
            let _gui = harness.state.manager.ui_seat().hold();
            let origin = local_origin(&harness).await;
            let row = local_row(&harness).await;
            let (task, id) = waiting_for_action(
                &harness,
                origin,
                "sess-1",
                ApprovalAction::OpenUrl {
                    url: if local_network {
                        "http://localhost/"
                    } else {
                        "https://example.test/"
                    }
                    .into(),
                    local_network,
                    preapproved: false,
                    tunnel_available: false,
                },
            )
            .await;
            harness
                .store
                .adopt_identity(
                    origin.host,
                    &crate::store::DialedAs::of(&row),
                    row.host_identity.as_deref().unwrap(),
                    "replacement-identity",
                )
                .await
                .unwrap();
            assert!(
                crate::agent_requests::origin_is_live(&harness.state, origin),
                "premise: connection liveness alone would allow the stale grant"
            );
            let (status, body) = answer(&harness, &id, "always_allow").await;
            assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
            let row = local_row(&harness).await;
            assert!(
                !row.links_without_asking
                    && !row.local_links_without_asking
                    && !row.commands_without_asking
            );
            assert!(
                !task.is_finished(),
                "a refused grant must leave the card answerable"
            );
            assert_eq!(
                answer(&harness, &id, "deny").await.0,
                axum::http::StatusCode::NO_CONTENT
            );
            assert_eq!(refusal_of(ended(task).await).kind, ErrorKind::Unauthorized);
        }
    }

    /// Success means the native opener accepted the admitted URL. Its failure must
    /// reach the CLI as a short error, while an invalid URL never reaches the capability.
    #[farhelm_testtrace::test]
    async fn browser_native_failure_is_reported_and_invalid_urls_never_reach_the_opener() {
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let seen = Arc::clone(&calls);
        let harness = rest_harness::idle_helm_with_link_opener(Arc::new(move |_| {
            seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Err("private opener details".into())
        }))
        .await;
        let origin = local_origin(&harness).await;
        harness
            .store
            .set_browser_permission(origin.host, crate::store::BrowserPermission::Public, true)
            .await
            .unwrap();
        assert!(
            crate::browser::open_url(
                &harness.state,
                origin,
                "sess-1",
                "javascript:alert(1)".into()
            )
            .await
            .is_err()
        );
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        let error = crate::browser::open_url(
            &harness.state,
            origin,
            "sess-1",
            "https://example.test/".into(),
        )
        .await
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "the default browser could not open the link"
        );
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert!(harness.state.approvals.list().is_empty());
    }

    /// Spec: a host whose "run farhelm commands without asking" setting is on
    /// is not asked about, with or without a GUI; turning the setting back off
    /// asks again.
    ///
    /// Why: the setting is R-M77NW's per-host way to stop asking, and it is
    /// the helm's to read from its own registry, never from the request.
    #[farhelm_testtrace::test]
    async fn a_host_set_to_run_commands_without_asking_is_not_asked() {
        let harness = rest_harness::idle_helm().await;
        let origin = local_origin(&harness).await;
        harness
            .store
            .set_commands_without_asking(origin.host, true)
            .await
            .unwrap();
        ask(&harness.state, origin, "asker", false, stop_action())
            .await
            .expect("allowed without asking");
        assert!(harness.state.approvals.list().is_empty());
        harness
            .store
            .set_commands_without_asking(origin.host, false)
            .await
            .unwrap();
        let refused = refusal_of(ask(&harness.state, origin, "asker", false, stop_action()).await);
        assert_eq!(refused.message, NO_GUI_REFUSAL, "asks again once it is off");
    }

    /// The host-local answer persists only the narrow permission and releases
    /// only the selected card. Another already waiting request still needs its
    /// own answer; a later covered request can use the newly stored grant.
    #[farhelm_testtrace::test]
    async fn own_host_answer_grants_only_local_session_authority() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let before = local_row(&harness).await;
        assert!(!before.own_sessions_without_asking && !before.commands_without_asking);
        let (first, first_id) =
            waiting_for_scoped_action(&harness, origin, "first", true, stop_action()).await;
        let (second, second_id) =
            waiting_for_scoped_action(&harness, origin, "second", true, stop_action()).await;
        let cards = harness.state.approvals.list();
        assert_eq!(cards.len(), 2);
        assert!(cards.iter().all(|card| card.own_host_session_action));
        let (status, body) = answer(&harness, &first_id, "always_allow_own_host").await;
        assert_eq!(status, axum::http::StatusCode::NO_CONTENT, "{body}");
        ended(first)
            .await
            .expect("the selected request was approved");
        let granted = local_row(&harness).await;
        assert!(granted.own_sessions_without_asking);
        assert!(!granted.commands_without_asking);
        assert_eq!(granted.links_without_asking, before.links_without_asking);
        assert_eq!(
            granted.local_links_without_asking,
            before.local_links_without_asking
        );
        assert_eq!(granted.yolo_without_asking, before.yolo_without_asking);
        assert!(
            !second.is_finished(),
            "the other card has not been answered"
        );
        assert_eq!(
            harness
                .state
                .approvals
                .list()
                .iter()
                .map(|card| card.id.as_str())
                .collect::<Vec<_>>(),
            vec![second_id.as_str()]
        );
        assert_eq!(
            answer(&harness, &second_id, "deny").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        assert_eq!(
            refusal_of(ended(second).await).kind,
            ErrorKind::Unauthorized
        );
        tokio::time::timeout(
            STEP,
            ask(&harness.state, origin, "later", true, stop_action()),
        )
        .await
        .expect("a later covered request must not wait for a card")
        .expect("the new grant applies to the later request");
        assert!(harness.state.approvals.list().is_empty());
    }

    /// An unchanged connection cannot grant trust to an adopted successor.
    /// Identity is checked by the same SQL statement that writes the selected
    /// permission, and a mismatch must leave the original card answerable.
    #[farhelm_testtrace::test]
    async fn own_host_answer_refuses_a_replaced_install_without_spending_the_card() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let before = local_row(&harness).await;
        assert!(!before.own_sessions_without_asking && !before.commands_without_asking);
        let (task, id) =
            waiting_for_scoped_action(&harness, origin, "asker", true, stop_action()).await;
        harness
            .store
            .adopt_identity(
                origin.host,
                &crate::store::DialedAs::of(&before),
                before
                    .host_identity
                    .as_deref()
                    .expect("premise: fixture identity"),
                "replacement-identity",
            )
            .await
            .unwrap();
        assert!(
            crate::agent_requests::origin_is_live(&harness.state, origin),
            "premise: liveness alone would permit the stale grant"
        );
        let (status, body) = answer(&harness, &id, "always_allow_own_host").await;
        assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
        assert!(body.contains("different install"), "{body}");
        let after = local_row(&harness).await;
        assert_eq!(after.host_identity.as_deref(), Some("replacement-identity"));
        assert!(!after.own_sessions_without_asking && !after.commands_without_asking);
        assert!(
            !task.is_finished(),
            "a refused grant cannot answer the card"
        );
        assert_eq!(
            harness.state.approvals.list().first().map(|card| &card.id),
            Some(&id)
        );
        assert_eq!(
            answer(&harness, &id, "deny").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        assert_eq!(refusal_of(ended(task).await).kind, ErrorKind::Unauthorized);
    }

    /// Metadata and answer validation must agree about a card's offer. A
    /// nonqualifying action, a direct-Allow action or a browser action cannot
    /// turn a forged host-local answer into a grant or consume its pending card.
    #[farhelm_testtrace::test]
    async fn own_host_answers_leave_ineligible_cards_pending() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        for (own_action, action) in [
            (false, stop_action()),
            (
                true,
                ApprovalAction::HostAdd {
                    destination: "user@new-host".into(),
                    alias: None,
                    tailscale: false,
                },
            ),
            (
                true,
                ApprovalAction::TemplateWrite {
                    name: "wrapped".into(),
                    replaces_existing: false,
                    fields: farhelm_proto::launcher::TemplateFields {
                        wrapper_prefix: Some(Some(vec!["with-endpoint".into(), "--".into()])),
                        ..Default::default()
                    },
                    host_name: None,
                },
            ),
            (
                false,
                ApprovalAction::OpenUrl {
                    url: "https://example.test/".into(),
                    local_network: false,
                    preapproved: false,
                    tunnel_available: false,
                },
            ),
            // Browser authority stays separate even if an internal caller
            // accidentally marks its own-host fact true.
            (
                true,
                ApprovalAction::OpenUrl {
                    url: "http://localhost/".into(),
                    local_network: true,
                    preapproved: false,
                    tunnel_available: false,
                },
            ),
        ] {
            let direct_allow = action.requires_direct_allow();
            let (task, id) =
                waiting_for_scoped_action(&harness, origin, "asker", own_action, action).await;
            let card = harness
                .state
                .approvals
                .list()
                .into_iter()
                .find(|card| card.id == id)
                .unwrap();
            assert!(!card.own_host_session_action);
            let (status, body) = answer(&harness, &id, "always_allow_own_host").await;
            assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
            assert!(
                body.contains(if direct_allow {
                    "only be approved with Allow"
                } else {
                    "cannot grant permission"
                }),
                "{body}"
            );
            assert!(
                !task.is_finished(),
                "the invalid answer must not settle the wait"
            );
            assert_eq!(
                harness
                    .state
                    .approvals
                    .list()
                    .first()
                    .map(|waiting| &waiting.id),
                Some(&id)
            );
            let row = local_row(&harness).await;
            assert!(!row.own_sessions_without_asking && !row.commands_without_asking);
            assert!(!row.links_without_asking && !row.local_links_without_asking);
            assert_eq!(
                answer(&harness, &id, "deny").await.0,
                axum::http::StatusCode::NO_CONTENT
            );
            assert_eq!(refusal_of(ended(task).await).kind, ErrorKind::Unauthorized);
        }
    }

    /// Only the matching own-host fact may use the narrower stored permission.
    /// With no GUI, a missing grant/fact yields the no-window refusal, making
    /// this a direct observation of the bypass rather than a timed absence of cards.
    #[farhelm_testtrace::test]
    async fn own_session_permission_requires_both_scope_and_grant() {
        let harness = rest_harness::idle_helm().await;
        let origin = local_origin(&harness).await;
        for own_grant in [false, true] {
            harness
                .store
                .set_own_sessions_without_asking(origin.host, own_grant)
                .await
                .unwrap();
            for fleet_grant in [false, true] {
                harness
                    .store
                    .set_commands_without_asking(origin.host, fleet_grant)
                    .await
                    .unwrap();
                for own_action in [false, true] {
                    let result =
                        ask(&harness.state, origin, "asker", own_action, stop_action()).await;
                    if fleet_grant || (own_grant && own_action) {
                        result.expect("the applicable permission waived the card");
                    } else {
                        assert_eq!(refusal_of(result).message, NO_GUI_REFUSAL);
                    }
                    assert!(harness.state.approvals.list().is_empty());
                }
            }
        }
    }

    /// Exercise consent on a resolved launch without going through launch composition.
    pub(crate) fn goal_launch() -> farhelm_proto::SessionLaunch {
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection, SessionLaunch};
        SessionLaunch::Agent {
            selection: LaunchSelection {
                harness: LaunchHarness::CodexDirect,
                permissions: Some(LaunchPermission::Guarded),
                custom_agent: None,
                model: None,
                effort: None,
                guarded_reviewer: None,
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            },
            start: vec![
                "codex".into(),
                "--no-daemon".into(),
                "app-server".into(),
                "--listen".into(),
                "stdio://".into(),
            ],
            resume: None,
            custom_reporting: None,
        }
    }

    /// Even with both command grants, resuming an active or unknown goal
    /// needs the user's own Allow. Neither forged Always allow answer may
    /// consume the pending card or stand in for that one-time decision.
    #[farhelm_testtrace::test]
    async fn goal_cards_cannot_be_waived_by_either_command_permission() {
        use farhelm_proto::ResumeGoal;
        let harness = rest_harness::idle_helm().await;
        let origin = local_origin(&harness).await;
        harness
            .store
            .set_commands_without_asking(origin.host, true)
            .await
            .unwrap();
        harness
            .store
            .set_own_sessions_without_asking(origin.host, true)
            .await
            .unwrap();
        let row = local_row(&harness).await;
        assert!(row.commands_without_asking && row.own_sessions_without_asking);
        let _gui = harness.state.manager.ui_seat().hold();
        let launch = goal_launch();
        for action in [
            ApprovalAction::LaunchWithGoal {
                verb: farhelm_proto::approvals::LaunchVerb::Create,
                host_name: "box".into(),
                cwd: "/work".into(),
                repo: None,
                title: None,
                launch: launch.clone(),
                source: None,
                conversation: "thread".into(),
                prompt: None,
                agent_wrapper: false,
                goal: ResumeGoal::Unknown,
            },
            ApprovalAction::RestartWithGoal {
                target: ApprovalSession {
                    agent_instance: None,
                    id: full_id(&harness, origin.host, "target"),
                    title: None,
                    host_name: Some("box".into()),
                    launch_kind: None,
                },
                launch: Some(launch),
                stop_if_running: true,
                conversation: "thread".into(),
                goal: ResumeGoal::Active([1; 32]),
            },
        ] {
            let (task, id) =
                waiting_for_scoped_action(&harness, origin, "asker", true, action).await;
            assert!(!harness.state.approvals.list()[0].own_host_session_action);
            for grant in ["always_allow", "always_allow_own_host"] {
                let (status, body) = answer(&harness, &id, grant).await;
                assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
                assert!(body.contains("only be approved with Allow"), "{body}");
                assert!(!task.is_finished());
            }
            assert_eq!(
                answer(&harness, &id, "allow").await.0,
                axum::http::StatusCode::NO_CONTENT
            );
            ended(task).await.expect("one direct Allow");
        }
    }

    /// An agent-written wrapper cannot become a trusted template through the
    /// requesting host's command shortcut. The card needs a one-time Allow,
    /// and Always allow must leave both it and the host setting unchanged.
    #[farhelm_testtrace::test]
    async fn wrapper_template_write_requires_a_direct_allow() {
        let harness = rest_harness::idle_helm().await;
        let origin = local_origin(&harness).await;
        harness
            .store
            .set_commands_without_asking(origin.host, true)
            .await
            .unwrap();
        let action = || ApprovalAction::TemplateWrite {
            name: "wrapped".into(),
            replaces_existing: false,
            fields: farhelm_proto::launcher::TemplateFields {
                wrapper_prefix: Some(Some(vec!["with-endpoint".into(), "--".into()])),
                container: None,
                ..Default::default()
            },
            host_name: None,
        };
        let refused = refusal_of(ask(&harness.state, origin, "asker", false, action()).await);
        assert_eq!(
            refused.message, NO_GUI_REFUSAL,
            "the shortcut did not approve it"
        );

        let _gui = harness.state.manager.ui_seat().hold();
        let (task, id) = waiting_for_action(&harness, origin, "asker", action()).await;
        assert!(
            harness.state.approvals.list()[0]
                .action
                .requires_direct_allow()
        );
        let (status, _) = answer(&harness, &id, "always_allow").await;
        assert_eq!(status, axum::http::StatusCode::CONFLICT);
        assert_eq!(
            harness.state.approvals.list().len(),
            1,
            "the card remains answerable"
        );
        let (status, _) = answer(&harness, &id, "allow").await;
        assert_eq!(status, axum::http::StatusCode::NO_CONTENT);
        ended(task)
            .await
            .expect("direct Allow approved the request");
    }

    /// Spec: with a GUI connected, a request waits as a card listed by
    /// `GET /api/approvals`, naming the requesting host, the asking session
    /// with its title from that host's cache, and the action. Allow over
    /// `POST /api/approvals/{id}` lets the request go ahead, removes the card
    /// and bumps the event feed; a second answer to the same card is 410 Gone.
    ///
    /// Why: this is the round trip every acting agent verb depends on. The
    /// listing is the only way the GUI learns what it is approving, the bump
    /// is the only way an open GUI learns to drop the card, and Gone is how it
    /// tells a stale card from a refusal it must show.
    #[farhelm_testtrace::test]
    async fn an_allowed_card_lets_the_request_through_and_disappears() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (task, id) = waiting(&harness, origin, "sess-1").await;
        let (status, body) = request(&harness, "GET", "/api/approvals", None).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        let listed: PendingApprovals = serde_json::from_str(&body).unwrap();
        assert_eq!(listed.approvals.len(), 1, "{body}");
        let card = &listed.approvals[0];
        assert_eq!(card.id, id);
        assert_eq!(card.host_id, origin.host);
        assert_eq!(card.session.id, full_id(&harness, origin.host, "sess-1"));
        assert!(
            card.session.title.is_some(),
            "the origin host caches sess-1: {body}"
        );
        assert!(matches!(card.action, ApprovalAction::Stop { .. }));

        let before = harness.state.manager.events().revision();
        let (status, body) = answer(&harness, &id, "allow").await;
        assert_eq!(status, axum::http::StatusCode::NO_CONTENT, "{body}");
        ended(task).await.expect("allowed");
        assert!(harness.state.approvals.list().is_empty());
        assert!(
            harness.state.manager.events().revision() > before,
            "the card's removal is announced"
        );
        let (status, _) = answer(&harness, &id, "allow").await;
        assert_eq!(status, axum::http::StatusCode::GONE);
    }

    /// A card inhibits idle suspension only on its asking host. Once it
    /// goes away the next idle interval must exclude the whole wait,
    /// even if the timer never ran while the card was up.
    #[farhelm_testtrace::test]
    async fn pending_approval_keeps_only_the_asking_host_awake() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let host = origin.host;
        let (task, id) = waiting(&harness, origin, "sess-1").await;
        let approvals = &harness.state.approvals;
        assert!(approvals.has_pending_for_host(host));
        assert!(!approvals.has_pending_for_host(host + 1));
        let activity = harness.state.manager.activity();
        let pending = activity.snapshot(host);
        assert!(pending.in_flight > 0);
        let (status, body) = answer(&harness, &id, "allow").await;
        assert_eq!(status, axum::http::StatusCode::NO_CONTENT, "{body}");
        ended(task).await.expect("allowed");
        assert!(!approvals.has_pending_for_host(host));
        let settled = activity.snapshot(host);
        assert_eq!(settled.in_flight, 0);
        assert!(settled.generation > pending.generation);
    }

    /// Spec: the asking session on a card is looked up on the requesting
    /// host only: a request claiming the id of a session another host caches
    /// gets no title from that host.
    ///
    /// Why: the session id is the requesting supervisor's claim, believed
    /// about its own host only. A fleet-wide lookup would let a compromised
    /// host dress its request up as another machine's session.
    #[farhelm_testtrace::test]
    async fn a_card_does_not_borrow_another_hosts_session_title() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let elsewhere = AgentOrigin {
            host: origin.host + 1_000,
            ..origin
        };
        assert_eq!(
            asking_session_title(&harness.state, elsewhere, "sess-1", "nothing was done")
                .await
                .unwrap(),
            None,
            "a host that does not own sess-1 learns nothing about it"
        );
        assert!(
            asking_session_title(&harness.state, origin, "sess-1", "nothing was done")
                .await
                .unwrap()
                .is_some(),
            "premise: the owning host's cache has the title"
        );
    }

    /// Spec: Deny refuses the request as Unauthorized with a message saying
    /// the user declined it, and leaves the host's setting alone.
    ///
    /// Why: R-23SV0 makes declined a distinct, readable refusal after which
    /// nothing is carried out.
    #[farhelm_testtrace::test]
    async fn a_denied_card_refuses_the_request() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (task, id) = waiting(&harness, origin, "asker").await;
        let (status, _) = answer(&harness, &id, "deny").await;
        assert_eq!(status, axum::http::StatusCode::NO_CONTENT);
        let refused = refusal_of(ended(task).await);
        assert_eq!(refused.kind, ErrorKind::Unauthorized);
        assert!(refused.message.contains("declined"), "{}", refused.message);
        assert!(!local_row(&harness).await.commands_without_asking);
    }

    /// Spec: Always allow turns the requesting host's setting on, then
    /// approves this request.
    ///
    /// Why: R-J5RH7's Always allow is the setting change and the approval
    /// together; approving without storing the setting would keep asking,
    /// and storing it without approving would leave the agent waiting on a
    /// card the user already answered.
    #[farhelm_testtrace::test]
    async fn always_allow_turns_the_host_setting_on_and_approves() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (task, id) = waiting(&harness, origin, "asker").await;
        let (status, body) = answer(&harness, &id, "always_allow").await;
        assert_eq!(status, axum::http::StatusCode::NO_CONTENT, "{body}");
        ended(task).await.expect("allowed");
        assert!(local_row(&harness).await.commands_without_asking);
        assert!(!local_row(&harness).await.own_sessions_without_asking);
    }

    /// Delivering a verdict before expiry does not ensure the waiter takes
    /// it. The reply reports Gone and keeps the separately saved permission.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn an_ordinary_answer_losing_to_expiry_is_gone() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (task, id) = waiting(&harness, origin, "asker").await;
        assert!(!local_row(&harness).await.commands_without_asking);

        // Hold the delivered verdict while the actual waiter reaches expiry.
        let (send, delivery) = oneshot::channel();
        let waiter = {
            let mut inner = harness.state.approvals.lock();
            let entry = inner
                .pending
                .values_mut()
                .find(|entry| entry.view.id == id)
                .unwrap();
            std::mem::replace(&mut entry.answer, send)
        };
        let expire = async {
            let verdict = tokio::time::timeout(STEP, delivery).await.unwrap().unwrap();
            tokio::time::advance(harness.state.approvals.wait).await;
            let expired = refusal_of(ended(task).await);
            assert!(expired.message.contains("nobody answered"));
            drop((waiter, verdict));
        };
        let ((status, body), ()) = tokio::join!(answer(&harness, &id, "always_allow"), expire);
        assert_eq!(status, axum::http::StatusCode::GONE, "{body}");
        assert!(local_row(&harness).await.commands_without_asking);
    }

    /// Spec: when the requesting host's connection goes away while a card
    /// waits, the request is refused as Unavailable saying so, its card goes,
    /// and an Always allow sent for it changes no setting.
    ///
    /// Why: the helm never cancels a started mutation when its connection
    /// dies, so without this watch a dead connection's card would stay up for
    /// the whole wait, and Always allow on it could grant the setting to a
    /// different install that took over the host row in the meantime.
    #[farhelm_testtrace::test]
    async fn a_card_goes_with_its_connection_and_grants_nothing() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (task, id) = waiting(&harness, origin, "asker").await;
        harness.fleet.take_down(origin.host);
        harness
            .await_state(origin.host, |state| state.phase() != "connected")
            .await;
        let (status, body) = answer(&harness, &id, "always_allow").await;
        assert!(
            status == axum::http::StatusCode::CONFLICT || status == axum::http::StatusCode::GONE,
            "a card from a dead connection cannot be approved: {status} {body}"
        );
        let refused = refusal_of(ended(task).await);
        assert_eq!(refused.kind, ErrorKind::Unavailable);
        assert_eq!(refused.message, ORIGIN_GONE_REFUSAL);
        assert!(harness.state.approvals.list().is_empty());
        assert!(!local_row(&harness).await.commands_without_asking);
    }

    /// Exercise the shared deadline under R-657YV.
    /// Spending half on the command must leave only half for the goal,
    /// even if the GUI never sends the second answer.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_goal_question_uses_only_the_remaining_approval_wait() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let target = ApprovalSession {
            agent_instance: None,
            id: full_id(&harness, origin.host, "target"),
            title: None,
            host_name: None,
            launch_kind: None,
        };
        let deadline = harness.state.approvals.deadline();
        let command = ApprovalAction::Restart {
            folder: None,
            target: target.clone(),
            launch: Some(goal_launch()),
            stop_if_running: false,
        };
        let (first, id) = waiting_until(&harness, origin, "asker", false, command, deadline).await;
        assert_eq!(
            harness.state.approvals.list()[0].expires_at_ms,
            deadline.expires_at_ms
        );
        tokio::time::advance(harness.state.approvals.wait / 2).await;
        assert_eq!(
            answer(&harness, &id, "allow").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        ended(first).await.unwrap();
        let goal = ApprovalAction::RestartWithGoal {
            target,
            launch: Some(goal_launch()),
            stop_if_running: false,
            conversation: "thread".into(),
            goal: farhelm_proto::ResumeGoal::Unknown,
        };
        let (second, goal_id) =
            waiting_until(&harness, origin, "asker", false, goal, deadline).await;
        assert_ne!(goal_id, id);
        assert_eq!(
            harness.state.approvals.list()[0].expires_at_ms,
            deadline.expires_at_ms
        );
        assert!(deadline.until > tokio::time::Instant::now());
        tokio::time::advance(deadline.until.duration_since(tokio::time::Instant::now())).await;
        let refused = refusal_of(ended(second).await);
        assert_eq!(refused.kind, ErrorKind::Unavailable);
        assert!(
            refused.message.contains("nobody answered")
                && refused.message.contains("not restarted"),
            "{}",
            refused.message
        );
        assert!(harness.state.approvals.list().is_empty());
    }

    /// Spec: a request nobody answers within the wait is refused as
    /// Unavailable, saying nobody answered, and its card is gone.
    ///
    /// Why: R-DKHMF bounds the wait so an agent always gets an answer before
    /// its own tool timeout, and a card left behind would offer the user an
    /// approval that can no longer reach anything.
    #[farhelm_testtrace::test]
    async fn an_unanswered_request_expires_and_its_card_goes() {
        let harness = rest_harness::FleetBuilder::new()
            .await
            .approval_wait(Duration::from_millis(300))
            .local(rest_harness::HostScript {
                identity: Some("local-identity".to_string()),
                ..rest_harness::HostScript::default()
            })
            .await
            .start()
            .await;
        let local = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(local).await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = live_origin(&harness, local);
        let refused = refusal_of(ask(&harness.state, origin, "asker", false, stop_action()).await);
        assert_eq!(refused.kind, ErrorKind::Unavailable);
        assert!(
            refused.message.contains("nobody answered"),
            "{}",
            refused.message
        );
        assert!(refused.message.contains("0 seconds"), "{}", refused.message);
        assert!(harness.state.approvals.list().is_empty());
    }

    /// Spec: a delete of the asking session denies its waiting requests with
    /// a message naming the delete, refuses new requests from it for as long
    /// as the delete is in flight, and leaves other sessions' cards alone;
    /// once the delete is over, the session may ask again.
    ///
    /// Why: the supervisor holds the asking session's request fence from
    /// before a request reaches the helm, and its delete waits on that fence.
    /// Denying only the cards already up would miss a request still on its
    /// way to one, which would then hold the delete for the whole wait.
    #[farhelm_testtrace::test]
    async fn a_delete_in_flight_denies_and_refuses_the_sessions_requests() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (doomed, _) = waiting(&harness, origin, "doomed").await;
        let (other, _) = waiting(&harness, origin, "other").await;
        let mark = harness.state.approvals.deny_session(
            &SessionKey::new(origin.host, "doomed"),
            None,
            LaunchWaits::Keep,
        );
        let refused = refusal_of(ended(doomed).await);
        assert_eq!(refused.message, DELETING_REFUSAL);
        let refused = refusal_of(ask(&harness.state, origin, "doomed", false, stop_action()).await);
        assert_eq!(refused.kind, ErrorKind::Unauthorized);
        assert_eq!(
            refused.message, DELETING_REFUSAL,
            "no card while the delete runs"
        );
        let left = harness.state.approvals.list();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].session.id, full_id(&harness, origin.host, "other"));
        drop(mark);
        let (again, _) = waiting(&harness, origin, "doomed").await;
        again.abort();
        other.abort();
    }

    /// A stale Delete can race both the replacement's first card and its
    /// next request. Neither belongs to the agent the user meant to delete.
    #[farhelm_testtrace::test]
    async fn a_delete_for_a_previous_agent_leaves_the_new_agents_cards_answerable() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let first = local_origin(&harness).await;
        let next = AgentOrigin {
            agent_instance: Some("second"),
            generation: 2,
            ..first
        };
        let (old, old_id) = waiting(&harness, first, "sess-1").await;
        let (new, new_id) = waiting(&harness, next, "sess-1").await;
        assert_ne!(new_id, old_id);
        let _mark = harness.state.approvals.deny_session(
            &SessionKey::new(first.host, "sess-1"),
            None,
            LaunchWaits::End,
        );
        assert_eq!(refusal_of(ended(old).await).message, DELETING_REFUSAL);
        assert_eq!(
            answer(&harness, &new_id, "allow").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        ended(new).await.expect("the new agent kept its card");
        let (later, id) = waiting(&harness, next, "sess-1").await;
        assert_eq!(
            answer(&harness, &id, "allow").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        ended(later)
            .await
            .expect("the mark only refuses the first agent");
    }

    /// Link requests can wait across Replace. Even without its reply or
    /// a user answer, a listing must retire the old agent's card. The new
    /// agent's request can get there before that listing and must survive.
    #[farhelm_testtrace::test]
    async fn a_listing_retires_only_the_replaced_agents_unanswered_link() {
        let mut listed = rest_harness::session("session", 1);
        listed.launch_order = farhelm_proto::LaunchOrder::Known(1);
        let harness = rest_harness::helm_listing(vec![listed.clone()]).await;
        let _gui = harness.state.manager.ui_seat().hold();
        let first = AgentOrigin {
            generation: 1,
            ..local_origin(&harness).await
        };
        let next = AgentOrigin {
            agent_instance: Some("second"),
            generation: 2,
            ..first
        };
        let open = ApprovalAction::OpenUrl {
            url: "https://example.test/".into(),
            local_network: false,
            preapproved: false,
            tunnel_available: false,
        };
        let (old, old_id) = waiting_for_action(&harness, first, "session", open.clone()).await;
        let (new, new_id) = waiting_for_action(&harness, next, "session", open).await;
        assert_ne!(old_id, new_id);
        assert_eq!(harness.state.approvals.list().len(), 2);

        // Publish only the listing and its invalidation, as after a lost reply.
        listed.agent_instance = Some("second".into());
        listed.launch_order = farhelm_proto::LaunchOrder::Known(2);
        let cached = crate::store::CachedRow::new(first.host, listed).unwrap();
        let row = local_row(&harness).await;
        assert!(
            harness
                .store
                .remember_session(first.host, row.host_identity.as_deref().unwrap(), &cached)
                .await
                .unwrap()
        );
        harness.state.manager.events().bump();
        let result = tokio::time::timeout(STEP, old).await.unwrap_or_else(|_| {
            panic!(
                "old link still waiting, connection live: {}, pending cards: {}",
                crate::agent_requests::origin_is_live(&harness.state, first),
                harness.state.approvals.list().len()
            )
        });
        let refused = refusal_of(result.unwrap());
        assert_eq!(refused.kind, ErrorKind::Unauthorized);
        assert!(refused.message.contains("replaced"));
        assert!(crate::agent_requests::origin_is_live(&harness.state, first));
        let remaining = harness.state.approvals.list();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, new_id);
        assert_eq!(
            answer(&harness, &new_id, "allow").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        ended(new).await.expect("the new agent kept its link card");
    }

    /// A lost Replace reply leaves the listing as the only evidence that
    /// the asking agent changed. Its old card can't grant host permission,
    /// nor can a delayed request from it put up another card.
    #[farhelm_testtrace::test]
    async fn a_listing_can_overtake_the_asking_agent_before_or_after_its_card() {
        let mut listed = rest_harness::session("session", 1);
        listed.launch_order = farhelm_proto::LaunchOrder::Known(1);
        let harness = rest_harness::helm_listing(vec![listed.clone()]).await;
        let _gui = harness.state.manager.ui_seat().hold();
        let first = AgentOrigin {
            generation: 1,
            ..local_origin(&harness).await
        };
        let (old, id) = waiting(&harness, first, "session").await;
        let row = local_row(&harness).await;
        assert!(!row.commands_without_asking);
        // Write only the cache. The test exercises the check in the
        // answer itself, without an intervening call to deny_session.
        listed.agent_instance = Some("second".into());
        listed.launch_order = farhelm_proto::LaunchOrder::Known(2);
        let cached = crate::store::CachedRow::new(first.host, listed).unwrap();
        assert!(
            harness
                .store
                .remember_session(first.host, row.host_identity.as_deref().unwrap(), &cached)
                .await
                .unwrap()
        );
        assert_eq!(
            harness
                .store
                .cached_session(first.host, "session")
                .await
                .unwrap()
                .unwrap()
                .agent_instance
                .as_deref(),
            Some("second")
        );
        assert_eq!(
            answer(&harness, &id, "always_allow").await.0,
            axum::http::StatusCode::GONE
        );
        assert!(refusal_of(ended(old).await).message.contains("replaced"));
        assert!(!local_row(&harness).await.commands_without_asking);
        let late = tokio::time::timeout(
            STEP,
            ask(&harness.state, first, "session", false, stop_action()),
        )
        .await
        .expect("a late request cannot wait on a card");
        assert!(refusal_of(late).message.contains("replaced"));
        let fresh = AgentOrigin {
            generation: 3,
            agent_instance: Some("third"),
            ..first
        };
        let (task, id) = waiting(&harness, fresh, "session").await;
        assert_eq!(
            answer(&harness, &id, "allow").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        ended(task)
            .await
            .expect("a listing behind the request cannot disqualify it");
    }

    /// Why: this is what decides whether an environment launch goes on holding
    /// the fence that a user's Delete waits behind. A mark that is missed
    /// brings back a wait of half an hour, and a mark counted too long would
    /// cost a session whose Delete was refused the result of its next launch.
    ///
    /// Spec: `launch_wait_ended` stays pending with no mark, under a
    /// `LaunchWaits::Keep` mark, and under an `End` mark of another session. An
    /// `End` mark ends a wait already running and one that starts after it.
    /// Once every `End` mark is dropped, a new wait is pending again, even
    /// while a `Keep` mark still denies the session's requests.
    #[farhelm_testtrace::test]
    async fn only_a_mark_that_ends_launch_waits_ends_one() {
        /// Whether one poll of `wait` leaves it pending.
        async fn pending(mut wait: std::pin::Pin<&mut impl Future<Output = ()>>) -> bool {
            std::future::poll_fn(|cx| std::task::Poll::Ready(wait.as_mut().poll(cx).is_pending()))
                .await
        }

        let approvals = Approvals::new(STEP);
        let key = SessionKey::new(1, "doomed");
        let mut running = std::pin::pin!(approvals.launch_wait_ended(&key, None));
        assert!(pending(running.as_mut()).await, "nothing is being deleted");
        let _kept = approvals.deny_session(&key, None, LaunchWaits::Keep);
        let _elsewhere =
            approvals.deny_session(&SessionKey::new(2, "doomed"), None, LaunchWaits::End);
        assert!(
            pending(running.as_mut()).await,
            "neither mark concerns this wait"
        );

        let first = approvals.deny_session(&key, None, LaunchWaits::End);
        assert!(
            pending(std::pin::pin!(
                approvals.launch_wait_ended(&key, Some("second"))
            ))
            .await,
            "the next agent keeps its wait"
        );
        let second = approvals.deny_session(&key, None, LaunchWaits::End);
        assert!(!pending(running.as_mut()).await, "the mark ends the wait");
        assert!(
            !pending(std::pin::pin!(approvals.launch_wait_ended(&key, None))).await,
            "a wait that starts after the mark ends at once"
        );
        drop(first);
        assert!(
            !pending(std::pin::pin!(approvals.launch_wait_ended(&key, None))).await,
            "the second delete still needs the fence"
        );
        drop(second);
        assert!(
            pending(std::pin::pin!(approvals.launch_wait_ended(&key, None))).await,
            "no delete that ends launch waits is left"
        );
        assert!(approvals.session_is_being_deleted(&key));
    }

    /// Standing command, own-session and native link grants can bypass a
    /// card. They still need the requesting session to have no pending delete.
    #[farhelm_testtrace::test]
    async fn a_delete_in_flight_refuses_requests_with_standing_permissions() {
        let harness = rest_harness::idle_helm_with_link_opener(Arc::new(|_| Ok(()))).await;
        let origin = local_origin(&harness).await;
        harness
            .store
            .set_own_sessions_without_asking(origin.host, true)
            .await
            .unwrap();
        harness
            .store
            .set_browser_permission(origin.host, crate::store::BrowserPermission::Public, true)
            .await
            .unwrap();
        let approvals = &harness.state.approvals;
        let _mark = approvals.deny_session(
            &SessionKey::new(origin.host, "doomed"),
            None,
            LaunchWaits::Keep,
        );
        let open = ApprovalAction::OpenUrl {
            url: "https://example.test/".into(),
            local_network: false,
            preapproved: false,
            tunnel_available: false,
        };
        for (commands, own_action, action) in [
            (true, false, stop_action()),
            (false, true, stop_action()),
            (false, false, open),
        ] {
            harness
                .store
                .set_commands_without_asking(origin.host, commands)
                .await
                .unwrap();
            let other =
                ask_with_answer(&harness.state, origin, "other", own_action, action.clone()).await;
            assert!(
                matches!(other, Ok(Allowed::Raw)),
                "premise: this request has a standing grant"
            );
            let result =
                ask_with_answer(&harness.state, origin, "doomed", own_action, action).await;
            let refused = refusal_of(result.map(|_| ()));
            assert_eq!(refused.kind, ErrorKind::Unauthorized);
            assert_eq!(refused.message, DELETING_REFUSAL);
        }
        assert!(approvals.list().is_empty());
    }

    /// Deletion counters and pending-card ownership distinguish entries even
    /// when two authenticated supervisors claim the same asking suffix.
    #[farhelm_testtrace::test]
    async fn deleting_one_entry_does_not_deny_another_entries_equal_suffix() {
        let (builder, remote) = rest_harness::FleetBuilder::new()
            .await
            .local(rest_harness::HostScript {
                identity: Some("identity-local".into()),
                sessions: vec![rest_harness::session("local", 1)],
                ..rest_harness::HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                rest_harness::HostScript {
                    identity: Some("identity-remote".into()),
                    sessions: vec![rest_harness::session("remote", 2)],
                    ..rest_harness::HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        let local = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(local).await;
        harness.await_refreshed(remote).await;
        let _gui = harness.manager.ui_seat().hold();
        let local_origin = live_origin(&harness, local);
        let remote_origin = live_origin(&harness, remote);
        let (local_wait, _) = waiting(&harness, local_origin, "shared").await;
        let (remote_wait, remote_card) = waiting(&harness, remote_origin, "shared").await;
        assert_eq!(
            harness.state.approvals.list().len(),
            2,
            "premise: both entries have a waiting card"
        );
        let _deleting = harness.state.approvals.deny_session(
            &SessionKey::new(local, "shared"),
            None,
            LaunchWaits::Keep,
        );
        assert_eq!(
            refusal_of(ended(local_wait).await).message,
            DELETING_REFUSAL
        );
        let pending = harness.state.approvals.list();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, remote_card);
        assert_eq!(pending[0].session.id, full_id(&harness, remote, "shared"));
        assert!(
            !remote_wait.is_finished(),
            "the other entry's request still awaits its own answer"
        );
        assert_eq!(
            answer(&harness, &remote_card, "deny").await.0,
            axum::http::StatusCode::NO_CONTENT
        );
        assert!(
            refusal_of(ended(remote_wait).await)
                .message
                .contains("declined")
        );
    }

    /// Spec: a card's id is a fresh random value, so it cannot name a request
    /// of another helm process.
    ///
    /// Why: the old browser client could keep a card across a helm restart and answer it
    /// before its next listing arrives. Ids counted from 1 in every process
    /// would let that answer approve whatever unrelated request the new
    /// process numbered the same.
    #[farhelm_testtrace::test]
    async fn card_ids_are_not_a_process_local_count() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (task, id) = waiting(&harness, origin, "asker").await;
        assert!(uuid::Uuid::parse_str(&id).is_ok(), "{id}");
        let (status, _) = answer(&harness, "1", "allow").await;
        assert_eq!(status, axum::http::StatusCode::GONE);
        assert_eq!(harness.state.approvals.list().len(), 1, "still waiting");
        task.abort();
    }

    /// Spec: when the task waiting on a card is dropped (the helm shutting
    /// down drops every answer task), the card disappears from the listing
    /// and the removal is announced.
    ///
    /// Why: nothing would ever answer or expire such a card, so the user
    /// would be left approving a request that can no longer happen.
    #[farhelm_testtrace::test]
    async fn a_dropped_wait_removes_its_card() {
        let harness = rest_harness::idle_helm().await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (task, _) = waiting(&harness, origin, "asker").await;
        let before = harness.state.manager.events().revision();
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        assert!(harness.state.approvals.list().is_empty());
        assert!(harness.state.manager.events().revision() > before);
    }

    /// Spec: `DELETE /api/sessions/{id}` denies the session's waiting
    /// requests before the delete reaches the supervisor.
    ///
    /// Why: the supervisor parks a delete behind the asking session's
    /// in-flight request; if the helm forwarded the delete first, the user
    /// deleting a session would wait on a card for that same session.
    #[farhelm_testtrace::test]
    async fn deleting_a_session_over_rest_denies_its_cards_first() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let (delete_seen, delete_seen_rx) = oneshot::channel::<()>();
        let (reply, reply_rx) = oneshot::channel::<()>();
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::DeleteSession { req_id, .. } = request else {
                panic!("expected DeleteSession, got {request:?}");
            };
            delete_seen.send(()).unwrap();
            reply_rx.await.unwrap();
            writer
                .write_control(&ControlMsg::SessionDeleted {
                    notice_paths: Vec::new(),
                    req_id,
                    archived: false,
                    notice: None,
                })
                .await
                .unwrap();
        });
        let harness = rest_harness::spliced_helm(client_side).await;
        let _gui = harness.state.manager.ui_seat().hold();
        let origin = local_origin(&harness).await;
        let (task, _) = waiting(&harness, origin, "sess-1").await;
        let target_uri = format!("/api/sessions/{}", full_id(&harness, origin.host, "sess-1"));
        let router = harness.router();
        let delete = tokio::spawn(async move {
            router
                .oneshot(
                    axum::http::Request::builder()
                        .method("DELETE")
                        .uri(target_uri)
                        .header("host", "127.0.0.1:7433")
                        .body(axum::body::Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap()
                .status()
        });
        tokio::time::timeout(STEP, delete_seen_rx)
            .await
            .expect("the delete reached the supervisor")
            .unwrap();
        let refused = refusal_of(ended(task).await);
        assert_eq!(refused.message, DELETING_REFUSAL);
        reply.send(()).unwrap();
        assert_eq!(delete.await.unwrap(), axum::http::StatusCode::OK);
        peer.await.unwrap();
    }
}
