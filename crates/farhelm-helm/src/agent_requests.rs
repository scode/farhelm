//! The helm's answers to questions asked — and actions requested — by an
//! agent from inside a session: the top of the relay whose supervisor half
//! lives in `farhelm-supervisor`'s `service::agent_relay`.
//!
//! # Why the question arrives here at all
//!
//! An agent's mental model is that it is talking to the HELM: the process
//! that knows the whole fleet and the one the user is looking at. It
//! cannot talk to it directly — the host it runs on has no route, address,
//! or credential back to the machine running the helm, and every
//! connection in this system is dialled by the helm outward. So the
//! request comes the only way it can: the agent hands it to its own
//! supervisor over the per-session credential, and the supervisor sends it
//! back UP the control connection the helm opened, as
//! [`ControlMsg::AgentRequest`]. This module is what answers it.
//!
//! # Same answers as the UI, on purpose
//!
//! Listings, lifecycle changes, creates and template writes use the exact
//! code path their REST counterparts use — `hosts::host_views` for hosts,
//! `aggregate::session_list` for
//! sessions, `sessions::do_rename_session`/`do_stop_session`/
//! `do_restart_session`/`do_delete_session` for the lifecycle verbs,
//! `sessions::do_create_session` for `create` and `clone`,
//! `templates::store_template`/`remove_template` for the template writes, and
//! `hosts::edit_identity_checked`/`remove_host_checked` (the GUI routes'
//! own writes, with the card's expectations checked under their locks) for
//! the host edit and remove.
//! Host add approves the edited destination, then the answering GUI runs its
//! own ordinary discovery/setup flow. Its receipt binds that continuation to
//! this handler's final successful origin check, not to installation success.
//! Prompt delivery has no REST counterpart: [`agent_prompt`] routes the
//! approved message to the owning supervisor's confirmed input operation.
//! That path is dormant in this build: while [`AGENT_PROMPTS_ENABLED`] is
//! off, `handle` refuses prompt requests before verb validation or target work.
//! Not for economy:
//! the point of routing an agent's questions (and its actions) through the
//! helm at all is that the agent and the user see, and act on, one fleet.
//! Two listings assembled two ways would drift, and the drift would show
//! up as an agent confidently naming a host that is not in the panel the
//! user is reading; two rename implementations would drift on exactly the
//! validation rule that matters (R-EGXWB's control-character refusal); two
//! create implementations would drift on the cache seed that makes a new
//! session appear in the UI without a refresh. Recording the launch as the
//! user's explicit choice is deliberately not shared: only a user-originated
//! REST create decides what the user's next create dialog suggests.
//!
//! # The creating verbs are what could not have been built anywhere else
//!
//! `create` and `clone` name their target host by DISPLAY NAME — the value
//! `hosts` reports — and that is the capability the whole relay exists for.
//! A supervisor-local implementation has no fleet, no host names, and no
//! route to another machine, so "clone this session onto that host" is
//! precisely the thing it could not do. Everything the verbs need lives on
//! this side: the host list and the create path.
//!
//! # Lifecycle verbs act on ANY session, not only the asker's own
//!
//! `Rename`, `Stop`, `Restart`, and `Delete` each carry `session_id: Option<String>` so
//! an old wire shape can still be decoded and refused. The relay and this
//! authoritative boundary both require `Some(id)`, including for a deliberate
//! self-action (Delete refuses self). The id may name any session the helm knows, on any host.
//! Public targets carry the helm-assigned host-entry UUID and the supervisor's
//! opaque ID. Exact own-bare equality is the only exception, resolved on the
//! authenticated origin. Operations retain that pair across approval waits;
//! supervisors receive only its bare suffix.
//! [`resolve_target`] logs both asking and target identities so an operator
//! can distinguish a self-action from one reaching across the fleet.
//!
//! `Clone` names its source explicitly. The helm resolves the live owner,
//! reads the source from that pinned connection, then rechecks the owner
//! before dispatching to the destination. The asking identity remains
//! separate for fences, audit, and replay refusal.
//!
//! # What `current` means, and why only this side can compute it
//!
//! Neither endpoint of the relay can work out on its own which host the
//! asking session is on. The agent does not know (its host has no name it
//! has ever been told), and the supervisor knows only itself, not its
//! registry id here. The helm knows because of WHERE the upcall arrived:
//! it came up one host actor's connection, and that host is by
//! construction the asking session's host. That id is threaded through
//! [`AgentRequestHandler::handle`] as part of [`AgentOrigin`] for exactly
//! this.
//!
//! # Acting verbs wait for the user first
//!
//! Every verb that changes something (rename, stop, restart, delete, prompt, create, clone,
//! `farhelm spawn` through create, the template writes, and the host add, edit and
//! remove) is carried out only once the user has
//! approved it on a card in the GUI, or the requesting host's "run farhelm
//! commands from this host without asking" setting is on (R-M77NW).
//! The setting never covers a host add, edit or remove,
//! nor an agent-supplied wrapper: those always wait for the user's own Allow
//! (`ApprovalAction::requires_direct_allow`). [`approved`] is that gate: it asks
//! (`approvals::ask`) after the verb has resolved exactly what it would do,
//! so the card shows that, and before any of it happens; it then rechecks
//! that the request's connection is still the one serving its host, so an
//! approval cannot carry over to whatever replaced it during the wait. New
//! sessions also pass the agent YOLO rule ([`approve_launch`],
//! `yolo_guard::check_agent_wrapper`) before the card and again after it. A
//! lifecycle verb routes its target before asking, so a session no host
//! knows is refused without a card. Listings never ask.
//!
//! # Agents inside disposable environments reach only their own
//!
//! A sandbox or container session runs on a session-owned host row, and an
//! agent there is confined to that row ([`AgentScope`],
//! R-53E06): its listings show only its environment, its creates land
//! there, its lifecycle verbs reach only sessions there, and clone, the
//! template verbs and the host verbs are refused before any card. What makes
//! this safe to decide here is the same thing that makes `current`
//! computable: the connection a request arrived on says which row asked, and
//! a confined supervisor cannot claim to be another row. Inside its scope a
//! confined agent gets the ordinary rules, cards included, under its
//! environment host's own settings. Deleting another session in its
//! environment is session-only, because the asker is still there.
//!
//! # What this side does NOT verify, and why that is deliberate
//!
//! The `session_id` on an upcall, and the claim that the connection it
//! arrived on is that session's host, are both taken on trust. The helm
//! never sees the per-session credential — only the supervisor can check
//! it, and it does, before forwarding — so there is nothing here to
//! re-verify against.
//!
//! That is sound only because of how far the claim reaches. The helm's
//! trust in a supervisor is scoped by EFFECT (R-KT45S): it is believed about things that affect
//! only its own host, and "which of my sessions is asking" is one of them —
//! a supervisor lying about it can misattribute only its own sessions, over
//! which it already has full authority. It is NOT believed, by virtue of
//! the connection, about anything that reaches past its own host: another
//! host's sessions, another supervisor, the helm's machine, or helm-owned
//! state. Each verb below answers only what the spec grants any agent, and
//! the connection adds nothing to that grant. The template writes do change
//! helm-owned state, but on the user's authority, not the connection's: each
//! one is the write the user approved on its card (or that the user's
//! "without asking" setting for the requesting host lets through), and it
//! lands only on the template that card showed.
//!
//! The host verbs change a host's registry entry, and do so ONLY on the
//! user's approval of that one request, never on the connection's authority:
//! their cards always need the user's own Allow, which neither the
//! requesting host's "without asking" setting nor an Always allow can stand
//! in for, so no supervisor, however trusted its host, changes a host
//! through this relay by itself. Even approved, an edit reaches only a host's
//! alias, icon and color, never its permissions or destination, and a remove
//! never reaches the asking session's own host or this machine.

use std::sync::{Arc, Weak};

use anyhow::Context as _;
use async_trait::async_trait;
use farhelm_proto::approvals::{
    ApprovalAction, ApprovalLaunchKind, ApprovalSession, HostFieldChange, LaunchVerb,
    QuickLaunchCard, TemplateKeyCard, TemplateShortcutCard,
};
use farhelm_proto::host_appearance::{HostColor, HostIcon};
use farhelm_proto::{
    AgentHost, AgentOutcome, AgentReply, AgentSession, AgentVerb, ErrorKind, HostAliasEdit,
    SessionStatus, TemplateFieldClear, TemplateKeyEdit, TemplateShortcutEdit,
};
use tracing::info;

use crate::AppState;
use crate::store::TemplateBindings;
use crate::store::{HostId, SessionKey};
use crate::workspace_trust::{
    TrustDestination, TrustResolvedLaunch, normalize_launch_workspace_trust,
    try_without_workspace_trust,
};
use farhelm_proto::SessionRef;

/// Which connection an upcall arrived on — the whole of what the helm
/// knows about who is asking, beyond the session id the supervisor
/// forwarded.
///
/// The pair is carried together because neither half answers the question
/// alone. `host` says which registry row this is about, which is what
/// makes `current` computable. `connection` says WHICH connection to that
/// row, which is what keeps the answer honest across a retarget: a
/// registry row's id survives having its machine swapped out from under
/// it, so a request forwarded by a connection that has since been replaced
/// would otherwise be attributed to the row's new occupant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentOrigin {
    /// The registry id of the host whose connection carried this request.
    pub host: HostId,
    /// That connection's identity — [`crate::SupervisorClient::connection_id`].
    pub connection: u64,
}

/// The helm-side answer to one agent request.
///
/// A trait rather than a concrete call so that `client` — which owns the
/// connection and the demultiplexer — has no dependency on the listing
/// modules, and so that a test can drive the whole relay end to end with a
/// handler it controls. The single production implementation is
/// [`HelmAgentRequests`].
///
/// Implementations must not panic and must answer every call: the
/// supervisor is holding an agent's `farhelm` process open until one
/// arrives or its budget expires, so a handler that returns nothing costs
/// a user a timeout rather than an error.
///
/// That remains the CONTRACT, not merely a wish, even though the caller
/// now survives a breach of it: `client::SupervisorClient`'s answer task is
/// supervised and answers on a dead handler's behalf (see
/// `client::panic_fallback`). The backstop exists because the cost of a
/// silent handler is not one lost reply — a mutation's delete fence stays
/// claimed against the asking session until the connection dies — and it
/// can only ever produce the outcome-unknown ending, which is strictly
/// worse for the user than the real answer this trait promises.
#[async_trait]
pub trait AgentRequestHandler: Send + Sync {
    /// Answer one verb on behalf of `session_id`.
    ///
    /// `origin` names the connection this request arrived on — the asking
    /// session's own host, which is the only way `current` can be answered
    /// (see the module docs). `session_id` has already been proven by the
    /// supervisor to be the session that authenticated; nothing here
    /// re-checks it, and nothing here may treat it as authority for
    /// anything beyond marking its own row.
    ///
    /// On mutating verbs, `session_id` remains the authenticated CALLER.
    /// Lifecycle targets and clone sources come from their explicit verb
    /// fields. Keeping those identities separate is required for mutation
    /// fences, audit, and refusing a clone replay that returns either the
    /// source row or the caller row as the alleged new child.
    async fn handle(&self, origin: AgentOrigin, session_id: &str, verb: AgentVerb) -> AgentOutcome;

    /// Whether `origin`'s connection is STILL the one its host is served
    /// by, asked again once an answer is ready.
    ///
    /// Separate from [`Self::handle`], and synchronous, because of when it
    /// is called: the client asks it one step before it queues a successful
    /// answer to a READ-ONLY verb (see `SupervisorClient::spawn_agent_answer`),
    /// to close the window between the entry check and the reply. The
    /// listing in between awaits on the database and the manager, and a
    /// host retargeted, adopted or reconnected in that window has a
    /// registry row whose machine has changed — so the answer's `current`
    /// marker would name a host that is no longer the asking session's.
    ///
    /// A COMPLETED MUTATION SKIPS THIS CHECK. Every verb
    /// [`AgentVerb::is_mutating`] answers `true` for — the lifecycle four
    /// and the two creating verbs — is re-checked on the way IN by `handle`
    /// and not on the way out, because by then the change has already
    /// happened at its target and there is nothing to withdraw: converting
    /// it into the `Unavailable` refusal this check produces would tell the
    /// caller "nothing happened, retry freely" about an act that just took
    /// effect, and for a `Create`/`Clone` the act was starting a session
    /// whose id the caller would then never learn. See
    /// `SupervisorClient::spawn_agent_answer`'s own docs for the full
    /// argument, including why the one thing the exit check could still
    /// have caught for those verbs is handled by pinning the reply's host
    /// name instead ([`agent_session_reply`]).
    ///
    /// Defaults to `true` for the test doubles that have no fleet behind
    /// them: a handler that cannot tell a stale connection from a live one
    /// has nothing useful to say here, and refusing by default would make
    /// every such handler answer nothing at all.
    fn origin_is_live(&self, origin: AgentOrigin) -> bool {
        let _ = origin;
        true
    }
}

/// Where a connection finds the handler to use.
///
/// Filled ONCE at startup and read at request time, which is what closes a
/// window that a plain injected value would leave open: the connection
/// manager starts dialling hosts before `AppState` exists, so a handler
/// captured when a connection was opened would be permanently absent on
/// every connection that raced startup. A shared cell read per request has
/// no such window — the worst case is a request in the first moments of
/// process life being answered "not ready", instead of a host that can
/// never answer for the rest of the run.
pub type AgentRequestSlot = Arc<std::sync::OnceLock<Arc<dyn AgentRequestHandler>>>;

/// The production handler: the helm's own listings, projected down to what
/// an agent can name and act on.
///
/// Holds a `Weak`, deliberately. `AppState` owns the connection manager,
/// the manager hands every connection a clone of the slot this handler
/// sits in, so a strong handle here would close a cycle
/// (state → manager → slot → handler → state) that nothing would ever
/// break. A failed upgrade means the helm is shutting down, which is a
/// refusal rather than a panic: the connection may outlive the state by
/// moments, and an agent deserves a sentence rather than a dead socket.
pub(crate) struct HelmAgentRequests {
    state: Weak<AppState>,
    /// Whether [`AgentVerb::Prompt`] is carried out or refused up front.
    /// Production always takes [`AGENT_PROMPTS_ENABLED`]; only the unit
    /// tests that keep the dormant delivery path covered turn it on.
    prompts_enabled: bool,
}

impl HelmAgentRequests {
    /// Build the production handler for `state`, already erased to the
    /// trait object the slot holds.
    ///
    /// Returns the erased form rather than `Self` because there is exactly
    /// one caller and it needs the trait object; handing back the concrete
    /// type would only make every call site write the same `Arc::new` and
    /// coercion.
    pub(crate) fn for_state(state: &Arc<AppState>) -> Arc<dyn AgentRequestHandler> {
        Arc::new(HelmAgentRequests {
            state: Arc::downgrade(state),
            prompts_enabled: AGENT_PROMPTS_ENABLED,
        })
    }

    /// [`Self::for_state`] with agent prompts carried out even while
    /// [`AGENT_PROMPTS_ENABLED`] is off.
    ///
    /// Test-only, so the approval binding, connection rechecks and delivery
    /// that a re-enable would ship keep their unit coverage while no
    /// production handler can reach them. Nothing outside tests may build a
    /// handler this way: the switch is the constant, not this constructor.
    #[cfg(test)]
    fn with_prompts_enabled(state: &Arc<AppState>) -> Arc<dyn AgentRequestHandler> {
        Arc::new(HelmAgentRequests {
            state: Arc::downgrade(state),
            prompts_enabled: true,
        })
    }
}

/// Whether the helm carries out `farhelm agent prompt` (a message pasted
/// into another session's running Claude or Codex agent). Off: every such
/// request is refused with [`AGENT_PROMPTS_OFF_REFUSAL`] before any card,
/// routing or supervisor contact. Flipping this is the whole re-enable on
/// the helm side; see TODO.md, "Re-assess letting agents prompt running
/// sessions", for what has to be fixed or accepted first.
///
/// The remaining gap is the owning supervisor's "waiting on a question"
/// refusal: its latest status sample can be about two seconds old. A
/// permission or trust question that appears inside that window (or right
/// after a launch, before the first sample) can receive the pasted message
/// and its submit key as the answer. The card's permission shield is an
/// informational snapshot, so approval may reach a replacement run. Blank
/// messages are refused separately before any card or typed input.
///
/// The verb itself stays: the CLI still parses valid requests (hidden from
/// agents) so a caller gets this refusal, and the wire protocol
/// is unchanged.
const AGENT_PROMPTS_ENABLED: bool = false;

/// What an agent prompt gets while [`AGENT_PROMPTS_ENABLED`] is off.
/// Worded as final rather than "retry": no retry or approval changes it in
/// this build.
const AGENT_PROMPTS_OFF_REFUSAL: &str = "sending prompts to other sessions is turned off in this version of Farhelm, so nothing \
     was sent";

/// The remedy both agent clone paths append when the source's launch cannot
/// be copied as it is (a legacy session, or one that chose a retired agent).
///
/// It names Clone alone on purpose. Replace with also opens a launcher on the
/// source's settings, but it deletes the source once the replacement starts
/// (R-FZD2N), so offering it to an agent that asked for a copy would steer
/// the user toward a destructive action (R-33S1Z).
const CLONE_REMEDY: &str = "the user can start a copy with Clone, which chooses a launch";

/// The one refusal an agent in a sandbox or container session gets for
/// anything outside its own environment (R-S521F).
/// One fixed sentence for every verb, so an agent learns the rule rather than
/// a per-verb detail it could probe around.
const ENVIRONMENT_SCOPE_REFUSAL: &str =
    "Agents in sandbox and container sessions can only act within their own sandbox or container.";

/// How far an agent request may reach, decided once per request from the
/// host row its connection serves.
///
/// An origin whose row is session-owned (the hidden host of a sandbox or
/// container session, for any provider) is confined to that row: it may list,
/// create on and act on its own environment and nothing else, and it may not
/// touch templates or hosts at all. Every other origin keeps the fleet-wide
/// reach the rest of this module describes.
///
/// The decision rests on the connection the request arrived on, never on
/// anything the request or its supervisor says, so a confined supervisor
/// cannot widen its own scope. Nothing here names a provider: a third kind of
/// disposable environment is confined because its rows are session-owned,
/// not because a branch remembered it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AgentScope {
    /// An ordinary host's agent: the whole fleet, minus session-owned rows
    /// as destinations.
    Fleet,
    /// An agent inside the environment served by this session-owned row.
    Environment(HostId),
}

impl AgentScope {
    /// Whether a host listing shows `view` to this scope's agents. Ordinary
    /// agents never see session-owned rows (they are nobody's destination);
    /// a confined agent sees exactly its own row.
    fn lists_host(self, view: &crate::hosts::HostView) -> bool {
        match self {
            Self::Fleet => !view.is_session_owned,
            Self::Environment(own) => view.id == own,
        }
    }

    /// Refuse a lifecycle target outside a confined origin's environment.
    /// Ordinary origins reach any target here; their own restrictions on
    /// session-owned targets live in the verbs that have them.
    fn admit_target(self, target: &SessionKey) -> anyhow::Result<()> {
        match self {
            Self::Fleet => Ok(()),
            Self::Environment(own) if target.host == own => Ok(()),
            Self::Environment(_) => Err(environment_scope_refusal()),
        }
    }

    /// Refuse outright a verb a confined origin has no form of, which is what
    /// [`ParsedAgentVerb::reaches_past_an_environment`] says. A no-op for ordinary origins.
    fn admit_fleet_verb(self) -> anyhow::Result<()> {
        match self {
            Self::Fleet => Ok(()),
            Self::Environment(_) => Err(environment_scope_refusal()),
        }
    }
}

/// [`ENVIRONMENT_SCOPE_REFUSAL`] as the error every confined refusal returns.
/// `Unauthorized`, like the other policy refusals an agent cannot retry its
/// way past.
fn environment_scope_refusal() -> anyhow::Error {
    anyhow::Error::new(crate::SupervisorError::helm(
        ErrorKind::Unauthorized,
        ENVIRONMENT_SCOPE_REFUSAL.to_string(),
    ))
}

/// The most ENCODED session bytes one `sessions` reply will ever carry.
///
/// The listing itself is bounded by rows (`farhelm_proto::LIST_SESSIONS_CAP`,
/// applied by every supervisor and by the helm's merge), but rows say
/// nothing about size: session creation admits tens of kilobytes of
/// caller-supplied title, cwd and invocation text, so a fleet of legally
/// fat records could produce a reply no frame could carry. That answer
/// would be discarded at the writer's size backstop and the agent would
/// get `Internal` instead of the partial listing with `truncated: true`
/// that the verb promises, after the helm had already paid to build and
/// encode it (up to `client::AGENT_ANSWER_SLOTS` times over per host).
///
/// Six MiB of ROWS against `MAX_FRAME_LEN`'s eight leaves the reply's
/// envelope — the `AgentResponse` wrapper, the `req_id`, the JSON
/// punctuation between rows — about two MiB of headroom, which is orders
/// of magnitude more than that envelope can be. Deliberately generous
/// rather than tight: this cut is meant to be unreachable by any real
/// fleet, and the size backstop in `client::agent_response_frame` is what
/// catches an arithmetic mistake here, so slack costs nothing while a
/// miscalculated ceiling would cost the whole answer.
///
/// Reaching it means the same thing the listing cap means, and says so the
/// same way: `truncated: true`.
const AGENT_REPLY_BYTE_BUDGET: usize = 6 * 1024 * 1024;

#[async_trait]
impl AgentRequestHandler for HelmAgentRequests {
    async fn handle(&self, origin: AgentOrigin, session_id: &str, verb: AgentVerb) -> AgentOutcome {
        // Preserve the global Prompt switch's existing precedence, including
        // for a disconnected origin: this verb is unavailable in every session.
        if matches!(verb, AgentVerb::Prompt { .. }) && !self.prompts_enabled {
            return AgentOutcome::Err {
                kind: ErrorKind::Unauthorized,
                message: AGENT_PROMPTS_OFF_REFUSAL.to_string(),
            };
        }
        let Some(state) = self.state.upgrade() else {
            return AgentOutcome::Err {
                kind: ErrorKind::Unavailable,
                message: "the helm is shutting down; retry once it is back".to_string(),
            };
        };
        // Refused BEFORE any listing work, because the whole answer depends
        // on the origin: `current` is computed from the host id, and a host
        // id from a superseded connection names a registry row whose
        // machine may since have been replaced. Answering anyway would mark
        // an unrelated machine as the asking session's own.
        if !origin_is_live(&state, origin) {
            return AgentOutcome::Err {
                kind: ErrorKind::Unavailable,
                message: "the host connection was replaced; retry".to_string(),
            };
        }
        // Keep the wire type's exhaustive classification as the authority for
        // lost-reply handling, even though dispatch takes only parsed fields.
        let mutating = verb.is_mutating();
        let verb = match ParsedAgentVerb::parse(verb) {
            Ok(verb) => verb,
            Err(message) => {
                return AgentOutcome::Err {
                    kind: ErrorKind::InvalidRequest,
                    message,
                };
            }
        };
        // Capture the caller's entry from the same published connection used by
        // the liveness check. Discovery must never recover an entry from a bare ID.
        let Some(caller_status) = state.manager.status(origin.host).filter(|status| {
            status
                .client
                .as_ref()
                .is_some_and(|client| client.connection_id() == origin.connection)
        }) else {
            return AgentOutcome::Err {
                kind: ErrorKind::Unavailable,
                message: "the host connection was replaced; retry".to_string(),
            };
        };
        // The scope comes from the same captured status as the caller's
        // entry, so the row the request is attributed to and the row that
        // decides its reach cannot be two different observations.
        let scope = if caller_status.is_session_owned {
            AgentScope::Environment(origin.host)
        } else {
            AgentScope::Fleet
        };
        let caller_entry_uuid = caller_status.entry_uuid;
        // Verbs a confined origin has no form of are refused before any of
        // their own work, so a refusal never depends on the target existing.
        if verb.reaches_past_an_environment()
            && let Err(refusal) = scope.admit_fleet_verb()
        {
            return outcome_of(Err(refusal), mutating);
        }
        let reply = match verb {
            ParsedAgentVerb::Hosts => {
                crate::hosts::host_views(&state)
                    .await
                    .map(|views| AgentReply::Hosts {
                        hosts: views
                            .iter()
                            .filter(|view| scope.lists_host(view))
                            .map(|view| agent_host(view, origin.host))
                            .collect(),
                        complete: true,
                        caller_host_id: caller_entry_uuid.clone(),
                    })
            }
            ParsedAgentVerb::Sessions => {
                session_listing(&state, scope, origin.host, session_id, &caller_entry_uuid).await
            }
            ParsedAgentVerb::OpenUrl { url } => {
                crate::browser::open_url(&state, origin, session_id, url).await
            }
            ParsedAgentVerb::Notify { reason } => {
                notify_blocked(&state, origin, session_id, reason).await
            }
            ParsedAgentVerb::Rename {
                session_id: target,
                expected_title,
                title,
            } => {
                let target = match resolve_scoped_target(
                    scope,
                    &state,
                    origin,
                    target.into_string(),
                    session_id,
                    "rename",
                )
                .await
                {
                    Ok(target) => target,
                    Err(error) => return outcome_of(Err(error), mutating),
                };
                let (target_claim, _) =
                    match crate::sessions::route_active_session(&state, &target).await {
                        Ok(route) => route,
                        Err(unroutable) => return outcome_of(Err(unroutable), mutating),
                    };
                let action = ApprovalAction::Rename {
                    target: crate::approvals::describe_session(
                        &state,
                        &target,
                        &target_claim.entry_uuid,
                    )
                    .await,
                    title: title.clone(),
                };
                match approved(
                    &state,
                    origin,
                    session_id,
                    target.host == origin.host,
                    action,
                )
                .await
                {
                    Ok(()) => crate::sessions::do_rename_session(
                        &state,
                        &target,
                        &title,
                        Some(&expected_title),
                    )
                    .await
                    .map(|(claim, info)| {
                        agent_session_reply(&state, &claim, info, origin.host, session_id)
                    }),
                    Err(refused) => Err(refused),
                }
            }
            ParsedAgentVerb::Stop { session_id: target } => {
                let target = match resolve_scoped_target(
                    scope,
                    &state,
                    origin,
                    target.into_string(),
                    session_id,
                    "stop",
                )
                .await
                {
                    Ok(target) => target,
                    Err(error) => return outcome_of(Err(error), mutating),
                };
                let (target_claim, client) =
                    match crate::sessions::route_active_session(&state, &target).await {
                        Ok(route) => route,
                        Err(unroutable) => return outcome_of(Err(unroutable), mutating),
                    };
                let action = ApprovalAction::Stop {
                    target: describe_stop_target(
                        &state,
                        &target,
                        &target_claim.entry_uuid,
                        &client,
                    )
                    .await,
                };
                match approved(
                    &state,
                    origin,
                    session_id,
                    target.host == origin.host,
                    action,
                )
                .await
                {
                    Ok(()) => crate::sessions::do_stop_session(
                        &state,
                        &target,
                        // This card authorizes the program and all tabs.
                        // It never describes a particular failed run.
                        farhelm_proto::SessionStopRequest {
                            refuse_if_tabs_open: false,
                            refuse_if_agent_running: false,
                            failed_run: None,
                        },
                        Some(client.connection_id()),
                    )
                    .await
                    .and_then(|outcome| {
                        // The agent reply has no notice field. Preserve
                        // the truthful partial outcome in its existing
                        // error message rather than claiming every tab
                        // closed when Stop could not confirm that.
                        if let Some(notice) = outcome.notice {
                            anyhow::bail!(notice);
                        }
                        Ok(AgentReply::Stopped {})
                    }),
                    Err(refused) => Err(refused),
                }
            }
            ParsedAgentVerb::Delete {
                session_id: target,
                stop_if_running,
            } => {
                let target = match resolve_scoped_target(
                    scope,
                    &state,
                    origin,
                    target.into_string(),
                    session_id,
                    "delete",
                )
                .await
                {
                    Ok(target) => target,
                    Err(error) => return outcome_of(Err(error), mutating),
                };
                // Only the user deletes a session in somebody else's
                // environment. A confined origin's own targets were already
                // held to its environment, where deletion is session-only.
                if scope == AgentScope::Fleet
                    && let Err(error) = refuse_sandbox_target(&state, target.host).await
                {
                    return outcome_of(Err(error), mutating);
                }
                if target == SessionKey::new(origin.host, session_id) {
                    return outcome_of(Err(anyhow::Error::new(crate::SupervisorError::helm(
                        ErrorKind::InvalidRequest,
                        "a session cannot delete itself; use stop to end its agent while keeping the session".to_string(),
                    ))), mutating);
                }
                agent_delete(&state, origin, scope, session_id, &target, stop_if_running).await
            }
            ParsedAgentVerb::Prompt {
                session_id: target,
                prompt,
            } => {
                let target = match resolve_scoped_target(
                    scope,
                    &state,
                    origin,
                    target.into_string(),
                    session_id,
                    "prompt",
                )
                .await
                {
                    Ok(target) => target,
                    Err(error) => return outcome_of(Err(error), mutating),
                };
                if target == SessionKey::new(origin.host, session_id) {
                    return outcome_of(
                        Err(anyhow::Error::new(crate::SupervisorError::helm(
                            ErrorKind::InvalidRequest,
                            "a session cannot send a prompt to itself".to_string(),
                        ))),
                        mutating,
                    );
                }
                agent_prompt(&state, origin, session_id, &target, prompt.as_str()).await
            }
            ParsedAgentVerb::Restart {
                session_id: target,
                stop_if_running,
            } => {
                let target = match resolve_scoped_target(
                    scope,
                    &state,
                    origin,
                    target.into_string(),
                    session_id,
                    "restart",
                )
                .await
                {
                    Ok(target) => target,
                    Err(error) => return outcome_of(Err(error), mutating),
                };
                let (target_claim, _) =
                    match crate::sessions::route_active_session(&state, &target).await {
                        Ok(route) => route,
                        Err(unroutable) => return outcome_of(Err(unroutable), mutating),
                    };
                // A plain restart resumes the session's own stored launch, so
                // the YOLO rule does not apply (R-8TVE4); the card shows that
                // launch, resume command included, as the cache knows it.
                // Without the launch there is nothing to show on the card and
                // nothing to hold the restart to, so the user would approve a
                // restart of whatever the session holds by then: refused, to
                // be retried once the helm has the session's details again.
                let Some(shown) = cached_launch(&state, &target).await else {
                    return outcome_of(
                        Err(anyhow::Error::new(crate::SupervisorError::helm(
                            ErrorKind::Unavailable,
                            "Farhelm cannot read this session's launch right now, so \
                                      it cannot show you what a restart would run; nothing was \
                                      done, retry shortly"
                                .to_string(),
                        ))),
                        mutating,
                    );
                };
                if let Err(error) = crate::sessions::require_restartable_launch(
                    &shown,
                    "start a new session with another agent or command",
                ) {
                    return outcome_of(Err(error), mutating);
                }
                let action = ApprovalAction::Restart {
                    target: crate::approvals::describe_session(
                        &state,
                        &target,
                        &target_claim.entry_uuid,
                    )
                    .await,
                    stop_if_running,
                    launch: Some(shown.clone()),
                };
                // The card showed `shown`; a Restart with in the GUI during the
                // wait would make the approved restart resume a different
                // launch. A change the cache already saw is refused here with
                // the clearer message; the supervisor then holds the restart
                // to `shown` under its lifecycle claim, which catches one
                // landing after this check (`expected_launch`).
                let approval = match approved(
                    &state,
                    origin,
                    session_id,
                    target.host == origin.host,
                    action,
                )
                .await
                {
                    Ok(()) if cached_launch(&state, &target).await.as_ref() != Some(&shown) => {
                        Err(anyhow::Error::new(crate::SupervisorError::helm(
                            ErrorKind::Conflict,
                            "the session's launch changed while this restart waited \
                                      for approval, so it was not restarted; retry to see the \
                                      new launch on the card"
                                .to_string(),
                        )))
                    }
                    other => other,
                };
                match approval {
                    Ok(()) => crate::sessions::do_restart_session(
                        &state,
                        &target,
                        stop_if_running,
                        None,
                        false,
                        Some(shown),
                    )
                    .await
                    .map(|(claim, info)| {
                        agent_restarted_reply(&state, &claim, info, origin.host, session_id)
                    }),
                    Err(refused) => Err(refused),
                }
            }
            ParsedAgentVerb::Agents => {
                crate::custom_agents::agent_listing(&state.store)
                    .await
                    .map(|agents| AgentReply::Agents {
                        agents,
                        caller_host_id: caller_entry_uuid,
                    })
            }
            ParsedAgentVerb::Templates => template_listing(&state, &caller_entry_uuid).await,
            ParsedAgentVerb::TemplateCreate {
                name,
                fields,
                host,
                shortcuts,
            } => {
                write_template_for_agent(
                    &state,
                    origin,
                    session_id,
                    TemplateWrite {
                        name: name.into_string(),
                        fields,
                        host: host.map(NonEmptyString::into_string),
                        shortcuts,
                        clear: Default::default(),
                        create: true,
                    },
                )
                .await
            }
            ParsedAgentVerb::TemplateEdit {
                clear,
                name,
                fields,
                host,
                shortcuts,
            } => {
                write_template_for_agent(
                    &state,
                    origin,
                    session_id,
                    TemplateWrite {
                        name: name.into_string(),
                        fields,
                        host: host.map(NonEmptyString::into_string),
                        shortcuts,
                        clear,
                        create: false,
                    },
                )
                .await
            }
            ParsedAgentVerb::TemplateDelete { name } => {
                delete_template_for_agent(&state, origin, session_id, name.into_string()).await
            }
            ParsedAgentVerb::HostAdd {
                destination,
                alias,
                tailscale,
            } => {
                host_add_for_agent(&state, origin, session_id, destination, alias, tailscale).await
            }
            ParsedAgentVerb::HostEdit {
                host,
                alias,
                icon,
                color,
            } => {
                edit_host_for_agent(
                    &state,
                    origin,
                    session_id,
                    HostEditRequest {
                        host: host.into_string(),
                        alias,
                        icon,
                        color,
                    },
                )
                .await
            }
            ParsedAgentVerb::HostRemove { host } => {
                remove_host_for_agent(&state, origin, session_id, host.into_string()).await
            }
            // `confirm_yolo` is ignored on both creating verbs: an agent has
            // no YOLO override (R-HB607), whatever a
            // modified CLI sends; `yolo_guard::check_agent_wrapper` decides instead.
            ParsedAgentVerb::Create {
                host,
                templates,
                edits,
                conversation,
                intent_key,
                spawn,
            } => {
                create_for_agent(
                    &state,
                    origin,
                    &caller_entry_uuid,
                    session_id,
                    CreateRequest {
                        edits: LaunchEditsRequest {
                            host: host.map(NonEmptyString::into_string),
                            templates,
                            edits,
                            conversation,
                            spawn,
                        },
                        intent_key,
                        scope,
                    },
                )
                .await
            }
            ParsedAgentVerb::CreateEnvironment {
                recipe,
                container_host,
                templates,
                edits,
            } => {
                create_environment_for_agent(
                    &state,
                    origin,
                    session_id,
                    templates,
                    edits,
                    ExplicitEnvironment {
                        recipe: recipe.into_string(),
                        container_host: container_host.map(NonEmptyString::into_string),
                    },
                )
                .await
            }
            ParsedAgentVerb::Clone {
                source_session_id,
                host,
                cwd,
                title,
                intent_key,
            } => {
                clone_for_agent(
                    &state,
                    origin,
                    &caller_entry_uuid,
                    session_id,
                    CloneRequest {
                        source_session_id: source_session_id.into_string(),
                        host: host.map(NonEmptyString::into_string),
                        cwd: cwd.map(NonEmptyString::into_string),
                        title,
                        intent_key,
                    },
                )
                .await
            }
        };
        outcome_of(reply, mutating)
    }

    /// The same question `handle` asks on the way in, asked again for the
    /// caller that is about to put an answer on the wire.
    ///
    /// A failed upgrade answers `false`: a helm that is shutting down has
    /// no published client for anything, so there is no connection this
    /// answer could still be current for.
    fn origin_is_live(&self, origin: AgentOrigin) -> bool {
        self.state
            .upgrade()
            .is_some_and(|state| origin_is_live(&state, origin))
    }
}

/// Turn a verb's result into the answer the agent gets.
///
/// Classified the same way the REST surface classifies the SAME failures
/// (`crate::error_kind`), rather than flattened to `Internal`: a lifecycle or
/// creating verb's refusal (an unknown session, a rejected title, a
/// non-connected host, a directory the target does not have, a request the
/// user declined) is exactly the kind of thing a caller can act on
/// differently, and an agent deserves the same distinction the desktop app gets.
/// The read-only verbs rarely produce a classifiable error at all (a listing
/// failure has nothing upstream to classify against), so this falls back to
/// `Internal` for them.
///
/// A dead target-supervisor connection is consulted FIRST, because
/// `error_kind` has no answer for it: nothing in that chain is a
/// `SupervisorError` (the peer never replied), so it falls through to
/// `Internal`, the one kind that tells a caller nothing at all about
/// retrying.
fn outcome_of(reply: anyhow::Result<AgentReply>, mutating: bool) -> AgentOutcome {
    match reply {
        Ok(reply) => AgentOutcome::Ok { reply },
        Err(error) => transport_outcome(&error, mutating).unwrap_or(AgentOutcome::Err {
            kind: crate::error_kind(&error),
            message: format!("{error:#}"),
        }),
    }
}

/// Classify a failure whose cause is the TARGET supervisor never giving a
/// usable answer, or `None` if that is not what went wrong.
///
/// The helm sits in the middle of two hops, and this is the far one: the
/// asking session's supervisor forwarded the verb up to the helm, and the
/// helm routed it down to the supervisor that owns the target session. A
/// MUTATION — `Rename`/`Stop`/`Restart`, or a `Create`/`Clone` — that
/// reached THAT supervisor and lost only its reply is the same
/// delivered-outcome-unknown ending the near hop already speaks about
/// (`service::agent_relay::connection_lost_after_queueing`) — and it used to
/// arrive at the agent as `Internal`, because [`crate::error_kind`] finds
/// nothing to classify in a chain whose peer never answered. `Internal` says
/// nothing about retrying, and a blind retry is not free either way: a
/// second stop can kill an agent somebody restarted after the first one took
/// effect, and a second create can leave a real session running on a host
/// under an id nobody was ever told.
///
/// So the phase [`crate::SupervisorTransportError`] records decides the
/// vocabulary, and only for a mutation:
///
/// - Never enqueued, either class: [`ErrorKind::Unavailable`] — nothing
///   left this process, so nothing happened and a retry is free. (This is a
///   change for listings too, and a strictly more accurate one: the old
///   `Internal` claimed a fault where there was a missing peer.)
/// - Enqueued, then no USABLE answer, MUTATION: [`ErrorKind::Timeout`],
///   whose documented contract is "delivered, outcome unknown", plus the
///   remedy that says to look before retrying. "No usable answer" covers
///   all three post-send endings — the connection dying without a reply, a
///   correlated reply of a variant the request's own wrapper does not
///   accept, and the right variant carrying a payload the ingress rules
///   refuse. They differ in how they look and not at all in what they let a
///   caller conclude: the request went out, and nothing came back that says
///   what became of it. A peer that answered a `stop` with a rename
///   confirmation may perfectly well have stopped the session first; one
///   that answered a `create` with anything but a `SessionCreated` may
///   perfectly well have started the session; and one that answered with a
///   `SessionCreated` whose id this helm had to refuse almost certainly
///   did, under an id nobody can now be told.
/// - Enqueued, then no answer, listing: `Unavailable` as well. A listing
///   has nothing to double-apply, so the retry-safe kind stays true however
///   far the request got; the mutation vocabulary is deliberately not
///   spread to a class that cannot need it.
/// - Enqueued, then an unusable reply (wrong variant or refused payload),
///   listing: not classified here at all (`None`), so
///   [`crate::error_kind`]'s `Internal` stands. A peer violating the
///   protocol is a fault rather than an unavailability, and for a class
///   with nothing at stake the honest word for it is the one that says
///   "this should not happen".
///
/// The class is the FAILED REQUEST's, not the verb's, and those are not the
/// same thing. `Clone` is mutating, but it begins by SNAPSHOTTING its source
/// with a plain listing, and a transport failure there is a failure of that
/// listing: no create has been dispatched anywhere, so retrying is free and
/// telling the agent to go inspect the fleet before it does would be a
/// fabricated hazard. A phase that is read-only inside a mutating verb marks
/// its failures with [`ReadOnlyPhase`], and this reads that marker as
/// overriding `mutating` — which is also why the marker is attached where
/// the read is issued rather than inferred here: only the caller knows which
/// of its requests had nothing at stake.
///
/// The message keeps the whole chain (`{error:#}`) rather than a sentence
/// of its own, because the context above the transport error names which
/// operation was attempted and the agent has no other way to learn it.
///
/// That makes the chain's SIZE this function's problem, since what it
/// returns is re-encoded into the asking agent's own reply frame: a
/// transport error carrying an unbounded rendering of the peer's message
/// pushes that frame past the protocol limit, and
/// `client::agent_response_frame`'s backstop then replaces the answer. That
/// is why [`crate::SupervisorTransportError::SentWrongReply`] keeps only a
/// variant name and its `SentInvalidReply` sibling only a fixed phrase, and
/// why the backstop preserves this function's `Timeout` and remedy when it
/// does have to replace an oversized outcome.
fn transport_outcome(error: &anyhow::Error, mutating: bool) -> Option<AgentOutcome> {
    use crate::SupervisorTransportError as Lost;
    let lost = crate::find_cause::<Lost>(error)?;
    // The verb's class, narrowed to the FAILED REQUEST's class: a read-only
    // phase of a mutating verb put nothing durable at stake, so it takes the
    // listing rules whatever the verb was.
    let mutating = mutating && crate::find_cause::<ReadOnlyPhase>(error).is_none();
    match (lost, mutating) {
        (
            Lost::SentUnanswered | Lost::SentWrongReply { .. } | Lost::SentInvalidReply { .. },
            true,
        ) => Some(AgentOutcome::Err {
            kind: ErrorKind::Timeout,
            message: format!(
                "{error:#}; the outcome is unknown — {}",
                farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY
            ),
        }),
        (Lost::SentWrongReply { .. } | Lost::SentInvalidReply { .. }, false) => None,
        _ => Some(AgentOutcome::Err {
            kind: ErrorKind::Unavailable,
            message: format!("{error:#}"),
        }),
    }
}

/// Marks a transport failure as one a MUTATING verb suffered while doing
/// something READ-ONLY — gathering the input for the mutation, not
/// performing it.
///
/// Attached as anyhow context at the read itself, and consulted by
/// [`transport_outcome`], and for the user's Replace by
/// `sessions::outcome_is_unconfirmed`. Clone, delete, prompt and Replace
/// gather source or target facts before dispatch. Without this marker a
/// supervisor that mishandles that read would tell the caller its mutation
/// might have happened — the one thing that is certainly untrue at that
/// point, since nothing has been sent to any target yet.
///
/// A marker rather than a second `mutating` parameter threaded down through
/// the request helpers because the fact belongs to one request out of
/// several inside one verb, and the classifier sees only the error that
/// escaped. The `&'static str` is the phase's name, and it is not
/// decoration: it becomes the context line the agent reads above the
/// transport failure, which is the only thing distinguishing "your clone's
/// source could not be read" from "your clone could not be created".
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(crate) struct ReadOnlyPhase(pub(crate) &'static str);

/// Whether `origin`'s connection is still the one this host row is served
/// by.
///
/// The manager mints a fresh incarnation token every time a row's client
/// changes, but it does so when the connection is PUBLISHED — after the
/// connection itself exists — so a connection cannot capture its own token
/// on the way up. The client's own id is the same fact from the other
/// side: it is minted with the connection, it is never reused, and the
/// manager publishes exactly one client per incarnation, so "the published
/// client is the one that asked" and "the incarnation still matches" are
/// the same question.
///
/// A row with no actor, or one that is not currently connected, fails this
/// too — which is right: there is then no live connection this request
/// could have come from, so whatever forwarded it is a corpse.
pub(crate) fn origin_is_live(state: &AppState, origin: AgentOrigin) -> bool {
    origin_client(state, origin).is_some()
}

/// A reconnect gives the host a new client. Waiting for that one to close
/// would miss the loss of the connection that can carry this reply.
fn origin_client(state: &AppState, origin: AgentOrigin) -> Option<Arc<crate::SupervisorClient>> {
    state
        .manager
        .status(origin.host)
        .and_then(|status| status.client)
        .filter(|client| client.connection_id() == origin.connection)
}

/// Original request bytes with an established nonempty-field contract.
///
/// Admission never trims or normalizes: host lookup and request digests must
/// see exactly what the caller sent. This promises no syntax beyond nonempty;
/// session routing and the prompt's stronger checks remain separate.
#[derive(Debug)]
struct NonEmptyString(String);

impl NonEmptyString {
    /// Preserve a present value or return the field's existing refusal.
    fn new(value: String, refusal: &str) -> Result<Self, String> {
        if value.is_empty() {
            Err(refusal.to_string())
        } else {
            Ok(Self(value))
        }
    }

    /// Require an explicit selector, including for deliberate self-actions.
    fn required(value: Option<String>, flag: &str) -> Result<Self, String> {
        let refusal = format!("{flag} is required and must not be empty");
        let value = value.ok_or_else(|| refusal.clone())?;
        Self::new(value, &refusal)
    }

    /// Borrow the unchanged request spelling for existing policy checks.
    fn as_str(&self) -> &str {
        &self.0
    }

    /// Hand the checked bytes to established routing and request helpers.
    fn into_string(self) -> String {
        self.0
    }
}

/// An agent request whose authoritative ingress checks cannot be forgotten.
///
/// Required selectors and names are nonempty values rather than wire Options.
/// Rename's expected title remains an ordinary String because an explicitly
/// empty title is legal. Prompt text has additionally passed check_agent_prompt;
/// URL, launch and target semantics still belong to the existing policy helpers.
#[derive(Debug)]
enum ParsedAgentVerb {
    HostAdd {
        destination: String,
        alias: Option<String>,
        /// Already checked against the Tailscale destination rules when true.
        tailscale: bool,
    },
    Hosts,
    Sessions,
    Agents,
    Templates,
    OpenUrl {
        url: String,
    },
    /// `farhelm agent notify`, its reason already cleaned ([`notify_reason`]).
    Notify {
        reason: String,
    },
    Rename {
        session_id: NonEmptyString,
        expected_title: String,
        title: String,
    },
    Stop {
        session_id: NonEmptyString,
    },
    Prompt {
        session_id: NonEmptyString,
        prompt: NonEmptyString,
    },
    Delete {
        session_id: NonEmptyString,
        stop_if_running: bool,
    },
    Restart {
        session_id: NonEmptyString,
        stop_if_running: bool,
    },
    Create {
        host: Option<NonEmptyString>,
        templates: Vec<String>,
        edits: farhelm_proto::launcher::TemplateFields,
        conversation: Option<String>,
        intent_key: Option<String>,
        spawn: Option<farhelm_proto::SpawnPlacement>,
    },
    /// `farhelm agent create --recipe`: a new environment's first session.
    CreateEnvironment {
        recipe: NonEmptyString,
        container_host: Option<NonEmptyString>,
        templates: Vec<String>,
        edits: farhelm_proto::launcher::TemplateFields,
    },
    /// The host is required unless the source lives in an environment, which
    /// only the helm can tell, so it is checked in [`clone_for_agent`].
    Clone {
        source_session_id: NonEmptyString,
        host: Option<NonEmptyString>,
        cwd: Option<NonEmptyString>,
        title: Option<String>,
        intent_key: Option<String>,
    },
    TemplateCreate {
        name: NonEmptyString,
        fields: farhelm_proto::launcher::TemplateFields,
        host: Option<NonEmptyString>,
        shortcuts: TemplateShortcutEdit,
    },
    TemplateEdit {
        clear: TemplateFieldClear,
        name: NonEmptyString,
        fields: farhelm_proto::launcher::TemplateFields,
        host: Option<NonEmptyString>,
        shortcuts: TemplateShortcutEdit,
    },
    TemplateDelete {
        name: NonEmptyString,
    },
    /// At least one of the three fields is present: an edit naming none is
    /// refused here, before the host is even resolved.
    HostEdit {
        host: NonEmptyString,
        alias: Option<HostAliasEdit>,
        icon: Option<HostIcon>,
        color: Option<HostColor>,
    },
    HostRemove {
        host: NonEmptyString,
    },
}

/// An agent's `farhelm agent notify` reason as the ntfy alert shows it: every run of whitespace (line breaks
/// included) one space, control and invisible formatting characters removed (variation selectors stay, as in alert
/// titles; R-7CNC8), trimmed. Refused when nothing is left, or when it is longer than
/// [`farhelm_proto::AGENT_NOTIFY_REASON_CAP`] characters: the agent is asked for one short sentence, and a refusal
/// tells it to shorten rather than have the end of its reason silently cut off.
fn notify_reason(reason: &str) -> Result<String, String> {
    // Unsafe characters go first, so one standing between two spaces cannot leave
    // a double space behind once whitespace is collapsed.
    let safe: String = reason
        .chars()
        .filter(|c| c.is_whitespace() || !farhelm_proto::text::is_presentation_unsafe(*c))
        .collect();
    let cleaned = safe.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        return Err("the reason must say what is blocked and why; it was empty".to_string());
    }
    let cap = farhelm_proto::AGENT_NOTIFY_REASON_CAP;
    let length = cleaned.chars().count();
    if length > cap {
        return Err(format!(
            "the reason is {length} characters, more than the {cap} a notification may carry; keep it to one \
             short sentence"
        ));
    }
    Ok(cleaned)
}

/// Answer an agent's `farhelm agent notify` for its own session: mark the session blocked whatever the ntfy settings
/// say, so the session list shows it waiting on the user, then queue the ntfy alert, which the sender sends only while
/// blocked alerts are on. The mark wakes clients only when the session was not blocked already; a repeated report
/// changes nothing they show. The alert names the session by the helm's cached title; a session not cached yet (it
/// has just started) is named by its id, so the alert still says which session it is. The alert waits out the grace
/// period like a waiting alert, and attending to the session or clearing its mark meanwhile withdraws it.
///
/// The reason goes only into the alert. The session list shows the mark alone: the agent explains itself in its own
/// terminal, which is where the user goes to answer it.
///
/// An asking session id the helm cannot represent (empty, past the helm's length cap, holding control characters, or a
/// dot segment) is refused before anything is stored or queued, the same way `resolve_target` refuses it for the verbs
/// that act on the asking session. The supervisor names the asking session, and a broken or hostile host could otherwise
/// leave a blocked mark, and an alert titled by that raw id, for a session the helm would not let any other verb act on.
///
/// Once admitted, the mark and everything that follows from it (waking clients, withdrawing the alerts of marks the
/// per-host cap evicted, queueing the alert) run on a helm-owned task, so a supervisor connection lost mid-report costs
/// only the reply.
async fn notify_blocked(
    state: &Arc<AppState>,
    origin: AgentOrigin,
    session_id: &str,
    reason: String,
) -> anyhow::Result<AgentReply> {
    if farhelm_proto::session_ref::bare_session_id_problem(session_id).is_some() {
        return Err(crate::sessions::invalid_request(
            "this session ID cannot be represented by the helm; run `farhelm agent sessions` for current full IDs"
                .to_string(),
        ));
    }
    let key = crate::store::SessionKey::new(origin.host, session_id);
    let session_id = session_id.to_owned();
    let state = Arc::clone(state);
    // On a helm-owned task (R-S6GA7), because the relay client drops this future when the supervisor's connection is
    // withdrawn: Notify is not mutating, so its answer task is cancellable. The mark's transaction runs on the blocking
    // pool and commits anyway; inline, a drop while it was pending skipped every step after it, leaving the mark stored
    // with no client woken, the alerts of marks the cap evicted still held, and the report's own alert never queued. A
    // retry would find the mark already there and wake nobody either. `run_owned` spawns when first polled, and nothing
    // above awaits, so once this function is polled at all the whole sequence runs to the end.
    crate::run_owned(async move {
        // The alert's start, read before the mark can reach any client: a switch to the session from then on is
        // attention after the report, and must withdraw the alert.
        let reported = tokio::time::Instant::now();
        let marked = state.store.mark_blocked(&key).await?;
        if marked.newly_blocked {
            state.manager.events().bump();
        }
        // The cap's evictions are removals like any other.
        crate::attention::cleared_marks(state.manager.events(), &state.ntfy, &marked.evicted);
        let title = state
            .store
            .cached_session(origin.host, &session_id)
            .await
            .ok()
            .flatten()
            .map(|info| info.title)
            .filter(|title| !title.is_empty())
            .unwrap_or(session_id);
        state.ntfy.enqueue_blocked(key, title, reason, reported);
        Ok(AgentReply::Notified {})
    })
    .await
}

impl ParsedAgentVerb {
    /// Whether this command has no form confined to one environment, so an agent in a sandbox or container session is
    /// refused it outright (R-P0J9P).
    ///
    /// The match has no wildcard arm on purpose. A new command left out of a list of refused ones would silently be
    /// open to agents that may only act within their own environment; here it does not compile until someone has
    /// decided.
    ///
    /// `false` says only that the command is not refused outright. The arms say what limits it instead, if anything
    /// does.
    fn reaches_past_an_environment(&self) -> bool {
        match self {
            Self::Templates
            | Self::TemplateCreate { .. }
            | Self::TemplateEdit { .. }
            | Self::TemplateDelete { .. }
            | Self::HostAdd { .. }
            | Self::HostEdit { .. }
            | Self::HostRemove { .. }
            | Self::Clone { .. }
            | Self::CreateEnvironment { .. } => true,
            // Usable within the environment. Each applies the caller's scope where it lists rows or resolves its host
            // or target, which is the first place that knows whether the request stays inside.
            Self::Hosts
            | Self::Sessions
            | Self::Rename { .. }
            | Self::Stop { .. }
            | Self::Prompt { .. }
            | Self::Delete { .. }
            | Self::Restart { .. }
            | Self::Create { .. } => false,
            // Not restricted by the environment, on purpose: the launch choices are the helm's own (R-6FCWV), and
            // opening a link (R-FCT4G) or notifying the user (R-MJVWY) works the same on every host.
            Self::Agents | Self::OpenUrl { .. } | Self::Notify { .. } => false,
        }
    }

    /// Check the wire fields at the same boundary and in the same refusal order.
    ///
    /// This runs after origin liveness, before any target resolution or await.
    /// Optional placement stays optional: a create can obtain its host from a
    /// template, and an absent clone cwd means to copy the source's directory.
    fn parse(verb: AgentVerb) -> Result<Self, String> {
        let optional_host = |host: Option<String>| {
            host.map(|host| NonEmptyString::new(host, "--host must not be empty"))
                .transpose()
        };
        Ok(match verb {
            AgentVerb::HostAdd {
                destination,
                alias,
                tailscale,
            } => {
                farhelm_proto::approvals::validate_host_add_destination(&destination)?;
                // A Tailscale destination is a node name, DNS name or address
                // with an optional login, a narrower shape than ordinary SSH
                // accepts (no `ssh://` URL, no port). The add dialog's probe
                // would refuse anything else only after the user had already
                // been shown a card for it, so refuse it here, before a card
                // exists, with the same guidance the dialog would give.
                if tailscale {
                    crate::ssh::tailscale::destination_host(&destination)
                        .map_err(|error| error.to_string())?;
                }
                let alias = crate::store::validate_alias(alias.as_deref())
                    .map_err(|error| error.to_string())?;
                Self::HostAdd {
                    destination,
                    alias,
                    tailscale,
                }
            }
            AgentVerb::Hosts {} => Self::Hosts,
            AgentVerb::Sessions {} => Self::Sessions,
            AgentVerb::Agents {} => Self::Agents,
            AgentVerb::Templates {} => Self::Templates,
            AgentVerb::OpenUrl { url } => Self::OpenUrl { url },
            AgentVerb::Notify { reason } => Self::Notify {
                reason: notify_reason(&reason)?,
            },
            AgentVerb::Prompt { session_id, prompt } => {
                let session_id = NonEmptyString::required(session_id, "--session")?;
                if session_id.as_str().chars().any(char::is_control) {
                    return Err("--session must not contain control characters".to_string());
                }
                farhelm_proto::launcher::check_agent_prompt(&prompt)?;
                Self::Prompt {
                    session_id,
                    prompt: NonEmptyString::new(
                        prompt,
                        "a prompt for a running agent must contain non-whitespace text",
                    )?,
                }
            }
            AgentVerb::Rename {
                session_id,
                expected_title,
                title,
            } => {
                let session_id = NonEmptyString::required(session_id, "--session")?;
                let expected_title = expected_title.ok_or_else(|| {
                    "--expected-title is required (an explicitly empty title is legal)".to_string()
                })?;
                Self::Rename {
                    session_id,
                    expected_title,
                    title,
                }
            }
            AgentVerb::Stop { session_id } => Self::Stop {
                session_id: NonEmptyString::required(session_id, "--session")?,
            },
            AgentVerb::Delete {
                session_id,
                stop_if_running,
            } => Self::Delete {
                session_id: NonEmptyString::required(session_id, "--session")?,
                stop_if_running,
            },
            AgentVerb::Restart {
                session_id,
                stop_if_running,
            } => Self::Restart {
                session_id: NonEmptyString::required(session_id, "--session")?,
                stop_if_running,
            },
            AgentVerb::Create {
                host,
                templates,
                edits,
                conversation,
                intent_key,
                confirm_yolo: _,
                spawn,
            } => Self::Create {
                host: optional_host(host)?,
                templates,
                edits,
                conversation,
                intent_key,
                spawn,
            },
            AgentVerb::Clone {
                source_session_id,
                host,
                cwd,
                title,
                intent_key,
                confirm_yolo: _,
            } => {
                let source_session_id =
                    NonEmptyString::required(source_session_id, "--source-session")?;
                let host = optional_host(host)?;
                let cwd = cwd.map(|cwd| NonEmptyString::new(cwd,
                    "--cwd must not be empty; omit it to use the source session's directory"
                )).transpose()?;
                Self::Clone {
                    source_session_id,
                    host,
                    cwd,
                    title,
                    intent_key,
                }
            }
            AgentVerb::CreateEnvironment {
                recipe,
                container_host,
                templates,
                edits,
            } => Self::CreateEnvironment {
                recipe: NonEmptyString::new(recipe, "--recipe must not be empty")?,
                container_host: container_host
                    .map(|host| NonEmptyString::new(host, "--container-host must not be empty"))
                    .transpose()?,
                templates,
                edits,
            },
            AgentVerb::TemplateCreate {
                name,
                fields,
                host,
                shortcuts,
            } => {
                let name = NonEmptyString::required(Some(name), "the template name")?;
                let host = optional_host(host)?;
                Self::TemplateCreate {
                    name,
                    fields,
                    host,
                    shortcuts,
                }
            }
            AgentVerb::TemplateEdit {
                clear,
                name,
                fields,
                host,
                shortcuts,
            } => {
                let name = NonEmptyString::required(Some(name), "the template name")?;
                let host = optional_host(host)?;
                Self::TemplateEdit {
                    clear,
                    name,
                    fields,
                    host,
                    shortcuts,
                }
            }
            AgentVerb::TemplateDelete { name } => Self::TemplateDelete {
                name: NonEmptyString::required(Some(name), "the template name")?,
            },
            AgentVerb::HostEdit {
                host,
                alias,
                icon,
                color,
            } => {
                let host = NonEmptyString::required(Some(host), "the host name")?;
                if alias.is_none() && icon.is_none() && color.is_none() {
                    return Err(
                        "a host edit needs at least one of --alias, --no-alias, --icon \
                         or --color; nothing else about a host can be changed this way"
                            .to_string(),
                    );
                }
                Self::HostEdit {
                    host,
                    alias,
                    icon,
                    color,
                }
            }
            AgentVerb::HostRemove { host } => Self::HostRemove {
                host: NonEmptyString::required(Some(host), "the host name")?,
            },
        })
    }
}

/// Bind an agent target to one entry before any card or asynchronous operation.
///
/// Exact equality with the authenticated caller's bare ID wins even when that
/// string resembles a full reference. Every other target must carry an entry
/// UUID; a bare ID never triggers a fleet-wide ownership search. Audit the raw
/// spelling, which also remains unchanged in create/clone request digests.
async fn resolve_target(
    state: &AppState,
    origin: AgentOrigin,
    target: String,
    asking: &str,
    verb: &str,
) -> anyhow::Result<SessionKey> {
    info!(
        asking = escape_for_log(asking).as_str(),
        target = escape_for_log(&target).as_str(),
        verb,
        "an agent is acting on a session"
    );
    if target == asking {
        if farhelm_proto::session_ref::bare_session_id_problem(asking).is_some() {
            return Err(crate::sessions::invalid_request(
                "this session ID cannot be represented by the helm; run `farhelm agent sessions` for current full IDs".to_string(),
            ));
        }
        return Ok(SessionKey::new(origin.host, asking));
    }
    if target.parse::<SessionRef>().is_err() {
        return Err(crate::sessions::invalid_request(
            "use a full session ID from `farhelm agent sessions`; only your own bare session ID is accepted".to_string(),
        ));
    }
    crate::sessions::resolve_session_ref(state, &target).await
}

/// [`resolve_target`], then held to `scope`: a confined origin's lifecycle
/// verb is refused before routing, approval or any supervisor contact when its
/// target lies outside the origin's own environment. Resolving first keeps the
/// audit line and the ordinary malformed-reference refusals unchanged.
async fn resolve_scoped_target(
    scope: AgentScope,
    state: &AppState,
    origin: AgentOrigin,
    target: String,
    asking: &str,
    verb: &str,
) -> anyhow::Result<SessionKey> {
    let key = resolve_target(state, origin, target, asking, verb).await?;
    scope.admit_target(&key)?;
    Ok(key)
}

/// Render an id for the AUDIT LOG with everything that could forge the
/// line's presentation replaced by a visible `\u{…}` escape.
///
/// Only for logging. The value the caller goes on to route with is the
/// original, because an escaped id is not the id.
///
/// Escapes exactly [`farhelm_proto::text::is_presentation_unsafe`]: control
/// characters (a newline forges a whole extra log line) and the characters
/// that are not controls but still change what a reader SEES (bidi overrides
/// that reorder a line, zero-width characters that make two ids render
/// identically, line separators some viewers break on). The set is shared with
/// the hook log and with the checks that refuse a value.
///
/// NOTE: The app and the command line spell out more than this, variation
/// selectors among them ([`farhelm_proto::text::shown_chars`]). In the log the
/// formatter covers those: it writes a string field in its `Debug` form, which
/// escapes them too (R-RJVZX). So record the result as a field's value, never
/// with `%` or inside the message.
pub(crate) fn escape_for_log(id: &str) -> String {
    // The common case is an id with nothing to escape, and the borrow-free
    // early return keeps this off the allocation path for it.
    if !id.chars().any(farhelm_proto::text::is_presentation_unsafe) {
        return id.to_string();
    }
    let mut out = String::with_capacity(id.len());
    for c in id.chars() {
        if farhelm_proto::text::is_presentation_unsafe(c) {
            out.push_str(&format!("\\u{{{:04x}}}", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}

/// One `create` verb's fields, moved out of [`AgentVerb`] so the handler
/// arm stays a dispatch and the policy lives in [`create_for_agent`].
struct CreateRequest {
    edits: LaunchEditsRequest,
    intent_key: Option<String>,
    /// The origin's reach. A confined origin creates only on its own host
    /// ([`confine_create`]).
    scope: AgentScope,
}

/// What an agent's create asked for, as it asked: the templates and flags,
/// the `--host` name, and for `farhelm spawn` where it creates.
struct LaunchEditsRequest {
    host: Option<String>,
    templates: Vec<String>,
    edits: farhelm_proto::launcher::TemplateFields,
    /// A one-time start target. It never becomes part of the saved launch or the template.
    conversation: Option<String>,
    spawn: Option<farhelm_proto::SpawnPlacement>,
}

impl LaunchEditsRequest {
    /// The request fingerprint a keyed create of this request sends, or
    /// `None` for an inheriting spawn, which keeps the resolved-launch
    /// fingerprint: its launch is the asking session's own, copied by its
    /// supervisor, with no template for an edit to change. Destination trust
    /// is still normalized before the resolved launch is fingerprinted.
    fn request_fingerprint(&self) -> anyhow::Result<Option<String>> {
        if self
            .spawn
            .as_ref()
            .is_some_and(|placement| placement.inherit_agent)
        {
            return Ok(None);
        }
        AgentRequestDigest::Create {
            host: self.host.as_deref(),
            templates: &self.templates,
            edits: &self.edits,
            spawned: self.spawn.is_some(),
            parent: (),
            conversation: self.conversation.as_deref(),
        }
        .digest()
        .map(Some)
    }
}

/// The request an agent's keyed create or clone is matched by on its host,
/// as the helm digests it (`ControlMsg::CreateSession::request_fingerprint`;
/// R-9XRNS): what the agent sent, never what it
/// resolved to, so a retry repeating the request replays its first attempt
/// even after a template it names, or a clone's source, was edited.
///
/// ## The serialized shape is frozen
///
/// The digest lands in reservations that outlive builds, and a digest that
/// moved between builds would turn every outstanding key into a key-reuse
/// refusal after an upgrade. So this type, not the protocol request, is
/// what is hashed, each verb under its own versioned tag so a create and a
/// clone can never collide under one key; a different shape gets a new tag
/// rather than an edit to an existing one. The one protocol type inside it
/// is `TemplateFields`, whose JSON is already a stored format (the helm's
/// template catalog keeps it) and which omits every unset field, so a field
/// the launcher gains later leaves existing digests alone. `--confirm-yolo`
/// is in neither: a retry that adds the confirmation it was asked for is the
/// same request.
#[derive(serde::Serialize)]
#[serde(tag = "request")]
enum AgentRequestDigest<'a> {
    /// `farhelm agent create`, or `farhelm spawn` with launch flags.
    #[serde(rename = "agent_create_v1")]
    Create {
        host: Option<&'a str>,
        templates: &'a [String],
        edits: &'a farhelm_proto::launcher::TemplateFields,
        spawned: bool,
        /// Always null. A spawn used to be able to name the session that
        /// started it, and this was that ID. Requests no longer carry one,
        /// but the member stays in the frozen shape so that a key first used
        /// without a parent keeps matching its retry (R-791W0).
        parent: (),
        // An omitted selector retains the exact original digest. A retry with a different
        // conversation must refuse rather than return a session on the wrong conversation.
        #[serde(skip_serializing_if = "Option::is_none")]
        conversation: Option<&'a str>,
    },
    /// `farhelm agent clone`, with its overrides as given (absent stays
    /// absent, distinct from an override that repeats the source's value).
    #[serde(rename = "agent_clone_v1")]
    Clone {
        source: &'a str,
        host: &'a str,
        cwd: Option<&'a str>,
        title: Option<&'a str>,
    },
}

impl AgentRequestDigest<'_> {
    /// SHA-256 of the JSON encoding, as the 64 lowercase hex characters the
    /// supervisor checks for.
    fn digest(&self) -> anyhow::Result<String> {
        use sha2::Digest as _;
        let json = serde_json::to_vec(self).context("encoding the agent request")?;
        Ok(sha2::Sha256::digest(&json)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect())
    }
}

/// Where an agent's create resolved to: the host chosen (with the registry's
/// name for it, for the audit line and the approval card) and what the
/// templates and flags produced. Its launch parameter distinguishes local
/// resolution from the fixed workspace policy carried through approval.
struct ResolvedCreate<L = farhelm_proto::SessionLaunch> {
    host: HostId,
    host_name: String,
    resolution: crate::agent_launch::Resolution<L>,
    /// The install identity a template named the host by, when the host
    /// came from a template and from nothing else (not `--host`, not a
    /// spawn's own host). Dispatch refuses unless the connection it sends on
    /// still reaches that installation: the row can be pointed at another
    /// machine, and the new installation adopted, between resolution and
    /// dispatch (the approval's own recheck covers only the wait for the
    /// user, not the stretches on either side of it), and R-N5PTQ has a
    /// template's host then stop applying "rather than silently aiming at
    /// the successor".
    template_identity: Option<String>,
}

/// One `clone` verb's fields, moved out of [`AgentVerb`] so the handler arm
/// stays a dispatch. A struct rather than positional parameters because
/// several are `Option<String>`: a call site that transposed `cwd` and
/// `title` would compile and be wrong.
struct CloneRequest {
    source_session_id: String,
    /// Required for an ordinary source; refused for a source in an
    /// environment, whose clone targets a new environment instead.
    host: Option<String>,
    cwd: Option<String>,
    title: Option<String>,
    intent_key: Option<String>,
}

/// Resolve the exact host name a creating verb is required to carry.
///
/// Resolved against `hosts::host_views` — the very listing `AgentVerb::
/// Hosts` is projected from — rather than against the registry directly,
/// so the names an agent can successfully pass here are exactly the names
/// it was shown. Any other source would let the two drift, and the drift
/// would surface as an agent being refused a host it can see in its own
/// `farhelm agent hosts` output.
///
/// Matching is EXACT: no case folding, no trimming, no prefix match. Host
/// names are user-chosen and an ssh host's name is its destination, so
/// `builder` and `Builder` are two names a fleet may legitimately carry;
/// guessing between them would put a session on the wrong machine. R-93YW1
/// names hosts by their display name and never reinterprets a name as an
/// ID, and R-WH3TY refuses a name that matches more than one host.
///
/// An AMBIGUOUS name is refused, never arbitrated, and that is the one
/// behavior here worth stating twice. Display names are not unique by
/// construction: the local row renders as `this machine`, and nothing stops
/// an ssh destination from being spelled exactly that. A `.find` would hand
/// the create to whichever row the listing happened to order first, which
/// is a session started on a machine nobody chose.
///
/// Returns the registry's display NAME alongside the id so every refusal
/// below this point names the host it was actually aimed at rather than
/// echoing untrusted request text.
async fn resolve_host(
    state: &AppState,
    _origin: AgentOrigin,
    name: String,
) -> anyhow::Result<(HostId, String)> {
    let mut views = crate::hosts::host_views(state).await?;
    views.retain(|view| !view.is_session_owned);
    {
        let mut matches = views.iter().filter(|view| view.name == name);
        let Some(view) = matches.next() else {
            let names: Vec<&str> = views.iter().map(|view| view.name.as_str()).collect();
            return Err(anyhow::Error::new(crate::SupervisorError::helm(
                ErrorKind::NotFound,
                // The name is quoted back so a typo is visible as a
                // typo, and the alternatives are listed because the
                // agent's next move is to pick one.
                format!(
                    "no host named {name:?} is registered with this helm; known hosts: {}{}",
                    known_hosts(&names),
                    unnameable_hosts(&names).unwrap_or_default()
                ),
            )));
        };
        if matches.next().is_some() {
            let duplicates = views.iter().filter(|view| view.name == name).count();
            return Err(anyhow::Error::new(crate::SupervisorError::helm(
                ErrorKind::Conflict,
                // `Conflict`, not `NotFound` or `InvalidRequest`: the
                // request is well formed and the fleet is the thing
                // that is incoherent. The remedy is a rename the agent cannot perform, so the
                // message says who has to do it.
                format!(
                    "{duplicates} hosts registered with this helm are named {name:?}, so the \
                         target is ambiguous; rename one in the Farhelm UI, or name a host whose \
                         display name is unique"
                ),
            )));
        }
        Ok((view.id, view.name.clone()))
    }
}

/// Destroying a disposable environment stays a deliberate user action, even
/// when an agent on an ordinary host names one of its sessions by full ID.
/// This preflight also works while that environment's supervisor is
/// suspended.
async fn refuse_sandbox_target(state: &AppState, host: HostId) -> anyhow::Result<()> {
    if crate::hosts::registry_row(state, host)
        .await?
        .is_session_owned()
    {
        return Err(anyhow::Error::new(crate::SupervisorError::helm(
            ErrorKind::Unauthorized,
            "Only the user can delete a sandbox or container session in Farhelm".to_string(),
        )));
    }
    Ok(())
}

/// The sentence a not-found refusal adds when the fleet holds a host no
/// agent could have named, or `None` when every name is usable.
///
/// The listing an agent reads is a terminal table, so a display name
/// carrying a control character is shown ESCAPED — and the relay refuses a
/// `--host` value containing one outright, which means such a host is
/// visible and permanently unreachable. Saying so is the difference between
/// an agent retrying a name it will never get right and an agent reporting
/// something an operator can fix; the fix is a rename, which is not a verb
/// an agent has.
///
/// Only the control-character case is called out. Length is no longer a way
/// to be unnameable: the hosts table prints its NAME column whole (see
/// `render_agent_reply`), so a long name is still exactly copyable.
fn unnameable_hosts(names: &[&str]) -> Option<String> {
    let count = names
        .iter()
        .filter(|name| name.chars().any(char::is_control))
        .count();
    (count > 0).then(|| {
        format!(
            " ({count} further host(s) carry control characters in their display names and cannot \
             be named as a target at all; rename them in the Farhelm UI)"
        )
    })
}

/// The known-host list an unknown-name refusal ends with, under a fixed
/// byte budget.
///
/// Budgeted rather than joined outright because this string is built from
/// the WHOLE registry and ends up inside an `AgentOutcome` that has to fit
/// in one 8 MiB protocol frame. A fleet large enough — or carrying names
/// long enough — to blow past that turns a useful `NotFound` into the
/// generic `Internal` the oversized-response backstop substitutes, which is
/// the one outcome this diagnostic exists to avoid. Each name is also cut
/// on its own so a single enormous name cannot spend the whole allowance,
/// and the count of what was left out is reported: "and 412 more" is a
/// usable answer, a silently short list is not.
fn known_hosts(names: &[&str]) -> String {
    /// Total bytes the joined list may occupy. Small next to the frame
    /// limit on purpose — this is a hint for a reader, and a listing verb
    /// is the right way to see the whole fleet.
    const BUDGET: usize = 4096;
    /// Longest any single name is rendered at, so one pathological name
    /// cannot crowd out every other.
    const PER_NAME: usize = 128;

    /// One name, cut on a CHARACTER boundary so the result is still UTF-8,
    /// with the cut made visible. A silently shortened host name is worse
    /// than an obviously shortened one: the reader's next move is to type
    /// it back as `--host`.
    fn capped(name: &str) -> String {
        match name.char_indices().nth(PER_NAME) {
            None => name.to_string(),
            Some((cut, _)) => format!("{}…", &name[..cut]),
        }
    }

    if names.is_empty() {
        return "none".to_string();
    }
    let mut out = String::new();
    let mut shown = 0usize;
    for name in names {
        let name = capped(name);
        let separator = if out.is_empty() { "" } else { ", " };
        if !out.is_empty() && out.len() + separator.len() + name.len() > BUDGET {
            break;
        }
        out.push_str(separator);
        out.push_str(&name);
        shown += 1;
    }
    let omitted = names.len() - shown;
    if omitted > 0 {
        out.push_str(&format!(", and {omitted} more"));
    }
    out
}

/// Name the HOST in a refusal the target supervisor produced.
///
/// The target's own refusals are written for a caller that already knows
/// which machine it is talking to, and say "this host". An agent does not:
/// it named a host by display name and may have several in view, so a bare
/// "working directory does not exist" leaves it unable to tell a typo in the
/// path from a typo in the host. This wraps rather than rewrites,
/// so the target's sentence survives verbatim inside the chain and
/// `crate::error_kind` still finds the [`crate::SupervisorError`] under it —
/// the classification an agent acts on is the target's, not this helm's.
///
/// One refusal it wraps is the helm's own: the clone verb's
/// `accept_result` veto, which travels out of `do_create_session` like any
/// other create failure. That one is about the same machine, and it is
/// written in the target's voice ("this host") so the composed sentence
/// reads as one.
///
/// A create that lost its answer is not a refusal. Its words are the helm's
/// own sentence about the host, so the name goes into that sentence.
fn on_host<T>(result: anyhow::Result<T>, host_name: &str) -> anyhow::Result<T> {
    result.map_err(|mut error| {
        if let Some(unanswered) = error.downcast_mut::<crate::sessions::CreateUnanswered>() {
            unanswered.name_host(host_name);
            return error;
        }
        error.context(format!("on host {host_name:?}"))
    })
}

/// The intent key an agent's create or clone is stored under on the target:
/// the agent's own key, scoped to the registry, session and authenticated host
/// that asked.
///
/// Keys are chosen by agents, and nothing else in a request records who
/// asked, so an unscoped key let one session replay another's result: a
/// child re-running its parent's keyed `farhelm agent create` got the
/// parent's create back, which is the child itself, printed as "the new
/// session" (R-76B1T: keys are scoped to the asking
/// session). A supervisor supplies the session ID, so that ID alone cannot
/// authorize recovery of another host's approved checkout. The host is the
/// helm's connection origin, never a host named by the request.
///
/// Hash the complete scope with length-delimited strings: neither a long
/// session ID nor an agent key can exceed the target's intent-key limit or
/// blur component boundaries. Keys reserved before this host binding no
/// longer match: such a retry is approved afresh and creates a new session
/// (or checkout) instead of returning the earlier one. The host is the
/// registry entry the request arrived on, which approvals follow across a
/// destination change or an adopted identity (R-MXNY1).
/// The random entry UUID also distinguishes a host number reused after a
/// registry rollback; a numeric row must never inherit an earlier entry's
/// approval. The registry namespace separates fresh databases. Keys from
/// before the entry-UUID binding need approval again rather than reusing an
/// earlier attempt's reservation.
fn asker_scoped_intent_key(
    registry_namespace: &str,
    asking_host_entry: &str,
    asking_session: &str,
    key: Option<String>,
) -> Option<String> {
    use sha2::Digest as _;
    key.map(|key| {
        let mut hash = sha2::Sha256::new();
        hash.update((registry_namespace.len() as u64).to_be_bytes());
        hash.update(registry_namespace.as_bytes());
        for part in [asking_host_entry, asking_session, key.as_str()] {
            hash.update((part.len() as u64).to_be_bytes());
            hash.update(part.as_bytes());
        }
        let digest: String = hash
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        format!("agent-v3-{digest}")
    })
}

/// `create`: one session from the templates and flags an agent named
/// (`farhelm agent create`, or `farhelm spawn` with launch flags).
///
/// The templates and flags are resolved here (`agent_launch::resolve`), on
/// an empty launcher: an agent request never consults the create dialog's
/// remembered settings, so a field nothing set is a refusal naming its flag.
///
/// ## Which host
///
/// A spawn creates on the asking session's own host, the one its request
/// arrived from. Nothing here takes the asking session's delete fence,
/// because the relay already holds it for the request (R-MZC01). A spawn's
/// key is marked to live only as long as the child, as every spawn's is. An
/// inheriting spawn takes its launch from its supervisor
/// ([`inherited_spawn_resolution`]) rather than from templates and flags.
/// Otherwise an explicit `--host` name
/// wins; failing that, the install a template named; failing both, the
/// create is refused, since R-7K4D5's creation contract has no default host.
///
/// ## What a keyed retry is matched by
///
/// The request as the agent sent it, not what it resolves to (R-9XRNS).
/// Every attempt resolves the templates and flags
/// afresh and sends the target the request's digest
/// ([`AgentRequestDigest`]) beside its key; the target compares the digest,
/// so a retry repeating the request replays the first attempt's outcome even
/// when a template it names was edited in between, and the same key with a
/// different request is refused as key reuse. A retry that no longer
/// resolves (a template deleted, the host unconnected) is refused here
/// before anything is sent, which never starts a second session. An
/// inheriting spawn is the exception: it keeps the resolved-launch
/// fingerprint after destination trust normalization
/// ([`LaunchEditsRequest::request_fingerprint`]). Changing Settings between
/// retries can therefore make an inherited key refuse as changed intent.
///
/// A keyed `create` must name its host with `--host`; see the refusal below
/// for why.
///
/// ## What this function does NOT decide
///
/// The working directory. A directory that does not exist on the target is
/// the TARGET supervisor's refusal, reported verbatim through
/// [`AgentOutcome::Err`] like every other create precondition — this side
/// never stats a path on another machine, and could not.
///
/// The INSTALLATION behind a host named by `--host`. The host is the
/// registry's durable [`HostId`], and `sessions::host_client` takes the
/// connection currently published for that row — exactly what the lifecycle
/// verbs do through `route_session`, and exactly what the REST create does
/// through `create_target`. A row retargeted or adopted between the two reads
/// sends the create to the new installation, and nothing here pins an
/// incarnation to prevent that. The claim is what makes it safe rather than
/// silent: every write below revalidates against the connection the create
/// was actually sent on, so the create either lands on one coherent
/// installation or fails.
///
/// A host that came from a TEMPLATE is different: the template names an
/// installation, not a row (R-N5PTQ), so its identity is
/// carried from resolution to dispatch (`ResolvedCreate::template_identity`)
/// and dispatch refuses when the connection's claim names another one
/// (`template_host_moved`). That is an installation check; the approval
/// path's own recheck (`approved`) is about the REQUESTING host's connection,
/// not the target's.
async fn create_for_agent(
    state: &Arc<AppState>,
    origin: AgentOrigin,
    asking_host_entry: &str,
    asking_session: &str,
    request: CreateRequest,
) -> anyhow::Result<AgentReply> {
    let CreateRequest {
        edits,
        intent_key,
        scope,
    } = request;
    if let AgentScope::Environment(own) = scope {
        confine_create(state, own, &edits).await?;
    }
    let spawned = edits.spawn.is_some();
    // A template whose target is a recipe asks for a new environment, which
    // is its own path with its own card. `--host` replaces a template's
    // placement, and a spawn stays on its own host (its recipe templates are
    // refused as unavailable there), so only a hostless ordinary create goes.
    // Only the final placement decides: a later template may replace a
    // recipe target with an installed host, which leaves an ordinary create
    // that can still reopen a conversation.
    if scope == AgentScope::Fleet
        && !spawned
        && edits.host.is_none()
        && names_recipe_template(state, &edits.templates).await?
        && let Some(plan) =
            plan_environment_create(state, origin, &edits.templates, edits.edits.clone(), None)
                .await?
    {
        if intent_key.is_some() {
            return Err(keyed_environment_refusal());
        }
        if edits.conversation.is_some() {
            return Err(crate::sessions::invalid_request(
                "--conversation cannot be used when a recipe creates a new sandbox or container"
                    .into(),
            ));
        }
        return launch_environment_for_agent(state, origin, asking_session, plan).await;
    }
    // A key's record lives only on the host the first attempt reached, so a
    // retry has to reach that same host to be matched against it. A host
    // taken from a template could change between the attempt and its retry
    // (the template edited to name another machine), and the retry would then
    // start a second session there, so a keyed create must name its host
    // explicitly; `--host` also makes the templates' host fields irrelevant.
    // A host NAME reassigned to another machine between the two attempts is
    // the remaining gap, accepted (R-NZY6Z): the
    // retry is then an ordinary create on that machine, with every check a
    // fresh create gets. A spawn always creates on its own host and takes no
    // `--host`, and neither does a confined origin's create, whose host is its
    // own environment whatever its templates say (they are refused if they
    // name one).
    if intent_key.is_some() && !spawned && edits.host.is_none() && scope == AgentScope::Fleet {
        return Err(crate::sessions::invalid_request(
            "an idempotency key needs --host: the key is kept on the host the first attempt \
             reached, so a retry must name that host rather than take it from a template"
                .to_string(),
        ));
    }
    let request_fingerprint = match &intent_key {
        Some(_) => edits.request_fingerprint()?,
        None => None,
    };
    let intent_key = match intent_key {
        Some(key) => asker_scoped_intent_key(
            &state.store.registry_namespace().await?,
            asking_host_entry,
            asking_session,
            Some(key),
        ),
        None => None,
    };
    let mut resolved = resolve_agent_create(state, origin, scope, &edits).await?;
    if resolved.resolution.github_repo.is_some() {
        if edits.conversation.is_some() {
            return Err(crate::sessions::invalid_request(
                "--conversation cannot start in a new managed checkout; choose an existing folder"
                    .into(),
            ));
        }
        // Only the helm turns session-authenticated repository intent into
        // a checkout payload. Recovery must precede preview and the card:
        // a taken path may be this approved attempt's own allocation.
        // Only a keyed request has an attempt to abandon; telling an unkeyed
        // one to pick a new key would point the agent at the wrong fix.
        let keyed = intent_key.is_some();
        return create_checkout_for_agent(
            state,
            origin,
            asking_session,
            resolved,
            intent_key,
            request_fingerprint,
        )
        .await
        .map_err(|error| {
            if keyed
                && crate::find_cause::<crate::SupervisorError>(&error)
                    .is_some_and(|e| e.kind() == ErrorKind::CheckoutConflict)
            {
                error.context("this checkout attempt was refused; retry with a new idempotency key")
            } else {
                error
            }
        });
    }
    let mut composition_incarnation = None;
    // No-trust launches skip this original-wrapper check and target read.
    // Their first wrapper check remains in approve_launch, as before.
    let launch = match try_without_workspace_trust(resolved.resolution.launch) {
        Ok(launch) => launch,
        Err(launch) => {
            // Inherited launches carry the source supervisor's stored words.
            // Check those before editing trust, just as clone does: changing
            // the words first must not hide a forged command/selection pair.
            crate::yolo_guard::check_agent_wrapper(
                state,
                resolved.host,
                &launch,
                resolved.resolution.agent_wrapper_supplied,
            )
            .await?;
            // Resolve trust before the card. The same launch is carried through
            // approval and dispatch, so a Settings change while the card waits
            // cannot silently change what the user approved. If the path is
            // checked here, keep that earlier connection through dispatch.
            // A confined create can only land on its own disposable host.
            // Fleet host names and template destinations exclude those rows.
            let destination = TrustDestination::for_host(
                matches!(scope, AgentScope::Environment(host) if host == resolved.host),
            );
            let launch = normalize_launch_workspace_trust(state, launch, destination).await?;
            if launch.pins_approval_cwd() {
                let (claim, client) = crate::sessions::host_client(state, resolved.host)?;
                composition_incarnation = Some(claim.incarnation);
                launch
                    .pin_trusted_approval_cwd(&client, &mut resolved.resolution.cwd)
                    .await
                    .context(ReadOnlyPhase("checking the launch folder for approval"))?;
            }
            launch
        }
    };
    // Transfer the same metadata across the trust boundary. The one launch
    // shown on the card remains the typed value consumed at dispatch.
    let resolved = ResolvedCreate {
        host: resolved.host,
        host_name: resolved.host_name,
        template_identity: resolved.template_identity,
        resolution: crate::agent_launch::Resolution {
            launch,
            prompt: resolved.resolution.prompt,
            cwd: resolved.resolution.cwd,
            github_repo: resolved.resolution.github_repo,
            agent_wrapper_supplied: resolved.resolution.agent_wrapper_supplied,
            title: resolved.resolution.title,
            title_kind: resolved.resolution.title_kind,
            template_host: resolved.resolution.template_host,
        },
    };
    let verb = match &edits.spawn {
        Some(placement) if placement.inherit_agent => LaunchVerb::SpawnInherited,
        Some(_) => LaunchVerb::Spawn,
        None => LaunchVerb::Create,
    };
    let launch = resolved.resolution.launch.as_launch();
    let named_start = edits
        .conversation
        .map(|value| {
            crate::launches::named_start(launch, value).map_err(crate::sessions::invalid_request)
        })
        .transpose()?;
    if named_start.is_some() {
        launch
            .validate_initial_prompt(resolved.resolution.prompt.as_deref(), true)
            .map_err(crate::sessions::invalid_request)?;
    }
    let agent_wrapper_supplied = resolved.resolution.agent_wrapper_supplied;
    let approval = approve_launch(
        state,
        origin,
        asking_session,
        LaunchApproval {
            verb,
            prompt: resolved.resolution.prompt.clone(),
            host: resolved.host,
            source_on_origin_host: true,
            host_name: resolved.host_name.clone(),
            cwd: resolved.resolution.cwd.clone(),
            repo: None,
            title: resolved.resolution.title.clone(),
            launch: resolved.resolution.launch.as_launch().clone(),
            agent_wrapper_supplied,
            source: None,
        },
        named_start.as_ref(),
    )
    .await?;
    #[cfg(test)]
    state.approvals.hold_at_host_write_gate(resolved.host).await;
    dispatch_agent_create(
        state,
        origin,
        asking_session,
        resolved,
        AgentCreateDispatch {
            named_start,
            intent_key,
            spawned,
            request_fingerprint,
            expected_incarnation: composition_incarnation.or(approval.target_incarnation),
            agent_wrapper_supplied,
            wrapper_approved: approval.wrapper_approved,
        },
    )
    .await
}

/// Hold a confined origin's create (spawn included) to its own environment
/// before any template is applied or any card shown.
///
/// What is refused: a `--host` other than the environment's own name, and any
/// placement a template or the flags would carry, whether an installed host or
/// a recipe target. Templates are checked by their stored fields rather than
/// after resolution, because resolution would otherwise report a recipe
/// template as merely "unavailable" and an installed-host template as a
/// stale host, neither of which tells the agent the actual rule.
///
/// Everything else (launch choices, destination, title, prompt) is the
/// ordinary create's, resolved and approved as on any host.
async fn confine_create(
    state: &AppState,
    own: HostId,
    edits: &LaunchEditsRequest,
) -> anyhow::Result<()> {
    if let Some(name) = &edits.host {
        let views = crate::hosts::host_views(state).await?;
        let own_name = views
            .iter()
            .find(|view| view.id == own)
            .map(|view| &view.name);
        if own_name != Some(name) {
            return Err(environment_scope_refusal());
        }
    }
    let places = |fields: &farhelm_proto::launcher::TemplateFields| {
        fields.host.is_some() || fields.launch_target().is_some()
    };
    if places(&edits.edits) {
        return Err(environment_scope_refusal());
    }
    if edits.templates.is_empty() {
        return Ok(());
    }
    let stored = state.store.launch_templates().await?;
    let placing = edits.templates.iter().any(|name| {
        stored
            .iter()
            .any(|template| &template.name == name && places(&template.fields))
    });
    if placing {
        return Err(environment_scope_refusal());
    }
    Ok(())
}

/// Execute managed intent on one target connection, from recovery through
/// approval and dispatch. Keeping the claim avoids approving one directory
/// and then silently creating it on a replacement installation.
async fn create_checkout_for_agent(
    state: &AppState,
    origin: AgentOrigin,
    asking_session: &str,
    resolved: ResolvedCreate,
    intent_key: Option<String>,
    request_identity: Option<String>,
) -> anyhow::Result<AgentReply> {
    let (claim, client) = crate::sessions::host_client(state, resolved.host)?;
    if let Some(error) = template_host_moved(
        resolved.template_identity.as_deref(),
        &claim,
        &resolved.host_name,
    ) {
        return Err(error);
    }
    let resolution = resolved.resolution;
    let repo = resolution
        .github_repo
        .clone()
        .expect("managed destination selected");
    let launch = normalize_launch_workspace_trust(
        state,
        resolution.launch,
        TrustDestination::for_host(claim.is_session_owned),
    )
    .await?;
    // Fresh intent resolves trust before its original-wrapper check. Keep
    // this order, and carry this exact launch past preview and approval.
    let mut resolution = crate::agent_launch::Resolution {
        launch,
        prompt: resolution.prompt,
        cwd: resolution.cwd,
        github_repo: resolution.github_repo,
        agent_wrapper_supplied: resolution.agent_wrapper_supplied,
        title: resolution.title,
        title_kind: resolution.title_kind,
        template_host: resolution.template_host,
    };
    // A keyed retry still checks today's resolved request, as it does for
    // other agent creates. Recovery below also checks the retained launch
    // before it can run; neither check stands in for the other.
    crate::yolo_guard::check_agent_wrapper(
        state,
        claim.host,
        resolution.launch.as_launch(),
        resolution.agent_wrapper_supplied,
    )
    .await?;
    // Unkeyed requests never reconcile; their identity still has to satisfy
    // the supervisor's nonempty checkout identity contract.
    let identity = request_identity.unwrap_or_else(|| "unkeyed_agent_create_v1".to_string());
    if let Some(key) = &intent_key {
        let (settled, recovery) = on_host(
            client
                .inspect_github_checkout(key.clone(), identity.clone())
                .await,
            &resolved.host_name,
        )?;
        if let Some(session) = settled {
            crate::sessions::record_session(state, &claim, &session).await;
            return Ok(agent_created_reply(
                state,
                &claim,
                session,
                origin.host,
                asking_session,
            ));
        }
        if let Some(recovery) = recovery {
            let mut wrapper_approved = recovery.wrapper_approved;
            // A retained attempt runs the original launch, even when a
            // named template now resolves to different words or path.
            // The original card must therefore carry the frozen facts.
            let verdict = crate::yolo_guard::check_agent_wrapper(
                state,
                claim.host,
                &recovery.launch,
                recovery.agent_wrapper_supplied,
            )
            .await?;
            if !wrapper_approved
                && matches!(verdict, crate::yolo_guard::AgentVerdict::ApprovalRequired)
            {
                wrapper_approved = approve_launch(
                    state,
                    origin,
                    asking_session,
                    LaunchApproval {
                        verb: LaunchVerb::Create,
                        prompt: recovery.prompt.clone(),
                        host: claim.host,
                        source_on_origin_host: true,
                        host_name: resolved.host_name.clone(),
                        cwd: recovery.cwd.clone(),
                        repo: Some(format!("{}/{}", recovery.repo.owner, recovery.repo.name)),
                        title: recovery.title.clone(),
                        launch: recovery.launch.clone(),
                        agent_wrapper_supplied: recovery.agent_wrapper_supplied,
                        source: None,
                    },
                    None,
                )
                .await?
                .wrapper_approved;
            }
            crate::yolo_guard::check_agent_approved(
                state,
                claim.host,
                &recovery.launch,
                recovery.agent_wrapper_supplied,
                wrapper_approved,
            )
            .await?;
            let session = on_host(
                crate::sessions::reconcile_agent_checkout(
                    state,
                    &claim,
                    &client,
                    key,
                    &identity,
                    recovery.fingerprint,
                    !recovery.wrapper_approved && wrapper_approved,
                )
                .await,
                &resolved.host_name,
            )?
            .ok_or_else(|| {
                anyhow::anyhow!("the inspected checkout intent disappeared before recovery; retry")
            })?;
            return Ok(agent_created_reply(
                state,
                &claim,
                session,
                origin.host,
                asking_session,
            ));
        }
    }
    // Recovery above owns the original accepted name. Only a fresh preview
    // search may number a template Base; neither a lost create race nor a
    // keyed retry gets another automatic dispatch.
    let preview = on_host(
        crate::sessions::preview_named_github_checkout(
            state,
            &claim,
            &client,
            &repo,
            &mut resolution.title,
            resolution.title_kind,
        )
        .await,
        &resolved.host_name,
    )?;
    let wrapper_approved = approve_launch(
        state,
        origin,
        asking_session,
        LaunchApproval {
            verb: LaunchVerb::Create,
            prompt: resolution.prompt.clone(),
            host: claim.host,
            source_on_origin_host: true,
            host_name: resolved.host_name.clone(),
            cwd: preview.binding.cwd.clone(),
            repo: Some(repo.clone()),
            title: resolution.title.clone(),
            launch: resolution.launch.as_launch().clone(),
            agent_wrapper_supplied: resolution.agent_wrapper_supplied,
            source: None,
        },
        None,
    )
    .await?
    .wrapper_approved;
    // Every other agent mutation leaves a line in the helm log; a clone is the
    // one that can run the maintainer's post-clone command on code the agent
    // chose, so it must not be the one that leaves no record.
    info!(
        asking = escape_for_log(asking_session).as_str(),
        host = escape_for_log(&resolved.host_name).as_str(),
        repo = escape_for_log(&repo).as_str(),
        "an agent is creating a session in a managed checkout"
    );
    let session = on_host(
        crate::sessions::create_agent_checkout(
            state,
            &claim,
            &client,
            farhelm_proto::GithubCheckoutRequest {
                repo,
                title: resolution.title.clone(),
                preview: Some(preview),
            },
            resolution,
            wrapper_approved,
            intent_key,
            identity,
        )
        .await,
        &resolved.host_name,
    )?;
    Ok(agent_created_reply(
        state,
        &claim,
        session,
        origin.host,
        asking_session,
    ))
}

/// Resolve an agent's create request to a host and a launch; see
/// [`create_for_agent`] for the host rule.
async fn resolve_agent_create(
    state: &AppState,
    origin: AgentOrigin,
    scope: AgentScope,
    edits: &LaunchEditsRequest,
) -> anyhow::Result<ResolvedCreate> {
    let views = crate::hosts::host_views(state).await?;
    if let Some(placement) = &edits.spawn
        && placement.inherit_agent
    {
        return inherited_spawn_resolution(&views, origin, edits, placement);
    }
    let templates = state.store.launch_templates().await?;
    let custom_agents = state.store.custom_agents().await?;
    let resolution = if edits.spawn.is_some() {
        crate::agent_launch::resolve(
            &templates,
            &edits.templates,
            &edits.edits,
            &crate::agent_launch::template_host_identities(&views),
            &custom_agents,
            true,
            edits.host.is_some(),
        )?
    } else {
        // An ordinary create may stack a recipe template under an
        // installed-host one, which replaces it; the recipes must be known for
        // that earlier template to apply at all. A final recipe target never
        // reaches here: `create_for_agent` sends it to the environment path,
        // and `--host` drops template placements.
        let rows = state.store.list_hosts().await?;
        let recipes = state.store.tensorlake_recipe_names().await?;
        let places = existing_places(&rows);
        let (resolution, target) = crate::agent_launch::resolve_placed(
            &templates,
            &edits.templates,
            &edits.edits,
            &crate::agent_launch::Placement {
                known_hosts: &crate::agent_launch::template_host_identities(&views),
                known_recipes: &recipes,
                known_places: &places,
                custom_agents: &custom_agents,
            },
            edits.host.is_some(),
        )?;
        anyhow::ensure!(
            target.is_none(),
            "a recipe target reached the ordinary create path"
        );
        resolution
    };
    let mut template_identity = None;
    let (host, host_name) = if edits.spawn.is_some() {
        if edits.host.is_some() {
            return Err(crate::sessions::invalid_request(
                "farhelm spawn always creates on its own host and takes no --host".to_string(),
            ));
        }
        let name = views
            .iter()
            .find(|view| view.id == origin.host)
            .map(|view| view.name.clone())
            .unwrap_or_default();
        (origin.host, name)
    } else if let AgentScope::Environment(own) = scope {
        // `confine_create` already refused any other `--host` and every
        // template that names a host, so the environment is the only answer.
        let name = views
            .iter()
            .find(|view| view.id == own)
            .map(|view| view.name.clone())
            .ok_or_else(|| crate::sessions::no_such_host(own))?;
        (own, name)
    } else if let Some(name) = edits.host.clone() {
        resolve_host(state, origin, name).await?
    } else if let Some(identity) = &resolution.template_host {
        // `agent_launch::resolve` accepted this identity against the same
        // rows, so a miss here is a defect rather than a stale template.
        let view = crate::agent_launch::template_host_row(&views, identity).ok_or_else(|| {
            anyhow::anyhow!("a template's host matched no host row it was checked against")
        })?;
        template_identity = Some(identity.clone());
        (view.id, view.name.clone())
    } else {
        return Err(crate::sessions::invalid_request(
            "--host is required unless a template sets the host".to_string(),
        ));
    };
    Ok(ResolvedCreate {
        host,
        host_name,
        resolution,
        template_identity,
    })
}

/// The resolution of `farhelm spawn --inherit-agent`: the asking session's
/// own stored launch, as its supervisor filled it in on the way up
/// (`SpawnPlacement::inherited_launch`), in the folder and under the title
/// the CLI gave, on the asking session's own host.
///
/// R-D5BQ2 makes `--inherit-agent` exclusive with every launch flag; the CLI
/// refuses the combination, and so does this, since only a folder and a title
/// may ride beside it. The launch is believed as the supervisor sent it: a
/// spawn acts only on its own host, which the threat model already trusts
/// (R-KA084 accepts that a compromised supervisor could misreport it).
/// An inherited launch bypasses compilation, so check its recorded agent
/// type here. `create_for_agent` still checks the original words and
/// recomputes destination trust before approval.
fn inherited_spawn_resolution(
    views: &[crate::hosts::HostView],
    origin: AgentOrigin,
    edits: &LaunchEditsRequest,
    placement: &farhelm_proto::SpawnPlacement,
) -> anyhow::Result<ResolvedCreate> {
    let Some(launch) = placement.inherited_launch.as_deref().cloned() else {
        return Err(crate::sessions::invalid_request(
            "the asking session's supervisor did not supply the launch to inherit".to_string(),
        ));
    };
    let farhelm_proto::launcher::TemplateFields {
        destination, name, ..
    } = &edits.edits;
    let only_folder_and_title = farhelm_proto::launcher::TemplateFields {
        destination: destination.clone(),
        name: name.clone(),
        ..Default::default()
    };
    if !edits.templates.is_empty()
        || edits.edits != only_folder_and_title
        || edits.host.is_some()
        || edits.conversation.is_some()
    {
        return Err(crate::sessions::invalid_request(
            "--inherit-agent is exclusive with every launch flag and template".to_string(),
        ));
    }
    let Some(farhelm_proto::launcher::TemplateDestination::Folder(cwd)) = destination.clone()
    else {
        return Err(crate::sessions::invalid_request(
            "farhelm spawn --inherit-agent needs --cwd".to_string(),
        ));
    };
    let Some(host_name) = views
        .iter()
        .find(|view| view.id == origin.host)
        .map(|view| view.name.clone())
    else {
        return Err(crate::sessions::no_such_host(origin.host));
    };
    crate::sessions::require_reusable_launch(
        &launch,
        "drop --inherit-agent and choose another --agent or a --command",
    )?;
    Ok(ResolvedCreate {
        host: origin.host,
        host_name,
        resolution: crate::agent_launch::Resolution {
            prompt: None,
            cwd,
            github_repo: None,
            launch,
            agent_wrapper_supplied: placement
                .inherited_launch
                .as_deref()
                .and_then(|launch| launch.agent_selection())
                .is_some_and(|selection| selection.wrapper_prefix.is_some()),
            title: name.clone(),
            title_kind: name
                .as_ref()
                .map(|_| farhelm_proto::launcher::TemplateNameKind::Fixed),
            template_host: None,
        },
        template_identity: None,
    })
}

/// The resolved launch and its context for the approval card and YOLO rule.
/// A named start travels separately so the guard checks the reusable command
/// while the card shows exactly what this invocation runs.
struct LaunchApproval {
    /// The exact message this card approves, separate from reusable commands.
    prompt: Option<String>,
    verb: LaunchVerb,
    host: HostId,
    /// Every source stays on the origin too. Creates have no source; clone
    /// resolves its source host separately from its destination before asking.
    source_on_origin_host: bool,
    host_name: String,
    cwd: String,
    /// GitHub repository for the source-qualified card row; absent for folders and clones.
    repo: Option<String>,
    title: Option<String>,
    launch: farhelm_proto::SessionLaunch,
    agent_wrapper_supplied: bool,
    source: Option<farhelm_proto::approvals::ApprovalSession>,
}

/// Retain the host connection observed at approval and any explicit wrapper consent through dispatch.
struct ApprovedLaunch {
    target_incarnation: Option<u64>,
    wrapper_approved: bool,
}

/// The gate in front of every new session an agent asks for: the agent YOLO
/// rule, then the user's approval, then the rule, the request's own
/// connection and the target host's connection all rechecked for the time the
/// user took. The create path applies the rule once more at dispatch
/// (`sessions::do_create_session`).
///
/// The YOLO rule comes first so the user is never asked to approve something
/// the target host's own setting rules out (`yolo_guard::check_agent_wrapper`), and
/// again after the approval, because the setting can change during the wait
/// (R-KMZV5: the rule is applied again when the user approves). The origin
/// recheck is [`approved`]'s. The wrapper bit is true only after the special
/// wrapper card's Allow; the final dispatch needs it because a host's command
/// shortcut can approve an ordinary card without ever showing one.
async fn approve_launch(
    state: &AppState,
    origin: AgentOrigin,
    asking_session: &str,
    approval: LaunchApproval,
    named_start: Option<&farhelm_proto::NamedConversationStart>,
) -> anyhow::Result<ApprovedLaunch> {
    let wrapper_card = matches!(
        crate::yolo_guard::check_agent_wrapper(
            state,
            approval.host,
            &approval.launch,
            approval.agent_wrapper_supplied,
        )
        .await?,
        crate::yolo_guard::AgentVerdict::ApprovalRequired
    );
    let host = approval.host;
    let own_host_session_action = host == origin.host && approval.source_on_origin_host;
    let launch = approval.launch.clone();
    let agent_wrapper_supplied = approval.agent_wrapper_supplied;
    // The target as the card names it: the connection serving its registry
    // row now. A row can be retargeted or adopt a new install while the user
    // takes their time, and the approval was for the machine on the card.
    let target_before = state.manager.status(host).map(|status| status.incarnation);
    let LaunchApproval {
        prompt,
        verb,
        host_name,
        cwd,
        repo,
        title,
        launch: mut approved_launch,
        source,
        ..
    } = approval;
    let action = if let Some(named) = named_start {
        // Only the card gets the one-time argv in its launch. The supervisor
        // gets the reusable launch and the named start separately. A direct
        // agent gets the selector over its protocol, so argv alone can hide it.
        if let farhelm_proto::SessionLaunch::Agent { start, .. } = &mut approved_launch {
            start.clone_from(&named.argv);
        }
        ApprovalAction::LaunchWithConversation {
            conversation: named.conversation.clone(),
            agent_wrapper: wrapper_card,
            prompt,
            verb,
            host_name,
            cwd,
            repo,
            title,
            launch: approved_launch,
            source,
        }
    } else if wrapper_card {
        ApprovalAction::LaunchWithAgentWrapper {
            prompt,
            verb,
            host_name,
            cwd,
            repo,
            title,
            launch: approved_launch,
            source,
        }
    } else {
        match prompt {
            Some(prompt) => ApprovalAction::LaunchWithPrompt {
                prompt,
                verb,
                host_name,
                cwd,
                repo,
                title,
                launch: approved_launch,
                source,
            },
            None => ApprovalAction::Launch {
                verb,
                host_name,
                cwd,
                repo,
                title,
                launch: approved_launch,
                source,
            },
        }
    };
    approved(
        state,
        origin,
        asking_session,
        own_host_session_action,
        action,
    )
    .await?;
    if state.manager.status(host).map(|status| status.incarnation) != target_before {
        return Err(anyhow::Error::new(crate::SupervisorError::helm(
            ErrorKind::Unavailable,
            "the target host's connection changed while this request waited for \
                      approval, so nothing was started; retry"
                .to_string(),
        )));
    }
    crate::yolo_guard::check_agent_approved(
        state,
        host,
        &launch,
        agent_wrapper_supplied,
        wrapper_card,
    )
    .await?;
    Ok(ApprovedLaunch {
        target_incarnation: target_before,
        wrapper_approved: wrapper_card,
    })
}

/// Approve a message using the target's current display facts and pinned owner.
///
/// Attachment and shield facts are informational snapshots. The connection is
/// not: approval cannot carry over to a replacement host connection. Delivery
/// uses the original client after checking the route again, while eligibility
/// and the input lifecycle remain the owning supervisor's responsibility.
async fn agent_prompt(
    state: &AppState,
    origin: AgentOrigin,
    asking: &str,
    target: &SessionKey,
    prompt: &str,
) -> anyhow::Result<AgentReply> {
    let (claim, client) = crate::sessions::route_active_session(state, target).await?;
    let (shown, attached) = client
        .prompt_target_info(&target.session_id)
        .await
        .context(ReadOnlyPhase("reading the session to prompt"))?;
    crate::sessions::refuse_retired_source(&shown)?;
    let snapshot =
        state.manager.snapshots().into_iter().find(|snapshot| {
            snapshot.id == claim.host && snapshot.incarnation == claim.incarnation
        });
    let Some(snapshot) = snapshot.filter(|_| shown.id == target.session_id) else {
        return Err(anyhow::Error::new(crate::SupervisorError::helm(
            ErrorKind::Unavailable,
            "Farhelm cannot confirm the target session's current owner, so no prompt was sent; retry".to_string(),
        )));
    };
    let action = ApprovalAction::Prompt {
        target: farhelm_proto::approvals::ApprovalSession {
            id: SessionRef::new(&claim.entry_uuid, &target.session_id)?.to_string(),
            title: Some(shown.title),
            host_name: Some(snapshot.display_name()),
            launch_kind: None,
        },
        launch: shown.launch,
        screen_yolo: shown.screen_yolo,
        attached,
        prompt: prompt.to_string(),
    };
    // Prompt is deliberately outside the own-host grant, even if re-enabled.
    approved(state, origin, asking, false, action).await?;
    let (current_claim, current_client) =
        crate::sessions::route_active_session(state, target).await?;
    if current_claim.host != claim.host
        || current_claim.incarnation != claim.incarnation
        || current_client.connection_id() != client.connection_id()
    {
        return Err(anyhow::Error::new(crate::SupervisorError::helm(
            ErrorKind::Unavailable,
            "the target host's connection changed while this request waited for approval, so no prompt was sent; retry".to_string(),
        )));
    }
    client.prompt_session(&target.session_id, prompt).await?;
    Ok(AgentReply::Prompted {})
}

/// A fresh Stop target can be routable before its row reaches the helm's
/// cache. Read its exact ID on the pinned connection for the card's wording.
/// A failed or slow read leaves the description unknown. Wording alone
/// cannot hold the agent's mutation fence for the life of the connection.
async fn describe_stop_target(
    state: &AppState,
    target: &SessionKey,
    entry_uuid: &str,
    client: &crate::SupervisorClient,
) -> ApprovalSession {
    let cached = state
        .store
        .cached_session(target.host, &target.session_id)
        .await
        .ok()
        .flatten();
    let info = match cached {
        Some(info) => Some(info),
        None => client
            .list_sessions_for_description(std::time::Duration::from_secs(2))
            .await
            .and_then(|listing| {
                listing
                    .sessions
                    .into_iter()
                    .find(|info| info.id == target.session_id)
            }),
    };
    crate::approvals::describe_session_with_info(state, target, entry_uuid, info.as_ref()).await
}

/// Bind an approved deletion to one target snapshot. The supervisor checks
/// this guard again under its lifecycle claim; a restarted agent or new tab
/// cannot gain destructive consent while the approval card waits.
///
/// A confined origin's deletion is session-only: the target shares the
/// asker's environment, which therefore keeps at least the asker and must not
/// be destroyed. It uses the supervisor delete Replace uses for its source,
/// which never seals, never the user's environment Delete, which can seal
/// the environment and destroy it.
async fn agent_delete(
    state: &AppState,
    origin: AgentOrigin,
    scope: AgentScope,
    asking: &str,
    target: &SessionKey,
    stop_if_running: bool,
) -> anyhow::Result<AgentReply> {
    let (claim, client) = crate::sessions::route_session(state, target).await?;
    let listing = client
        .list_sessions()
        .await
        .context(ReadOnlyPhase("reading the session to delete"))?;
    let shown = listing.sessions.iter().find(|info| info.id == target.session_id).ok_or_else(|| {
        anyhow::Error::new(crate::SupervisorError::helm(
            ErrorKind::Unavailable,
            "Farhelm cannot read the target session's running state, so nothing was deleted; retry after refreshing the session listing".to_string(),
        ))
    })?;
    let guard = agent_delete_guard(shown, stop_if_running).map_err(|message| {
        anyhow::Error::new(crate::SupervisorError::helm(ErrorKind::Conflict, message))
    })?;
    let action = ApprovalAction::Delete {
        target: crate::approvals::describe_session_with_info(
            state,
            target,
            &claim.entry_uuid,
            Some(shown),
        )
        .await,
        guard,
        managed_checkout: Some(shown.working_copy.is_some()),
    };
    approved(state, origin, asking, target.host == origin.host, action).await?;
    let connection = Some(client.connection_id());
    let outcome = match scope {
        AgentScope::Fleet => {
            crate::sessions::do_delete_session(state, target, guard, connection).await
        }
        AgentScope::Environment(_) => {
            crate::sessions::delete_session_within_environment(state, target, guard, connection)
                .await
        }
    }?;
    // The agent may never relay the warning. Save it for the user, but keep
    // the bell ID local to the helm and app.
    if let Some(detail) = outcome.notice.clone() {
        crate::notices::persist_cleanup_notice(state, target.clone(), detail).await;
    }
    Ok(AgentReply::Deleted { outcome })
}

/// The delete card and dispatch share this guard. Unknown status carries
/// the same consent requirement as a program known to be running, and so
/// does a directly integrated agent's Error until its listing shows the
/// agent ended, since until then its process may still run
/// (`SessionInfo::agent_known_ended`). With stop permission the card for a
/// possibly live program explicitly covers all tabs, even when the listing
/// has none (R-9BG71). The card doesn't show Error, so the listing used
/// to prepare it cannot bind consent to a failed run the user never saw.
fn agent_delete_guard(
    info: &farhelm_proto::SessionInfo,
    stop_if_running: bool,
) -> Result<farhelm_proto::DeleteGuard, String> {
    use farhelm_proto::DeleteGuard;
    if info.agent_known_ended() && info.tabs.is_empty() {
        Ok(DeleteGuard::NothingAlive)
    } else if !stop_if_running {
        let program = match ApprovalLaunchKind::of(&info.launch) {
            ApprovalLaunchKind::Agent => "agent",
            ApprovalLaunchKind::Shell => "shell",
            ApprovalLaunchKind::Command
            | ApprovalLaunchKind::Legacy
            | ApprovalLaunchKind::Unknown => "main program",
        };
        Err(format!(
            "the target session's {program} or terminal tabs may still be running; pass --stop-if-running to permit stopping them before deletion"
        ))
    } else if info.agent_known_ended() {
        Ok(DeleteGuard::AgentEnded)
    } else {
        Ok(DeleteGuard::Unconditional)
    }
}

/// Ask the user to approve `action` for `asking_session` (see
/// `approvals::ask`) and, once approved, confirm that the connection the
/// request arrived on is still the one serving its host.
///
/// The recheck is what keeps an approval from carrying over to whatever
/// replaced or re-identified the host while the user took their time
/// (R-YB868: an approval holds only for the connection the request arrived
/// on). It is the same check `handle` makes on the way in.
/// Only covered session verbs may pass a same-host fact; template and host
/// mutations and the dormant prompt path must always pass false.
async fn approved(
    state: &AppState,
    origin: AgentOrigin,
    asking_session: &str,
    own_host_session_action: bool,
    action: ApprovalAction,
) -> anyhow::Result<()> {
    crate::approvals::ask(
        state,
        origin,
        asking_session,
        own_host_session_action,
        action,
    )
    .await?;
    #[cfg(test)]
    state.approvals.hold_at_host_write_gate(origin.host).await;
    if !origin_is_live(state, origin) {
        return Err(anyhow::Error::new(crate::SupervisorError::helm(
            ErrorKind::Unavailable,
            crate::approvals::ORIGIN_GONE_REFUSAL.to_string(),
        )));
    }
    Ok(())
}

/// A session's stored launch as the helm's cache knows it, for a restart
/// card. Read only on the resolved entry, so another entry's equal suffix
/// cannot supply the launch. `None` when the cache does not know the pair.
async fn cached_launch(state: &AppState, key: &SessionKey) -> Option<farhelm_proto::SessionLaunch> {
    state
        .store
        .cached_session(key.host, &key.session_id)
        .await
        .ok()?
        .map(|info| info.launch)
}

/// The per-attempt inputs of an agent create's dispatch, beside its
/// resolution.
struct AgentCreateDispatch {
    /// Compiled after trust resolution so the displayed argv and the dispatched argv agree.
    named_start: Option<farhelm_proto::NamedConversationStart>,
    intent_key: Option<String>,
    spawned: bool,
    /// What the target matches a keyed retry by; see
    /// [`LaunchEditsRequest::request_fingerprint`].
    request_fingerprint: Option<String>,
    /// The destination connection that resolved a trusted path or supplied the approval's target.
    /// Its replacement cannot inherit that approval.
    expected_incarnation: Option<u64>,
    agent_wrapper_supplied: bool,
    wrapper_approved: bool,
}

/// The refusal for a create whose host came from a template, when the
/// connection it would be sent on reaches a different installation than the
/// one the template names; `None` when it may go ahead.
///
/// Compared against the claim taken with the client, which is the identity
/// of the connection the create would actually travel on, so a row pointed
/// at another machine, and its new installation adopted, after resolution
/// cannot carry the create to the replacement machine. A connection whose identity is
/// unknown is refused too: it is not shown to be the template's install.
fn template_host_moved(
    template_identity: Option<&str>,
    claim: &crate::manager::SessionClaim,
    host_name: &str,
) -> Option<anyhow::Error> {
    let expected = template_identity?;
    if claim.identity.as_deref() == Some(expected) {
        return None;
    }
    Some(anyhow::Error::new(crate::SupervisorError::helm(
        ErrorKind::Conflict,
        format!(
            "the host {host_name} that the template names now reaches a different Farhelm \
             installation than the one the template was made for, so nothing was created; \
             check that host in the host list, or name a host with --host"
        ),
    )))
}

/// Send the launch whose workspace policy was fixed before approval.
/// Destination and template checks remain dispatch-time checks; a resolved
/// trust policy does not make either connection observation current forever.
async fn dispatch_agent_create(
    state: &AppState,
    origin: AgentOrigin,
    asking_session: &str,
    resolved: ResolvedCreate<TrustResolvedLaunch>,
    dispatch: AgentCreateDispatch,
) -> anyhow::Result<AgentReply> {
    // The claim and the client come from ONE read, which is what lets every
    // write the create goes on to make revalidate against the connection it
    // was actually sent on (see `sessions::host_client`).
    let (claim, client) = crate::sessions::host_client(state, resolved.host)?;
    crate::precondition::incarnation_holds(&claim, dispatch.expected_incarnation)?;
    let host_name = resolved.host_name.as_str();
    if let Some(refusal) =
        template_host_moved(resolved.template_identity.as_deref(), &claim, host_name)
    {
        return Err(refusal);
    }
    // Use the resolved host name and keep the supervisor's asking-session
    // ID legible without allowing it to change the log's presentation.
    info!(
        asking = escape_for_log(asking_session).as_str(),
        host = host_name,
        verb = "create",
        "an agent is creating a session"
    );
    let resolution = resolved.resolution;
    let session = on_host(
        crate::sessions::do_create_session(
            state,
            &claim,
            &client,
            crate::sessions::CreateSpec {
                bulk_replace: None,
                prompt: resolution.prompt,
                named_start: dispatch.named_start,
                cwd: resolution.cwd,
                mode: resolution.launch,
                title: resolution.title,
                cols: crate::sessions::default_cols(),
                rows: crate::sessions::default_rows(),
                intent_key: dispatch.intent_key,
                // Managed destinations take the claim-bound fresh pipeline
                // before this ordinary folder/spawn dispatch.
                github_checkout: None,
                origin: crate::sessions::CreateOrigin::Agent {
                    agent_wrapper_supplied: dispatch.agent_wrapper_supplied,
                    wrapper_approved: dispatch.wrapper_approved,
                },
                // `create` names a directory and a launch rather than a
                // session, so no answer of the target's is forbidden — a
                // keyed replay is the caller's own earlier create coming
                // back, which is what the key is for. Contrast
                // `clone_for_agent`, whose replay can be the ASKING session.
                accept_result: None,
                // Never an agent's to give: `approve_launch` applied the
                // agent YOLO rule, which refuses everything this override
                // would let through on a host that asks.
                confirm_yolo: false,
                settings_from_source: false,
                // An agent's create never teaches the user's launch memory.
                custom_registration: None,
                spawned: dispatch.spawned,
                request_fingerprint: dispatch.request_fingerprint,
            },
        )
        .await,
        host_name,
    )?;
    Ok(agent_created_reply(
        state,
        &claim,
        session,
        origin.host,
        asking_session,
    ))
}

/// One `template create` or `template edit`, moved out of [`AgentVerb`].
struct TemplateWrite {
    /// An edit can remove a setting (R-WVMVV). Creates always leave
    /// this empty, since there's no saved value to remove.
    clear: TemplateFieldClear,
    name: String,
    fields: farhelm_proto::launcher::TemplateFields,
    /// The host to pin the template to, by display name.
    host: Option<String>,
    /// Binding edits live in fleet preferences, outside composable template
    /// fields, but share this write's single approval card.
    shortcuts: TemplateShortcutEdit,
    /// `create` refuses an existing name; `edit` refuses a missing one.
    create: bool,
}

/// Resolve a shortcut edit against the same fleet snapshot the card will
/// describe. The store later compares that whole snapshot before committing,
/// so a move cannot silently take a binding changed during the wait.
fn apply_template_shortcuts(
    name: &str,
    fields: &farhelm_proto::launcher::TemplateFields,
    edit: &TemplateShortcutEdit,
    create: bool,
    before: &TemplateBindings,
) -> Result<(TemplateBindings, Option<TemplateShortcutCard>), String> {
    if create
        && (edit.quick_launch == Some(false)
            || matches!(edit.key.as_ref(), Some(TemplateKeyEdit::Clear)))
    {
        return Err("a new template has no shortcut to clear; use --quick-launch or --key".into());
    }
    let mut after = before.clone();
    let quick_launch = match edit.quick_launch {
        Some(true) => {
            if before.quick_launch.as_deref() == Some(name) {
                None
            } else {
                after.quick_launch = Some(name.to_string());
                Some(QuickLaunchCard::Set {
                    moved_from: before.quick_launch.clone(),
                })
            }
        }
        Some(false) => {
            if before.quick_launch.as_deref() != Some(name) {
                return Err(format!(
                    "cannot clear ⚡ from {name:?}: it is on {}",
                    before.quick_launch.as_deref().unwrap_or("no template")
                ));
            }
            after.quick_launch = None;
            Some(QuickLaunchCard::Clear)
        }
        None => None,
    };
    // An edit can make an already-marked template unusable without mentioning
    // the mark. Keep the same eligibility rule for the stored result.
    if after.quick_launch.as_deref() == Some(name)
        && !farhelm_proto::launcher::quick_launch_eligible(fields)
    {
        return Err(
            "⚡ needs a built-in or registered custom agent for an agent launch, or a nonblank command for a command launch"
                .into(),
        );
    }
    let current_key = before
        .keys
        .iter()
        .find_map(|(key, owner)| (owner == name).then(|| key.clone()));
    let key = match &edit.key {
        Some(TemplateKeyEdit::Set(next)) => {
            if !matches!(
                next.as_str(),
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "0"
            ) {
                return Err("--key must be one digit, 1–9 or 0".into());
            }
            if current_key.as_deref() == Some(next.as_str()) {
                None
            } else {
                let moved_from = before
                    .keys
                    .get(next)
                    .filter(|owner| *owner != name)
                    .cloned();
                after.keys.retain(|_, owner| owner != name);
                after.keys.insert(next.clone(), name.to_string());
                Some(TemplateKeyCard::Set {
                    key: next.clone(),
                    replaced_key: current_key,
                    moved_from,
                })
            }
        }
        Some(TemplateKeyEdit::Clear) => {
            let Some(old) = current_key else {
                return Err(format!(
                    "cannot clear a number key from {name:?}: it holds none"
                ));
            };
            after.keys.retain(|_, owner| owner != name);
            Some(TemplateKeyCard::Clear { key: old })
        }
        None => None,
    };
    let card = (quick_launch.is_some() || key.is_some())
        .then_some(TemplateShortcutCard { quick_launch, key });
    Ok((after, card))
}

/// `template create` and `template edit`: build the template the write would
/// store, show the whole of it on a card, and store it through the GUI
/// editor's own path (`templates::store_template`) once the user approves.
///
/// The host is named by display name and written as that host's recorded
/// install identity, which is how every template names a host; a `host` field
/// in the request itself is refused, so an agent cannot pin a template to an
/// install the helm did not resolve. Validate the whole result of an edit
/// (R-WVMVV), even one changing only a shortcut. Keep the raw stored fields
/// for the comparison after approval so that a concurrent edit invalidates
/// the card even if it made the same repair.
async fn write_template_for_agent(
    state: &Arc<AppState>,
    origin: AgentOrigin,
    asking_session: &str,
    write: TemplateWrite,
) -> anyhow::Result<AgentReply> {
    let TemplateWrite {
        clear,
        name,
        mut fields,
        host,
        shortcuts,
        create,
    } = write;
    // Edits cannot rename, so historical names the new-name rule refuses
    // remain editable (R-Y9CTY). The store's shape check also stays permissive
    // for the GUI's delete undo.
    if create {
        farhelm_proto::launcher::check_new_template_name(&name)
            .map_err(crate::sessions::invalid_request)?;
    }
    if fields.host.is_some() {
        return Err(crate::sessions::invalid_request(
            "name the template's host with --host, by the name farhelm agent hosts shows"
                .to_string(),
        ));
    }
    if fields.launch_target().is_some() {
        return Err(recipe_template_refusal());
    }
    if !create
        && fields == farhelm_proto::launcher::TemplateFields::default()
        && host.is_none()
        && shortcuts.is_empty()
        && clear.is_empty()
    {
        return Err(crate::sessions::invalid_request(
            "give at least one field to change or clear".to_string(),
        ));
    }
    // A reset (--model default, for example) still sets a field. Enforce
    // the CLI's conflicts here too, since a request can bypass clap.
    for (remove, set, field) in [
        (clear.model, fields.model.is_some(), "model"),
        (clear.effort, fields.effort.is_some(), "effort"),
        (
            clear.permissions,
            fields.permissions.is_some() || fields.permission_flags.is_some(),
            "permissions",
        ),
        (clear.prompt, fields.prompt.is_some(), "prompt"),
    ] {
        if remove && set {
            return Err(crate::sessions::invalid_request(format!(
                "choose either --{field} or --clear-{field}"
            )));
        }
    }
    // Plain Restart runs the resume command without another check
    // (R-PSRNR). Require an answer even when the agent repeats a saved
    // command or gives only a resume command for stacking (R-HC4R4).
    if fields.yolo.is_none() {
        if fields.command.is_some() {
            return Err(crate::sessions::invalid_request(
                "--command needs --yolo or --no-yolo".to_string(),
            ));
        }
        let gives_resume_command = matches!(
            &fields.resume_command,
            Some(Some(resume)) if !resume.trim().is_empty()
        );
        if gives_resume_command {
            // An agent taught by an earlier release that --resume-command
            // goes alone has only this message to go by (R-ZZXEG).
            return Err(crate::sessions::invalid_request(
                "--resume-command needs --yolo or --no-yolo. That choice covers the template's \
                 command too, if set. Use --yolo if either bypasses safety checks"
                    .to_string(),
            ));
        }
    }
    let mut host_name = None;
    if let Some(host) = host {
        let (id, name) = resolve_host(state, origin, host).await?;
        let identity = crate::hosts::host_views(state)
            .await?
            .into_iter()
            .find(|view| view.id == id)
            .and_then(|view| view.identity);
        let Some(identity) = identity else {
            return Err(crate::sessions::invalid_request(format!(
                "{name} has not reported an install yet, so a template cannot name it; retry \
                 once it has connected"
            )));
        };
        fields.host = Some(identity);
        host_name = Some(name);
    }
    if let Some(Some(id)) = &fields.custom_agent {
        let registered = state.store.custom_agents().await?;
        if !registered.iter().any(|agent| agent.id == *id) {
            return Err(crate::custom_agents::unknown_agent(id, &registered));
        }
    }
    let before = find_template(state, &name).await?;
    let mut template = match (&before, create) {
        (Some(_), true) => {
            return Err(anyhow::Error::new(crate::SupervisorError::helm(
                ErrorKind::Conflict,
                format!(
                    "a template named {name:?} already exists; change it with farhelm agent \
                     template edit"
                ),
            )));
        }
        (None, false) => return Err(no_such_template(&name)),
        (None, true) => farhelm_proto::launcher::LaunchTemplate {
            name,
            fields: with_launch_kind(fields),
        },
        (Some(existing), false) => {
            use farhelm_proto::launcher::LauncherKind;

            // Check the old choices before a clear can erase the only
            // evidence of a legacy template's launch kind (R-4BFBR).
            // A command template that already has stray agent settings
            // can still be repaired by removing them.
            let old = &existing.fields;
            let adds_command =
                fields.sets_command_fields() || fields.kind == Some(LauncherKind::Command);
            let agent_choices = old.sets_agent_only_fields()
                && old.kind.or(old.implied_kind()) == Some(LauncherKind::Agent);
            if matches!((old.kind, fields.kind), (Some(was), Some(now)) if was != now)
                || (adds_command && agent_choices)
            {
                return Err(changes_launch_kind(&name));
            }
            farhelm_proto::launcher::LaunchTemplate {
                name,
                fields: merge_template_fields(old.clone(), fields, clear),
            }
        }
    };
    template.fields.trim_model();
    if mixes_launch_kinds(&template.fields) {
        // An old command template can have stray agent settings. Its
        // command is hidden from the agent (R-W5QJT), so point to the
        // repair that preserves it when the edit can clear every leftover.
        let fields = &template.fields;
        if before
            .as_ref()
            .is_some_and(|old| mixes_launch_kinds(&old.fields))
            && fields.kind != Some(farhelm_proto::launcher::LauncherKind::Agent)
            && fields.wrapper_prefix.is_none()
            && fields.container.is_none()
        {
            let flags = [
                (fields.model.is_some(), "--clear-model"),
                (fields.effort.is_some(), "--clear-effort"),
                (
                    fields.permissions.is_some() || fields.permission_flags.is_some(),
                    "--clear-permissions",
                ),
                (fields.prompt.is_some(), "--clear-prompt"),
            ]
            .into_iter()
            .filter_map(|(set, flag)| set.then_some(flag))
            .collect::<Vec<_>>();
            return Err(crate::sessions::invalid_request(format!(
                "A command template cannot keep agent-only settings. Remove them with {}",
                flags.join(" ")
            )));
        }
        return Err(changes_launch_kind(&template.name));
    }
    // Even --no-quick-launch writes the merged template. An agent edit
    // cannot unset a saved declaration, and changing it alone would give
    // the same command another program's integration.
    //
    // The last sentence spares a second refusal round: removing only the
    // declaration saves, because save checks leave assembled-launch
    // placeholders to launch admission (R-1EEKC) so stacking templates can
    // stay partial. A command that then runs on its own is refused at launch
    // while it keeps `{farhelm_args}` or a resume command, since both need a
    // declared agent type (R-4Y697, R-2XND9).
    if let Some(agent) = template.fields.agent
        && agent.is_retired()
    {
        return Err(crate::sessions::invalid_request(format!(
            "{} is no longer offered. Choose another --agent for an Agent template. \
             For a command, omit --agent on create or remove the saved agent type in the Templates dialog. \
             If that command will run on its own without an agent type, also remove {{farhelm_args}} and any \
             resume command; a template meant only for stacking can keep them.",
            agent.display_name()
        )));
    }
    // Shape stops at its first error, which can itself be a model or
    // effort error. Give the agent every remedy together first.
    let catalog = crate::launches::launcher_catalog();
    let issues =
        farhelm_proto::launcher::check_template_save_values(&template.fields, Some(&catalog));
    if !issues.is_empty() {
        let remedies = issues
            .into_iter()
            .map(|issue| template_save_remedy(issue, create, &template.fields, &catalog))
            .collect::<Vec<_>>();
        return Err(crate::sessions::invalid_request(remedies.join(". ")));
    }
    farhelm_proto::launcher::check_template_shape(&template)
        .map_err(crate::sessions::invalid_request)?;
    let before_bindings = TemplateBindings::from_preferences(&state.store.preferences().await?);
    let (desired_bindings, shortcut_card) = apply_template_shortcuts(
        &template.name,
        &template.fields,
        &shortcuts,
        create,
        &before_bindings,
    )
    .map_err(crate::sessions::invalid_request)?;
    let shown_host = match (&host_name, &template.fields.host) {
        (Some(name), _) => Some(name.clone()),
        (None, Some(identity)) => template_host_name(state, identity).await,
        (None, None) => None,
    };
    let changes_bindings = shortcut_card.is_some();
    let action = if let Some(shortcuts) = shortcut_card {
        ApprovalAction::TemplateWriteWithShortcuts {
            name: template.name.clone(),
            replaces_existing: !create,
            fields: template.fields.clone(),
            host_name: shown_host.clone(),
            shortcuts,
        }
    } else {
        ApprovalAction::TemplateWrite {
            name: template.name.clone(),
            replaces_existing: !create,
            fields: template.fields.clone(),
            host_name: shown_host.clone(),
        }
    };
    approved(state, origin, asking_session, false, action).await?;
    info!(
        asking = escape_for_log(asking_session).as_str(),
        template = escape_for_log(&template.name).as_str(),
        "an agent is writing a launch template"
    );
    // The write lands only on the template the card was built from: another
    // agent's create of the same name, or a GUI edit made while the card
    // waited, refuses this one instead of being overwritten by it.
    let expected_template = before.map(|t| Box::new(t.fields));
    let unchanged = if changes_bindings {
        crate::templates::Precondition::UnchangedWithBindings {
            template: expected_template,
            expected: before_bindings,
            desired: desired_bindings,
        }
    } else {
        crate::templates::Precondition::Unchanged(expected_template)
    };
    let Some(template) = crate::templates::store_template(state, template, unchanged).await? else {
        return Err(if changes_bindings {
            template_or_shortcuts_changed()
        } else {
            template_changed()
        });
    };
    let bindings = TemplateBindings::from_preferences(&state.store.preferences().await?);
    let mut listed = farhelm_proto::AgentTemplate::listed(&template, shown_host);
    listed.quick_launch = bindings.quick_launch.as_deref() == Some(template.name.as_str());
    listed.key = bindings
        .keys
        .iter()
        .find_map(|(key, owner)| (owner == &template.name).then(|| key.clone()));
    Ok(AgentReply::TemplateWritten {
        template: Box::new(listed),
    })
}

/// `template delete`: show the template as it is on a card, and remove it
/// through the GUI's own path once the user approves, unless it changed
/// during the wait.
async fn delete_template_for_agent(
    state: &Arc<AppState>,
    origin: AgentOrigin,
    asking_session: &str,
    name: String,
) -> anyhow::Result<AgentReply> {
    let Some(existing) = find_template(state, &name).await? else {
        return Err(no_such_template(&name));
    };
    let host_name = match &existing.fields.host {
        Some(identity) => template_host_name(state, identity).await,
        None => None,
    };
    approved(
        state,
        origin,
        asking_session,
        false,
        ApprovalAction::TemplateDelete {
            name: name.clone(),
            fields: existing.fields.clone(),
            host_name,
        },
    )
    .await?;
    info!(
        asking = escape_for_log(asking_session).as_str(),
        template = escape_for_log(&name).as_str(),
        "an agent is deleting a launch template"
    );
    // Only the definition the card showed is deleted; one that changed or
    // went away while the card waited is reported as changed.
    let unchanged = crate::templates::Precondition::Unchanged(Some(Box::new(existing.fields)));
    if !crate::templates::remove_template(state, name, unchanged).await? {
        return Err(template_changed());
    }
    Ok(AgentReply::TemplateDeleted {})
}

// ---------------------------------------------------------------------------
// Host add, edit and remove
//
// All three verbs affect the helm's registry, so each needs the user's Allow
// (`ApprovalAction::requires_direct_allow`); the requesting host's command
// shortcut and Always allow cannot stand in for it. Add continues through
// the ordinary GUI discovery/setup flow. Edit and remove use the settings
// dialog's and hosts panel's own writes, so those paths cannot drift.
// Their card expectations are compared under the write locks: a host that
// changed while approval waited is refused, without a gap in which a GUI
// write could change the values after that comparison.
// ---------------------------------------------------------------------------

/// Accept only the edited destination whose answer passed the final origin
/// check. The receipt is the last fallible approval step, with no await or
/// origin veto after it: a successful answer POST permits the GUI to probe.
/// Discovery and setup still belong to the ordinary GUI flow, not this relay.
///
/// `tailscale` is the agent's request and only seeds the card and dialog;
/// the reply reports the user's answered choice, which may differ.
async fn host_add_for_agent(
    state: &AppState,
    origin: AgentOrigin,
    asking_session: &str,
    destination: String,
    alias: Option<String>,
    tailscale: bool,
) -> anyhow::Result<AgentReply> {
    let answer = crate::approvals::ask_with_answer(
        state,
        origin,
        asking_session,
        false,
        ApprovalAction::HostAdd {
            destination,
            alias,
            tailscale,
        },
    )
    .await?;
    let crate::approvals::Allowed::HostAdd {
        destination,
        tailscale,
        receipt,
    } = answer
    else {
        anyhow::bail!("host add requires its edited destination answer");
    };
    #[cfg(test)]
    state.approvals.hold_at_host_write_gate(origin.host).await;
    if !origin_is_live(state, origin) {
        return Err(anyhow::Error::new(crate::SupervisorError::helm(
            ErrorKind::Unavailable,
            crate::approvals::ORIGIN_GONE_REFUSAL.to_string(),
        )));
    }
    receipt
        .send(())
        .map_err(|_| anyhow::anyhow!("the host add answer was withdrawn"))?;
    Ok(AgentReply::HostAddAccepted {
        destination,
        tailscale,
    })
}

/// One `host edit` verb's fields, moved out of [`AgentVerb`] so the handler
/// arm stays a dispatch.
struct HostEditRequest {
    /// The display name, resolved as `--host` is for `create`.
    host: String,
    alias: Option<HostAliasEdit>,
    icon: Option<HostIcon>,
    color: Option<HostColor>,
}

/// `host edit`: show each field the request would change, old and new, on a
/// card that needs the user's own Allow, then write the approved fields
/// through the settings dialog's own writes and nothing else.
///
/// The alias is canonicalized before the card by the rule its route stores
/// it with, so the card shows the value that will be stored. Only an alias
/// that fails that rule's shape checks (control characters, length; a
/// whitespace-only alias means none) is refused without a card. A collision
/// with another host's name is not checked here: the card is shown, and the
/// alias write after the Allow refuses it with nothing changed, since the
/// alias is written before the appearance. A request whose
/// fields all already have the asked values is refused as having nothing
/// to change, without a card: no edit ever succeeds without an explicit
/// Allow, so an agent cannot take a success for an approval.
///
/// After the Allow, the write is [`crate::hosts::edit_identity_checked`]:
/// under the locks the settings dialog's writers take, it refuses the edit
/// with nothing changed if the host's destination, or a field the card
/// showed changing, is no longer what the card showed, and otherwise writes
/// the approved fields while still holding them. A field the request leaves
/// alone keeps whatever the GUI wrote last, even a change made after the
/// Allow.
async fn edit_host_for_agent(
    state: &AppState,
    origin: AgentOrigin,
    asking_session: &str,
    request: HostEditRequest,
) -> anyhow::Result<AgentReply> {
    let (host, host_name) = resolve_host(state, origin, request.host).await?;
    let row = crate::hosts::registry_row(state, host).await?;
    let alias = match request.alias {
        None => None,
        Some(HostAliasEdit::Clear) => Some(None),
        Some(HostAliasEdit::Set(alias)) => {
            Some(crate::store::validate_alias(Some(&alias)).map_err(anyhow::Error::new)?)
        }
    };
    let alias = alias
        .filter(|new| *new != row.alias)
        .map(|new| HostFieldChange {
            old: row.alias.clone(),
            new,
        });
    let icon = request
        .icon
        .filter(|new| *new != row.icon)
        .map(|new| HostFieldChange { old: row.icon, new });
    let color = request
        .color
        .filter(|new| *new != row.color)
        .map(|new| HostFieldChange {
            old: row.color,
            new,
        });
    if alias.is_none() && icon.is_none() && color.is_none() {
        return Err(crate::sessions::invalid_request(format!(
            "{host_name} already has the requested alias, icon and color, so there is nothing \
             to change"
        )));
    }
    approved(
        state,
        origin,
        asking_session,
        false,
        ApprovalAction::HostEdit {
            host_name,
            destination: row.destination.clone(),
            alias: alias.clone(),
            icon: icon.clone(),
            color: color.clone(),
        },
    )
    .await?;
    info!(
        asking = escape_for_log(asking_session).as_str(),
        host, "an agent is changing a host's alias, icon or color"
    );
    let edit = crate::hosts::IdentityEdit {
        alias: alias.as_ref().map(|change| change.new.clone()),
        icon: icon.as_ref().map(|change| change.new),
        color: color.as_ref().map(|change| change.new),
    };
    crate::hosts::edit_identity_checked(state, host, edit, |now| {
        let unchanged = now.destination == row.destination
            && alias.as_ref().is_none_or(|change| now.alias == change.old)
            && icon.as_ref().is_none_or(|change| now.icon == change.old)
            && color.as_ref().is_none_or(|change| now.color == change.old);
        if unchanged {
            Ok(())
        } else {
            Err(host_changed("nothing was changed"))
        }
    })
    .await?;
    edited_host_reply(state, host, origin.host).await
}

/// `host remove`: forget a host exactly as the GUI's remove does, once the
/// user allows it on a card that needs their own Allow.
///
/// Two hosts are refused without a card. This machine gets the remove
/// route's own refusal for the local row ([`HostStoreError::LocalHostImmutable`]),
/// raised here before the card rather than by the route after it, so the
/// user is never asked to approve what cannot happen. The asking session's
/// own host is refused for the reason a session cannot delete itself:
/// removing it stops the connection this request is waiting on, mid-request.
///
/// After the Allow, the removal is [`crate::hosts::remove_host_checked`]:
/// with the GUI's refusal of a host busy with a setup, update or uninstall,
/// and refused with nothing removed if the host was retargeted since the
/// card, which named the old destination. That comparison is made under the
/// lock every retarget holds, so a retarget cannot slip in after it.
///
/// [`HostStoreError::LocalHostImmutable`]: crate::store::HostStoreError::LocalHostImmutable
async fn remove_host_for_agent(
    state: &AppState,
    origin: AgentOrigin,
    asking_session: &str,
    name: String,
) -> anyhow::Result<AgentReply> {
    let (host, host_name) = resolve_host(state, origin, name).await?;
    let row = crate::hosts::registry_row(state, host).await?;
    if row.kind == crate::store::HostKind::Local {
        return Err(anyhow::Error::new(
            crate::store::HostStoreError::LocalHostImmutable,
        ));
    }
    // Removing such a host deletes the machine behind it, files and sessions
    // included. An agent can ask for a new sandbox or container (R-VZRF9) but
    // never delete one (R-7S8S4, R-2YMN1), so this is refused before any card
    // rather than offered as an ordinary removal the card would misdescribe.
    if row.kind.removal_deletes_machine() {
        return Err(crate::sessions::invalid_request(
            crate::environment::agent_removal_refusal(&host_name, row.kind.environment_provider()),
        ));
    }
    if host == origin.host {
        return Err(crate::sessions::invalid_request(
            "a session cannot remove its own host: that would cut the connection this request \
             is waiting on; ask the user to remove it in Farhelm"
                .to_string(),
        ));
    }
    let destination = row
        .destination
        .clone()
        .context("an ssh host row has no destination")?;
    approved(
        state,
        origin,
        asking_session,
        false,
        ApprovalAction::HostRemove {
            host_name,
            destination: destination.clone(),
        },
    )
    .await?;
    info!(
        asking = escape_for_log(asking_session).as_str(),
        host, "an agent is removing a host"
    );
    crate::hosts::remove_host_checked(state, host, |now| {
        if now.destination.as_deref() == Some(destination.as_str()) {
            Ok(())
        } else {
            Err(host_changed("it was not removed"))
        }
    })
    .await?;
    Ok(AgentReply::HostRemoved {})
}

/// A host edit's answer: the host as the agent listing now shows it, so the
/// caller sees the display name an alias change gave it.
async fn edited_host_reply(
    state: &AppState,
    host: HostId,
    asking: HostId,
) -> anyhow::Result<AgentReply> {
    let view = crate::hosts::host_views(state)
        .await?
        .into_iter()
        .find(|view| view.id == host)
        .ok_or_else(|| anyhow::Error::new(crate::store::HostStoreError::HostNotFound(host)))?;
    Ok(AgentReply::HostEdited {
        host: agent_host(&view, asking),
    })
}

/// The refusal for a host that changed while its card waited. `outcome`
/// says what did not happen, in the verb's own words.
fn host_changed(outcome: &str) -> anyhow::Error {
    anyhow::Error::new(crate::SupervisorError::helm(
        ErrorKind::Conflict,
        format!(
            "the host changed while this request waited for approval, so {outcome}; retry to \
             see it as it is now on a new card"
        ),
    ))
}

/// Give a new template the launch kind its choices require, leaving placement-only
/// templates usable under either kind. An agent type beside command fields is
/// the command's declaration; without them it selects an agent launch.
///
/// Explicit kinds stay explicit, and mixed choices are still refused by the
/// caller. This inference runs only on create: an edit must keep the stored
/// template's kind, and no existing template is migrated. Retired trust is
/// discarded before inference so an old client cannot pin a trust-only
/// template to the agent tab or put the discarded choice on an approval card.
fn with_launch_kind(
    mut fields: farhelm_proto::launcher::TemplateFields,
) -> farhelm_proto::launcher::TemplateFields {
    fields.workspace_trust = None;
    fields.kind = fields.kind.or(fields.implied_kind());
    fields
}

/// Give a remedy the requesting verb accepts, without echoing stored
/// text. Omitting a flag on edit would keep the incompatible choice.
/// Use the merged template and the validator's catalog for suggestions
/// so the listed efforts work for the model the template would keep.
fn template_save_remedy(
    issue: farhelm_proto::launcher::TemplateSaveIssue,
    create: bool,
    fields: &farhelm_proto::launcher::TemplateFields,
    catalog: &[farhelm_proto::launcher::LaunchCatalogModel],
) -> String {
    use farhelm_proto::launcher::TemplateSaveIssue::*;
    let remove = |field: &str| {
        if create {
            format!("omit --{field}")
        } else {
            format!("use --clear-{field}")
        }
    };
    let unavailable = |field: &str| {
        format!(
            "This agent type has no --{field} option. Change --agent or {}",
            remove(field)
        )
    };
    let replace =
        |field: &str, reason: &str| format!("For --{field}, {reason}. Otherwise {}", remove(field));
    match issue {
        ModelNotOffered => unavailable("model"),
        BlankModel => replace("model", "give a nonblank model ID"),
        ModelWhitespace => replace("model", "give a model ID without whitespace"),
        OtherAgentsModel(owner) => {
            let why = match owner {
                Some(agent) => format!("Only {} offers this model", agent.display_name()),
                None => "Only other agents offer this model".to_string(),
            };
            format!(
                "{why}. {}",
                replace("model", "choose a model for this agent type")
            )
        }
        InvalidCustomModel(reason) => replace("model", reason),
        EffortNotOffered => unavailable("effort"),
        UnsupportedEffort => {
            let model = fields.model.as_ref().and_then(Option::as_deref);
            let choices = fields
                .agent
                .map(|agent| farhelm_proto::launcher::compatible_efforts(agent, model, catalog))
                .unwrap_or_default();
            if choices.is_empty() {
                format!(
                    "This model has no --effort setting. Change --model or {}",
                    remove("effort")
                )
            } else {
                let words = choices
                    .into_iter()
                    .map(farhelm_proto::LaunchEffort::as_cli_arg)
                    .collect::<Vec<_>>()
                    .join(", ");
                replace("effort", &format!("choose one of {words}"))
            }
        }
        InvalidCustomEffort(reason) => replace("effort", reason),
        PermissionsNotOffered => unavailable("permissions"),
        UnsupportedPermissions => replace("permissions", "choose a mode this agent type offers"),
        PromptNotOffered => unavailable("prompt"),
        EmptyFolder => {
            "The folder path is empty. Give --cwd an absolute path, ~, or a path starting with ~/"
                .into()
        }
        NamedHome => {
            "--cwd does not support ~user. Use an absolute path, ~, or a path starting with ~/"
                .into()
        }
        RelativeFolder => "Start --cwd with / or ~/, or use ~ for the home folder".into(),
    }
}

/// Whether `fields` holds choices only an agent launch takes beside choices
/// only a command launch takes (or a kind that contradicts either).
///
/// Such a template can never apply. Judge the merged result here so
/// an edit can repair a stored mix using the clears in R-WVMVV.
fn mixes_launch_kinds(fields: &farhelm_proto::launcher::TemplateFields) -> bool {
    use farhelm_proto::launcher::LauncherKind;
    let agent_side = fields.kind == Some(LauncherKind::Agent) || fields.sets_agent_only_fields();
    let command_side = fields.kind == Some(LauncherKind::Command) || fields.sets_command_fields();
    agent_side && command_side
}

/// An omitted edit keeps the stored choice unless explicitly cleared
/// (R-WVMVV). A reset like `Some(None)` must survive as a choice of its
/// own when the template is stacked. Retired trust always drops out.
fn merge_template_fields(
    mut existing: farhelm_proto::launcher::TemplateFields,
    edits: farhelm_proto::launcher::TemplateFields,
    clear: TemplateFieldClear,
) -> farhelm_proto::launcher::TemplateFields {
    if clear.model {
        existing.model = None;
    }
    if clear.effort {
        existing.effort = None;
    }
    if clear.permissions {
        existing.permissions = None;
        existing.permission_flags = None;
    }
    if clear.prompt {
        existing.prompt = None;
    }
    let farhelm_proto::launcher::TemplateFields {
        prompt,
        kind,
        agent,
        custom_agent,
        model,
        effort,
        permissions,
        permission_flags,
        wrapper_prefix,
        container,
        workspace_trust: _,
        command,
        yolo,
        resume_command,
        host,
        recipe,
        target,
        destination,
        name,
        name_kind,
    } = edits;
    farhelm_proto::launcher::TemplateFields {
        custom_agent: if agent.is_some_and(|agent| !agent.uses_custom_catalog()) {
            None
        } else {
            custom_agent.or(existing.custom_agent)
        },
        prompt: prompt.or(existing.prompt),
        kind: kind.or(existing.kind),
        agent: agent.or(existing.agent),
        model: model.or(existing.model),
        effort: effort.or(existing.effort),
        permissions: permissions.or(existing.permissions),
        // A permission edit replaces the whole custom choice, not just its
        // mode. Other template edits retain the existing literal words.
        permission_flags: if permissions.is_some() {
            permission_flags
        } else {
            permission_flags.or(existing.permission_flags)
        },
        wrapper_prefix: wrapper_prefix.or(existing.wrapper_prefix),
        container: container.or(existing.container),
        workspace_trust: None,
        command: command.or(existing.command),
        yolo: yolo.or(existing.yolo),
        resume_command: resume_command.or(existing.resume_command),
        host: host.or(existing.host),
        recipe: recipe.or(existing.recipe),
        target: target.or(existing.target),
        destination: destination.or(existing.destination),
        name: name.or(existing.name),
        // A title-only edit keeps a stored Fixed policy. Explicit Base is
        // retained until the shared writer normalizes its persisted shape.
        name_kind: name_kind.or(existing.name_kind),
    }
}

/// The template named `name`, if the helm holds one.
async fn find_template(
    state: &AppState,
    name: &str,
) -> anyhow::Result<Option<farhelm_proto::launcher::LaunchTemplate>> {
    let template = state
        .store
        .launch_templates()
        .await?
        .into_iter()
        .find(|template| template.name == name);
    if template
        .as_ref()
        .is_some_and(|template| template.fields.launch_target().is_some())
    {
        return Err(recipe_template_refusal());
    }
    Ok(template)
}

/// Template management stays with the desktop app. Create handles recipe
/// launches separately because their approval must cover the new environment.
fn recipe_template_refusal() -> anyhow::Error {
    anyhow::Error::new(crate::SupervisorError::helm(
        ErrorKind::Unauthorized,
        "Manage recipe templates in Farhelm's GUI. From an ordinary host, launch one with `farhelm agent create --template`.".into(),
    ))
}

/// The display name of the host whose recorded install is `identity`, if
/// one is registered.
async fn template_host_name(state: &AppState, identity: &str) -> Option<String> {
    let views = crate::hosts::host_views(state).await.ok()?;
    crate::agent_launch::template_host_row(&views, identity).map(|view| view.name.clone())
}

fn no_such_template(name: &str) -> anyhow::Error {
    anyhow::Error::new(crate::SupervisorError::helm(
        ErrorKind::NotFound,
        format!("no template is named {name:?}; farhelm agent templates lists them"),
    ))
}

/// The refusal of a template write that would switch a template between
/// the agent and command launch kinds, or leave it holding both kinds'
/// choices (see [`mixes_launch_kinds`]).
fn changes_launch_kind(name: &str) -> anyhow::Error {
    crate::sessions::invalid_request(format!(
        "this would change template {name:?} between an agent launch and a command launch, \
         or leave it with choices for both, which no launch can apply; an edit cannot change \
         a template's launch kind, so delete it and create it again"
    ))
}

fn template_changed() -> anyhow::Error {
    anyhow::Error::new(crate::SupervisorError::helm(
        ErrorKind::Conflict,
        "the template changed while this request waited for approval, so nothing was \
                  written; look at it again and retry"
            .to_string(),
    ))
}

/// A shortcut card bound both the template and every shortcut assignment.
/// Name both in this refusal so an agent knows why a retry needs a new card.
fn template_or_shortcuts_changed() -> anyhow::Error {
    anyhow::Error::new(crate::SupervisorError::helm(
        ErrorKind::Conflict,
        "the template or its shortcut bindings changed while this request waited for approval, so nothing was written; look again and retry".to_string(),
    ))
}

/// `templates`: every template the helm holds, with command text withheld.
///
/// Host display names come from current install identities, and shortcut
/// fields come from current fleet preferences; neither is saved in the
/// template definition itself.
async fn template_listing(state: &AppState, caller_entry_uuid: &str) -> anyhow::Result<AgentReply> {
    let views = crate::hosts::host_views(state).await?;
    let templates = state.store.launch_templates().await?;
    let bindings = TemplateBindings::from_preferences(&state.store.preferences().await?);
    Ok(AgentReply::Templates {
        templates: templates
            .iter()
            .filter(|template| template.fields.launch_target().is_none())
            .map(|template| {
                let host_name = template.fields.host.as_deref().and_then(|identity| {
                    crate::agent_launch::template_host_row(&views, identity)
                        .map(|view| view.name.clone())
                });
                let mut listed = farhelm_proto::AgentTemplate::listed(template, host_name);
                listed.quick_launch =
                    bindings.quick_launch.as_deref() == Some(template.name.as_str());
                listed.key = bindings
                    .keys
                    .iter()
                    .find_map(|(key, owner)| (owner == &template.name).then(|| key.clone()));
                listed
            })
            .collect(),
        caller_host_id: caller_entry_uuid.to_string(),
    })
}

/// `clone`: another session like an explicitly named source, on an
/// explicitly named host.
///
/// ## The source is read LIVE
///
/// From the source's current owning host, by draining its session list — the
/// same live read `sessions::get_session` performs for a connected host,
/// and for the same reason: the helm's cache is for the stale list, not a
/// serving layer, and a clone built from a cached row could copy a title
/// or a working directory the session no longer has.
///
/// ## Agent resolution
///
/// Snapshotted by `sessions::mode_from_source`. Agent launches retain every
/// historical word except the compiler-owned workspace-trust segment,
/// which follows the current setting for that agent. The
/// original source passes the YOLO guard before that edit, so normalization
/// cannot erase a forged command/selection mismatch. Command launches stay
/// exact. A legacy source (created before launch kinds) is refused with a
/// remedy, because its launch carries no YOLO answer to copy.
///
/// ## What is copied and what can be overridden
///
/// The working directory and the title default to the source's, which is
/// what makes a same-host clone mean "another session on this project".
/// Both can be overridden. A directory that does not exist on the TARGET
/// is the target supervisor's own refusal, reported verbatim — cloning
/// onto a machine that does not have the source's checkout is a real and
/// expected failure, and inventing a directory would be worse.
///
/// ## What a keyed retry is matched by
///
/// The request as the agent sent it ([`AgentRequestDigest::Clone`]): the
/// source session, the target host's name, and the overrides as given, as
/// for `create`. A retry repeating them replays the first attempt's session
/// even when the source's stored launch, folder or title changed in between;
/// the copy is still read live on every attempt, and a retry whose source is
/// gone, unreachable or legacy is refused before anything is sent.
async fn clone_for_agent(
    state: &Arc<AppState>,
    origin: AgentOrigin,
    asking_host_entry: &str,
    asking_session: &str,
    request: CloneRequest,
) -> anyhow::Result<AgentReply> {
    let source_key = resolve_target(
        state,
        origin,
        request.source_session_id.clone(),
        asking_session,
        "clone",
    )
    .await?;
    // A copy of a session in a disposable environment is a new environment,
    // never a session on an existing host (R-NEFS8),
    // so it leaves this path before the host is required.
    if crate::hosts::registry_row(state, source_key.host)
        .await?
        .is_session_owned()
    {
        return clone_environment_for_agent(state, origin, asking_session, &source_key, request)
            .await;
    }
    let Some(target_host) = request.host.clone() else {
        return Err(crate::sessions::invalid_request(
            "--host is required and must not be empty".to_string(),
        ));
    };
    let request_fingerprint = request
        .intent_key
        .as_ref()
        .map(|_| {
            AgentRequestDigest::Clone {
                source: &request.source_session_id,
                host: &target_host,
                cwd: request.cwd.as_deref(),
                title: request.title.as_deref(),
            }
            .digest()
        })
        .transpose()?;
    let (source_claim, source_client) = crate::sessions::route_session(state, &source_key).await?;
    // Marked as the read-only phase it is: this listing runs before any
    // create is dispatched, so a transport failure here is retry-safe and
    // must not inherit the clone's own outcome-unknown vocabulary. See
    // [`ReadOnlyPhase`].
    let source = crate::manager::drain_sessions(&source_client, source_claim.host)
        .await
        .map_err(|error| error.context(ReadOnlyPhase("reading the session to clone")))?
        .sessions
        .into_iter()
        .map(crate::store::CachedRow::into_info)
        .find(|session| session.id == source_key.session_id)
        .ok_or_else(|| {
            anyhow::Error::new(crate::SupervisorError::helm(
                ErrorKind::NotFound,
                format!(
                    "the selected source host no longer lists session {:?}, so there is nothing to clone",
                    request.source_session_id
                ),
            ))
        })?;

    let mode = crate::sessions::mode_from_source(&source, CLONE_REMEDY)?;
    let (host, host_name) = resolve_host(state, origin, target_host).await?;
    let mut cwd = request.cwd.unwrap_or(source.cwd);
    let (claim, client) = crate::sessions::host_client(state, host)?;
    // The source's words must be vouched for before changing any of them.
    // Otherwise normalization could erase the mismatch a forged source
    // relies on to smuggle a different command under safe-looking choices.
    let agent_wrapper_supplied = mode
        .agent_selection()
        .is_some_and(|selection| selection.wrapper_prefix.is_some());
    crate::yolo_guard::check_agent_wrapper(state, host, &mode, agent_wrapper_supplied).await?;
    let mode = normalize_launch_workspace_trust(
        state,
        mode,
        TrustDestination::for_host(claim.is_session_owned),
    )
    .await?;
    mode.pin_trusted_approval_cwd(&client, &mut cwd)
        .await
        .context(ReadOnlyPhase("checking the clone folder for approval"))?;
    // The source's title is copied VERBATIM, empty string included: a clone
    // that let the target derive a title from the directory would silently
    // rename the copy, which is the one thing a user reading two rows side by
    // side would notice first.
    let title = request.title.unwrap_or(source.title);
    let wrapper_approved = approve_launch(
        state,
        origin,
        asking_session,
        LaunchApproval {
            verb: LaunchVerb::Clone,
            prompt: None,
            host,
            source_on_origin_host: source_key.host == origin.host,
            host_name: host_name.clone(),
            cwd: cwd.clone(),
            repo: None,
            title: Some(title.clone()),
            launch: mode.as_launch().clone(),
            agent_wrapper_supplied,
            source: Some(
                crate::approvals::describe_session(state, &source_key, &source_claim.entry_uuid)
                    .await,
            ),
        },
        None,
    )
    .await?
    .wrapper_approved;
    // The source row is authoritative only while it still belongs to the
    // same owner connection. Re-resolving closes the read/dispatch window
    // (which now includes the user's approval) without trusting the helm's
    // stale cache as source truth.
    let (confirmed_claim, confirmed_client) =
        crate::sessions::route_session(state, &source_key).await?;
    if confirmed_claim != source_claim || !Arc::ptr_eq(&confirmed_client, &source_client) {
        return Err(anyhow::Error::new(crate::SupervisorError::helm(
            ErrorKind::Conflict,
            "the source session's owner changed while it was being read; run discovery again before retrying the clone".to_string(),
        )));
    }
    let (current_claim, _) = crate::sessions::host_client(state, host)?;
    crate::precondition::incarnation_holds(&current_claim, Some(claim.incarnation))?;
    // See `create_for_agent`'s own note on why both logged values are safe.
    info!(
        asking = asking_session,
        source = request.source_session_id.as_str(),
        host = host_name.as_str(),
        verb = "clone",
        "an agent is cloning a session"
    );
    let intent_key = match request.intent_key {
        Some(key) => asker_scoped_intent_key(
            &state.store.registry_namespace().await?,
            asking_host_entry,
            asking_session,
            Some(key),
        ),
        None => None,
    };
    let session = on_host(
        crate::sessions::do_create_session(
            state,
            &claim,
            &client,
            crate::sessions::CreateSpec {
                bulk_replace: None,
                prompt: None,
                named_start: None,
                cwd,
                mode,
                title: Some(title),
                cols: crate::sessions::default_cols(),
                rows: crate::sessions::default_rows(),
                intent_key,
                github_checkout: None,
                origin: crate::sessions::CreateOrigin::Agent {
                    agent_wrapper_supplied,
                    wrapper_approved,
                },
                // A clone that comes back as the SOURCE or ASKING session is
                // refused rather than reported. Either is reachable through
                // an idempotency-key replay, and this helm would otherwise
                // report an existing row as a new child to a caller whose next
                // move is to act on that id.
                // Answering "no new session was created" is the only honest
                // outcome, and `Conflict` says the caller's key is the thing
                // to change.
                //
                // It rides `accept_result` rather than an `if` after the call
                // because refusing AFTER the create's bookkeeping is refusing
                // too late: the cache seed and revision are effects of a
                // create this very refusal says did not happen. See
                // `sessions::do_create_session`'s "Two phases".
                accept_result: Some(Box::new({
                    let asking = SessionKey::new(origin.host, asking_session);
                    let source = source_key.clone();
                    let created_host = claim.host;
                    move |created: &farhelm_proto::SessionInfo| {
                        reject_clone_replay(&asking, &source, created_host, created)
                    }
                })),
                // Never an agent's to give; see `dispatch_agent_create`.
                confirm_yolo: false,
                settings_from_source: false,
                // An agent's create never teaches the user's launch memory.
                custom_registration: None,
                spawned: false,
                request_fingerprint,
            },
        )
        .await,
        &host_name,
    )?;
    Ok(agent_created_reply(
        state,
        &claim,
        session,
        origin.host,
        asking_session,
    ))
}

/// Refuse a clone result that is an existing participant rather than a new
/// child.
///
/// A target can legitimately replay either identity when an idempotency key
/// was already spent there. This check runs inside `do_create_session`'s
/// acceptance boundary so a refused replay cannot seed the helm cache or
/// publish a fleet revision first.
fn reject_clone_replay(
    asking_session: &SessionKey,
    source_session: &SessionKey,
    created_host: HostId,
    created: &farhelm_proto::SessionInfo,
) -> anyhow::Result<()> {
    let created_key = SessionKey::new(created_host, &created.id);
    if &created_key != asking_session && &created_key != source_session {
        return Ok(());
    }
    // "this host" rather than the name, because `on_host` wraps this
    // refusal with the host it is about, exactly as it wraps the target's
    // own refusals.
    Err(anyhow::Error::new(crate::SupervisorError::helm(
        ErrorKind::Conflict,
        "the idempotency key replayed the create that made the source or caller session, so no copy was made; retry the clone with a key that has not been used on this host, or with none at all".to_string(),
    )))
}

// ---------------------------------------------------------------------
// Launching new environments (R-VZRF9)
// ---------------------------------------------------------------------

/// `farhelm agent create --recipe NAME [--container-host HOST]` as the agent
/// sent it: the recipe by name and the container host by display name.
struct ExplicitEnvironment {
    recipe: String,
    container_host: Option<String>,
}

/// One new environment's first session, decided and ready for its card.
///
/// Both front ends, a create (with `--recipe` or a recipe template) and a
/// clone of a session in an environment, produce one of these, so the card,
/// the launch and the reply have one implementation.
struct PlannedEnvironmentLaunch {
    verb: LaunchVerb,
    target: farhelm_proto::LaunchTarget,
    launch: farhelm_proto::SessionLaunch,
    prompt: Option<String>,
    /// `owner/repo` for a managed checkout cloned inside the new environment;
    /// `None` starts in its home.
    repo: Option<String>,
    title: Option<String>,
    title_kind: Option<farhelm_proto::launcher::TemplateNameKind>,
    source: Option<farhelm_proto::approvals::ApprovalSession>,
    /// The launch carries a wrapper prefix the agent chose (its own flag, or
    /// a clone source's), which the direct-Allow card then answers.
    agent_wrapper_supplied: bool,
    /// For a clone: the source and the owner connection its launch was read
    /// from, rechecked after the Allow as ordinary clone rechecks it.
    source_owner: Option<SourceOwner>,
}

/// The source pair a clone read, and the owner claim and connection it read
/// it from. A clone may act on that read only while the same connection still
/// owns the same pair: the read is the authority for what the copy runs.
struct SourceOwner {
    key: SessionKey,
    claim: crate::manager::SessionClaim,
    client: Arc<crate::SupervisorClient>,
}

/// Whether any template a create names carries a recipe target, which makes
/// it an environment launch. An unknown name is not this function's to
/// refuse; template resolution reports it.
async fn names_recipe_template(state: &AppState, names: &[String]) -> anyhow::Result<bool> {
    if names.is_empty() {
        return Ok(false);
    }
    Ok(state
        .store
        .launch_templates()
        .await?
        .iter()
        .any(|template| {
            names.contains(&template.name) && template.fields.launch_target().is_some()
        }))
}

/// The refusal a keyed environment launch gets, before anything else: the
/// key would have to live in a supervisor that exists only once the launch
/// has run, so a retry could never find it and would build a second
/// environment instead of returning the first.
fn keyed_environment_refusal() -> anyhow::Error {
    crate::sessions::invalid_request(
        "an idempotency key cannot be used when a new sandbox or container is created: the key \
         would be kept inside the environment the first attempt creates, where a retry could \
         not find it; retry without a key, and check farhelm agent sessions first"
            .to_string(),
    )
}

/// `create --recipe`: a session in a new environment, whatever placement
/// the named templates carry. Only an ordinary origin gets here (a confined
/// origin's `--recipe` is refused with every other fleet verb).
async fn create_environment_for_agent(
    state: &Arc<AppState>,
    origin: AgentOrigin,
    asking_session: &str,
    templates: Vec<String>,
    edits: farhelm_proto::launcher::TemplateFields,
    explicit: ExplicitEnvironment,
) -> anyhow::Result<AgentReply> {
    let plan = plan_environment_create(state, origin, &templates, edits, Some(explicit))
        .await?
        .context("an explicit recipe always leaves a recipe target")?;
    launch_environment_for_agent(state, origin, asking_session, plan).await
}

/// Every place a new environment can be created at, for the creates that may
/// apply a template naming one ([`farhelm_proto::Place::all`] over the hosts
/// in `rows` that can hold containers).
///
/// Both kinds of non-spawn create need the whole list, the account included.
/// Templates stack, so even a create that ends on an installed host can apply
/// a recipe template first, and one whose place is missing here is refused.
fn existing_places(rows: &[crate::store::HostRow]) -> Vec<farhelm_proto::Place> {
    let container_hosts: Vec<i64> = rows
        .iter()
        .filter(|row| row.kind.can_host_environments())
        .map(|row| row.id)
        .collect();
    farhelm_proto::Place::all(&container_hosts)
}

/// Refuse `create --recipe NAME` with no `--container-host` when the recipe
/// cannot run at `account`, the place such a request means (R-VZRF9).
///
/// This comes before anything about the account is looked at, because no
/// account setup fixes it. A missing API key used to be reported first, so an
/// agent could have the user set up Tensorlake for a recipe that only a
/// container can run. The refusal names the missing flag and never picks a
/// host: one could be the user's own machine, which the agent did not ask for.
///
/// A recipe that does not exist passes here and gets the ordinary refusal
/// from template application.
async fn require_recipe_without_host(
    state: &AppState,
    recipe: &str,
    account: farhelm_proto::Place,
) -> anyhow::Result<()> {
    let Some(definition) = state.store.tensorlake_recipe_spec(recipe).await? else {
        return Ok(());
    };
    if definition.base.supports(account.provider()) {
        return Ok(());
    }
    Err(crate::sessions::invalid_request(format!(
        "recipe {recipe:?} cannot run in a Tensorlake sandbox. To run it in a container, name \
         the host with --container-host, using a name from farhelm agent hosts. Nothing was \
         started."
    )))
}

/// Resolve a create that may land in a new environment, `None` when its
/// final placement is an installed host instead (a hostless create naming a
/// recipe template that a later template overrides).
///
/// An explicit recipe replaces whatever placement the named templates carry,
/// as any flag wins over a template. The container host is named by display
/// name and must be a host that can hold containers, and a recipe that needs
/// one is refused without it. Everything else about the recipe and the place
/// is checked by template application, which knows the installed hosts, the
/// recipes and every existing place, and then again before the card and by
/// the launch task.
async fn plan_environment_create(
    state: &Arc<AppState>,
    origin: AgentOrigin,
    templates: &[String],
    mut edits: farhelm_proto::launcher::TemplateFields,
    explicit: Option<ExplicitEnvironment>,
) -> anyhow::Result<Option<PlannedEnvironmentLaunch>> {
    let rows = state.store.list_hosts().await?;
    let explicit_given = explicit.is_some();
    if let Some(explicit) = explicit {
        let place = match explicit.container_host {
            None => {
                let account = farhelm_proto::Place::TensorlakeAccount;
                require_recipe_without_host(state, &explicit.recipe, account).await?;
                account
            }
            Some(name) => {
                let (host, host_name) = resolve_host(state, origin, name).await?;
                if !rows
                    .iter()
                    .any(|row| row.id == host && row.kind.can_host_environments())
                {
                    return Err(crate::sessions::invalid_request(format!(
                        "{host_name} cannot hold containers; choose a local or SSH Linux host from \
                         farhelm agent hosts"
                    )));
                }
                farhelm_proto::Place::PodmanHost(host)
            }
        };
        edits.host = None;
        edits.recipe = None;
        edits.target = Some(farhelm_proto::LaunchTarget::Environment {
            recipe: explicit.recipe,
            place,
        });
    }
    let stored: Vec<_> = state
        .store
        .launch_templates()
        .await?
        .into_iter()
        .map(|mut template| {
            if explicit_given {
                template.fields.host = None;
                template.fields.recipe = None;
                template.fields.target = None;
            }
            template
        })
        .collect();
    let recipes = state.store.tensorlake_recipe_names().await?;
    let places = existing_places(&rows);
    let views = crate::hosts::host_views(state).await?;
    let custom_agents = state.store.custom_agents().await?;
    let (resolution, target) = crate::agent_launch::resolve_placed(
        &stored,
        templates,
        &edits,
        &crate::agent_launch::Placement {
            known_hosts: &crate::agent_launch::template_host_identities(&views),
            known_recipes: &recipes,
            known_places: &places,
            custom_agents: &custom_agents,
        },
        false,
    )?;
    let Some(target) = target else {
        return Ok(None);
    };
    Ok(Some(PlannedEnvironmentLaunch {
        verb: LaunchVerb::Create,
        target,
        launch: resolution.launch,
        prompt: resolution.prompt,
        repo: resolution.github_repo,
        title: resolution.title,
        title_kind: resolution.title_kind,
        source: None,
        agent_wrapper_supplied: resolution.agent_wrapper_supplied,
        source_owner: None,
    }))
}

/// The session an environment launch task answered with, with its own ID
/// back in the bare supervisor form every agent reply projection qualifies.
///
/// The launch task answers as the launcher's REST route does, with references
/// already qualified by the new host's entry; qualifying again would panic
/// on a real 36-byte ID and mangle a short one. The prefix must be the entry
/// this launch created, which `claim` names, or the reply would route the
/// agent's next command to some other host.
fn unqualified_launch_session(
    claim: &crate::manager::SessionClaim,
    mut session: farhelm_proto::SessionInfo,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    let reference: SessionRef = session
        .id
        .parse()
        .context("the launch task answered with an unreadable session reference")?;
    anyhow::ensure!(
        reference.entry_uuid() == claim.entry_uuid,
        "the launch task answered with a session of another host"
    );
    session.id = reference.bare_id().to_string();
    Ok(session)
}

/// `clone` of a session in a disposable environment: a new environment from
/// the same recipe at the same place, with the source's launch, title and
/// repository, never a copy of its disk (R-PQX7A,
/// as GUI Clone does).
///
/// The source's launch is read live from its owning supervisor, as ordinary
/// clone reads it: [`crate::sessions::mode_from_source`] must never copy a
/// launch from the helm's cache, which can describe one the session no longer
/// has. A suspended or unreachable source is therefore refused until it is
/// resumed. A host or folder override is refused instead of ignored: the copy
/// cannot land on an existing host, and it starts in its new home or its own
/// checkout.
async fn clone_environment_for_agent(
    state: &Arc<AppState>,
    origin: AgentOrigin,
    asking_session: &str,
    source_key: &SessionKey,
    request: CloneRequest,
) -> anyhow::Result<AgentReply> {
    if request.intent_key.is_some() {
        return Err(keyed_environment_refusal());
    }
    if request.host.is_some() {
        return Err(crate::sessions::invalid_request(
            "a copy of a sandbox or container session is a new sandbox or container, so clone \
             takes no --host for it"
                .to_string(),
        ));
    }
    if request.cwd.is_some() {
        return Err(crate::sessions::invalid_request(
            "a copy of a sandbox or container session starts in the new environment's home or \
             its own checkout, so clone takes no --cwd for it"
                .to_string(),
        ));
    }
    let row = crate::hosts::registry_row(state, source_key.host).await?;
    let target = row
        .environment_binding()
        .map(|binding| binding.handle.launch_target())
        .context("the source's environment has no recorded recipe")?;
    let (source_claim, source_client) = crate::sessions::route_session(state, source_key).await?;
    // A read-only phase of a mutating verb: nothing has been created yet,
    // so a transport failure here is a free retry (see [`ReadOnlyPhase`]).
    let source = crate::manager::drain_sessions(&source_client, source_claim.host)
        .await
        .map_err(|error| error.context(ReadOnlyPhase("reading the session to clone")))?
        .sessions
        .into_iter()
        .map(crate::store::CachedRow::into_info)
        .find(|session| session.id == source_key.session_id)
        .ok_or_else(|| {
            anyhow::Error::new(crate::SupervisorError::helm(
                ErrorKind::NotFound,
                format!(
                    "the source's environment no longer lists session {:?}, so there is nothing \
                     to clone",
                    request.source_session_id
                ),
            ))
        })?;
    let launch = crate::sessions::mode_from_source(&source, CLONE_REMEDY)?;
    let repo = source
        .github_repo
        .as_ref()
        .map(|repo| format!("{}/{}", repo.owner, repo.name));
    let agent_wrapper_supplied = launch
        .agent_selection()
        .is_some_and(|selection| selection.wrapper_prefix.is_some());
    let description = crate::approvals::describe_session(state, source_key, &row.entry_uuid).await;
    launch_environment_for_agent(
        state,
        origin,
        asking_session,
        PlannedEnvironmentLaunch {
            verb: LaunchVerb::Clone,
            target,
            launch,
            prompt: None,
            repo,
            // Copied verbatim, as an ordinary clone copies it.
            title: Some(request.title.unwrap_or(source.title)),
            title_kind: None,
            source: Some(description),
            agent_wrapper_supplied,
            source_owner: Some(SourceOwner {
                key: source_key.clone(),
                claim: source_claim,
                client: source_client,
            }),
        },
    )
    .await
}

/// Ask on the always-asking card, then run the launcher's own environment
/// launch task and wait for its session.
///
/// Before the card: the place must still be able to run environments (the
/// provider's cached availability, so a Tensorlake account with no key or a
/// container host whose Podman is unusable is refused without a card), and
/// the create must pass the same validation the launcher's environment
/// route applies, so the user is never asked to approve something that is
/// then refused before anything starts.
///
/// The card's Allow is the creation confirmation. The shared launch task
/// checks consent under the registration lock, and this caller passes it the
/// agent-allowed variant, which only an Allow here produces.
/// `own_host_session_action` is false and the kind requires the user's
/// direct Allow, so no host setting skips it. The task belongs to the helm:
/// losing the asking connection or deleting or replacing the session
/// ends only our wait for a reply. A relay giving up on its own is
/// invisible here (R-6Y7V6).
async fn launch_environment_for_agent(
    state: &Arc<AppState>,
    origin: AgentOrigin,
    asking_session: &str,
    plan: PlannedEnvironmentLaunch,
) -> anyhow::Result<AgentReply> {
    let recipe = plan.target.recipe().to_string();
    let place = plan.target.place();
    let provider = state
        .manager
        .providers()
        .get(place.provider())
        .map_err(|error| {
            anyhow::Error::new(crate::SupervisorError::helm(
                ErrorKind::Unavailable,
                error.0,
            ))
        })?;
    let available = provider
        .places()
        .await?
        .into_iter()
        .find(|candidate| candidate.place == place)
        .ok_or_else(|| {
            crate::SupervisorError::helm(
                ErrorKind::Unavailable,
                "that place cannot run sandboxes or containers right now; nothing was started"
                    .to_string(),
            )
        })?;
    let unavailable = |reason: &str| {
        crate::SupervisorError::helm(
            ErrorKind::Unavailable,
            format!("{reason}; nothing was started"),
        )
    };
    if let Some(reason) = &available.reason {
        return Err(unavailable(reason).into());
    }
    // The recipe checks the launch task makes before it registers anything,
    // made here too so a launch that is already impossible never gets a card.
    // The task makes them again after the Allow, for a recipe changed since.
    let (definition, saved) = state
        .store
        .tensorlake_recipe_row(&recipe)
        .await?
        .ok_or_else(|| {
            crate::sessions::invalid_request(format!("there is no recipe named {recipe:?}"))
        })?;
    if !definition.base.supports(place.provider()) {
        return Err(crate::sessions::invalid_request(format!(
            "recipe {recipe:?} cannot run there; its base does not support that kind of \
             environment"
        )));
    }
    // The card shows this scope and admission compares against it, so Allow
    // covers exactly the size and work the user saw (R-6CE4M, R-623VR).
    let scope = farhelm_proto::environment::CreationScope::new(
        &recipe,
        place,
        farhelm_proto::environment::CreationOwnership::Session,
        definition.size,
    );
    saved
        .require_launch_source(&scope)
        .map_err(crate::sessions::invalid_request)?;
    // The card and dispatch share one launch. The destination is already
    // known to be disposable even though the host has not been registered.
    let launch =
        normalize_launch_workspace_trust(state, plan.launch, TrustDestination::Disposable).await?;
    let shown = launch.as_launch().clone();
    let mut request = crate::sessions::CreateReq::for_agent_environment(
        launch,
        plan.agent_wrapper_supplied,
        plan.prompt.clone(),
        plan.title.clone(),
        plan.repo.clone(),
    )?;
    request.prepare_sandbox_launch(&state.store).await?;
    // What only a session's launch needs at this place, a local SSH key for
    // one. It comes after the recipe and request checks, so a launch the
    // agent itself has to correct says that first.
    if let Some(reason) = available.creation.session_reason {
        return Err(unavailable(reason).into());
    }
    let place_pin = crate::environment::PlacePin::capture(state, place).await?;
    let place_name = match place.host() {
        Some(host) => crate::hosts::host_views(state)
            .await?
            .into_iter()
            .find(|view| view.id == host)
            .map(|view| view.name),
        None => None,
    };
    approved(
        state,
        origin,
        asking_session,
        false,
        ApprovalAction::LaunchEnvironment {
            verb: plan.verb,
            scope: scope.clone(),
            place_name,
            cwd: if plan.repo.is_some() {
                String::new()
            } else {
                "~".to_string()
            },
            repo: plan.repo.clone(),
            title: plan.title.clone(),
            launch: shown,
            source: plan.source.clone(),
            prompt: plan.prompt.clone(),
        },
    )
    .await?;
    if let Some(pin) = &place_pin {
        pin.recheck(state).await?;
    }
    // A clone's source read is authority only while its owner is unchanged;
    // the user may have taken minutes to answer. Re-route rather than reread,
    // so the launch that runs is exactly the one the card showed.
    if let Some(owner) = &plan.source_owner {
        let (claim, client) = crate::sessions::route_session(state, &owner.key).await?;
        if claim != owner.claim || !Arc::ptr_eq(&client, &owner.client) {
            return Err(anyhow::Error::new(crate::SupervisorError::helm(
                ErrorKind::Conflict,
                "the source session's owner changed while it was being read; run discovery \
                 again before retrying the clone"
                    .to_string(),
            )));
        }
    }
    info!(
        asking = escape_for_log(asking_session).as_str(),
        recipe = escape_for_log(&recipe).as_str(),
        "an agent is launching a session in a new environment"
    );
    // Like the REST route, keep registration and task startup together on
    // a helm-owned task. The client lets this mutation finish on disconnect
    // (R-Y967T), so we have to end the reply wait ourselves.
    let (accepted, result) =
        crate::run_owned(Arc::clone(&state.provisioning).start_session_environment(
            Arc::clone(state),
            recipe,
            place,
            request,
            plan.title_kind,
            crate::sessions::EnvironmentConsent::AgentAllowed { scope, place_pin },
        ))
        .await?;
    // The relay includes time for the approval and this post-approval wait,
    // which normally lets the "still launching" outcome reach the agent.
    // Planning before approval and registering the launch afterwards can
    // use up the relay's margin before this wait begins.
    // The launch task continues and the host's attention area shows progress.
    //
    // The asking session's supervisor holds its request fence until this
    // answers, and a user's Delete or a Replace of that session waits behind
    // the fence. So the wait also ends when one of those begins (R-GX2TV).
    let asker = SessionKey::new(origin.host, asking_session);
    let client = origin_client(state, origin);
    let waited = tokio::time::timeout(farhelm_proto::approvals::ENVIRONMENT_LAUNCH_WAIT, async {
        tokio::select! {
            // A launch that has already ended is still answered with its own
            // result, whatever else ended the wait.
            biased;
            ended = result => Some(ended),
            () = state.approvals.launch_wait_ended(&asker) => None,
            () = async {
                // Already gone at registration's end also counts (R-GX2TV).
                if let Some(client) = client {
                    client.closed().await;
                }
            } => None,
        }
    })
    .await;
    let session = match waited {
        Ok(Some(Ok(outcome))) => outcome?,
        Ok(Some(Err(_))) => anyhow::bail!(
            "the launch task ended without a result; check farhelm agent sessions and the host \
             list before launching again"
        ),
        // The same answer covers every early end of the wait.
        Ok(None) | Err(_) => {
            return Err(anyhow::Error::new(crate::SupervisorError::helm(
                ErrorKind::Timeout,
                "the new sandbox or container is still being set up; it carries on, and its \
                 session will appear in farhelm agent sessions once it exists. Do not launch it \
                 again"
                    .to_string(),
            )));
        }
    };
    // The new host normally has a published connection by now. If it was
    // lost in the moments since, the reply keeps the entry prefix and marks
    // itself stale rather than naming a host it cannot vouch for.
    let claim = match crate::sessions::host_client(state, accepted.host_id) {
        Ok((claim, _)) => claim,
        Err(_) => crate::manager::SessionClaim {
            host: accepted.host_id,
            is_session_owned: true,
            entry_uuid: crate::hosts::registry_row(state, accepted.host_id)
                .await?
                .entry_uuid,
            incarnation: u64::MAX,
            identity: None,
        },
    };
    let session = unqualified_launch_session(&claim, session)?;
    Ok(agent_created_reply(
        state,
        &claim,
        session,
        origin.host,
        asking_session,
    ))
}

/// Project a session a lifecycle verb just mutated into the same
/// [`AgentSession`] shape the `sessions` listing uses, so a rename
/// reply and a later listing agree about the row they both describe.
///
/// Built from the [`crate::manager::SessionClaim`] `route_session` already
/// resolved while performing the mutation, rather than by re-listing the
/// fleet: the mutation's own reply already carries the fresh `SessionInfo`,
/// and asking again would be an extra round trip to relearn what the
/// supervisor just said.
///
/// The host's display NAME, though, is NOT read from a fresh, unchecked
/// snapshot lookup — a prior version did exactly that, and it was wrong
/// twice over. A snapshot lookup that finds no row for `claim.host` (the
/// row was removed between the mutation returning and this projection
/// running) used to fall back to an empty string while still asserting
/// `stale: false` — a silent lie about a name nobody could vouch for. And a
/// snapshot lookup that DOES find a row says nothing about whether it is
/// the SAME install `route_session` just sent the mutation to: a retarget
/// or adoption in that same window keeps the row but swaps the machine
/// behind it, so a fresh lookup would combine THIS session's freshly
/// mutated data with a DIFFERENT connection's host name and call the
/// mix current.
///
/// The fix is to require the snapshot's own
/// [`crate::manager::HostSnapshot::incarnation`] to still match
/// [`crate::manager::SessionClaim::incarnation`] —
/// the same connection identity `route_session` captured before the
/// mutation went out — before trusting its name at all. A mismatch (or no
/// row) means there is no name this reply can vouch for, so it answers
/// `host: None` and marks itself `stale` rather than asserting freshness
/// the mutation cannot back up. The `None` is load-bearing: this used to be
/// an empty string, which a reader could not tell from a host whose name
/// really was empty.
fn agent_session_reply(
    state: &AppState,
    claim: &crate::manager::SessionClaim,
    info: farhelm_proto::SessionInfo,
    asking_host: HostId,
    asking_session: &str,
) -> AgentReply {
    AgentReply::Session {
        session: agent_row_of_mutation(state, claim, info, asking_host, asking_session),
    }
}

/// [`agent_session_reply`]'s restart twin, kept under a distinct reply tag.
///
/// A successful restart is an observed relaunch, not merely a session row
/// that happened to change. Keeping that fact in the response prevents a
/// malformed relay from making the CLI acknowledge a different lifecycle
/// operation as a restart.
fn agent_restarted_reply(
    state: &AppState,
    claim: &crate::manager::SessionClaim,
    info: farhelm_proto::SessionInfo,
    asking_host: HostId,
    asking_session: &str,
) -> AgentReply {
    AgentReply::Restarted {
        session: agent_row_of_mutation(state, claim, info, asking_host, asking_session),
    }
}

/// [`agent_session_reply`]'s twin for the two CREATING verbs: the same row,
/// under [`AgentReply::Created`]'s tag.
///
/// A separate function rather than a boolean on the one above, because the
/// tag is the only thing distinguishing "the row you asked me to change"
/// from "what your creating verb produced" and a caller keys on it — see
/// [`AgentReply::Created`]'s own docs, including why the tag makes no
/// novelty claim (a keyed replay returns an existing session under it). A
/// flag parameter at each call site would be one `true`/`false` away from
/// telling an agent it created something it merely renamed.
fn agent_created_reply(
    state: &AppState,
    claim: &crate::manager::SessionClaim,
    info: farhelm_proto::SessionInfo,
    asking_host: HostId,
    asking_session: &str,
) -> AgentReply {
    AgentReply::Created {
        session: agent_row_of_mutation(state, claim, info, asking_host, asking_session),
    }
}

/// The row both reply shapes above carry — the projection, and the
/// incarnation check that decides whether its host name can be vouched
/// for. See [`agent_session_reply`] for the whole reasoning.
fn agent_row_of_mutation(
    state: &AppState,
    claim: &crate::manager::SessionClaim,
    info: farhelm_proto::SessionInfo,
    asking_host: HostId,
    asking_session: &str,
) -> AgentSession {
    let current =
        state.manager.snapshots().into_iter().find(|snapshot| {
            snapshot.id == claim.host && snapshot.incarnation == claim.incarnation
        });
    let (host_name, stale) = match current {
        Some(snapshot) => (Some(snapshot.display_name()), false),
        None => (None, true),
    };
    let row = crate::aggregate::SessionRow {
        info,
        host: claim.host,
        entry_uuid: claim.entry_uuid.clone(),
        host_identity: None,
        // The row's own copy of the name is unused by the projection below,
        // which takes it as a parameter precisely so absence can be said
        // out loud; this keeps the struct's field consistent with what is
        // reported rather than leaving a stale second copy beside it.
        host_name: host_name.clone().unwrap_or_default(),
        // Never read by `agent_session` below — the agent-facing `AgentSession`
        // reply carries no seen-state field at all, since that state is a
        // human-viewer fact (R-S6QD9) an agent verb has no use for.
        seen_activity_at: None,
        seen_marked_at: None,
        // Like seen state, pins are omitted by the agent-facing projection.
        pinned: false,
        pin_position: None,
        group: None,
        mute: None,
        activity_order_hold: None,
        // Likewise never read: notifications are a human-viewer surface.
        notifications_read_through: 0,
        stale,
        // Never read either: the agent-facing projection carries no blocked mark.
        blocked: false,
    };
    agent_session(&row, host_name, asking_host, asking_session)
}

/// Project the merged fleet listing into one reply, cut at
/// [`AGENT_REPLY_BYTE_BUDGET`] if the rows will not fit a frame.
///
/// Served from `aggregate::session_list` — the same function the UI's list
/// is built from, on purpose (see the module docs) — which answers with the
/// whole view up to the listing cap and says when that cap was hit. That
/// flag carries straight through: an agent asking for the fleet must be
/// able to tell a partial answer from the whole one, and the listing's own
/// `truncated` is exactly that distinction.
///
/// Each row is measured as it is projected and the projection stops BEFORE
/// the row that would exceed the allowance, so the helm never encodes a
/// reply it has already decided not to send.
///
/// A confined origin's listing is filtered to its own host by the listing's
/// own host filter, so the fleet-wide cap cannot crowd its sessions out and
/// `truncated` describes that environment alone.
async fn session_listing(
    state: &AppState,
    scope: AgentScope,
    asking_host: HostId,
    asking_session: &str,
    caller_entry_uuid: &str,
) -> anyhow::Result<AgentReply> {
    let filter = match scope {
        AgentScope::Fleet => crate::store::SessionFilter::default(),
        AgentScope::Environment(own) => crate::store::SessionFilter::default().host(own),
    };
    let sort = crate::store::ListSort::default();
    let listing =
        crate::aggregate::session_list(&state.manager, &state.store, &filter, sort).await?;
    let mut sessions: Vec<AgentSession> = Vec::new();
    let mut spent = 0usize;
    let mut truncated = listing.truncated;
    for row in &listing.sessions {
        // Old cache rows can predate the boundary's small ID limit. They must
        // not escape under a second encoding or panic the whole discovery reply.
        if SessionRef::new(&row.entry_uuid, &row.info.id).is_err() {
            continue;
        }
        let row = agent_session(
            row,
            Some(row.host_name.clone()),
            asking_host,
            asking_session,
        );
        // The ENCODED size, because that is what has to fit in a frame;
        // a struct's in-memory footprint says nothing about it. The
        // expect is a statement, not a hope: `AgentSession` is strings,
        // integers and booleans, which serde_json serializes infallibly,
        // so a failure here is a serializer defect — and it must be LOUD,
        // not laundered into a plausible-looking `truncated: true` that
        // hides the fault behind ordinary wording.
        let encoded = serde_json::to_vec(&row)
            .expect("an AgentSession is plain strings and numbers; serialization cannot fail")
            .len();
        if spent + encoded > AGENT_REPLY_BYTE_BUDGET {
            truncated = true;
            break;
        }
        spent += encoded;
        sessions.push(row);
    }
    Ok(AgentReply::Sessions {
        sessions,
        truncated,
        caller_host_id: caller_entry_uuid.to_string(),
    })
}

/// Project one host view down to what an agent is told about it.
/// Limit connection status to the phase (R-H3RQE). The local GUI's evidence can
/// include SSH output from after a sign-in question.
///
/// A free function, not a method, so the mapping is testable without a
/// live helm: everything interesting about it — which word the phase
/// becomes, which row is marked current — is a pure function of the view
/// and the asking host's id.
fn agent_host(view: &crate::hosts::HostView, asking: HostId) -> AgentHost {
    AgentHost {
        id: view.entry_uuid.clone(),
        name: view.name.clone(),
        kind: view.kind.to_string(),
        // The helm's own stable phase label, not a re-derivation: the
        // serialized `phase` tag, the UI's chip, the diagnostic trail and
        // this reply are one vocabulary, which is what lets an agent quote
        // a state word back to a user who is looking at the panel.
        state: view.state.phase().to_string(),
        current: view.id == asking,
        tailscale: view.tailscale,
    }
}

/// Project one merged session row down to what an agent is told about it.
///
/// Pure, for [`agent_host`]'s reason. The substitutions it makes — the
/// recorded agent label standing in for the raw invocation, empty
/// string standing in for an unclassified status — are the parts a reader
/// has to be able to check without standing up a fleet.
///
/// `current` compares the internal host/session pair before formatting. The
/// same suffix reported by another entry never marks that row as the caller.
/// Rows must have passed boundary ID admission before this pure projection.
///
/// The host NAME is a parameter rather than read from `row.host_name`, and
/// the redundancy is deliberate: `SessionRow` has no way to say "there is
/// no name I can vouch for", so the reply path that discovers exactly that
/// ([`agent_session_reply`], when the mutation's connection is no longer
/// the row's current one) had to encode absence as an empty string —
/// indistinguishable, on the wire, from a host actually named nothing.
/// Passing the name in makes the absence a `None` the caller states
/// explicitly. Listing callers pass the row's own name, which is always one
/// the fleet snapshot vouched for.
fn agent_session(
    row: &crate::aggregate::SessionRow,
    host_name: Option<String>,
    asking_host: HostId,
    asking_session: &str,
) -> AgentSession {
    AgentSession {
        id: SessionRef::new(&row.entry_uuid, &row.info.id)
            .expect("projection requires an admitted ID and a validated entry UUID")
            .to_string(),
        host_id: row.entry_uuid.clone(),
        host: host_name,
        title: row.info.title.clone(),
        cwd: row.info.cwd.clone(),
        agent: agent_label(&row.info),
        status: status_word(&row.info.status).to_string(),
        current: row.host == asking_host && row.info.id == asking_session,
        restart_offer: row.info.restart_offer,
        stale: row.stale,
    }
}

/// The non-secret name for what is running in a session.
///
/// Use the recorded integration kind's word, or [`CUSTOM_AGENT_LABEL`] when
/// there is none. Both Grok launches use the same integration. Only a stored
/// Grok Build selection or declaration can justify the newer word. A legacy
/// row recording just the Grok kind keeps its original label.
///
/// The invocation is never consulted, and that is the whole design. See
/// [`AgentSession::agent`] for why this label must not carry a credential:
/// the listing is fleet-wide and reachable with any one session's
/// credential. An earlier version took the invocation's first word and
/// stripped it to a basename, which leaked a leading `KEY=secret` whole
/// (`ANTHROPIC_API_KEY=sk-… claude` became the label) and read every `env …`
/// launch as `env`. Parsing the command line more cleverly would only move
/// the next such shape somewhere else; a label drawn from a closed vocabulary
/// cannot leak anything, whatever the user typed.
#[warn(clippy::wildcard_enum_match_arm)]
fn agent_label(info: &farhelm_proto::SessionInfo) -> String {
    use farhelm_proto::{AgentKind, LaunchHarness};
    let label = match info.agent_kind {
        AgentKind::Generic => CUSTOM_AGENT_LABEL,
        AgentKind::Grok => match info.launch.agent_type() {
            Some(LaunchHarness::GrokBuild) => "grok-build",
            // A missing selection is normal for a legacy row. Even a peer
            // sending inconsistent fields cannot imply the new choice.
            None
            | Some(
                LaunchHarness::Grok
                | LaunchHarness::Codex
                | LaunchHarness::Claude
                | LaunchHarness::Muse
                | LaunchHarness::Cursor
                | LaunchHarness::OpenCode
                | LaunchHarness::Goose
                | LaunchHarness::Pi
                | LaunchHarness::Omp
                | LaunchHarness::Antigravity
                | LaunchHarness::AntigravityAcp
                | LaunchHarness::Bash
                | LaunchHarness::Zsh
                | LaunchHarness::Custom,
            ) => info.agent_kind.word(),
        },
        AgentKind::Claude
        | AgentKind::Codex
        | AgentKind::Goose
        | AgentKind::Pi
        | AgentKind::Omp
        | AgentKind::Antigravity
        | AgentKind::AntigravityAcp
        | AgentKind::Muse
        | AgentKind::Custom => info.agent_kind.word(),
    };
    label.to_string()
}

/// The `agent` label for a session with no supported agent kind: a generic
/// program, or a row from a supervisor too old to report a kind at all.
const CUSTOM_AGENT_LABEL: &str = "custom";

/// The status word a user sees for one session, or `""` for a session
/// nothing has classified.
///
/// The empty string is deliberate and is the whole reason this is a
/// function rather than a serde tag. `SessionStatus::Unknown` is plumbing
/// that must never render as a verdict (see that variant's docs): a client
/// showing the word "unknown" looks like it has decided something. Absent
/// text is this wire's way of saying the same thing the UI's absent badge
/// says.
///
/// Exit codes and stop annotations are deliberately NOT folded in the way
/// the UI's badge folds them. The badge is one capped string a person
/// reads; this is a column in a table an agent may go on to match against,
/// so the word stays a word. Staleness is separate
/// fields for the same reason — see [`AgentSession::stale`].
fn status_word(status: &SessionStatus) -> &'static str {
    match status {
        SessionStatus::Running => "running",
        SessionStatus::Waiting => "waiting",
        SessionStatus::Idle => "idle",
        SessionStatus::Exited { .. } => "exited",
        SessionStatus::Interrupted => "interrupted",
        SessionStatus::Error { .. } => "error",
        SessionStatus::Unknown => "",
    }
}

/// A test's `farhelm agent create --command <command> --no-yolo` on a named
/// host: the create shape most relay tests need, spelled once.
#[cfg(test)]
pub(crate) fn command_create(
    host: &str,
    cwd: &str,
    command: &str,
    title: Option<&str>,
    intent_key: Option<&str>,
) -> AgentVerb {
    AgentVerb::Create {
        conversation: None,
        host: Some(host.to_string()),
        templates: Vec::new(),
        edits: farhelm_proto::launcher::TemplateFields {
            kind: Some(farhelm_proto::launcher::LauncherKind::Command),
            command: Some(command.to_string()),
            yolo: Some(false),
            destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                cwd.to_string(),
            )),
            name: title.map(str::to_string),
            ..Default::default()
        },
        intent_key: intent_key.map(str::to_string),
        confirm_yolo: false,
        spawn: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::{HostStateView, HostView, RefreshView};
    use farhelm_proto::{RestartOffer, SessionInfo};

    /// An agent's key belongs to one registry, asking session and authenticated
    /// host, including when another host claims the same session ID and raw key.
    ///
    /// Why it matters: nothing else in a create or clone records who asked,
    /// so a child re-running its parent's keyed create used to get the
    /// parent's result back, which is the child itself, reported as the new
    /// session (R-76B1T: keys are scoped to the
    /// asking session). The full tuple must be unambiguous and bounded even
    /// when the supervisor supplies an unusually long session ID. No key
    /// stays no key; retrying the same tuple keeps the stored key.
    #[farhelm_testtrace::test]
    fn agent_intent_keys_are_scoped_to_the_registry_host_and_session() {
        let namespace = "first-registry";
        let parent = asker_scoped_intent_key(namespace, "a", "parent-session", Some("k".into()));
        let child = asker_scoped_intent_key(namespace, "a", "child-session", Some("k".into()));
        assert_ne!(parent, child);
        assert_ne!(
            parent,
            asker_scoped_intent_key(namespace, "b", "parent-session", Some("k".into()))
        );
        assert_ne!(
            parent,
            asker_scoped_intent_key("other-registry", "a", "parent-session", Some("k".into()))
        );
        assert_eq!(
            parent,
            asker_scoped_intent_key(namespace, "a", "parent-session", Some("k".into()))
        );
        assert_ne!(
            asker_scoped_intent_key(namespace, "a", "ab", Some("c".into())),
            asker_scoped_intent_key(namespace, "a", "a", Some("bc".into()))
        );
        assert_eq!(
            asker_scoped_intent_key(namespace, "a", "parent-session", None),
            None
        );
        let long = asker_scoped_intent_key(
            namespace,
            "00000000-0000-4000-8000-000000000001",
            &"s".repeat(1024),
            Some("x".repeat(512)),
        )
        .unwrap();
        assert!(long.starts_with("agent-v3-"));
        assert!(long.len() <= 512, "{}", long.len());
    }

    /// Recovered registries can assign identical numeric host IDs. Even when
    /// the supplied session, key and request are unchanged, their target-side
    /// reservations must differ: a request digest cannot supply the missing
    /// registry identity. A lost tail can also reuse a number within the same
    /// namespace, so distinct entry UUIDs must suffice without a namespace change.
    #[farhelm_testtrace::test]
    async fn agent_intent_keys_distinguish_fresh_registries() {
        let dir = tempfile::tempdir().unwrap();
        let first = crate::store::HelmStore::open(&dir.path().join("first.db"))
            .await
            .unwrap();
        let second = crate::store::HelmStore::open(&dir.path().join("second.db"))
            .await
            .unwrap();
        let first_host = first.list_hosts().await.unwrap()[0].id;
        let second_host = second.list_hosts().await.unwrap()[0].id;
        assert_eq!(
            first_host, second_host,
            "premise: independently assigned host IDs collide"
        );
        let first_entry = first.entry_uuid_of(first_host).await.unwrap().unwrap();
        let second_entry = second.entry_uuid_of(second_host).await.unwrap().unwrap();
        assert_ne!(first_entry, second_entry, "premise: distinct host entries");
        let first_namespace = first.registry_namespace().await.unwrap();
        let second_namespace = second.registry_namespace().await.unwrap();
        assert_ne!(
            first_namespace, second_namespace,
            "premise: registries have distinct namespaces"
        );
        assert_ne!(
            asker_scoped_intent_key(
                &first_namespace,
                &first_entry,
                "same-session",
                Some("same-key".into())
            ),
            asker_scoped_intent_key(
                &second_namespace,
                &first_entry,
                "same-session",
                Some("same-key".into())
            ),
            "the same request must not find another registry's approved reservation"
        );
        let same_registry_key = |entry| {
            asker_scoped_intent_key(
                &first_namespace,
                entry,
                "same-session",
                Some("same-key".into()),
            )
        };
        assert_ne!(
            same_registry_key(&first_entry),
            same_registry_key(&second_entry),
            "a reused host number must not find the previous entry's approved reservation"
        );
    }

    /// The helm's parsed clone refuses an explicitly empty cwd.
    ///
    /// Why it matters: the helm treats supervisors as untrusted, and a clone
    /// with `cwd: Some("")` would otherwise replace the source session's
    /// directory with an empty path that only the target supervisor then
    /// refuses, possibly after the request's idempotency key was recorded.
    /// Spec: `Some("")` is refused here; an absent cwd stays legal.
    #[farhelm_testtrace::test]
    fn clone_parsing_refuses_an_explicitly_empty_cwd() {
        let clone = |cwd: Option<&str>| AgentVerb::Clone {
            source_session_id: Some("source".to_string()),
            host: Some("host".to_string()),
            cwd: cwd.map(str::to_string),
            title: None,
            intent_key: None,
            confirm_yolo: false,
        };
        assert!(
            ParsedAgentVerb::parse(clone(Some("")))
                .unwrap_err()
                .contains("--cwd must not be empty")
        );
        assert!(ParsedAgentVerb::parse(clone(None)).is_ok());
        assert!(ParsedAgentVerb::parse(clone(Some("/work"))).is_ok());
    }

    /// A malformed request keeps its first authoritative refusal as the wire
    /// fields become typed. In particular, later bad fields cannot hide an
    /// absent selector, and prompt target checks precede prompt text checks.
    #[farhelm_testtrace::test]
    fn parsed_verbs_preserve_refusal_precedence() {
        let rename = |session_id: Option<&str>, expected_title: Option<&str>| AgentVerb::Rename {
            session_id: session_id.map(str::to_string),
            expected_title: expected_title.map(str::to_string),
            title: String::new(),
        };
        let clone = |source: Option<&str>, host: Option<&str>| AgentVerb::Clone {
            source_session_id: source.map(str::to_string),
            host: host.map(str::to_string),
            cwd: Some(String::new()),
            title: None,
            intent_key: None,
            confirm_yolo: false,
        };
        let prompt = |session_id: Option<&str>, prompt: &str| AgentVerb::Prompt {
            session_id: session_id.map(str::to_string),
            prompt: prompt.to_string(),
        };
        for (verb, expected) in [
            (
                rename(None, None),
                "--session is required and must not be empty",
            ),
            (
                rename(Some(""), None),
                "--session is required and must not be empty",
            ),
            (
                rename(Some("target"), None),
                "--expected-title is required (an explicitly empty title is legal)",
            ),
            (
                clone(None, None),
                "--source-session is required and must not be empty",
            ),
            (
                clone(Some(""), Some("")),
                "--source-session is required and must not be empty",
            ),
            // A missing host is the helm's to refuse once it knows the source
            // is not in an environment (`clone_for_agent`), so parsing moves
            // on to the next field.
            (
                clone(Some("source"), None),
                "--cwd must not be empty; omit it to use the source session's directory",
            ),
            (clone(Some("source"), Some("")), "--host must not be empty"),
            (
                clone(Some("source"), Some("host")),
                "--cwd must not be empty; omit it to use the source session's directory",
            ),
            (
                prompt(None, "\u{1b}"),
                "--session is required and must not be empty",
            ),
            (
                prompt(Some("target\n"), ""),
                "--session must not contain control characters",
            ),
            (
                prompt(Some("target"), "\u{1b}"),
                "an initial prompt cannot contain control characters other than newline and tab",
            ),
            (
                prompt(Some("target"), " \t\n "),
                "a prompt for a running agent must contain non-whitespace text",
            ),
            (
                AgentVerb::TemplateCreate {
                    name: String::new(),
                    fields: Default::default(),
                    host: Some(String::new()),
                    shortcuts: Default::default(),
                },
                "the template name is required and must not be empty",
            ),
            (
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    name: "name".into(),
                    fields: Default::default(),
                    host: Some(String::new()),
                    shortcuts: Default::default(),
                },
                "--host must not be empty",
            ),
            (
                AgentVerb::TemplateDelete {
                    name: String::new(),
                },
                "the template name is required and must not be empty",
            ),
        ] {
            assert_eq!(ParsedAgentVerb::parse(verb).unwrap_err(), expected);
        }
        let oversize_with_control = format!(
            "{}\u{1b}",
            "x".repeat(farhelm_proto::launcher::TEMPLATE_FIELDS_CAP)
        );
        assert_eq!(
            ParsedAgentVerb::parse(prompt(Some("target"), &oversize_with_control)).unwrap_err(),
            "an initial prompt must fit within the 64 KiB launch budget"
        );
    }

    /// The parsed boundary guarantees nonempty selectors without normalizing
    /// request bytes used by routing or digests. Other fields retain their
    /// existing empty-value rules rather than inheriting the selector rule.
    #[farhelm_testtrace::test]
    fn parsed_verbs_preserve_original_bytes_and_legal_empty_fields() {
        assert!(NonEmptyString::new(String::new(), "empty").is_err());
        let ParsedAgentVerb::Rename {
            session_id,
            expected_title,
            title,
        } = ParsedAgentVerb::parse(AgentVerb::Rename {
            session_id: Some(" target ".into()),
            expected_title: Some(String::new()),
            title: String::new(),
        })
        .unwrap()
        else {
            panic!("a valid rename remains a rename")
        };
        assert_eq!(session_id.as_str(), " target ");
        assert!(expected_title.is_empty());
        assert!(title.is_empty());
        let ParsedAgentVerb::Prompt { prompt, .. } = ParsedAgentVerb::parse(AgentVerb::Prompt {
            session_id: Some("target".into()),
            prompt: " \tmessage\n ".into(),
        })
        .unwrap() else {
            panic!("a valid prompt remains a prompt")
        };
        assert_eq!(prompt.as_str(), " \tmessage\n ");
        let ParsedAgentVerb::Clone {
            source_session_id,
            host,
            cwd,
            title,
            intent_key,
        } = ParsedAgentVerb::parse(AgentVerb::Clone {
            source_session_id: Some(" source ".into()),
            host: Some(" host ".into()),
            cwd: Some(" /work ".into()),
            title: Some(String::new()),
            intent_key: Some(String::new()),
            confirm_yolo: true,
        })
        .unwrap()
        else {
            panic!("a valid clone remains a clone")
        };
        assert_eq!(source_session_id.as_str(), " source ");
        assert_eq!(host.unwrap().as_str(), " host ");
        assert_eq!(cwd.unwrap().as_str(), " /work ");
        assert_eq!(title.as_deref(), Some(""));
        assert_eq!(intent_key.as_deref(), Some(""));
        let ParsedAgentVerb::Create { host, edits, .. } =
            ParsedAgentVerb::parse(AgentVerb::Create {
                conversation: None,
                host: None,
                templates: vec![],
                edits: farhelm_proto::launcher::TemplateFields {
                    prompt: Some(String::new()),
                    ..Default::default()
                },
                intent_key: None,
                confirm_yolo: true,
                spawn: None,
            })
            .unwrap()
        else {
            panic!("a valid create remains a create")
        };
        assert!(host.is_none());
        assert_eq!(edits.prompt.as_deref(), Some(""));
        assert!(matches!(
            ParsedAgentVerb::parse(AgentVerb::OpenUrl { url: String::new() }).unwrap(),
            ParsedAgentVerb::OpenUrl { url } if url.is_empty()
        ));
    }

    const TEST_ENTRY: &str = "00000001-0000-4000-8000-000000000000";

    /// Public references in tests come from the same actor snapshot as routing.
    /// The helper also works for disconnected hosts, whose entries remain registered.
    fn full_id(h: &Harness, host: HostId, bare: &str) -> String {
        let status = h
            .manager
            .status(host)
            .expect("premise: the entry has an actor");
        SessionRef::new(&status.entry_uuid, bare)
            .expect("fixture IDs are admitted")
            .to_string()
    }

    /// Target parsing keeps equal suffixes separate and refuses remembered bare
    /// IDs. The authenticated own-bare exception precedes even a valid full parse.
    #[farhelm_testtrace::test]
    async fn target_references_bind_the_entry_and_own_bare_equality_wins_first() {
        let (h, local, remote) = two_host_fleet().await;
        let origin = origin_of(&h, local);
        for host in [local, remote] {
            let target = resolve_target(
                &h.state,
                origin,
                full_id(&h, host, "shared"),
                "asker",
                "stop",
            )
            .await
            .unwrap();
            assert_eq!(target, SessionKey::new(host, "shared"));
        }
        let error = resolve_target(&h.state, origin, "local-old".into(), "asker", "stop")
            .await
            .expect_err("a uniquely known bare target is still refused");
        assert_eq!(crate::error_kind(&error), ErrorKind::InvalidRequest);
        assert!(error.to_string().contains("farhelm agent sessions"));
        let looks_full = full_id(&h, remote, "x");
        assert!(
            SessionRef::new(TEST_ENTRY, &looks_full).is_ok(),
            "premise: full-looking bare ID fits admission"
        );
        let target = resolve_target(&h.state, origin, looks_full.clone(), &looks_full, "stop")
            .await
            .unwrap();
        assert_eq!(target, SessionKey::new(local, looks_full));
    }

    /// Disabled prompts must refuse even full-self requests before liveness;
    /// enabled prompts and Delete must reject that pair before any card or I/O.
    #[farhelm_testtrace::test]
    async fn full_self_targets_cannot_enter_delete_or_prompt_request_fences() {
        let (h, local, _) = two_host_fleet().await;
        let origin = origin_of(&h, local);
        let target = full_id(&h, local, "local-live");
        let disabled = HelmAgentRequests::for_state(&h.state)
            .handle(
                AgentOrigin {
                    connection: origin.connection + 1,
                    ..origin
                },
                "local-live",
                AgentVerb::Prompt {
                    session_id: Some(target.clone()),
                    prompt: "text".into(),
                },
            )
            .await;
        assert!(
            matches!(disabled, AgentOutcome::Err { kind: ErrorKind::Unauthorized, ref message }
            if message == AGENT_PROMPTS_OFF_REFUSAL)
        );
        for verb in [
            AgentVerb::Delete {
                session_id: Some(target.clone()),
                stop_if_running: true,
            },
            AgentVerb::Prompt {
                session_id: Some(target),
                prompt: "text".into(),
            },
        ] {
            let outcome = tokio::time::timeout(
                RESPONDER_JOIN_BUDGET,
                HelmAgentRequests::with_prompts_enabled(&h.state).handle(
                    origin,
                    "local-live",
                    verb,
                ),
            )
            .await
            .expect("self refusal must not wait for its own request fence");
            assert!(
                matches!(outcome, AgentOutcome::Err { kind: ErrorKind::InvalidRequest, ref message }
                if message.contains("itself")),
                "{outcome:?}"
            );
            assert!(h.state.approvals.list().is_empty());
        }
    }

    /// Successful replies retain the operation's entry prefix when that entry
    /// disappears. A full-looking peer suffix cannot choose the caller's entry.
    #[farhelm_testtrace::test]
    async fn removed_entry_mutation_replies_keep_the_claims_prefix_without_metadata() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let _seen = spawn_create_responder(peer, None);
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        let (claim, _) = crate::sessions::host_client(&h.state, remote).unwrap();
        let bare = full_id(&h, local, "x");
        let expected = SessionRef::new(&claim.entry_uuid, &bare)
            .unwrap()
            .to_string();
        h.store.remove_ssh_host(remote).await.unwrap();
        h.manager.sync_registry().await.unwrap();
        assert!(
            h.manager.status(remote).is_none(),
            "premise: the operation's entry is gone"
        );
        let info = session(&bare, 1);
        for reply in [
            agent_created_reply(&h.state, &claim, info.clone(), local, "asker"),
            agent_restarted_reply(&h.state, &claim, info.clone(), local, "asker"),
            agent_session_reply(&h.state, &claim, info, local, "asker"),
        ] {
            let row = match reply {
                AgentReply::Created { session }
                | AgentReply::Restarted { session }
                | AgentReply::Session { session } => session,
                other => panic!("a successful mutation row, got {other:?}"),
            };
            assert_eq!(row.id, expected);
            assert_eq!(row.host_id, claim.entry_uuid);
            assert!(row.stale);
            assert_eq!(row.host, None);
        }
    }

    /// A deterministic entry UUID keeps pure host-projection fixtures independent
    /// of the registry while preserving a distinct identity for each host number.
    fn host_view(id: i64, name: &str, kind: &'static str, state: HostStateView) -> HostView {
        HostView {
            id,
            tailscale: false,
            entry_uuid: format!("{id:08x}-0000-4000-8000-000000000000"),
            kind: kind.to_string(),
            environment: None,
            container_check: None,
            name: name.to_string(),
            destination: None,
            alias: None,
            identity: None,
            remote_farhelm: None,
            remote_state_dir: None,
            yolo_without_asking: false,
            commands_without_asking: false,
            own_sessions_without_asking: false,
            is_session_owned: false,
            links_without_asking: false,
            local_links_without_asking: false,
            icon: Default::default(),
            color: Default::default(),
            state,
            connection_failure: None,
            incarnation: 1,
            trash_epoch: 0,
            wake_outcome: None,
            credentials: None,
            outbound_tunnels: None,
            tunnels: None,
            credential_warning: None,
            provisioning_warning: None,
        }
    }

    fn session_info(id: &str, status: SessionStatus) -> SessionInfo {
        SessionInfo {
            persistent_hook_setup: Default::default(),
            terminal_missing: false,
            screen_yolo: false,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            // Matches the `claude` invocation below, as a supervisor's
            // basename recognition would have recorded it.
            agent_kind: farhelm_proto::AgentKind::Claude,
            id: id.to_string(),
            title: "a title".to_string(),
            created_at: 1,
            last_activity_at: 1,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/w".to_string(),
            canonical_cwd: None,
            invocation: "claude --dangerously".to_string(),
            launch: farhelm_proto::SessionLaunch::plain_command("claude --dangerously"),
            status,
            annotation: None,
            restart_offer: RestartOffer::NotCaptured,
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        }
    }

    /// One internal bare row with an independently supplied entry prefix. Tests
    /// that move it to another host must change both fields as a snapshot would.
    fn session_row(info: SessionInfo, host_name: &str) -> crate::aggregate::SessionRow {
        crate::aggregate::SessionRow {
            info,
            host: 1,
            entry_uuid: TEST_ENTRY.to_string(),
            host_identity: None,
            host_name: host_name.to_string(),
            seen_activity_at: None,
            seen_marked_at: None,
            pinned: false,
            pin_position: None,
            group: None,
            mute: None,
            activity_order_hold: None,
            notifications_read_through: 0,
            stale: false,
            blocked: false,
        }
    }

    /// [`agent_session`] as the LISTING path calls it: with the row's own
    /// host name, which is the name a fleet snapshot already vouched for.
    ///
    /// A helper rather than the argument spelled out at a dozen call sites
    /// because the interesting variable in these tests is never the name —
    /// it is `current`, `agent`, `stale`. The one caller that
    /// passes something else is `agent_session_reply`, whose own test
    /// exercises the `None` case deliberately.
    fn projected(
        row: &crate::aggregate::SessionRow,
        asking_host: HostId,
        asking_session: &str,
    ) -> AgentSession {
        agent_session(
            row,
            Some(row.host_name.clone()),
            asking_host,
            asking_session,
        )
    }

    /// Spec: a lost target-supervisor connection is classified by PHASE and
    /// by verb class — never enqueued is retry-safe `Unavailable` for both
    /// classes, and a MUTATION that was enqueued and never answered is
    /// `Timeout` carrying the check-before-retrying remedy.
    ///
    /// This is the far hop's half of the vocabulary the near hop already
    /// speaks (`service::agent_relay`), and the table is asserted whole
    /// rather than by its interesting cell: the three non-mutating outcomes
    /// are what keep the remedy from spreading to callers who cannot act on
    /// it, and the `Internal` fallback is what keeps this classifier from
    /// swallowing failures that have nothing to do with the transport — an
    /// unknown session, a refused title — whose own kinds a caller needs.
    ///
    /// The error is wrapped in anyhow CONTEXT rather than handed over bare,
    /// because that is how it arrives in production (every call site adds
    /// which operation it was attempting) and because a `downcast_ref` on
    /// the chain alone would not see through it — the reason
    /// [`crate::find_cause`] exists.
    #[farhelm_testtrace::test]
    fn a_dead_target_connection_is_classified_by_phase_and_verb_class() {
        let wrapped = |lost: crate::SupervisorTransportError| {
            anyhow::Error::new(lost).context("stopping session s9 on host builder")
        };

        for mutating in [true, false] {
            let outcome =
                transport_outcome(&wrapped(crate::SupervisorTransportError::NotSent), mutating)
                    .expect("a transport failure must be classified");
            let AgentOutcome::Err { kind, message } = outcome else {
                panic!("a dead connection cannot succeed");
            };
            assert_eq!(
                kind,
                ErrorKind::Unavailable,
                "nothing was sent, so nothing happened, whatever the verb was"
            );
            assert!(
                !message.contains(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY),
                "an unsent request has no outcome to check: {message}"
            );
            assert!(
                message.contains("stopping session s9"),
                "the chain names what was attempted and must survive: {message}"
            );
        }

        let AgentOutcome::Err { kind, message } = transport_outcome(
            &wrapped(crate::SupervisorTransportError::SentUnanswered),
            true,
        )
        .expect("a transport failure must be classified") else {
            panic!("a dead connection cannot succeed");
        };
        assert_eq!(
            kind,
            ErrorKind::Timeout,
            "a mutation the target may already have applied is outcome-unknown, not retry-safe"
        );
        assert!(
            message.contains(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY),
            "and must say what to do about it: {message}"
        );

        let AgentOutcome::Err { kind, .. } = transport_outcome(
            &wrapped(crate::SupervisorTransportError::SentUnanswered),
            false,
        )
        .expect("a transport failure must be classified") else {
            panic!("a dead connection cannot succeed");
        };
        assert_eq!(
            kind,
            ErrorKind::Unavailable,
            "a listing has nothing to double-apply however far it got"
        );

        assert!(
            transport_outcome(&anyhow::anyhow!("no such session: s9"), true).is_none(),
            "a refusal that is not a transport failure must keep its own classification"
        );
    }

    /// Spec: a target supervisor that answers a MUTATION with a correlated
    /// reply of the wrong variant is the same outcome-unknown ending a dead
    /// connection is, while the same fault on a LISTING keeps its own
    /// classification.
    ///
    /// The asymmetry is the content. Both cases are a peer violating the
    /// protocol, but only one of them is a question about durable state: the
    /// `stop` was sent, and a peer broken enough to answer it with a rename
    /// confirmation is exactly as likely to have stopped the session first
    /// as not. An `Internal` there — which is what an untyped "unexpected
    /// reply" error classifies as — hands the agent the one kind that says
    /// nothing about retrying, for the situation where that is the whole
    /// question. A listing has nothing to double-apply, so this classifier
    /// declines it and `error_kind`'s `Internal` stands, which is the honest
    /// word for a peer that should not have said that.
    #[farhelm_testtrace::test]
    fn a_wrong_lifecycle_reply_is_outcome_unknown_for_a_mutation_only() {
        let wrapped = anyhow::Error::new(crate::SupervisorTransportError::SentWrongReply {
            request: "StopSession",
            reply: "SessionRenamed",
        })
        .context("stopping session s9 on host builder");

        let AgentOutcome::Err { kind, message } = transport_outcome(&wrapped, true)
            .expect("a wrong reply to a mutation must be classified")
        else {
            panic!("a wrong reply cannot succeed");
        };
        assert_eq!(
            kind,
            ErrorKind::Timeout,
            "the request was sent, so its outcome is unknown rather than retry-safe"
        );
        assert!(
            message.contains(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY),
            "and must say what to do about it: {message}"
        );
        assert!(
            message.contains("stopping session s9"),
            "the chain names what was attempted and must survive: {message}"
        );

        assert!(
            transport_outcome(&wrapped, false).is_none(),
            "a listing's wrong reply is a protocol fault, not an unavailability"
        );
    }

    /// Spec: a transport failure marked [`ReadOnlyPhase`] is classified by
    /// the LISTING rules even when the verb around it is mutating — an
    /// unusable reply keeps its own `Internal`, and a lost one is retry-safe
    /// `Unavailable` with no mutation remedy attached.
    ///
    /// The phase and the verb are different questions, and `clone` is where
    /// they come apart: it SNAPSHOTS its source with a plain listing before
    /// dispatching any create. A classifier that read only the verb's class
    /// would answer a source-snapshot failure with "delivered, outcome
    /// unknown — go check the fleet before retrying", about a create that
    /// provably never left this process. That is worse than unhelpful: the
    /// remedy costs the agent a fleet listing and a decision, and the
    /// honest answer is that retrying is free.
    ///
    /// Pinned here rather than end to end because the spliced fleet harness
    /// answers `ListSessions` itself on every scripted peer's behalf
    /// (`rest_harness`'s module docs), so no handler-level fixture can make
    /// a source snapshot fail at the transport. The error below is built the
    /// way `clone_for_agent` builds it — the marker over the drain's own
    /// context over the typed cause — so the layering it depends on is part
    /// of what is asserted.
    #[farhelm_testtrace::test]
    fn a_read_only_phase_of_a_mutating_verb_is_classified_as_a_listing() {
        let snapshot_failure = |lost: crate::SupervisorTransportError| {
            anyhow::Error::new(lost)
                .context("listing a page of the host's sessions")
                .context(ReadOnlyPhase("reading the session to clone"))
        };

        assert!(
            transport_outcome(
                &snapshot_failure(crate::SupervisorTransportError::SentWrongReply {
                    request: "ListSessions",
                    reply: "SessionCreated",
                }),
                true,
            )
            .is_none(),
            "a source snapshot's wrong reply is a protocol fault, not the clone's outcome-unknown"
        );

        for lost in [
            crate::SupervisorTransportError::NotSent,
            crate::SupervisorTransportError::SentUnanswered,
        ] {
            let error = snapshot_failure(lost.clone());
            let AgentOutcome::Err { kind, message } =
                transport_outcome(&error, true).expect("a transport failure must be classified")
            else {
                panic!("a dead connection cannot succeed");
            };
            assert_eq!(
                kind,
                ErrorKind::Unavailable,
                "no create has been dispatched yet, so {lost:?} is retry-safe"
            );
            assert!(
                !message.contains(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY),
                "a snapshot that failed has no mutation outcome to check: {message}"
            );
            assert!(
                message.contains("reading the session to clone"),
                "the agent must be told WHICH half of the clone failed: {message}"
            );
        }
    }

    /// Spec: [`escape_for_log`] neutralizes the two families that can forge
    /// an audit line's PRESENTATION — control characters and the invisible
    /// or direction-changing formatting characters — and leaves ordinary
    /// text, including ordinary non-ASCII text, exactly as it was.
    ///
    /// The last clause is half the point. An escaper that mangled every
    /// non-ASCII character would be trivially "safe" and would make the
    /// audit trail useless for any fleet whose session ids or hosts are not
    /// English, so the test pins what must NOT be touched as firmly as what
    /// must. The bidi and zero-width cases are the ones a bare
    /// `is_control` filter misses: U+202E reverses how the rest of the line
    /// renders, and U+200B lets two visibly identical ids be different
    /// strings — both of which turn "which session acted on which" into a
    /// question the log answers wrongly rather than not at all.
    #[farhelm_testtrace::test]
    fn log_escaping_covers_bidi_and_zero_width_as_well_as_control_characters() {
        assert_eq!(escape_for_log("ordinary-id"), "ordinary-id");
        assert_eq!(
            escape_for_log("café-Ω-日本"),
            "café-Ω-日本",
            "ordinary non-ASCII text must survive intact"
        );
        assert_eq!(
            escape_for_log("one\ntwo"),
            "one\\u{000a}two",
            "a newline must not be able to forge a second log line"
        );
        assert_eq!(
            escape_for_log("a\u{202e}b"),
            "a\\u{202e}b",
            "a bidi override must not reorder the line around it"
        );
        assert_eq!(
            escape_for_log("a\u{200b}b"),
            "a\\u{200b}b",
            "a zero-width space must not make two ids look like one"
        );
        assert_eq!(
            escape_for_log("a\u{2028}b"),
            "a\\u{2028}b",
            "a line separator breaks lines in some viewers exactly as a newline does"
        );
    }

    /// Spec: a host is reported by its display NAME, its kind word, the
    /// helm's own phase label, a `current` flag true for exactly the
    /// asking session's host, and a `tailscale` flag copied from the host's
    /// own Tailscale setting without changing its kind word.
    ///
    /// This matters because every later verb an agent gets — create, clone
    /// — names its target by the `name` in this reply, so a projection that
    /// dropped or rewrote it would leave an agent with no way to name a
    /// host at all.
    ///
    /// Pin the literal states scripts read from the agent CLI. Deriving the
    /// expectations from `phase()` would let a rename break scripts unnoticed.
    /// `hosts::phase_matches_the_serialized_tag` separately checks that the
    /// helm agrees with the serializer.
    #[farhelm_testtrace::test]
    fn hosts_are_projected_with_the_helms_own_phase_vocabulary() {
        let connected = host_view(
            1,
            "this machine",
            "local",
            HostStateView::Connected {
                identity: None,
                build_version: "0.0.0".to_string(),
                old_version: true,
                newer_version: false,
                refresh: RefreshView::Pending,
            },
        );
        let mut unreachable = host_view(
            2,
            "builder",
            "ssh",
            HostStateView::Unreachable {
                cause: "transport-failure".to_string(),
                last_error: "no route".to_string(),
            },
        );
        unreachable.tailscale = true;

        let mine = agent_host(&connected, 1);
        assert_eq!(mine.name, "this machine");
        assert_eq!(mine.kind, "local");
        assert_eq!(mine.state, "connected");
        assert!(mine.current);
        assert!(!mine.tailscale);

        let theirs = agent_host(&unreachable, 1);
        assert_eq!(theirs.name, "builder");
        assert_eq!(theirs.kind, "ssh", "Tailscale does not change the kind");
        assert_eq!(theirs.state, "unreachable-reprobing");
        assert!(!theirs.current);
        assert!(theirs.tailscale);

        // Agents see the same phase whether Farhelm requested suspension
        // or discovered it in progress.
        for (requested_at, observed_at) in [
            (Some(1_700_000_000_000), None),
            (None, Some(1_700_000_000_000)),
        ] {
            let changing = host_view(
                3,
                "build",
                "tensorlake",
                HostStateView::EnvironmentChanging {
                    starting: false,
                    direction: farhelm_proto::LifecycleDirection::Suspending,
                    requested_at,
                    observed_at,
                },
            );
            assert_eq!(agent_host(&changing, 1).state, "environment-changing");
        }
    }

    /// Another host can ask for the fleet listing. The same row must carry
    /// SSH's error to the GUI and only the phase to that agent.
    #[farhelm_testtrace::test]
    fn agent_discovery_omits_private_connection_failures() {
        let mut view = host_view(
            2,
            "builder",
            "ssh",
            HostStateView::Unreachable {
                cause: "transport-failure".into(),
                last_error: "no route".into(),
            },
        );
        view.connection_failure = Some(farhelm_proto::ui_channel::ConnectionFailure {
            detail: "private-ssh-error".into(),
            sign_in: Some("private-ssh-error".into()),
        });
        let gui = serde_json::to_value(&view).unwrap();
        assert_eq!(gui["connection_failure"]["detail"], "private-ssh-error");
        let decoded: HostView = serde_json::from_value(gui).unwrap();
        assert_eq!(decoded.connection_failure, view.connection_failure);
        assert!(!format!("{view:?}").contains("private-ssh-error"));

        let agent = serde_json::to_value(agent_host(&view, 1)).unwrap();
        assert_eq!(agent["state"], "unreachable-reprobing");
        assert!(agent.get("connection_failure").is_none());
        assert!(!agent.to_string().contains("private-ssh-error"));
    }

    /// Spec: a session's `agent` label is the supervisor-recorded agent
    /// kind's word, or `custom`; the invocation never contributes a single
    /// character.
    ///
    /// This is the fleet-wide label any attached session's credential can
    /// read, so it is a redaction boundary. The two command-line shapes
    /// pinned here are the ones that broke the old "first word's basename"
    /// rule: a leading `NAME=secret` assignment surfaced the secret whole,
    /// and every `env …` launch (including the helm's own composed Goose
    /// launches) read as `env`.
    #[farhelm_testtrace::test]
    fn a_sessions_agent_is_its_agent_kind_or_custom() {
        let raw = session_row(session_info("s1", SessionStatus::Running), "this machine");
        assert_eq!(projected(&raw, 1, "s1").agent, "claude");

        let mut leading_secret = session_info(
            "s2",
            SessionStatus::Error {
                detail: "exec failed".to_string(),
                failed_run: None,
                agent_ended: false,
            },
        );
        leading_secret.invocation = "ANTHROPIC_API_KEY=sk-secret-value claude".to_string();
        leading_secret.agent_kind = farhelm_proto::AgentKind::Generic;
        let row = session_row(leading_secret, "this machine");
        assert_eq!(
            projected(&row, 1, "s1").agent,
            "custom",
            "a leading assignment must never reach this wire"
        );

        let mut composed_goose = session_info("s3", SessionStatus::Running);
        composed_goose.invocation =
            "env GOOSE_THINKING_EFFORT=high GOOSE_MODE=auto goose session".to_string();
        composed_goose.agent_kind = farhelm_proto::AgentKind::Goose;
        let row = session_row(composed_goose, "this machine");
        assert_eq!(projected(&row, 1, "s1").agent, "goose");

        let mut unrecognized = session_info("s4", SessionStatus::Running);
        unrecognized.invocation = "/opt/bin/my-tool --token abc123".to_string();
        unrecognized.agent_kind = farhelm_proto::AgentKind::Generic;
        let row = session_row(unrecognized, "this machine");
        assert_eq!(projected(&row, 1, "s1").agent, "custom");
    }

    /// An offline host can still have a pre-upgrade Resume offer. On both
    /// hosts keep the saved agent word and withhold that offer. The same
    /// command text can describe either Grok and may contain credentials,
    /// so only the typed choice can justify the new label.
    #[farhelm_testtrace::test]
    async fn grok_session_labels_and_offers_follow_the_recorded_launch() {
        use farhelm_proto::{AgentKind, CommandLaunch, LaunchHarness, SessionLaunch};
        let command = "KEY=secret-value wrapper {farhelm_args}";
        let declared = |agent| {
            SessionLaunch::Command(CommandLaunch {
                agent: Some(agent),
                command: command.into(),
                custom_agent: None,
                resume: Some("wrapper --resume {conversation} {farhelm_args}".into()),
                yolo: false,
            })
        };
        let legacy = SessionLaunch::Legacy {
            invocation: "grok --no-leader".into(),
            agent_kind: AgentKind::Grok,
            resume_template: Some(vec![
                "grok".into(),
                "--resume".into(),
                "{conversation}".into(),
            ]),
        };
        let mut rows = Vec::new();
        for (id, launch) in [
            ("old", declared(LaunchHarness::Grok)),
            ("new", declared(LaunchHarness::GrokBuild)),
            ("legacy", legacy),
        ] {
            assert_eq!(launch.agent_kind(), AgentKind::Grok);
            rows.push(SessionInfo {
                agent_kind: launch.agent_kind(),
                invocation: launch.display_command(),
                launch,
                restart_offer: RestartOffer::Resume,
                ..session(id, 1)
            });
        }
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".into()),
                sessions: rows.clone(),
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".into()),
                    sessions: rows,
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        h.fleet.take_down(remote);
        h.await_state(remote, |state| state.phase() != "connected")
            .await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let sessions = agent_sessions(&handler, origin_of(&h, local), "new").await;
        assert_eq!(sessions.len(), 6);
        assert!(
            !serde_json::to_string(&sessions)
                .unwrap()
                .contains("secret-value")
        );
        for (host, stale) in [(local, false), (remote, true)] {
            for (id, label, offer) in [
                ("old", "grok", RestartOffer::NotCaptured),
                ("new", "grok-build", RestartOffer::Resume),
                ("legacy", "grok", RestartOffer::NotCaptured),
            ] {
                let id = full_id(&h, host, id);
                let row = sessions.iter().find(|row| row.id == id).unwrap();
                assert_eq!(row.stale, stale, "{id}");
                assert_eq!(row.agent, label, "{id}");
                assert_eq!(row.restart_offer, offer, "{id}");
            }
        }
    }

    /// Duplicate host labels must not erase the identity an agent needs to
    /// resolve a session from host context. JSON preserves the registry id
    /// from each row, even though both display names are identical.
    #[farhelm_testtrace::test]
    fn session_discovery_distinguishes_duplicate_host_names() {
        let first = session_row(session_info("s1", SessionStatus::Idle), "builder");
        let mut second = session_row(session_info("s1", SessionStatus::Idle), "builder");
        second.host = 2;
        second.entry_uuid = "00000002-0000-4000-8000-000000000000".into();
        let first = serde_json::to_value(projected(&first, 1, "s1")).unwrap();
        let second = serde_json::to_value(projected(&second, 1, "s1")).unwrap();
        assert_eq!(first["host"], second["host"]);
        assert_ne!(
            first["id"], second["id"],
            "equal suffixes retain separate entry identities"
        );
        assert_eq!(first["host_id"], TEST_ENTRY);
        assert_eq!(second["host_id"], "00000002-0000-4000-8000-000000000000");
    }

    /// Spec: exactly the asking session's row is marked `current`, matched
    /// on host AND session id, and the host name travels as the row's
    /// denormalized display name.
    ///
    /// `current` is the one value in this reply that neither the CLI nor
    /// the supervisor could reconstruct, so a bug here is invisible
    /// everywhere else in the stack.
    ///
    /// The BOTH-identities clause has a specific failure behind it. The
    /// helm's merge already handles two hosts claiming one session id — it
    /// keeps the first cache owner's row and drops the later claimant's —
    /// so if the asker is the later claimant, an id-only comparison marks
    /// the OTHER host's retained row as the asker's own. The merge chose to
    /// fail closed there; this keeps the projection from reopening it.
    #[farhelm_testtrace::test]
    fn only_the_asking_session_on_the_asking_host_is_current() {
        let mine = session_row(session_info("s1", SessionStatus::Idle), "this machine");
        let other = session_row(session_info("s2", SessionStatus::Idle), "builder");
        assert!(projected(&mine, 1, "s1").current);
        assert!(!projected(&other, 1, "s1").current);
        assert_eq!(projected(&other, 1, "s1").host.as_deref(), Some("builder"));

        // Same id, different host: the collision case. `session_row` puts
        // every row on host 1, so asking as host 2 is the same shape as a
        // retained row belonging to someone else.
        assert!(
            !projected(&mine, 2, "s1").current,
            "a row on another host must not be marked as the asker's own"
        );
    }
    /// Spec: every live and ended status becomes the word the UI shows, and
    /// `Unknown` becomes the empty string rather than a word of its own
    /// beside the six real ones.
    ///
    /// The `Unknown` case is the reason this test exists. That variant is
    /// wire plumbing whose own documentation forbids rendering it, and the
    /// cheap implementation — serialize the tag — would put the word
    /// "unknown" in front of an agent as though the helm had decided
    /// something about the session.
    #[farhelm_testtrace::test]
    fn status_words_match_the_ui_and_unknown_renders_as_nothing() {
        assert_eq!(status_word(&SessionStatus::Running), "running");
        assert_eq!(status_word(&SessionStatus::Waiting), "waiting");
        assert_eq!(status_word(&SessionStatus::Idle), "idle");
        assert_eq!(status_word(&SessionStatus::Interrupted), "interrupted");
        assert_eq!(
            status_word(&SessionStatus::Exited { exit_code: Some(3) }),
            "exited"
        );
        assert_eq!(
            status_word(&SessionStatus::Error {
                detail: "no such file".to_string(),
                failed_run: None,
                agent_ended: false,
            }),
            "error"
        );
        assert_eq!(status_word(&SessionStatus::Unknown), "");
    }

    // ---------------------------------------------------------------
    // The production handler, against a real fleet.
    //
    // Everything above is the pure projection. What follows drives
    // `HelmAgentRequests::handle` itself over a real `AppState` — a real
    // connection manager, a real helm.db, scripted supervisors — because
    // the assembly is where the interesting mistakes live: the wrong
    // one host instead of the fleet, the local host only,
    // a `current` marker computed from the wrong side.
    // ---------------------------------------------------------------

    use crate::rest_harness::{FleetBuilder, Harness, HostScript, local_id, session};
    use farhelm_proto::environment::{CreationOwnership, CreationScope};

    /// The bell and the ntfy alert show an agent's reason as-is, so the helm cleans it at the boundary: an agent can
    /// pass any bytes, including line breaks, and a reordering character could make the alert misread. Specified:
    /// whitespace runs (line breaks included) become one space and the ends are trimmed; control and invisible
    /// formatting characters are removed, while a selector stays, inside an emoji or not (R-7CNC8); an empty or
    /// whitespace-only reason, and one over the cap, are refused; one at the cap is kept.
    #[test]
    fn a_notify_reason_is_cleaned_and_bounded() {
        assert_eq!(
            notify_reason("  deploy:\n  no\tcredentials  ").as_deref(),
            Ok("deploy: no credentials")
        );
        assert_eq!(
            notify_reason("a\u{202e}b").as_deref(),
            Ok("ab"),
            "a right-to-left override is removed"
        );
        assert_eq!(
            notify_reason("a \u{200b} b").as_deref(),
            Ok("a b"),
            "a removed character between spaces leaves one space"
        );
        assert_eq!(
            notify_reason("\u{2764}\u{fe0f} a\u{fe0f}b").as_deref(),
            Ok("\u{2764}\u{fe0f} a\u{fe0f}b"),
            "selectors stay"
        );
        assert!(notify_reason(" \n\t ").is_err());
        let cap = farhelm_proto::AGENT_NOTIFY_REASON_CAP;
        assert!(notify_reason(&"x".repeat(cap)).is_ok());
        assert!(notify_reason(&"x".repeat(cap + 1)).is_err());
    }

    /// R-RJET0: `farhelm agent notify` concerns the asking session only, asks nobody, and always reaches the session
    /// list, whatever the ntfy settings say; the notifications bell no longer carries it. Specified: on a fleet whose
    /// local session `local-live` is listed, a Notify from it answers `Notified`, marks exactly that
    /// session blocked (its listing row says so, its neighbour's does not, and its raw status is untouched) and
    /// writes no notice; an empty reason is refused as an invalid request and marks nothing, here a second session;
    /// a Notify from a session the helm has not listed yet (one that has only just started) still marks it.
    #[farhelm_testtrace::test]
    async fn notify_marks_the_asking_session_blocked_and_writes_no_notice() {
        let (h, local, _remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let list = || async {
            crate::aggregate::session_list(
                &h.manager,
                &h.store,
                &crate::store::SessionFilter::default().host(local),
                crate::store::ListSort::Created,
            )
            .await
            .unwrap()
            .sessions
        };
        assert!(
            list().await.iter().all(|row| !row.blocked),
            "the premise: nothing is blocked yet"
        );
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "local-live",
                AgentVerb::Notify {
                    reason: "tests:\n need a decision".into(),
                },
            )
            .await;
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Notified {}
                }
            ),
            "{outcome:?}"
        );
        let rows = list().await;
        let row = |id: &str| {
            rows.iter()
                .find(|row| row.info.id == id)
                .unwrap_or_else(|| panic!("{id} is listed: {rows:?}"))
        };
        assert!(row("local-live").blocked);
        assert_eq!(
            row("local-live").info.status,
            farhelm_proto::SessionStatus::Running,
            "the raw status stays what the supervisor reported"
        );
        assert!(!row("local-old").blocked);
        assert!(
            h.store.notices().await.unwrap().notices.is_empty(),
            "the bell no longer carries the report"
        );

        let refused = handler
            .handle(
                origin_of(&h, local),
                "local-old",
                AgentVerb::Notify {
                    reason: "   ".into(),
                },
            )
            .await;
        assert!(
            matches!(
                refused,
                AgentOutcome::Err {
                    kind: ErrorKind::InvalidRequest,
                    ..
                }
            ),
            "{refused:?}"
        );
        let local_old = crate::store::SessionKey::new(local, "local-old");
        assert!(
            h.store
                .blocked_sessions(std::slice::from_ref(&local_old))
                .await
                .unwrap()
                .is_empty(),
            "a refused Notify marks nothing"
        );

        let unlisted = handler
            .handle(
                origin_of(&h, local),
                "never-listed",
                AgentVerb::Notify {
                    reason: "blocked".into(),
                },
            )
            .await;
        assert!(
            matches!(
                unlisted,
                AgentOutcome::Ok {
                    reply: AgentReply::Notified {}
                }
            ),
            "{unlisted:?}"
        );
        let never_listed = crate::store::SessionKey::new(local, "never-listed");
        assert!(
            h.store
                .blocked_sessions(std::slice::from_ref(&never_listed))
                .await
                .unwrap()
                .contains(&never_listed)
        );
    }

    /// The live connection's origin for `host`, as the client itself would
    /// have supplied it.
    ///
    /// Reading it from the manager rather than inventing a number is what
    /// makes the incarnation check a real gate in these tests: a handler
    /// that stopped consulting the manager would pass, but so would one
    /// that never checked at all — which is why
    /// [`a_superseded_connection_is_refused`] supplies a wrong one on
    /// purpose.
    fn origin_of(h: &Harness, host: HostId) -> AgentOrigin {
        let client = h
            .manager
            .status(host)
            .expect("an actor is running for this host")
            .client
            .expect("the host is connected");
        AgentOrigin {
            host,
            connection: client.connection_id(),
        }
    }

    /// Sessions the fleet builder scripts, differing in exactly the
    /// dimensions the reply has fields for.
    fn scripted(id: &str, created_at: i64, agent_kind: farhelm_proto::AgentKind) -> SessionInfo {
        SessionInfo {
            invocation: "/usr/local/bin/claude --api-key sk-not-for-agents".to_string(),
            // What the supervisor records for the session; the label comes
            // from this, never the command line.
            agent_kind,
            ..session(id, created_at)
        }
    }

    /// Give the peer a structured shell launch. Command text alone must never
    /// make an approval card identify a program as a shell.
    fn scripted_shell(id: &str, shell: &str, status: SessionStatus) -> SessionInfo {
        let launch = serde_json::from_value(serde_json::json!({
            "kind": "agent",
            "selection": { "harness": shell },
            "start": [shell, "{farhelm_args}"],
        }))
        .unwrap();
        SessionInfo {
            launch,
            status,
            invocation: shell.into(),
            ..session(id, 2)
        }
    }

    /// A local host with three sessions (including one with another agent)
    /// and an ssh host that connects, caches two sessions, and then goes
    /// away — leaving stale rows behind.
    ///
    /// Built once and shared by the handler tests because standing a fleet
    /// up is the expensive part and every one of them wants the same
    /// interesting shape: two hosts, both kinds of session state, one host
    /// reachable and one not.
    async fn two_host_fleet() -> (Harness, HostId, HostId) {
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".to_string()),
                sessions: vec![
                    scripted("local-live", 30, farhelm_proto::AgentKind::Claude),
                    scripted("local-old", 20, farhelm_proto::AgentKind::Claude),
                    scripted("local-codex", 10, farhelm_proto::AgentKind::Codex),
                ],
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".to_string()),
                    sessions: vec![
                        scripted("remote-a", 40, farhelm_proto::AgentKind::Claude),
                        scripted("remote-b", 5, farhelm_proto::AgentKind::Claude),
                    ],
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        // The remote's rows are now cached. Taking it down is what makes
        // them STALE without removing them, which is the state R-MYHGM
        // requires to stay visible and marked.
        h.fleet.take_down(remote);
        h.await_state(remote, |state| state.phase() != "connected")
            .await;
        trust_without_asking(&h).await;
        (h, local, remote)
    }

    /// Spec: `agent_session_reply` names a host ONLY when the claim's own
    /// incarnation still matches the CURRENT snapshot for that host id, and
    /// otherwise reports no name at all and marks the row `stale` — rather
    /// than either an empty-string name asserted as fresh (the row's host
    /// vanished between the mutation and this projection) or a retargeted
    /// host's NEW name asserted as fresh (the row's machine changed in that
    /// same window). Both used to slip through a fresh, unchecked snapshot
    /// lookup with no incarnation check at all.
    #[farhelm_testtrace::test]
    async fn agent_session_reply_only_trusts_a_host_name_pinned_to_the_claims_incarnation() {
        let (h, local, _remote) = two_host_fleet().await;
        let state = &h.state;
        let info = session_info("local-live", SessionStatus::Idle);
        let live_incarnation = h
            .manager
            .status(local)
            .expect("the local host has a status")
            .incarnation;

        // The claim matches the connection that is STILL current: the
        // reply carries the real name and asserts freshness.
        let fresh_claim = crate::manager::SessionClaim {
            host: local,
            is_session_owned: false,
            entry_uuid: h.manager.status(local).unwrap().entry_uuid,
            incarnation: live_incarnation,
            identity: None,
        };
        let AgentReply::Session { session } =
            agent_session_reply(state, &fresh_claim, info.clone(), local, "local-live")
        else {
            panic!("agent_session_reply always answers with a Session");
        };
        assert_eq!(session.id, full_id(&h, local, "local-live"));
        assert_eq!(session.host.as_deref(), Some("this machine"));
        assert!(!session.stale);

        // The claim's incarnation no longer matches — the shape a retarget
        // or reconnect leaves behind — so the reply carries NO name rather
        // than whatever now occupies the row, and marks itself stale.
        let retargeted_claim = crate::manager::SessionClaim {
            host: local,
            is_session_owned: false,
            entry_uuid: h.manager.status(local).unwrap().entry_uuid,
            incarnation: live_incarnation + 1,
            identity: None,
        };
        let AgentReply::Session { session } =
            agent_session_reply(state, &retargeted_claim, info.clone(), local, "local-live")
        else {
            panic!("agent_session_reply always answers with a Session");
        };
        assert_eq!(
            session.host, None,
            "no name it can vouch for is said as None, not as an empty name"
        );
        assert!(session.stale);
        assert_eq!(session.id, full_id(&h, local, "local-live"));

        // A claim naming a host id that is not registered at all — the
        // shape a removed row leaves behind — is the same failure and gets
        // the same honest answer rather than a silently different one.
        let missing_host_claim = crate::manager::SessionClaim {
            host: local + 9999,
            is_session_owned: false,
            entry_uuid: h.manager.status(local).unwrap().entry_uuid,
            incarnation: live_incarnation,
            identity: None,
        };
        let AgentReply::Session { session } =
            agent_session_reply(state, &missing_host_claim, info, local, "local-live")
        else {
            panic!("agent_session_reply always answers with a Session");
        };
        assert_eq!(
            session.host, None,
            "no name it can vouch for is said as None, not as an empty name"
        );
        assert!(session.stale);
        assert_eq!(session.id, full_id(&h, local, "local-live"));
    }

    /// Spec: `sessions` answered by the production handler carries the
    /// WHOLE fleet — both hosts, each row flagged for staleness — with
    /// `current` on exactly the asking
    /// session's row and `truncated` false for a fleet that fits.
    ///
    /// This is the one test that exercises the assembly rather than the
    /// projection, and every clause is a bug that the pure unit tests above
    /// cannot see: a handler that listed only the local host, or passed the
    /// default filter, or listed one host and called it
    /// the fleet, would satisfy every one of them.
    #[farhelm_testtrace::test]
    async fn the_production_handler_lists_the_whole_fleet_with_its_flags() {
        let (h, local, remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);

        let outcome = handler
            .handle(origin_of(&h, local), "local-live", AgentVerb::Sessions {})
            .await;
        let AgentOutcome::Ok {
            reply:
                AgentReply::Sessions {
                    sessions,
                    truncated,
                    ..
                },
        } = outcome
        else {
            panic!("expected a sessions reply, got {outcome:?}");
        };

        assert!(!truncated, "five sessions is not a truncated fleet");
        let ids: Vec<&str> = sessions.iter().map(|s| s.id.as_str()).collect();
        for expected in [
            "local-live",
            "local-old",
            "local-codex",
            "remote-a",
            "remote-b",
        ] {
            let host = if expected.starts_with("remote-") {
                remote
            } else {
                local
            };
            let expected = full_id(&h, host, expected);
            assert!(
                ids.contains(&expected.as_str()),
                "{expected} missing from {ids:?}"
            );
        }

        let by_id = |id: &str| {
            sessions
                .iter()
                .find(|s| {
                    s.id == full_id(
                        &h,
                        if id.starts_with("remote-") {
                            remote
                        } else {
                            local
                        },
                        id,
                    )
                })
                .unwrap_or_else(|| panic!("{id} missing from {ids:?}"))
        };
        assert!(
            by_id("remote-a").stale,
            "a disconnected host's cached rows are last-known knowledge"
        );
        assert!(!by_id("local-live").stale);
        assert!(by_id("local-live").current);
        assert!(!by_id("remote-a").current);
        assert_eq!(
            by_id("local-live").agent,
            "claude",
            "the raw invocation's arguments must not reach the wire"
        );
        assert_eq!(by_id("local-codex").agent, "codex");
    }

    /// One scripted session whose caller-supplied text is `bytes` long.
    ///
    /// The size goes in the TITLE because a title is free-form text a user
    /// types, admitted at tens of kilobytes by session creation — so a
    /// fleet of these is a legal fleet, not a corrupted one, which is the
    /// whole point of the test that uses it. Nothing here is malformed and
    /// nothing here would be rejected on the way in.
    fn fat_session(id: &str, created_at: i64, bytes: usize) -> SessionInfo {
        SessionInfo {
            title: "x".repeat(bytes),
            ..session(id, created_at)
        }
    }

    /// Encode `outcome` as the frame the connection would actually send,
    /// for the assertions about what fits on the wire.
    fn response_frame(outcome: &AgentOutcome) -> farhelm_proto::Frame {
        farhelm_proto::Frame::control(&farhelm_proto::ControlMsg::AgentResponse {
            req_id: 1,
            outcome: outcome.clone(),
        })
    }

    /// Spec: a legal fleet whose rows are large is cut at the reply's
    /// cumulative byte allowance — `truncated: true`, and a reply that
    /// still fits in one protocol frame — rather than assembled into
    /// something unsendable.
    ///
    /// This is the assembly's most consequential bound and no other test
    /// reaches it. The listing's row cap says nothing about bytes, so
    /// without this allowance a fleet of fat records would assemble into a
    /// reply past `MAX_FRAME_LEN`, discarded whole at the writer's size
    /// backstop, reaching the agent as `Internal` instead of the partial
    /// listing the verb promises — after the helm had already paid to build
    /// and encode it, on up to four connections at once.
    ///
    /// The fixture is deliberately well past the allowance: 120 rows of
    /// 64 KiB is 7.5 MiB against a 6 MiB budget, split across two hosts so
    /// the cut lands inside a merged list rather than at one host's edge.
    #[farhelm_testtrace::test]
    async fn a_fat_fleet_is_cut_at_the_reply_byte_allowance() {
        const ROWS_PER_HOST: usize = 60;
        const TITLE_BYTES: usize = 64 * 1024;
        // Newest first, so the fixture reads like a real host's list; the
        // order is not validated anywhere, the merge sorts for itself.
        let fat = |prefix: &str| -> Vec<SessionInfo> {
            (0..ROWS_PER_HOST)
                .map(|n| {
                    fat_session(
                        &format!("{prefix}-{n}"),
                        (ROWS_PER_HOST - n) as i64,
                        TITLE_BYTES,
                    )
                })
                .collect()
        };

        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".to_string()),
                sessions: fat("local"),
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".to_string()),
                    sessions: fat("remote"),
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(origin_of(&h, local), "local-0", AgentVerb::Sessions {})
            .await;
        let AgentOutcome::Ok {
            reply:
                AgentReply::Sessions {
                    ref sessions,
                    truncated,
                    ..
                },
        } = outcome
        else {
            panic!("expected a sessions reply, got {outcome:?}");
        };

        assert!(
            truncated,
            "a fleet past the byte allowance must say so; got {} rows",
            sessions.len()
        );
        assert!(
            sessions.len() < 2 * ROWS_PER_HOST,
            "the whole fleet was carried, so nothing was actually cut"
        );
        // The BOUNDARY, pinned exactly: the retained rows fit the
        // allowance and the next (uniform) row would cross it. Encoded
        // sizes are measured the same way production measures them, so
        // this fails on an off-by-one (`>=` for `>`), a tally that resets
        // per host, or a budget change nobody meant.
        let spent: usize = sessions
            .iter()
            .map(|row| {
                serde_json::to_vec(row)
                    .expect("projected rows serialize")
                    .len()
            })
            .sum();
        let one_row = serde_json::to_vec(&sessions[0])
            .expect("projected rows serialize")
            .len();
        assert!(
            spent <= AGENT_REPLY_BYTE_BUDGET,
            "the retained rows must fit the allowance ({spent} > {AGENT_REPLY_BYTE_BUDGET})"
        );
        assert!(
            spent + one_row > AGENT_REPLY_BYTE_BUDGET,
            "the next row must be the one that crossed ({spent} + {one_row})"
        );
        let frame = response_frame(&outcome);
        assert!(
            !frame.exceeds_max_len(),
            "the reply must be sendable; it encoded to {} bytes",
            frame.encoded_len()
        );
    }

    /// Spec: a merged fleet past `farhelm_proto::LIST_SESSIONS_CAP` rows
    /// stops at the cap and reports `truncated`.
    ///
    /// The second ceiling, and the one that decides the answer when the
    /// rows are small enough that bytes never bind. Exercised through the
    /// production handler rather than `aggregate::session_list` alone,
    /// because this is where the listing's own `truncated` has to survive
    /// the projection into the agent reply.
    #[farhelm_testtrace::test]
    async fn a_fleet_past_the_row_cap_is_cut_at_the_cap() {
        // Split across two hosts because no single host may serve more than
        // the cap — the drain refuses past it — while the MERGED fleet can
        // exceed it, which is exactly the shape the merge's own cut exists
        // for.
        const PER_HOST: usize = farhelm_proto::LIST_SESSIONS_CAP / 2 + 100;
        let many = |prefix: &str| -> Vec<SessionInfo> {
            (0..PER_HOST)
                .map(|n| session(&format!("{prefix}-{n}"), (PER_HOST - n) as i64))
                .collect()
        };
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".to_string()),
                sessions: many("local"),
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".to_string()),
                    sessions: many("remote"),
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(origin_of(&h, local), "local-0", AgentVerb::Sessions {})
            .await;
        let AgentOutcome::Ok {
            reply:
                AgentReply::Sessions {
                    sessions,
                    truncated,
                    ..
                },
        } = outcome
        else {
            panic!("expected a sessions reply, got {outcome:?}");
        };
        assert_eq!(sessions.len(), farhelm_proto::LIST_SESSIONS_CAP);
        assert!(truncated, "a fleet past the cap must say it was cut");
    }

    /// Spec: `hosts` answered by the production handler names every host the helm knows, with `current` on the host
    /// whose connection the request arrived on and nowhere else, whichever of them asks.
    ///
    /// The asking host cannot be derived from anything in the request, so a handler that marked the local row, the
    /// first or last row, or none, would look correct in every serialized shape, and would tell an agent it is sitting
    /// on a machine it is not. A question from one host cannot tell all of those apart, so both hosts ask.
    #[farhelm_testtrace::test]
    async fn the_production_handler_marks_the_asking_hosts_row() {
        let (h, local, remote) = host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);

        for (asking, session_id, own_row) in [
            (local, "local-live", "this machine"),
            (remote, "remote-a", "user@builder"),
        ] {
            let outcome = handler
                .handle(origin_of(&h, asking), session_id, AgentVerb::Hosts {})
                .await;
            let AgentOutcome::Ok {
                reply: AgentReply::Hosts { hosts, .. },
            } = outcome
            else {
                panic!("expected a hosts reply, got {outcome:?}");
            };

            assert_eq!(hosts.len(), 2, "both hosts must be listed: {hosts:?}");
            let current: Vec<&str> = hosts
                .iter()
                .filter(|host| host.current)
                .map(|host| host.name.as_str())
                .collect();
            assert_eq!(
                current,
                [own_row],
                "only the asking host's row is marked: {hosts:?}"
            );
        }
    }

    /// Spec: a request whose origin names a connection the host is no
    /// longer served by is refused `Unavailable`, not answered.
    ///
    /// A registry row's id outlives the machine behind it — retarget and
    /// adoption both keep the row and replace what answers on it — so a
    /// request forwarded by a superseded connection would otherwise have
    /// its `current` marker computed against the row's new occupant. The
    /// manager already refuses to record a mutation against a stale
    /// incarnation for exactly this reason; this is the same rule on the
    /// read path.
    #[farhelm_testtrace::test]
    async fn a_superseded_connection_is_refused() {
        let (h, local, _remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let stale = AgentOrigin {
            connection: origin_of(&h, local).connection + 1_000,
            host: local,
        };

        match handler
            .handle(stale, "local-live", AgentVerb::Hosts {})
            .await
        {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::Unavailable);
                assert!(
                    message.contains("retry"),
                    "the refusal must name the remedy, got: {message}"
                );
            }
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // The withdrawal seam: what happens to an answer in flight when the
    // manager stops publishing the connection it was asked on.
    // ---------------------------------------------------------------

    /// A handler that announces every call and then parks until released.
    ///
    /// The park is the fixture: it holds a listing open across the moment
    /// the manager replaces the host's connection, which is the window the
    /// test is about and which nothing else in this crate can produce (the
    /// real listing finishes in microseconds).
    struct ParkedHandler {
        entered: tokio::sync::mpsc::Sender<()>,
        gate: Arc<tokio::sync::Semaphore>,
    }

    #[async_trait]
    impl AgentRequestHandler for ParkedHandler {
        async fn handle(
            &self,
            _origin: AgentOrigin,
            _session_id: &str,
            _verb: AgentVerb,
        ) -> AgentOutcome {
            let _ = self.entered.send(()).await;
            let _permit = self.gate.acquire().await.expect("the gate is never closed");
            AgentOutcome::Ok {
                reply: AgentReply::Hosts {
                    caller_host_id: "host-local".to_string(),
                    hosts: Vec::new(),
                    complete: true,
                },
            }
        }
    }

    /// Spec: when the manager withdraws a host's connection while an answer
    /// is being assembled on it, the superseded peer receives no answer and
    /// its transport does not survive the abandoned work.
    ///
    /// Both halves were real. A registry row outlives the machine behind it
    /// — retarget, adoption and reconnect all keep the row and replace what
    /// answers on it — so an answer that lands after the swap describes one
    /// machine while claiming to be about another; for a `hosts` reply that
    /// is the `current` marker pointing at whatever now occupies the row.
    /// And the connection did not merely leak the answer: the answering
    /// task owns a clone of the writer channel, so dropping the manager's
    /// `Arc` closed nothing — the writer task stayed parked, the transport
    /// (in production an ssh child) stayed open, and the reply went out on
    /// it. Explicit retirement at the withdrawal seam is what ends both.
    ///
    /// The retarget is driven through the REAL seam (a store edit plus
    /// `sync_registry`) rather than by calling any teardown directly, which
    /// is the point: this test fails if the manager gains another way to
    /// withdraw a client that forgets to retire it.
    #[farhelm_testtrace::test]
    async fn a_withdrawn_connection_never_delivers_its_parked_answer() {
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (ours, theirs) = tokio::io::duplex(1 << 20);
        let (builder, remote) = FleetBuilder::new()
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".to_string()),
                    sessions: vec![session("remote-a", 1)],
                    peer: Some(theirs),
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;

        let (entered, mut calls) = tokio::sync::mpsc::channel(4);
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        h.manager.set_agent_requests(Arc::new(ParkedHandler {
            entered,
            gate: Arc::clone(&gate),
        }));

        let (r, w) = tokio::io::split(ours);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .expect("the peer's half of the hello exchange");
        h.await_refreshed(remote).await;

        writer
            .write_control(&farhelm_proto::ControlMsg::AgentRequest {
                req_id: 7,
                session_id: "remote-a".to_string(),
                request: AgentVerb::Hosts {},
            })
            .await
            .expect("send the agent request");
        // The barrier: the listing is genuinely inside the handler, so what
        // happens next happens DURING it rather than racing it.
        tokio::time::timeout(std::time::Duration::from_secs(10), calls.recv())
            .await
            .expect("the upcall never reached the handler")
            .expect("the handler's announcement channel is open");

        // Retarget: the row now points at another machine, and the
        // connection that carried the request is no longer the one that
        // serves it.
        h.store
            .update_ssh_destination(remote, "user@elsewhere")
            .await
            .expect("retarget the host");
        h.manager.sync_registry().await.expect("reconcile");

        // Only now is the parked listing allowed to finish, so anything
        // that arrives below is the abandoned answer and nothing else.
        gate.add_permits(1);
        let ending = tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while let Ok(Some(frame)) = reader.read_frame().await {
                if let Ok(farhelm_proto::ControlMsg::AgentResponse { req_id, outcome }) =
                    parse_control(&frame)
                {
                    panic!("the superseded peer received an answer for {req_id}: {outcome:?}");
                }
            }
        })
        .await;
        assert!(
            ending.is_ok(),
            "the withdrawn connection was still open; the abandoned answer kept its transport \
             alive"
        );
    }

    /// Spec: once the helm's state is gone, the handler refuses with
    /// `Unavailable` rather than panicking — and it really is gone, which
    /// is to say the handler holds no strong reference to it.
    ///
    /// Both halves are lifetime properties nothing else observes. The
    /// `Weak` exists to break the cycle `AppState → manager → handler slot
    /// → handler → AppState`, and a change to a strong reference would leak
    /// the entire helm state (every connection, every actor task) with no
    /// test failing. The refusal is the other half: a connection can
    /// outlive the state by moments, and an `unwrap` on the upgrade would
    /// turn a shutdown into a panic inside a spawned task — which the
    /// supervisor on the far end experiences as an upcall that never
    /// answers.
    #[farhelm_testtrace::test]
    async fn a_dropped_helm_state_is_refused_rather_than_panicking() {
        let (h, local, _remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let observer = Arc::downgrade(&h.state);

        drop(h);
        assert!(
            observer.upgrade().is_none(),
            "the handler must not keep the helm's state alive"
        );

        match handler
            .handle(origin, "local-live", AgentVerb::Sessions {})
            .await
        {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::Unavailable);
                assert!(
                    message.contains("shutting down"),
                    "the refusal must say what happened, got: {message}"
                );
            }
            other => panic!("expected a shutdown refusal, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // The lifecycle verbs — Rename, Stop, Restart — against the same
    // production handler and the same real fleet machinery as the read-only
    // verbs above. Each drives the matching helper in `sessions.rs` through
    // a REAL routed call to a
    // scripted supervisor, so what is under test is the whole seam: origin
    // validation, explicit self and cross-session targets, the shared helper
    // functions the REST handlers also call, and the reply's
    // projection back into an `AgentSession`.
    // ---------------------------------------------------------------

    /// A single local host spliced to `client_side`, with `sessions`
    /// already cached — the fixture every scripted-exchange lifecycle test
    /// below needs. `route_session` requires a cached owner before it will
    /// forward anything.
    ///
    /// A thin wrapper over `rest_harness::spliced_helm_listing`, which
    /// builds the identical fleet for the REST-side splice tests; the only
    /// thing this adds is handing back the local host's id alongside the
    /// harness, which every lifecycle test here needs to build an
    /// `AgentOrigin` and none of `spliced_helm_listing`'s own callers do.
    ///
    /// Takes the duplex HALF rather than creating the pair itself, and that
    /// is load-bearing rather than a style choice: the splice relays the
    /// manager's own hello handshake across to whatever answers on the
    /// OTHER half (`rest_harness::run_spliced`'s crossing-hellos relay), so
    /// this function's own `await_refreshed` call (inside
    /// `spliced_helm_listing`) cannot resolve until a task is already
    /// running on that other half to complete it. A caller that built the
    /// duplex, awaited THIS function, and only then spawned its responder
    /// would deadlock — the responder's `tokio::spawn` line would never run
    /// because the awaiting test task is itself blocked inside this
    /// function. Every call site below therefore spawns its responder on
    /// the peer half FIRST and passes the other half in here second, so the
    /// two race properly instead of strictly sequencing.
    async fn spliced_local_fleet(
        client_side: tokio::io::DuplexStream,
        sessions: Vec<SessionInfo>,
    ) -> (Harness, HostId) {
        let harness = crate::rest_harness::spliced_helm_listing(client_side, sessions).await;
        let local = local_id(&harness.store).await;
        trust_without_asking(&harness).await;
        (harness, local)
    }

    /// Turn on, for every registered host, both settings that let agent
    /// requests through without a person: "run farhelm commands from this
    /// host without asking" and "start YOLO sessions here without asking".
    ///
    /// The relay tests here are about routing, replies and refusals from the
    /// far end, not about asking; with the settings off every acting verb would
    /// wait for an approval card nobody answers, and every command launch would
    /// be refused by the agent YOLO rule. Turning the real settings on, rather
    /// than any bypass, is what the plan's R4 asks for. The gate itself is
    /// tested separately, with the settings off.
    async fn trust_without_asking(h: &Harness) {
        for row in h.store.list_hosts().await.unwrap() {
            h.store
                .set_commands_without_asking(row.id, true)
                .await
                .unwrap();
            h.store.set_yolo_without_asking(row.id, true).await.unwrap();
        }
    }

    /// How long a scripted supervisor gets to finish its exchange before
    /// the test calls it a routing regression.
    ///
    /// Generous rather than tight, for the same reason `silent_supervisor`'s
    /// window is: the failure this bounds is a request that was never sent
    /// at all, which is instant, so a long wait costs nothing except on a
    /// machine slow enough that the whole suite is already suspect.
    const RESPONDER_JOIN_BUDGET: std::time::Duration = std::time::Duration::from_secs(10);

    /// Join a scripted supervisor, turning "it is still waiting for a frame"
    /// into a failure with a diagnosis instead of a hang.
    ///
    /// Every lifecycle test below ends by joining the peer it scripted, and
    /// an unbounded join is the wrong shape for that: the responder blocks
    /// in `read_frame()` until the request arrives, so ANY regression that
    /// makes the handler answer without forwarding — the wrong routing
    /// decision, a target the owner cache has not learned yet, a refusal
    /// raised too early — wedges the join forever rather than failing. That
    /// is not hypothetical: a cross-host lifecycle test hung exactly this
    /// way under a loaded suite, and the hang carried no clue as to why.
    ///
    /// The handler's own answer goes into the panic because it is the whole
    /// diagnosis. A responder that never heard anything plus an outcome of
    /// `NotFound` says "routing resolved locally"; the same silence plus an
    /// `Ok` would say something far stranger. Printing it turns a wedged
    /// run into a one-line explanation.
    async fn join_responder(responder: tokio::task::JoinHandle<()>, outcome: &AgentOutcome) {
        match tokio::time::timeout(RESPONDER_JOIN_BUDGET, responder).await {
            Ok(joined) => joined.expect("the scripted supervisor's own assertions"),
            Err(_) => panic!(
                "the scripted supervisor is still waiting for the request it was written to \
                 answer, so the handler resolved without forwarding one. It answered: {outcome:?}"
            ),
        }
    }

    /// Answer only prompt exchanges, retaining every request for assertions.
    /// The stop channel keeps the peer alive through refusal assertions, so
    /// an empty observation queue really means no mutation was dispatched.
    fn prompt_peer(
        shown: SessionInfo,
        wrong_ack: bool,
    ) -> (
        tokio::io::DuplexStream,
        tokio::task::JoinHandle<()>,
        tokio::sync::mpsc::UnboundedReceiver<farhelm_proto::ControlMsg>,
        tokio::sync::oneshot::Sender<()>,
    ) {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let (observed, received) = tokio::sync::mpsc::unbounded_channel();
        let (stop, mut stopped) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            loop {
                let frame = tokio::select! {
                    _ = &mut stopped => break,
                    frame = reader.read_frame() => match frame.unwrap() {
                        Some(frame) => frame,
                        None => break,
                    },
                };
                let request = parse_control(&frame).unwrap();
                observed.send(request.clone()).unwrap();
                let reply = match request {
                    ControlMsg::PromptTargetInfo { req_id, session_id } => {
                        assert_eq!(session_id, "target");
                        ControlMsg::PromptTarget {
                            req_id,
                            session: shown.clone(),
                            attached: true,
                        }
                    }
                    ControlMsg::PromptSession { req_id, .. } if wrong_ack => {
                        ControlMsg::SessionRenamed {
                            req_id,
                            session: session_info("secret-reply-payload", SessionStatus::Idle),
                        }
                    }
                    ControlMsg::PromptSession { req_id, .. } => {
                        ControlMsg::SessionPrompted { req_id }
                    }
                    other => panic!("unexpected prompt peer request: {other:?}"),
                };
                writer.write_control(&reply).await.unwrap();
            }
        });
        (client, task, received, stop)
    }

    /// Spec: the production handler refuses `farhelm agent prompt` with the
    /// turned-off refusal, as `Unauthorized`, without showing a card and
    /// without sending the target's supervisor anything, both on a host
    /// that would ask (a window is open to ask in) and on one whose
    /// commands run without asking (which would otherwise deliver at once).
    ///
    /// Why: agent prompts are switched off ([`AGENT_PROMPTS_ENABLED`])
    /// because a delivered message can answer a permission question that
    /// appeared after the target's latest status sample. The switch only
    /// protects anyone if it sits ahead of the card and the supervisor's
    /// input path, so this pins where it sits.
    /// Blank messages receive this refusal too: dormant-path validation must
    /// never take precedence over the production switch. When prompts
    /// are re-enabled this test goes, and the tests built on
    /// [`HelmAgentRequests::with_prompts_enabled`] go back to `for_state`.
    #[farhelm_testtrace::test]
    async fn prompt_is_refused_before_any_card_or_supervisor_contact_while_turned_off() {
        for (trusted, prompt) in [
            (false, "exact message"),
            (true, "exact message"),
            (false, ""),
            (true, ""),
            (false, " \t\n "),
            (true, "\u{a0}\u{2003}"),
        ] {
            let shown = session_info("target", SessionStatus::Running);
            let (client, peer, mut received, stop) = prompt_peer(shown.clone(), false);
            let (h, local) = spliced_local_fleet(client, vec![session("asker", 1), shown]).await;
            h.store
                .set_commands_without_asking(local, trusted)
                .await
                .unwrap();
            // A window to ask in, so the untrusted case would otherwise put
            // up a card instead of failing with the no-window refusal.
            let _gui = h.manager.ui_seat().hold();
            assert!(
                h.state.approvals.list().is_empty(),
                "premise: no card before the request"
            );
            let outcome = HelmAgentRequests::for_state(&h.state)
                .handle(
                    origin_of(&h, local),
                    "asker",
                    AgentVerb::Prompt {
                        session_id: Some("target".into()),
                        prompt: prompt.into(),
                    },
                )
                .await;
            assert!(
                matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Unauthorized, ref message } if message == AGENT_PROMPTS_OFF_REFUSAL),
                "trusted={trusted}: {outcome:?}"
            );
            assert!(
                h.state.approvals.list().is_empty(),
                "trusted={trusted}: a turned-off prompt must not put up a card"
            );
            // Every supervisor exchange on the enabled path awaits its reply,
            // and the peer records a request before answering it, so a
            // request sent before `handle` returned would already be here.
            assert!(
                received.try_recv().is_err(),
                "trusted={trusted}: a turned-off prompt must not reach the supervisor"
            );
            let _ = stop.send(());
            join_responder(peer, &outcome).await;
        }
    }

    /// Cards show authoritative target facts and the full approved text. A
    /// denial must stop after preflight; Allow must send exactly those bytes.
    #[farhelm_testtrace::test]
    async fn prompt_approval_binds_full_text_and_authoritative_target_facts() {
        use farhelm_proto::ControlMsg;
        const PROMPT: &str = "first\n<script>second</script>\t\u{202e}third";
        for allow in [false, true] {
            let mut shown = session_info("target", SessionStatus::Running);
            shown.title = "fresh target title".into();
            shown.screen_yolo = true;
            let (client, peer, mut received, stop) = prompt_peer(shown.clone(), false);
            let (h, local) =
                spliced_local_fleet(client, vec![session("asker", 1), shown.clone()]).await;
            h.store
                .set_commands_without_asking(local, false)
                .await
                .unwrap();
            let _gui = h.manager.ui_seat().hold();
            let handler = HelmAgentRequests::with_prompts_enabled(&h.state);
            let origin = origin_of(&h, local);
            let target_id = full_id(&h, local, "target");
            let task = tokio::spawn(async move {
                handler
                    .handle(
                        origin,
                        "asker",
                        AgentVerb::Prompt {
                            session_id: Some(target_id.clone()),
                            prompt: PROMPT.into(),
                        },
                    )
                    .await
            });
            let card = await_card(&h, &task).await;
            assert!(matches!(
                received.try_recv(),
                Ok(ControlMsg::PromptTargetInfo { .. })
            ));
            let ApprovalAction::Prompt {
                target,
                launch,
                screen_yolo,
                attached,
                prompt,
            } = card.action
            else {
                panic!("prompt needs its own card kind");
            };
            assert_eq!(target.id, full_id(&h, local, "target"));
            assert_eq!(target.title.as_deref(), Some("fresh target title"));
            assert!(target.host_name.is_some());
            assert_eq!(launch, shown.launch);
            assert!(screen_yolo && attached);
            assert_eq!(prompt, PROMPT);
            assert!(
                received.try_recv().is_err(),
                "no mutation before the answer"
            );
            assert_eq!(
                answer_card(&h, if allow { "allow" } else { "deny" }).await,
                axum::http::StatusCode::NO_CONTENT
            );
            let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
                .await
                .unwrap()
                .unwrap();
            if allow {
                assert!(
                    matches!(
                        outcome,
                        AgentOutcome::Ok {
                            reply: AgentReply::Prompted {}
                        }
                    ),
                    "{outcome:?}"
                );
                assert!(
                    matches!(received.try_recv(), Ok(ControlMsg::PromptSession { session_id, prompt, .. }) if session_id == "target" && prompt == PROMPT)
                );
            } else {
                assert!(
                    matches!(outcome, AgentOutcome::Err { ref message, .. } if message.contains("declined")),
                    "{outcome:?}"
                );
                assert!(
                    received.try_recv().is_err(),
                    "declined prompt must never dispatch"
                );
            }
            let _ = stop.send(());
            join_responder(peer, &outcome).await;
        }
    }

    /// No window means no prompt delivery; a trusted host needs no window and
    /// no launch permission override. Wrong delivery acknowledgements remain
    /// unknown without reflecting their potentially secret payload to the caller.
    #[farhelm_testtrace::test]
    async fn prompt_no_gui_trust_and_wrong_ack_preserve_delivery_boundaries() {
        use farhelm_proto::ControlMsg;
        for (trusted, wrong_ack) in [(false, false), (true, false), (true, true)] {
            let shown = session_info("target", SessionStatus::Running);
            let (client, peer, mut received, stop) = prompt_peer(shown.clone(), wrong_ack);
            let (h, local) = spliced_local_fleet(client, vec![session("asker", 1), shown]).await;
            h.store
                .set_commands_without_asking(local, trusted)
                .await
                .unwrap();
            h.store.set_yolo_without_asking(local, false).await.unwrap();
            assert!(!h.manager.ui_seat().is_held(), "premise: no GUI");
            let outcome = HelmAgentRequests::with_prompts_enabled(&h.state)
                .handle(
                    origin_of(&h, local),
                    "asker",
                    AgentVerb::Prompt {
                        session_id: Some(full_id(&h, local, "target")),
                        prompt: "exact message".into(),
                    },
                )
                .await;
            assert!(matches!(
                received.try_recv(),
                Ok(ControlMsg::PromptTargetInfo { .. })
            ));
            assert!(h.state.approvals.list().is_empty());
            if !trusted {
                assert!(
                    matches!(outcome, AgentOutcome::Err { ref message, .. } if message == crate::approvals::NO_GUI_REFUSAL),
                    "{outcome:?}"
                );
                assert!(received.try_recv().is_err(), "no GUI must prevent delivery");
            } else {
                assert!(matches!(
                    received.try_recv(),
                    Ok(ControlMsg::PromptSession { .. })
                ));
                if wrong_ack {
                    assert!(
                        matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Timeout, ref message } if message.contains("unknown") && !message.contains("secret-reply-payload")),
                        "{outcome:?}"
                    );
                } else {
                    assert!(
                        matches!(
                            outcome,
                            AgentOutcome::Ok {
                                reply: AgentReply::Prompted {}
                            }
                        ),
                        "{outcome:?}"
                    );
                }
            }
            let _ = stop.send(());
            join_responder(peer, &outcome).await;
        }
    }

    /// Validation and target-id binding happen before a card or typed input.
    /// Even a supervisor returning another session's facts cannot substitute it.
    #[farhelm_testtrace::test]
    async fn prompt_refuses_invalid_self_and_mismatched_preflight_targets() {
        let (client, peer, mut received, stop) =
            prompt_peer(session_info("different", SessionStatus::Running), false);
        let (h, local) =
            spliced_local_fleet(client, vec![session("asker", 1), session("target", 2)]).await;
        let handler = HelmAgentRequests::with_prompts_enabled(&h.state);
        let full_self = full_id(&h, local, "asker");
        for (target, prompt) in [
            (Some(full_self.as_str()), "ok"),
            (None, "ok"),
            (Some(""), "ok"),
            (Some("bad\n"), "ok"),
            (Some("asker"), "ok"),
            (Some("target"), "bad\u{1b}"),
            (Some("target"), ""),
            (Some("target"), " \t\n "),
            (Some("target"), "\u{a0}\u{2003}"),
        ] {
            let outcome = handler
                .handle(
                    origin_of(&h, local),
                    "asker",
                    AgentVerb::Prompt {
                        session_id: target.map(str::to_string),
                        prompt: prompt.into(),
                    },
                )
                .await;
            assert!(
                matches!(
                    outcome,
                    AgentOutcome::Err {
                        kind: ErrorKind::InvalidRequest,
                        ..
                    }
                ),
                "{outcome:?}"
            );
            if prompt.trim().is_empty() {
                assert!(
                    matches!(&outcome, AgentOutcome::Err { message, .. } if message.contains("must contain non-whitespace text")),
                    "{outcome:?}"
                );
            }
            assert!(
                received.try_recv().is_err(),
                "invalid input must fail before preflight"
            );
            assert!(h.state.approvals.list().is_empty());
        }
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Prompt {
                    session_id: Some(full_id(&h, local, "target")),
                    prompt: "ok".into(),
                },
            )
            .await;
        assert!(
            matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Unavailable, ref message } if message.contains("current owner")),
            "{outcome:?}"
        );
        assert!(matches!(
            received.try_recv(),
            Ok(farhelm_proto::ControlMsg::PromptTargetInfo { .. })
        ));
        assert!(
            received.try_recv().is_err(),
            "mismatched facts must never dispatch"
        );
        assert!(h.state.approvals.list().is_empty());
        let _ = stop.send(());
        join_responder(peer, &outcome).await;
    }

    /// Replacing the target connection while its card waits invalidates that
    /// approval even if the registry still routes the same session id.
    #[farhelm_testtrace::test]
    async fn prompt_refuses_a_target_connection_replaced_during_approval() {
        let shown = session_info("target", SessionStatus::Running);
        let (client, peer, mut received, stop) = prompt_peer(shown.clone(), false);
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("local-identity".into()),
                sessions: vec![session("asker", 1)],
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("remote-identity".into()),
                    sessions: vec![shown],
                    peer: Some(client),
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::with_prompts_enabled(&h.state);
        let origin = origin_of(&h, local);
        let target_id = full_id(&h, remote, "target");
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Prompt {
                        session_id: Some(target_id.clone()),
                        prompt: "ok".into(),
                    },
                )
                .await
        });
        let _card = await_card(&h, &task).await;
        assert!(matches!(
            received.try_recv(),
            Ok(farhelm_proto::ControlMsg::PromptTargetInfo { .. })
        ));
        let before = h.manager.status(remote).unwrap();
        h.fleet.kill_connection(remote);
        h.await_refreshed_after(remote, before.incarnation).await;
        assert_ne!(
            h.manager.status(remote).unwrap().incarnation,
            before.incarnation,
            "premise: target connection replaced"
        );
        assert_eq!(
            origin_of(&h, local),
            origin,
            "premise: origin connection stayed live"
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
            .await
            .unwrap()
            .unwrap();
        assert!(
            matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Unavailable, ref message } if message.contains("connection changed") && message.contains("no prompt was sent")),
            "{outcome:?}"
        );
        assert!(
            received.try_recv().is_err(),
            "withdrawn connection must never receive input"
        );
        let _ = stop.send(());
        join_responder(peer, &outcome).await;
    }

    /// Spec: an agent's restart of a session the helm still routes but whose
    /// cached launch it cannot read is refused as unavailable, with no card
    /// and nothing sent to the supervisor.
    ///
    /// Why: the approval card shows the launch a restart would resume, and
    /// the approved restart carries that launch to the supervisor as its
    /// precondition (`RestartSession::expected_launch`). With no launch to
    /// show, the user would be approving whatever the session holds by the
    /// time the restart runs. R-QK3AE holds a plain restart to the launch its
    /// card showed and refuses, before any card, a restart whose cached copy
    /// the helm cannot read. The owner lookup reads only
    /// the cached row's host, so an undecodable payload still routes; that
    /// is the state this test builds.
    #[farhelm_testtrace::test]
    async fn a_restart_whose_launch_cannot_be_read_is_refused_without_a_card() {
        let (client_side, _peer) = tokio::io::duplex(64 * 1024);
        let (h, local) =
            spliced_local_fleet(client_side, vec![session("target", 2), session("asker", 1)]).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let changed = h
            .store
            .connection_for_test()
            .lock()
            .execute(
                "UPDATE session_cache SET info_json = '{\"not\": \"a session\"}' \
                 WHERE session_id = 'target'",
                [],
            )
            .unwrap();
        assert_eq!(
            changed, 1,
            "fixture premise: the target's cached row exists"
        );
        assert!(
            h.store
                .has_cached_session(&SessionKey::new(local, "target"))
                .await
                .unwrap(),
            "fixture premise: the target still routes"
        );
        assert_eq!(
            cached_launch(&h.state, &SessionKey::new(local, "target")).await,
            None
        );

        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Restart {
                    session_id: Some(full_id(&h, local, "target")),
                    stop_if_running: true,
                },
            )
            .await;
        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::Unavailable, "{message}");
                assert!(
                    message.contains("cannot read this session's launch"),
                    "{message}"
                );
            }
            other => panic!("refused, got {other:?}"),
        }
        assert!(h.state.approvals.list().is_empty(), "no card was shown");
    }

    /// A correlated wrong reply does not establish whether restart ran.
    /// Keep its payload private and require inspection before another mutation.
    #[farhelm_testtrace::test]
    async fn a_wrong_restart_reply_preserves_uncertainty_without_leaking_launch() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let (release, held) = tokio::sync::oneshot::channel();
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            let frame = reader.read_frame().await.unwrap().expect("restart request");
            let ControlMsg::RestartSession { req_id, .. } =
                parse_control(&frame).expect("decode restart")
            else {
                panic!("expected RestartSession");
            };
            let mut wrong = session("target", 2);
            // In both places a session's command text travels: the derived
            // display string and the launch itself.
            wrong.invocation = "private-launch-sentinel".to_string();
            wrong.launch = farhelm_proto::SessionLaunch::plain_command("private-launch-sentinel");
            writer
                .write_control(&ControlMsg::SessionRenamed {
                    req_id,
                    session: wrong,
                })
                .await
                .expect("send correlated wrong reply");
            // Keep the peer connected so connection loss cannot satisfy the assertion.
            held.await.expect("release after the relay answers");
        });
        let (h, local) =
            spliced_local_fleet(client_side, vec![session("target", 2), session("asker", 1)]).await;
        let outcome = tokio::time::timeout(
            RESPONDER_JOIN_BUDGET,
            HelmAgentRequests::for_state(&h.state).handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Restart {
                    session_id: Some(full_id(&h, local, "target")),
                    stop_if_running: true,
                },
            ),
        )
        .await
        .expect("relay must resolve the wrong reply");
        release.send(()).expect("peer remains connected");
        join_responder(responder, &outcome).await;
        let AgentOutcome::Err { kind, message } = outcome else {
            panic!("a wrong reply cannot acknowledge restart");
        };
        assert_eq!(kind, ErrorKind::Timeout, "{message}");
        assert!(message.contains("RestartSession"), "{message}");
        assert!(message.contains("SessionRenamed"), "{message}");
        assert!(
            message.contains(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY),
            "{message}"
        );
        assert!(!message.contains("private-launch-sentinel"), "{message}");
    }

    /// Spec: `Rename` can target ANY session the helm knows, not only the
    /// asking one — the wider authority `AgentVerb`'s own docs describe —
    /// and the reply is the RENAMED row, current-marked against the
    /// ASKING session rather than the one it acted on.
    ///
    /// Two sessions are cached so the asker and the target are provably
    /// different rows: a fixture with only one session could not
    /// distinguish "targeted the named session" from "always acts on the
    /// asker and ignored the field".
    #[farhelm_testtrace::test]
    async fn rename_can_target_any_named_session_and_returns_its_updated_row() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        // Spawned BEFORE the fleet is built — see `spliced_local_fleet`'s
        // own docs for why the order is load-bearing rather than cosmetic.
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            let frame = reader
                .read_frame()
                .await
                .expect("read frame")
                .expect("a request");
            let ControlMsg::RenameSession {
                req_id,
                session_id,
                expected_title,
                title,
            } = parse_control(&frame).expect("decode request")
            else {
                panic!("expected RenameSession");
            };
            assert_eq!(session_id, "other", "the NAMED target, not the asker");
            assert_eq!(expected_title.as_deref(), Some("old title"));
            assert_eq!(title, "new title");
            writer
                .write_control(&ControlMsg::SessionRenamed {
                    req_id,
                    session: SessionInfo {
                        title,
                        ..session("other", 2)
                    },
                })
                .await
                .expect("write reply");
        });
        let (h, local) =
            spliced_local_fleet(client_side, vec![session("other", 2), session("asker", 1)]).await;

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Rename {
                    session_id: Some(full_id(&h, local, "other")),
                    expected_title: Some("old title".to_string()),
                    title: "new title".to_string(),
                },
            )
            .await;
        join_responder(responder, &outcome).await;

        match outcome {
            AgentOutcome::Ok {
                reply: AgentReply::Session { session },
            } => {
                assert_eq!(session.id, full_id(&h, local, "other"));
                assert_eq!(session.title, "new title");
                assert!(
                    !session.current,
                    "the row acted on is not the asking session's own"
                );
            }
            other => panic!("expected a session reply, got {other:?}"),
        }
    }

    /// Spec: an omitted lifecycle target is refused at the authoritative
    /// helm boundary before any target supervisor is contacted.
    ///
    /// The relay performs the same check, but the helm must defend itself
    /// against an older or handcrafted request that bypassed that hop.
    #[farhelm_testtrace::test]
    async fn rename_with_no_session_id_is_refused_without_target_dispatch() {
        let (h, local, _remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "local-live",
                AgentVerb::Rename {
                    session_id: None,
                    expected_title: Some("old title".to_string()),
                    title: "self-renamed".to_string(),
                },
            )
            .await;
        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::InvalidRequest);
                assert!(message.contains("--session"), "{message}");
            }
            other => panic!("an omitted target must be refused, got {other:?}"),
        }
    }

    /// Spec: naming your OWN session id explicitly is legal; there is no
    /// "you may not name yourself" rule.
    ///
    /// This is asserted at the far end, where the forwarded `RenameSession`
    /// names the id. That distinguishes a deliberate self target from the
    /// old omitted-target shape, which the preceding test refuses before
    /// dispatch.
    ///
    /// `Rename` rather than `Stop` on purpose: it is the one
    /// lifecycle verb whose self-targeting form does not also end the
    /// asking session, so the scenario stays about target resolution.
    #[farhelm_testtrace::test]
    async fn naming_the_asking_session_explicitly_targets_it() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            let frame = reader
                .read_frame()
                .await
                .expect("read frame")
                .expect("a request");
            let ControlMsg::RenameSession {
                req_id,
                session_id,
                expected_title,
                title,
            } = parse_control(&frame).expect("decode request")
            else {
                panic!("expected RenameSession");
            };
            assert_eq!(
                session_id, "asker",
                "an explicit self-target forwards the asking session's id"
            );
            assert_eq!(expected_title.as_deref(), Some("old title"));
            writer
                .write_control(&ControlMsg::SessionRenamed {
                    req_id,
                    session: SessionInfo {
                        title,
                        ..session("asker", 1)
                    },
                })
                .await
                .expect("write reply");
        });
        let (h, local) = spliced_local_fleet(client_side, vec![session("asker", 1)]).await;

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Rename {
                    session_id: Some("asker".to_string()),
                    expected_title: Some("old title".to_string()),
                    title: "explicitly self-renamed".to_string(),
                },
            )
            .await;
        join_responder(responder, &outcome).await;

        match outcome {
            AgentOutcome::Ok {
                reply: AgentReply::Session { session },
            } => {
                assert_eq!(session.id, full_id(&h, local, "asker"));
                assert_eq!(session.title, "explicitly self-renamed");
                assert!(
                    session.current,
                    "the explicitly named asker's row is current"
                );
            }
            other => panic!("expected a session reply, got {other:?}"),
        }
    }
    /// Spec: a title the supervisor refuses (R-EGXWB's control-character
    /// rule) reaches the agent as the supervisor's OWN refusal text,
    /// verbatim — the same passthrough contract `rename_session`'s REST
    /// route holds, now proven over the agent path.
    ///
    /// A sentinel string stands in for the refusal so the assertion checks
    /// the exact bytes crossed the relay rather than merely that SOME
    /// error came back — `rename_session_invalid_title_returns_400_with_
    /// supervisor_message` in `sessions_tests.rs` pins the identical
    /// contract on the REST route with the same technique.
    #[farhelm_testtrace::test]
    async fn rename_refusal_reaches_the_agent_verbatim() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        const SENTINEL: &str = "SENTINEL-agent-rename: title must not contain control characters";

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            let frame = reader
                .read_frame()
                .await
                .expect("read frame")
                .expect("a request");
            let ControlMsg::RenameSession { req_id, .. } =
                parse_control(&frame).expect("decode request")
            else {
                panic!("expected RenameSession");
            };
            writer
                .write_control(&ControlMsg::Error {
                    create_unaccepted: false,
                    req_id,
                    message: SENTINEL.to_string(),
                    kind: ErrorKind::InvalidRequest,
                })
                .await
                .expect("write reply");
        });
        let (h, local) = spliced_local_fleet(client_side, vec![session("asker", 1)]).await;

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Rename {
                    session_id: Some("asker".to_string()),
                    expected_title: Some("old title".to_string()),
                    title: "bad\u{7}title".to_string(),
                },
            )
            .await;
        join_responder(responder, &outcome).await;

        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::InvalidRequest);
                assert_eq!(
                    message, SENTINEL,
                    "the supervisor's own refusal must reach the agent verbatim"
                );
            }
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    /// Spec: `Stop` routes to the target's owning host as `StopSession` and
    /// answers with [`AgentReply::Stopped`] — empty, matching the REST
    /// route's own empty-object success body.
    ///
    /// Despite this test's session starting `Running`, what it proves is
    /// ROUTING and the REPLY SHAPE, not that any process actually stopped:
    /// the scripted responder answers `SessionStopped` unconditionally,
    /// without touching a real terminal or process tree, so a `Stop` that
    /// routed correctly and one that silently no-op'd would look identical
    /// here. (This is a renamed, re-scoped version of what used to be
    /// called `stop_ends_a_running_sessions_agent`, whose name overclaimed
    /// exactly this.) Proving a real kill happened is
    /// `tests/e2e/agent_listing_real_stack.rs`'s job, against a real
    /// supervisor and a real fake-agent process.
    #[farhelm_testtrace::test]
    async fn stop_routes_to_the_target_and_returns_the_empty_stopped_reply() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            let frame = reader
                .read_frame()
                .await
                .expect("read frame")
                .expect("a request");
            let ControlMsg::StopSession {
                req_id, session_id, ..
            } = parse_control(&frame).expect("decode request")
            else {
                panic!("expected StopSession");
            };
            assert_eq!(session_id, "asker");
            writer
                .write_control(&ControlMsg::SessionStopped {
                    req_id,
                    notice: None,
                })
                .await
                .expect("write reply");
        });
        let (h, local) = spliced_local_fleet(client_side, vec![session("asker", 1)]).await;

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Stop {
                    session_id: Some("asker".to_string()),
                },
            )
            .await;
        join_responder(responder, &outcome).await;

        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Stopped {}
                }
            ),
            "expected an empty Stopped reply, got {outcome:?}"
        );
    }

    /// An approved agent Stop authorizes all tabs, but cannot claim full
    /// completion when the supervisor names one it could not close. The
    /// existing agent error envelope preserves that partial-outcome text.
    #[farhelm_testtrace::test]
    async fn agent_stop_reports_tab_cleanup_notice_and_uses_no_tab_guard() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        const NOTICE: &str = "The agent stopped, but terminal tab t1 could not be closed";
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            let frame = reader.read_frame().await.expect("read").expect("request");
            let ControlMsg::StopSession {
                req_id,
                session_id,
                refuse_if_tabs_open,
                refuse_if_agent_running,
                failed_run: None,
            } = parse_control(&frame).expect("decode")
            else {
                panic!("expected StopSession");
            };
            assert_eq!(session_id, "asker");
            assert!(!refuse_if_tabs_open, "the approval authorized closing tabs");
            assert!(
                !refuse_if_agent_running,
                "the approval authorized stopping the agent"
            );
            writer
                .write_control(&ControlMsg::SessionStopped {
                    req_id,
                    notice: Some(NOTICE.into()),
                })
                .await
                .expect("reply");
        });
        let (h, local) = spliced_local_fleet(client_side, vec![session("asker", 1)]).await;
        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Stop {
                    session_id: Some("asker".into()),
                },
            )
            .await;
        join_responder(responder, &outcome).await;
        match outcome {
            AgentOutcome::Err { message, .. } => assert_eq!(message, NOTICE),
            other => panic!("expected the partial Stop notice, got {other:?}"),
        }
    }

    /// Delete describes the live program it bound to the liveness guard even
    /// while the cache holds a different description. The splice verifies the
    /// exact target and guard dispatched. The live shell's card covers all
    /// tabs even with none listed. The card also says that the live session
    /// uses a managed checkout, which the cached one doesn't (R-WEFWM).
    /// Checkout advice must reach both the agent's reply and the notices bell,
    /// but only the user needs the ID to acknowledge the saved copy.
    #[farhelm_testtrace::test]
    async fn agent_delete_preserves_the_card_guard_and_checkout_notice() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::DeleteSession {
                bulk_replace: false,
                req_id,
                session_id,
                guard,
                refuse_if_agent_request_in_flight,
            } = request
            else {
                panic!("expected DeleteSession, got {request:?}");
            };
            assert_eq!(session_id, "target");
            assert_eq!(guard, farhelm_proto::DeleteGuard::Unconditional);
            assert!(refuse_if_agent_request_in_flight);
            writer
                .write_control(&ControlMsg::SessionDeleted {
                    req_id,
                    notice: Some("checkout preserved; inspect it before removing it".into()),
                    archived: false,
                })
                .await
                .unwrap();
        });
        let mut cached_target = session("target", 2);
        cached_target.status = SessionStatus::Exited { exit_code: Some(0) };
        let (h, local) =
            spliced_local_fleet(client_side, vec![session("asker", 1), cached_target]).await;
        let key = SessionKey::new(local, "target");
        let cached = h
            .store
            .cached_session(local, &key.session_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(cached.title, "target");
        assert_eq!(
            agent_delete_guard(&cached, true).unwrap(),
            farhelm_proto::DeleteGuard::NothingAlive
        );
        assert_eq!(
            ApprovalLaunchKind::of(&cached.launch),
            ApprovalLaunchKind::Command
        );
        let mut shell = scripted_shell("target", "bash", SessionStatus::Running);
        shell.title = "Live shell title".into();
        shell.working_copy = Some(farhelm_proto::WorkingCopyInfo {
            id: "target-working-copy".into(),
            repo: farhelm_proto::parse_github_repo("acme/repo").unwrap(),
            canonical_path: shell.cwd.clone(),
            origin_session_id: shell.id.clone(),
        });
        assert!(cached.working_copy.is_none());
        assert!(shell.tabs.is_empty());
        h.fleet.edit(local, |script| script.sessions[1] = shell);
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        h.store
            .set_pinned(&crate::store::SessionKey::new(local, "target"), true)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let target_id = full_id(&h, local, "target");
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Delete {
                        session_id: Some(target_id.clone()),
                        stop_if_running: true,
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert!(matches!(
            card.action,
            ApprovalAction::Delete {
                guard: farhelm_proto::DeleteGuard::Unconditional,
                managed_checkout: Some(true),
                target
            } if target.id == full_id(&h, local, "target")
                && target.title.as_deref() == Some("Live shell title")
                && target.launch_kind == Some(ApprovalLaunchKind::Shell)
        ));
        assert_eq!(
            h.store
                .cached_session(local, &key.session_id)
                .await
                .unwrap()
                .unwrap()
                .title,
            cached.title
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = task.await.unwrap();
        join_responder(responder, &outcome).await;
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Deleted {
                        outcome: farhelm_proto::SessionDeleteOutcome {
                            notice: Some(_),
                            notice_id: None,
                            archived: false,
                            ..
                        }
                    }
                }
            ),
            "{outcome:?}"
        );
        assert_late_delete_notice(
            &h,
            local,
            "checkout preserved; inspect it before removing it",
        )
        .await;
        assert!(
            !h.store
                .has_cached_session(&SessionKey::new(local, "target"))
                .await
                .unwrap()
        );
    }

    /// The notices bell holds `detail` as a Delete's cleanup notice for `host`
    /// (a leftover checkout or an unconfirmed container stop): the agent's reply
    /// is not the only place it lands, since the asking agent may never pass it
    /// on to the user.
    async fn assert_late_delete_notice(h: &Harness, host: HostId, detail: &str) {
        let notices = h.store.notices().await.unwrap().notices;
        assert!(
            notices.iter().any(|notice| notice.host == Some(host)
                && notice.content
                    == crate::notices::NoticeContent::LateDelete {
                        detail: detail.into(),
                        problem: None,
                    }),
            "{notices:?}"
        );
    }

    /// Auto-approval applies to Delete, but a lost destructive reply remains
    /// unknown. The stopped target's guard must survive even without a card;
    /// otherwise a concurrent restart could be killed without consent.
    #[farhelm_testtrace::test]
    async fn agent_delete_without_asking_keeps_the_guard_and_unknown_outcome() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        for lost in [false, true] {
            let (sent, received) = tokio::sync::oneshot::channel();
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let responder = tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::DeleteSession {
                    req_id,
                    guard,
                    refuse_if_agent_request_in_flight,
                    ..
                } = request
                else {
                    panic!("{request:?}");
                };
                assert_eq!(guard, farhelm_proto::DeleteGuard::NothingAlive);
                assert!(refuse_if_agent_request_in_flight);
                sent.send(()).unwrap();
                if !lost {
                    writer
                        .write_control(&ControlMsg::SessionDeleted {
                            req_id,
                            notice: None,
                            archived: true,
                        })
                        .await
                        .unwrap();
                }
            });
            let target = session_info("target", SessionStatus::Exited { exit_code: Some(0) });
            let (h, local) =
                spliced_local_fleet(client_side, vec![session("asker", 1), target]).await;
            let handler = HelmAgentRequests::for_state(&h.state);
            let origin = origin_of(&h, local);
            let target_id = full_id(&h, local, "target");
            let task = tokio::spawn(async move {
                handler
                    .handle(
                        origin,
                        "asker",
                        AgentVerb::Delete {
                            session_id: Some(target_id.clone()),
                            stop_if_running: false,
                        },
                    )
                    .await
            });
            tokio::time::timeout(std::time::Duration::from_secs(20), received)
                .await
                .expect("the peer must observe the delete before disconnect")
                .unwrap();
            if lost {
                // A splice keeps answering listings after its peer exits.
                // Break the fleet connection only after DeleteSession reaches
                // the peer, distinguishing an unanswered mutation from a
                // refusal before any destructive request was sent.
                h.fleet.take_down(local);
            }
            let outcome = tokio::time::timeout(std::time::Duration::from_secs(20), task)
                .await
                .expect("delete must settle after its reply or connection loss")
                .unwrap();
            join_responder(responder, &outcome).await;
            assert!(
                h.state.approvals.list().is_empty(),
                "trusted host must not need a GUI"
            );
            if lost {
                assert!(
                    matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Timeout, ref message } if message.contains("unknown")),
                    "{outcome:?}"
                );
            } else {
                assert!(
                    matches!(
                        outcome,
                        AgentOutcome::Ok {
                            reply: AgentReply::Deleted {
                                outcome: farhelm_proto::SessionDeleteOutcome { archived: true, .. }
                            }
                        }
                    ),
                    "{outcome:?}"
                );
            }
        }
    }

    /// Have a session on the local host ask for what `verb` makes of a session on the remote host, reconnect the remote
    /// host while the card waits, and only then allow it. Returns what the card showed and how the request ended.
    ///
    /// The remote host's scripted supervisor never answers a Stop or a Delete. One that is sent anyway hangs until the
    /// bound here fails the test, so it cannot be mistaken for a refusal.
    async fn allow_after_the_target_reconnected(
        verb: impl FnOnce(String) -> AgentVerb,
    ) -> (ApprovalAction, AgentOutcome) {
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".into()),
                sessions: vec![session("asker", 1)],
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".into()),
                    sessions: vec![session("target", 2)],
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.manager.ui_seat().hold();
        let before = h.manager.status(remote).unwrap();
        let previous_connection = before.client.unwrap().connection_id();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let verb = verb(full_id(&h, remote, "target"));
        let task = tokio::spawn(async move { handler.handle(origin, "asker", verb).await });
        let card = await_card(&h, &task).await;
        h.fleet.kill_connection(remote);
        h.await_refreshed_after(remote, before.incarnation).await;
        assert_ne!(
            origin_of(&h, remote).connection,
            previous_connection,
            "premise: the target has a replacement connection"
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = tokio::time::timeout(std::time::Duration::from_secs(20), task)
            .await
            .expect("reconnected target must refuse before dispatch")
            .unwrap();
        (card.action, outcome)
    }

    /// Approval belongs to the target connection whose state the card showed.
    /// Even a reconnect of the same installation requires a fresh card, rather
    /// than sending a destructive request against a replacement connection.
    #[farhelm_testtrace::test]
    async fn agent_delete_refuses_a_target_reconnected_while_approval_waited() {
        let (action, outcome) = allow_after_the_target_reconnected(|target| AgentVerb::Delete {
            session_id: Some(target),
            stop_if_running: true,
        })
        .await;
        assert!(matches!(action, ApprovalAction::Delete { .. }));
        assert!(
            matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Conflict, ref message }
                if message.contains("connection changed") && message.contains("nothing was deleted")),
            "{outcome:?}"
        );
    }

    /// Spec: a Stop whose target host reconnects while its card waits is refused as a conflict that says nothing was
    /// stopped, and no Stop is sent (R-YART0).
    ///
    /// Why: the user allowed stopping what the card described. After a reconnect neither the session's state nor the
    /// machine behind the host is known to be the one shown. Stop makes this check in code of its own, which the Delete
    /// test does not run.
    #[farhelm_testtrace::test]
    async fn agent_stop_refuses_a_target_reconnected_while_approval_waited() {
        let (action, outcome) = allow_after_the_target_reconnected(|target| AgentVerb::Stop {
            session_id: Some(target),
        })
        .await;
        assert!(matches!(action, ApprovalAction::Stop { .. }));
        assert!(
            matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Conflict, ref message }
                if message.contains("connection changed") && message.contains("Nothing was stopped")),
            "{outcome:?}"
        );
    }

    /// A self-delete must fail before approval or supervisor dispatch, and a
    /// running target without explicit stop consent must not acquire a card.
    #[farhelm_testtrace::test]
    async fn agent_delete_refuses_self_and_running_targets_without_consent() {
        let (h, local, _) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);
        for (target, consent, expected) in [
            ("local-live", true, "cannot delete itself"),
            ("local-old", false, "--stop-if-running"),
        ] {
            let outcome = handler
                .handle(
                    origin_of(&h, local),
                    "local-live",
                    AgentVerb::Delete {
                        session_id: Some(full_id(&h, local, target)),
                        stop_if_running: consent,
                    },
                )
                .await;
            assert!(
                matches!(outcome, AgentOutcome::Err { ref message, .. } if message.contains(expected)),
                "{outcome:?}"
            );
            assert!(h.state.approvals.list().is_empty());
        }
    }

    /// A delete's guard follows the displayed state, even with explicit
    /// stop consent. An ended agent with open tabs never authorizes killing
    /// an agent restarted while the card waits; unknown is conservatively live,
    /// and so is a directly integrated agent's Error, whose agent may still
    /// run, while a terminal agent's Error still guards as ended. A direct
    /// Error whose listing shows its agent ended guards as ended too.
    #[farhelm_testtrace::test]
    fn agent_delete_guard_covers_ended_tabs_live_and_unknown_states() {
        use farhelm_proto::DeleteGuard;
        for (status, tabs, expected) in [
            (
                SessionStatus::Exited { exit_code: Some(0) },
                false,
                DeleteGuard::NothingAlive,
            ),
            (SessionStatus::Interrupted, true, DeleteGuard::AgentEnded),
            (SessionStatus::Running, false, DeleteGuard::Unconditional),
            (SessionStatus::Unknown, false, DeleteGuard::Unconditional),
        ] {
            let mut info = session_info("target", status);
            if tabs {
                info.tabs.push(farhelm_proto::TabInfo { id: "tab".into() });
            }
            assert_eq!(agent_delete_guard(&info, true).unwrap(), expected);
            assert_eq!(
                agent_delete_guard(&info, false).is_ok(),
                expected == DeleteGuard::NothingAlive
            );
        }

        // An Antigravity (Farhelm) session's Error can leave its agent running,
        // idle: the card must ask for stop consent and the dispatch send no
        // guard that the supervisor would refuse for that same agent, while
        // a terminal agent's Error counts as ended (R-NDD3T).
        let error = SessionStatus::Error {
            detail: "the agent ended before its session opened".into(),
            failed_run: Some(farhelm_proto::FailedRun::Id([1; 16])),
            agent_ended: false,
        };
        let mut direct = session_info("target", error.clone());
        direct.agent_kind = farhelm_proto::AgentKind::AntigravityAcp;
        assert_eq!(
            agent_delete_guard(&direct, true).unwrap(),
            DeleteGuard::Unconditional
        );
        assert!(agent_delete_guard(&direct, false).is_err());
        // With a tab open too, the guard still cannot claim the agent ended:
        // `AgentEnded` would be refused for that same live agent.
        direct
            .tabs
            .push(farhelm_proto::TabInfo { id: "tab".into() });
        assert_eq!(
            agent_delete_guard(&direct, true).unwrap(),
            DeleteGuard::Unconditional
        );
        let mut terminal = session_info("target", error);
        terminal.agent_kind = farhelm_proto::AgentKind::Claude;
        assert_eq!(
            agent_delete_guard(&terminal, true).unwrap(),
            DeleteGuard::NothingAlive
        );
        terminal
            .tabs
            .push(farhelm_proto::TabInfo { id: "tab".into() });
        assert_eq!(
            agent_delete_guard(&terminal, true).unwrap(),
            DeleteGuard::AgentEnded
        );

        // Once the listing shows the failed agent ended (after a Stop, or
        // its own exit), the same Error deletes without stop consent when
        // no tab is open, and with a tab takes the ordinary ended-agent
        // guard: `farhelm agent delete` no longer needs --stop-if-running.
        let mut ended = session_info(
            "target",
            SessionStatus::Error {
                detail: "the agent ended before its session opened".into(),
                failed_run: Some(farhelm_proto::FailedRun::Id([1; 16])),
                agent_ended: true,
            },
        );
        ended.agent_kind = farhelm_proto::AgentKind::AntigravityAcp;
        assert!(
            ended.agent_known_ended(),
            "premise: the row shows the agent ended"
        );
        assert_eq!(
            agent_delete_guard(&ended, false).unwrap(),
            DeleteGuard::NothingAlive
        );
        ended.tabs.push(farhelm_proto::TabInfo { id: "tab".into() });
        assert!(agent_delete_guard(&ended, false).is_err());
        assert_eq!(
            agent_delete_guard(&ended, true).unwrap(),
            DeleteGuard::AgentEnded
        );
    }

    /// Without stop consent, the refusal names the program that would be
    /// stopped. A literal command defaults to the neutral name.
    #[farhelm_testtrace::test]
    fn an_agent_delete_refusal_names_the_running_program() {
        let shell = scripted_shell("target", "zsh", SessionStatus::Running);
        let command = session("target", 2);
        for (info, name) in [(shell, "shell"), (command, "main program")] {
            let refusal = agent_delete_guard(&info, false).unwrap_err();
            assert!(
                refusal.contains(&format!("{name} or terminal tabs")),
                "{refusal}"
            );
            assert!(refusal.contains("--stop-if-running"), "{refusal}");
        }
    }

    /// Spec: `Stop`, like `Rename`, can target ANY session the helm knows,
    /// not only the asking one.
    ///
    /// `Rename`'s own cross-session test
    /// (`rename_can_target_any_named_session_and_returns_its_updated_row`)
    /// covers this for `Rename`; before this test, `Stop`'s only coverage
    /// used only an explicit self target, which cannot distinguish "targeted
    /// the named session" from "always acts on the asker and ignored the
    /// field" — a bug that field-substitution mistake would have shipped
    /// invisibly.
    #[farhelm_testtrace::test]
    async fn stop_can_target_a_named_session_other_than_the_asker() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            let frame = reader
                .read_frame()
                .await
                .expect("read frame")
                .expect("a request");
            let ControlMsg::StopSession {
                req_id, session_id, ..
            } = parse_control(&frame).expect("decode request")
            else {
                panic!("expected StopSession");
            };
            assert_eq!(session_id, "other", "the NAMED target, not the asker");
            writer
                .write_control(&ControlMsg::SessionStopped {
                    req_id,
                    notice: None,
                })
                .await
                .expect("write reply");
        });
        let (h, local) =
            spliced_local_fleet(client_side, vec![session("other", 2), session("asker", 1)]).await;

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Stop {
                    session_id: Some(full_id(&h, local, "other")),
                },
            )
            .await;
        join_responder(responder, &outcome).await;

        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Stopped {}
                }
            ),
            "expected an empty Stopped reply, got {outcome:?}"
        );
    }
    /// Spec: a lifecycle verb naming a session whose owning host is CACHED
    /// but not currently connected is refused `Conflict`, naming that
    /// host's state — the same refusal `route_session` produces for the
    /// REST routes, now proven over the agent path.
    ///
    /// Distinct from [`a_lifecycle_verb_on_an_unknown_session_is_not_found`]
    /// below: that case is a session nothing has ever heard of (`NotFound`,
    /// caught before any routing decision), while this one is a session
    /// the helm knows perfectly well but currently has no live connection
    /// to act through (`Conflict`, caught BY routing) — two different
    /// refusals a caller needs to tell apart, since only one of them
    /// clears on its own once the host reconnects.
    #[farhelm_testtrace::test]
    async fn a_lifecycle_verb_on_a_disconnected_hosts_session_is_a_conflict() {
        let (h, local, remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);

        // `remote-a` is cached from before `two_host_fleet` took the
        // remote host down, so this is a session the helm knows about —
        // unlike the unknown-session case below — with no live connection
        // to send the mutation through.
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "local-live",
                AgentVerb::Stop {
                    session_id: Some(full_id(&h, remote, "remote-a")),
                },
            )
            .await;

        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::Conflict);
                // NOT a check for the specific phase word ("unreachable-
                // reprobing"): `take_down` marks the host permanently
                // unreachable, but the manager still cycles it through a
                // brief `connecting` re-dial attempt on every retry
                // interval before it settles back to unreachable, and
                // asserting the exact phase would make this test flaky
                // against whichever one it happened to land on. What
                // `refusal_text` actually promises — and what this checks
                // — is the shared phrase EVERY non-connected state
                // produces, which is the very contract that lets a caller
                // treat them uniformly (see `sessions::route_session`'s
                // module docs).
                assert!(
                    message.contains("nothing was queued"),
                    "every non-connected state must refuse with the shared refusal shape: \
                     {message}"
                );
            }
            other => panic!("expected a Conflict refusal, got {other:?}"),
        }
    }

    /// Spec: a lifecycle verb naming a session the helm has never heard of
    /// is refused `NotFound`, before any supervisor is ever asked.
    ///
    /// A STANDALONE fleet (no scripted peer) is deliberate: if this ever
    /// regressed into forwarding the request anyway, there would be no
    /// script to answer it. Without the explicit timeout below, that
    /// regression would hang this ONE test (and, on a suite run without
    /// per-test isolation, potentially the whole binary) rather than
    /// failing cleanly with a diagnosis pointing at what actually broke.
    #[farhelm_testtrace::test]
    async fn a_lifecycle_verb_on_an_unknown_session_is_not_found() {
        let harness = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".to_string()),
                sessions: vec![session("asker", 1)],
                ..HostScript::default()
            })
            .await
            .start()
            .await;
        let local = local_id(&harness.store).await;
        harness.await_refreshed(local).await;

        assert!(
            harness.manager.status(local).unwrap().client.is_some(),
            "premise: the target entry is connected, so this is a membership refusal"
        );
        assert!(
            !harness
                .store
                .has_cached_session(&SessionKey::new(local, "ghost"))
                .await
                .unwrap(),
            "premise: the selected entry has no such session"
        );

        let handler = HelmAgentRequests::for_state(&harness.state);
        let outcome = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            handler.handle(
                origin_of(&harness, local),
                "asker",
                AgentVerb::Stop {
                    session_id: Some(full_id(&harness, local, "ghost")),
                },
            ),
        )
        .await
        .expect(
            "an unknown-session refusal must be immediate, with no supervisor ever asked; a hang \
             here means the request was forwarded anyway",
        );

        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::NotFound);
                // Public routing failures identify the missing entry-bound
                // session without echoing an opaque reference into GUI errors.
                assert_eq!(message, "no such session on this host entry");
            }
            other => panic!("expected a NotFound refusal, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------
    // The CREATING verbs.
    //
    // These need a scripted target supervisor that records the resolved
    // `CreateSession` bundle the helm sends. The catalog lookup has already
    // happened inside the helm; every test after this signpost is one fleet
    // plus one verb plus assertions on what crossed the target connection.
    // ---------------------------------------------------------------

    /// One `CreateSession` the helm sent, reduced to the fields these
    /// tests judge.
    ///
    /// Recorded rather than merely replied to, because almost every
    /// interesting property of the creating verbs is a property of the
    /// REQUEST: which launch bundle was sent, whether a clone copied the
    /// source's directory, whether the idempotency key survived the two hops.
    /// A test that only inspected the reply would pass against a helm that
    /// sent the wrong bundle and echoed the right row back.
    #[derive(Debug, Clone)]
    struct SeenCreate {
        setup_persistent_hooks: bool,
        prompt: Option<String>,
        cwd: String,
        launch: Option<farhelm_proto::SessionLaunch>,
        title: Option<String>,
        intent_key: Option<String>,
        request_fingerprint: Option<String>,
    }

    /// Script a supervisor that answers every `CreateSession`, recording
    /// the fully resolved bundle it was asked to launch.
    ///
    /// Spawned on the PEER half of a duplex whose other half is handed to
    /// [`FleetBuilder`] — and spawned BEFORE the fleet is built, for the
    /// ordering reason [`spliced_local_fleet`] documents.
    ///
    /// Loops rather than answering once because a test may make several
    /// creates in a row.
    /// Nothing joins this task: a refusal test's helm never sends the
    /// create at all, so a joinable responder would hang exactly the tests
    /// that are asserting an early failure. The runtime ends it with the
    /// test.
    ///
    /// The reply ECHOES the request's cwd, title and invocation back as the
    /// created `SessionInfo`, which is what a real supervisor does and what
    /// lets a clone test assert the copied values through the reply as well
    /// as through the recorded request.
    fn spawn_create_responder(
        peer: tokio::io::DuplexStream,
        refusal: Option<String>,
    ) -> std::sync::Arc<std::sync::Mutex<Vec<SeenCreate>>> {
        spawn_create_responder_answering_in(peer, refusal, None)
    }

    /// [`spawn_create_responder`], answering every create with a session in
    /// `reply_cwd` when it is set, whatever folder the request named: how a
    /// supervisor answers a keyed retry it replays, with the session an
    /// earlier attempt created.
    fn spawn_create_responder_answering_in(
        peer: tokio::io::DuplexStream,
        refusal: Option<String>,
        reply_cwd: Option<String>,
    ) -> std::sync::Arc<std::sync::Mutex<Vec<SeenCreate>>> {
        spawn_create_responder_with_membership(peer, refusal, reply_cwd, false).0
    }

    /// Requests observed independently of the peer's mutable reply script.
    type RecordedCreates = std::sync::Arc<std::sync::Mutex<Vec<SeenCreate>>>;
    /// Ownership reads observed before a create, including the no-read case.
    type RecordedBrowses = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

    /// The existing create peer with a controlled destination-ownership
    /// answer. Recording browses distinguishes a skipped query from an
    /// unmanaged answer without timing or a second mock transport.
    fn spawn_create_responder_with_membership(
        peer: tokio::io::DuplexStream,
        refusal: Option<String>,
        reply_cwd: Option<String>,
        managed_checkout: bool,
    ) -> (RecordedCreates, RecordedBrowses) {
        spawn_create_responder_with_directory(peer, refusal, reply_cwd, managed_checkout, None)
    }

    /// Optionally report a distinct canonical directory so a test can distinguish a lookup from use of its result.
    fn spawn_create_responder_with_directory(
        peer: tokio::io::DuplexStream,
        refusal: Option<String>,
        reply_cwd: Option<String>,
        managed_checkout: bool,
        canonical_cwd: Option<&'static str>,
    ) -> (RecordedCreates, RecordedBrowses) {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let recorded = std::sync::Arc::clone(&seen);
        let browsed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let recorded_browses = std::sync::Arc::clone(&browsed);
        tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            let mut created = 0usize;
            while let Ok(Some(frame)) = reader.read_frame().await {
                let reply = match parse_control(&frame).expect("decode request") {
                    ControlMsg::BrowseDirectory {
                        req_id,
                        cwd,
                        membership_only,
                    } => {
                        assert!(
                            membership_only,
                            "launch composition must not enumerate directory contents"
                        );
                        recorded_browses.lock().unwrap().push(cwd.clone());
                        ControlMsg::DirectoryListing {
                            req_id,
                            cwd: canonical_cwd.map_or(cwd, str::to_owned),
                            parent: Some("/".into()),
                            children: vec![],
                            truncated: false,
                            managed_checkout,
                        }
                    }
                    ControlMsg::CreateSession {
                        setup_persistent_hooks,
                        prompt,
                        named_start: None,
                        req_id,
                        cwd,
                        launch,
                        title,
                        intent_key,
                        request_fingerprint,
                        ..
                    } => {
                        recorded.lock().expect("seen mutex").push(SeenCreate {
                            setup_persistent_hooks,
                            prompt,
                            cwd: cwd.clone(),
                            launch: launch.clone(),
                            title: title.clone(),
                            intent_key,
                            request_fingerprint,
                        });
                        match refusal.clone() {
                            Some(message) => ControlMsg::Error {
                                create_unaccepted: false,
                                req_id,
                                message,
                                kind: ErrorKind::InvalidRequest,
                            },
                            None => {
                                created += 1;
                                ControlMsg::SessionCreated {
                                    req_id,
                                    session: SessionInfo {
                                        cwd: reply_cwd.clone().unwrap_or(cwd),
                                        title: title.unwrap_or_default(),
                                        invocation: launch
                                            .as_ref()
                                            .map(farhelm_proto::SessionLaunch::display_command)
                                            .unwrap_or_default(),
                                        launch: launch.unwrap_or_else(|| {
                                            farhelm_proto::SessionLaunch::plain_command("")
                                        }),
                                        ..session(&format!("created-{created}"), 100)
                                    },
                                }
                            }
                        }
                    }
                    // Everything else is the manager's own housekeeping,
                    // which the splice already answers for us.
                    _ => continue,
                };
                if writer.write_control(&reply).await.is_err() {
                    return;
                }
            }
        });
        (seen, browsed)
    }

    /// A two-host fleet whose SSH host is scripted by
    /// [`spawn_create_responder`] — the shape every cross-host creating
    /// test needs.
    ///
    /// The local host is standalone: it only has to exist, be connected,
    /// and list the asking session, which is exactly what a standalone
    /// script does.
    async fn creating_fleet(
        client_side: tokio::io::DuplexStream,
        local_sessions: Vec<SessionInfo>,
    ) -> (Harness, HostId, HostId) {
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".to_string()),
                sessions: local_sessions,
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".to_string()),
                    sessions: Vec::new(),
                    peer: Some(client_side),
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        trust_without_asking(&h).await;
        (h, local, remote)
    }

    /// Store `fields` as the template `name` on `h`'s helm.
    async fn put_template(
        h: &Harness,
        name: &str,
        fields: farhelm_proto::launcher::TemplateFields,
    ) {
        h.state
            .store
            .put_launch_template(farhelm_proto::launcher::LaunchTemplate {
                name: name.to_string(),
                fields,
            })
            .await
            .expect("store template");
    }

    /// A command template: `command`, asserted not YOLO, in `/srv/t`.
    fn command_template(command: &str) -> farhelm_proto::launcher::TemplateFields {
        farhelm_proto::launcher::TemplateFields {
            kind: Some(farhelm_proto::launcher::LauncherKind::Command),
            command: Some(command.to_string()),
            yolo: Some(false),
            destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                "/srv/t".to_string(),
            )),
            ..Default::default()
        }
    }

    /// A create naming only templates (and `key`), with no flags.
    fn template_create(templates: &[&str], key: Option<&str>) -> AgentVerb {
        AgentVerb::Create {
            conversation: None,
            host: None,
            templates: templates.iter().map(|name| name.to_string()).collect(),
            edits: farhelm_proto::launcher::TemplateFields::default(),
            intent_key: key.map(str::to_string),
            confirm_yolo: false,
            spawn: None,
        }
    }

    /// Spec: a create naming only a template takes its launch, folder,
    /// title and host from it: the template's host is matched by install
    /// identity, and `--cwd`/`--host` may then be omitted.
    ///
    /// Why: R-RWJSJ lets a verb-required flag (`--cwd`, the target host) be
    /// omitted when an applied template sets it; this pins that
    /// the helm, which owns the templates and the registry, resolves them,
    /// and that the identity selects the right installation. The destination also needs the opted-in hook setup for
    /// the agent the template declares.
    #[farhelm_testtrace::test]
    async fn a_template_supplies_the_launch_folder_title_and_host() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .set_agent_hook_setup(farhelm_proto::AgentKind::Grok, true)
            .await
            .unwrap();
        put_template(
            &h,
            "builder-agent",
            farhelm_proto::launcher::TemplateFields {
                host: Some("identity-builder".to_string()),
                name: Some("from-template".to_string()),
                agent: Some(farhelm_proto::LaunchHarness::GrokBuild),
                ..command_template("grok {farhelm_args}")
            },
        )
        .await;
        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                "asker",
                template_create(&["builder-agent"], None),
            )
            .await;
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{outcome:?}"
        );
        let seen = seen.lock().expect("seen mutex").clone();
        assert_eq!(seen.len(), 1, "the create reached the template's host");
        assert_eq!(seen[0].cwd, "/srv/t");
        assert_eq!(seen[0].title.as_deref(), Some("from-template"));
        assert!(
            seen[0].setup_persistent_hooks,
            "the selected remote supervisor needs the current consent"
        );
        assert_eq!(
            seen[0].launch,
            Some(farhelm_proto::SessionLaunch::Command(
                farhelm_proto::CommandLaunch {
                    custom_agent: None,
                    command: "grok {farhelm_args}".to_string(),
                    yolo: false,
                    agent: Some(farhelm_proto::LaunchHarness::GrokBuild),
                    resume: None,
                }
            ))
        );
    }

    /// Spec: a create naming a sandbox template and then one that names an
    /// installed host creates its session on that host, in the later
    /// template's folder, even if neither the recipe's settings nor its
    /// build record can be read.
    ///
    /// Why: templates stack and the last placement wins (R-GGHZ4), but each
    /// is checked as it is applied, so an ordinary create has to know the
    /// Tensorlake account as a place too. A place list holding only container
    /// hosts refuses the first template before the second can replace it.
    #[farhelm_testtrace::test]
    async fn a_host_template_replaces_a_sandbox_template_below_it() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        put_recipe(&h, "dev").await;
        // Both the environment check and the ordinary create resolve this
        // template stack. Each needs the recipe's name alone.
        crate::environment::recipes::tests_support::break_build_state(&h.store, "dev").await;
        crate::environment::recipes::tests_support::replace_spec(&h.store, "dev", "{}").await;
        assert!(h.store.tensorlake_recipe_spec("dev").await.is_err());
        let sandbox = farhelm_proto::LaunchTarget::Environment {
            recipe: "dev".into(),
            place: farhelm_proto::Place::TensorlakeAccount,
        };
        put_template(
            &h,
            "in-sandbox",
            farhelm_proto::launcher::TemplateFields {
                target: Some(sandbox),
                destination: None,
                ..command_template("sh")
            },
        )
        .await;
        put_template(
            &h,
            "on-builder",
            farhelm_proto::launcher::TemplateFields {
                host: Some("identity-builder".to_string()),
                ..command_template("sh")
            },
        )
        .await;
        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                "asker",
                template_create(&["in-sandbox", "on-builder"], None),
            )
            .await;
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{outcome:?}"
        );
        let seen = seen.lock().expect("seen mutex");
        assert_eq!(
            seen.len(),
            1,
            "the create reached the later template's host"
        );
        assert_eq!(seen[0].cwd, "/srv/t");
    }

    /// Spec: a keyed create sends its host a digest of the request as the
    /// agent sent it, and a retry repeating the request after the template it
    /// names was edited sends the same digest and key while launching the
    /// edited template; a different request under the key (another flag)
    /// sends another digest; an unkeyed create sends none; a keyed create
    /// without `--host` is refused naming it, with nothing sent.
    ///
    /// Why: the host replays a keyed create by that digest (R-9XRNS),
    /// so a retry across a template edit gets the
    /// first session back rather than a key-reuse refusal, and a reused key
    /// for another request is still refused. Only `--host` keeps a retry on
    /// the host holding the key's record.
    #[farhelm_testtrace::test]
    async fn a_keyed_create_sends_its_request_digest_across_a_template_edit() {
        let launched = |seen: &SeenCreate| match &seen.launch {
            Some(farhelm_proto::SessionLaunch::Command(command)) => command.command.clone(),
            other => panic!("a command launch: {other:?}"),
        };
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let keyed = |key: Option<&str>, title: Option<&str>| {
            let mut verb = template_create(&["t"], key);
            if let AgentVerb::Create { host, edits, .. } = &mut verb {
                *host = Some("user@builder".to_string());
                edits.name = title.map(str::to_string);
            }
            verb
        };
        let send = async |verb: AgentVerb| {
            let outcome = handler.handle(origin_of(&h, local), "asker", verb).await;
            assert!(
                matches!(
                    outcome,
                    AgentOutcome::Ok {
                        reply: AgentReply::Created { .. }
                    }
                ),
                "{outcome:?}"
            );
        };
        put_template(&h, "t", command_template("sh")).await;
        send(keyed(Some("k"), None)).await;
        put_template(&h, "t", command_template("bash")).await;
        send(keyed(Some("k"), None)).await;
        send(keyed(Some("k"), Some("renamed"))).await;
        send(keyed(None, None)).await;

        let sent = seen.lock().expect("seen mutex").clone();
        assert_eq!(sent.len(), 4, "{sent:?}");
        assert!(sent[0].request_fingerprint.is_some());
        assert_eq!(sent[0].intent_key, sent[1].intent_key);
        assert_eq!(
            sent[0].request_fingerprint, sent[1].request_fingerprint,
            "the retry repeats the request, so it repeats the digest"
        );
        assert_eq!(
            (launched(&sent[0]), launched(&sent[1])),
            ("sh".to_string(), "bash".to_string()),
            "every attempt resolves the templates afresh"
        );
        assert_ne!(
            sent[2].request_fingerprint, sent[0].request_fingerprint,
            "another request under the key is another digest"
        );
        assert_eq!(
            sent[3].request_fingerprint, None,
            "an unkeyed create sends none"
        );

        // A template that supplies the host is enough for an unkeyed create,
        // and exactly what a keyed one may not rely on.
        put_template(
            &h,
            "hosted",
            farhelm_proto::launcher::TemplateFields {
                host: Some("identity-builder".to_string()),
                ..command_template("sh")
            },
        )
        .await;
        send(template_create(&["hosted"], None)).await;
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                template_create(&["hosted"], Some("k")),
            )
            .await;
        let AgentOutcome::Err { message, .. } = outcome else {
            panic!("a keyed create without --host is refused: {outcome:?}");
        };
        assert!(
            message.contains("idempotency key needs --host"),
            "{message}"
        );
        assert_eq!(
            seen.lock().expect("seen mutex").len(),
            5,
            "the unkeyed create was sent and the refused keyed one was not"
        );
    }

    /// Spec: when a keyed create is answered with a session in another
    /// folder than the one this attempt resolved (a replay of an earlier
    /// attempt, made before a template moved the folder), the host's folder
    /// history records the folder the session has, not the retry's.
    ///
    /// Why: a request-matched retry resolves afresh, so its folder can differ
    /// from the replayed session's; recording the retry's would offer the
    /// user a folder no create used, paired with another folder's identity.
    #[farhelm_testtrace::test]
    async fn a_replayed_keyed_create_records_the_sessions_own_folder() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder_answering_in(peer, None, Some("/srv/first".to_string()));
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        put_template(&h, "t", command_template("sh")).await;
        let mut keyed = template_create(&["t"], Some("k"));
        if let AgentVerb::Create { host, .. } = &mut keyed {
            *host = Some("user@builder".to_string());
        }
        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(origin_of(&h, local), "asker", keyed)
            .await;
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{outcome:?}"
        );
        assert_eq!(
            seen.lock().expect("seen mutex")[0].cwd,
            "/srv/t",
            "premise: this attempt sent the template's current folder"
        );
        let folders = h
            .store
            .folder_history(remote, "identity-builder")
            .await
            .unwrap();
        assert_eq!(
            folders
                .iter()
                .map(|entry| entry.display_cwd.as_str())
                .collect::<Vec<_>>(),
            ["/srv/first"],
            "the template now resolves to /srv/t, which this session never used"
        );
    }

    /// Spec: the request digest covers the request as the agent sent it and
    /// nothing else. For a create: the `--host` name, the template list (in
    /// order), the flags (including model whitespace, title, folder and a reset to the
    /// default), a one-time conversation, and whether it is a spawn. For a clone:
    /// the source, the host name, and each override, an absent override
    /// distinct from one that names a value. A create and a clone never
    /// share a digest, and an inheriting spawn sends none. The pinned
    /// encodings include a create's always-null `parent` and a model ID
    /// that a template save would trim.
    ///
    /// Why: each field the digest missed would let a reused key for a
    /// different request replay the first session, and each field it wrongly
    /// covered (the resolution) would refuse an honest retry; the inheriting
    /// spawn keeps the resolved-launch fingerprint (Decision 5 of the plan
    /// that made this change).
    #[farhelm_testtrace::test]
    fn agent_request_digests_follow_the_request_as_sent() {
        use farhelm_proto::launcher::{TemplateDestination, TemplateFields};
        let create =
            |host: Option<&str>, templates: &[&str], edits: TemplateFields| LaunchEditsRequest {
                conversation: None,
                host: host.map(str::to_string),
                templates: templates.iter().map(|name| name.to_string()).collect(),
                edits,
                spawn: None,
            };
        let fingerprint = |request: &LaunchEditsRequest| {
            request
                .request_fingerprint()
                .unwrap()
                .expect("a create has a digest")
        };
        let base = fingerprint(&create(Some("a"), &["x", "y"], TemplateFields::default()));
        // Session creates share TemplateFields with template writes, but
        // their frozen digest still covers the exact model the agent sent.
        assert_eq!(
            fingerprint(&create(
                Some("a"),
                &[],
                TemplateFields {
                    model: Some(Some(" custom ".into())),
                    ..Default::default()
                }
            )),
            "c5cb5304596d2ecd993122feb0a46a4766c91eea0c69188540ae57a8db0fd982"
        );
        assert_eq!(base.len(), 64);
        assert_eq!(
            base,
            fingerprint(&create(Some("a"), &["x", "y"], TemplateFields::default())),
            "the same request is the same digest"
        );
        let variants = [
            create(Some("b"), &["x", "y"], TemplateFields::default()),
            create(None, &["x", "y"], TemplateFields::default()),
            create(Some("a"), &["y", "x"], TemplateFields::default()),
            create(
                Some("a"),
                &["x", "y"],
                TemplateFields {
                    name: Some("t".to_string()),
                    ..Default::default()
                },
            ),
            create(
                Some("a"),
                &["x", "y"],
                TemplateFields {
                    destination: Some(TemplateDestination::Folder("/w".to_string())),
                    ..Default::default()
                },
            ),
            create(
                Some("a"),
                &["x", "y"],
                TemplateFields {
                    resume_command: Some(None),
                    ..Default::default()
                },
            ),
        ];
        for variant in &variants {
            assert_ne!(fingerprint(variant), base, "{:?}", variant.edits);
        }
        let mut named = create(Some("a"), &["x", "y"], TemplateFields::default());
        named.conversation = Some("conv-a".into());
        let named_a = fingerprint(&named);
        assert_ne!(named_a, base);
        named.conversation = Some("conv-b".into());
        assert_ne!(fingerprint(&named), named_a);
        let mut spawned = create(None, &["x", "y"], TemplateFields::default());
        let unspawned = fingerprint(&spawned);
        spawned.spawn = Some(farhelm_proto::SpawnPlacement::default());
        assert_ne!(fingerprint(&spawned), unspawned);
        spawned.spawn = Some(farhelm_proto::SpawnPlacement {
            inherit_agent: true,
            ..Default::default()
        });
        assert_eq!(spawned.request_fingerprint().unwrap(), None);

        let clone = |cwd: Option<&str>, title: Option<&str>| {
            AgentRequestDigest::Clone {
                source: "s",
                host: "a",
                cwd,
                title,
            }
            .digest()
            .unwrap()
        };
        let clones = [
            clone(None, None),
            clone(Some(""), None),
            clone(None, Some("")),
            AgentRequestDigest::Clone {
                source: "other",
                host: "a",
                cwd: None,
                title: None,
            }
            .digest()
            .unwrap(),
            AgentRequestDigest::Clone {
                source: "s",
                host: "b",
                cwd: None,
                title: None,
            }
            .digest()
            .unwrap(),
        ];
        let distinct: std::collections::HashSet<_> = clones.iter().collect();
        assert_eq!(distinct.len(), clones.len(), "{clones:?}");
        assert_eq!(clone(None, None), clone(None, None));
        let as_create = AgentRequestDigest::Create {
            conversation: None,
            host: Some("a"),
            templates: &[],
            edits: &TemplateFields::default(),
            spawned: false,
            parent: (),
        }
        .digest()
        .unwrap();
        assert!(
            !clones.contains(&as_create),
            "a create never shares a clone's digest"
        );

        // Pinned: outstanding keys on every host are stored under digests of
        // these encodings. A failure here means the encoding moved (a renamed
        // field, or a change inside `TemplateFields` or its enums), which
        // must get a new tag rather than an updated constant.
        let pinned_create = AgentRequestDigest::Create {
            conversation: None,
            host: Some("builder"),
            templates: &["base".to_string()],
            edits: &TemplateFields {
                agent: Some(farhelm_proto::LaunchHarness::Codex),
                model: Some(None),
                destination: Some(TemplateDestination::Folder("/srv/w".to_string())),
                name: Some("t".to_string()),
                ..Default::default()
            },
            spawned: true,
            parent: (),
        };
        assert_eq!(
            serde_json::to_string(&pinned_create).unwrap(),
            r#"{"request":"agent_create_v1","host":"builder","templates":["base"],"edits":{"agent":"codex","model":null,"destination":{"folder":"/srv/w"},"name":"t"},"spawned":true,"parent":null}"#
        );
        let pinned_clone = AgentRequestDigest::Clone {
            source: "s",
            host: "builder",
            cwd: Some("/srv/w"),
            title: None,
        };
        assert_eq!(
            serde_json::to_string(&pinned_clone).unwrap(),
            r#"{"request":"agent_clone_v1","source":"s","host":"builder","cwd":"/srv/w","title":null}"#
        );
    }

    /// Spec: an explicit `--host` wins over a template's host, even one
    /// naming an install no host has any more, and a create with neither is
    /// refused naming `--host`.
    ///
    /// Why: R-RWJSJ has explicit flags win over templates, and agents cannot
    /// edit templates, so a template pinned to a reinstalled host would
    /// otherwise be unusable from the CLI; the refusal is how an agent
    /// learns the host is its to name.
    #[farhelm_testtrace::test]
    async fn an_explicit_host_wins_over_a_templates_host() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        let handler = HelmAgentRequests::for_state(&h.state);
        put_template(
            &h,
            "stale",
            farhelm_proto::launcher::TemplateFields {
                host: Some("identity-gone".to_string()),
                ..command_template("sh")
            },
        )
        .await;
        put_template(&h, "plain", command_template("sh")).await;
        let mut with_host = template_create(&["stale"], None);
        if let AgentVerb::Create { host, .. } = &mut with_host {
            *host = Some("user@builder".to_string());
        }
        let outcome = handler
            .handle(origin_of(&h, local), "asker", with_host)
            .await;
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{outcome:?}"
        );
        assert_eq!(
            seen.lock().expect("seen mutex").len(),
            1,
            "it reached --host's host"
        );
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                template_create(&["plain"], None),
            )
            .await;
        let AgentOutcome::Err { message, .. } = outcome else {
            panic!("no host anywhere is refused: {outcome:?}");
        };
        assert!(message.contains("--host is required"), "{message}");
    }

    /// Spec: a create whose host came from a template is sent only while the
    /// host's connection still reaches the installation the template names.
    /// When the machine behind the host entry is replaced and its new
    /// identity adopted between resolution and dispatch, the create is
    /// refused saying so and nothing is created; a create resolved and sent
    /// before the replacement goes through. Explicit `--host` is not checked
    /// this way (`an_explicit_host_wins_over_a_templates_host`).
    ///
    /// Why: R-N5PTQ names a template's host by install identity so that a
    /// retargeted row makes the template's host stop applying "rather than
    /// silently aiming at the successor"; resolution checks the identity,
    /// but dispatch comes later and used to send on whatever the row then
    /// reached. The resolutions come from the
    /// real `resolve_agent_create`, so a resolution that stopped carrying
    /// the template's identity fails here too.
    #[farhelm_testtrace::test]
    async fn a_template_host_that_now_reaches_another_install_is_refused() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        put_template(
            &h,
            "builder-shell",
            farhelm_proto::launcher::TemplateFields {
                host: Some("identity-builder".to_string()),
                ..command_template("sh")
            },
        )
        .await;
        let request = LaunchEditsRequest {
            conversation: None,
            host: None,
            templates: vec!["builder-shell".to_string()],
            edits: farhelm_proto::launcher::TemplateFields::default(),
            spawn: None,
        };
        let resolve = async || {
            let resolved =
                resolve_agent_create(&h.state, origin_of(&h, local), AgentScope::Fleet, &request)
                    .await
                    .expect("the template's host resolves");
            // This test holds a command launch across a host replacement.
            // Choose its no-trust policy without adding a host observation.
            let launch = try_without_workspace_trust(resolved.resolution.launch)
                .expect("the fixture uses a command launch");
            ResolvedCreate {
                host: resolved.host,
                host_name: resolved.host_name,
                template_identity: resolved.template_identity,
                resolution: crate::agent_launch::Resolution {
                    launch,
                    prompt: resolved.resolution.prompt,
                    cwd: resolved.resolution.cwd,
                    github_repo: resolved.resolution.github_repo,
                    agent_wrapper_supplied: resolved.resolution.agent_wrapper_supplied,
                    title: resolved.resolution.title,
                    title_kind: resolved.resolution.title_kind,
                    template_host: resolved.resolution.template_host,
                },
            }
        };
        let dispatch = || AgentCreateDispatch {
            named_start: None,
            intent_key: None,
            spawned: false,
            request_fingerprint: None,
            expected_incarnation: None,
            agent_wrapper_supplied: false,
            wrapper_approved: false,
        };
        let before = resolve().await;
        let held = resolve().await;
        assert_eq!(held.host, remote);
        assert_eq!(held.template_identity.as_deref(), Some("identity-builder"));

        dispatch_agent_create(&h.state, origin_of(&h, local), "asker", before, dispatch())
            .await
            .expect("sent while the host still reaches the template's install");
        assert_eq!(seen.lock().expect("seen mutex").len(), 1);

        // The machine behind the entry is replaced and the user adopts the
        // new install, all between `held`'s resolution and its dispatch.
        h.fleet.edit(remote, |script| {
            script.identity = Some("identity-replacement".to_string());
        });
        h.fleet.kill_connection(remote);
        h.await_state(remote, |state| state.phase() == "identity-mismatch")
            .await;
        h.manager
            .adopt(remote, "identity-replacement")
            .await
            .expect("adopt the replacement");
        h.await_refreshed_as(remote, "identity-replacement", 0)
            .await;

        let refused =
            dispatch_agent_create(&h.state, origin_of(&h, local), "asker", held, dispatch())
                .await
                .expect_err("a template host now reaching another install is refused");
        let message = format!("{refused:#}");
        assert!(
            message.contains("different Farhelm installation"),
            "{message}"
        );
        assert_eq!(
            seen.lock().expect("seen mutex").len(),
            1,
            "no second create reached the template's install; the refusal above came before any send \
             (the scripted replacement answers only listings, so a sent create would hang, not return)"
        );
    }

    /// Spec: a spawn with launch flags creates on the asking session's own
    /// host; a template that sets a host is refused for a spawn, with
    /// nothing sent.
    ///
    /// Why: R-FJYK7 keeps `farhelm spawn` to its own host whichever way its
    /// launch is described, and the helm is the one creating it here.
    #[farhelm_testtrace::test]
    async fn a_spawn_creates_on_its_own_host() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, _local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let spawn = |templates: Vec<String>| AgentVerb::Create {
            conversation: None,
            host: None,
            templates,
            edits: farhelm_proto::launcher::TemplateFields {
                destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                    "/srv/child".to_string(),
                )),
                ..command_template("sh")
            },
            intent_key: None,
            confirm_yolo: false,
            spawn: Some(farhelm_proto::SpawnPlacement::default()),
        };
        let outcome = handler
            .handle(origin_of(&h, remote), "asker", spawn(Vec::new()))
            .await;
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{outcome:?}"
        );
        put_template(
            &h,
            "elsewhere",
            farhelm_proto::launcher::TemplateFields {
                host: Some("identity-local".to_string()),
                ..Default::default()
            },
        )
        .await;
        let outcome = handler
            .handle(
                origin_of(&h, remote),
                "asker",
                spawn(vec!["elsewhere".to_string()]),
            )
            .await;
        let AgentOutcome::Err { kind, message } = outcome else {
            panic!("a host-setting template is refused for a spawn: {outcome:?}");
        };
        assert_eq!(kind, ErrorKind::InvalidRequest);
        assert!(
            message.contains("farhelm spawn always creates on its own host"),
            "{message}"
        );
        let seen = seen.lock().expect("seen mutex").clone();
        assert_eq!(seen.len(), 1, "only the first spawn was sent: {seen:?}");
        assert_eq!(seen[0].cwd, "/srv/child");
    }

    /// Spec: the templates verb lists every template by name with what it
    /// sets, withholding command and resume-command text, and names the
    /// host a template's install identity currently resolves to.
    ///
    /// Why: this is an agent's only view of templates (R-W5QJT: command
    /// text shows only as set), and the host name is how an agent reads a
    /// template's identity-valued host field.
    #[farhelm_testtrace::test]
    async fn the_templates_listing_withholds_command_text() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let _seen = spawn_create_responder(peer, None);
        let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        put_template(
            &h,
            "builder-shell",
            farhelm_proto::launcher::TemplateFields {
                host: Some("identity-builder".to_string()),
                ..command_template("secret-tool --token x")
            },
        )
        .await;
        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(origin_of(&h, local), "asker", AgentVerb::Templates {})
            .await;
        let AgentOutcome::Ok {
            reply: AgentReply::Templates { templates, .. },
        } = outcome
        else {
            panic!("a templates listing: {outcome:?}");
        };
        assert_eq!(templates.len(), 1);
        assert_eq!(templates[0].name, "builder-shell");
        assert!(templates[0].sets_command);
        assert_eq!(templates[0].host_name.as_deref(), Some("user@builder"));
        assert!(!format!("{templates:?}").contains("secret-tool"));
    }

    /// Spec: `create --host <name>` naming an unregistered host is
    /// `NotFound`, quoting the name and listing what does exist.
    ///
    /// The known-hosts list is part of the contract rather than decoration:
    /// the agent's next move after this refusal is to pick a real host, and
    /// a bare "no such host" would send it back for a second round trip to
    /// `farhelm agent hosts` — which is the listing this refusal is
    /// summarizing.
    #[farhelm_testtrace::test]
    async fn create_on_an_unknown_host_name_is_not_found() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let _seen = spawn_create_responder(peer, None);
        let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                command_create("nowhere", "/srv/work", "sh", None, None),
            )
            .await;

        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::NotFound);
                assert!(
                    message.contains("nowhere"),
                    "the refusal quotes the name that failed: {message}"
                );
                assert!(
                    message.contains("user@builder") && message.contains("this machine"),
                    "the refusal lists the names that would have worked: {message}"
                );
            }
            other => panic!("expected a NotFound refusal, got {other:?}"),
        }
    }

    /// Spec: once a host carries an alias, `create --host <alias>` resolves
    /// it exactly as the raw destination used to — `resolve_host` matches
    /// `view.name`, and the alias IS that name once set
    /// (`aggregate::host_display_name`), so this needs no code path of its
    /// own to prove, only that the wire actually reaches the aliased host.
    #[farhelm_testtrace::test]
    async fn create_resolves_by_alias_once_one_is_set() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .update_alias(remote, Some("builder-alias"))
            .await
            .expect("alias the remote host");
        // A direct store write, unlike the REST route, does not itself
        // reach the manager's live snapshot — `set_alias`'s handler
        // explicitly resyncs afterward (hosts.rs), and `resolve_host` reads
        // `host_views`, which is built from that snapshot rather than the
        // store. Skipping this would leave the alias written but invisible
        // to resolution, silently testing nothing.
        h.manager
            .sync_registry()
            .await
            .expect("resync the manager after aliasing directly through the store");

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                command_create("builder-alias", "/srv/work", "sh", None, None),
            )
            .await;
        match outcome {
            AgentOutcome::Ok {
                reply: AgentReply::Created { session },
            } => {
                // The mutation-reply projection (agent_requests.rs's own
                // `snapshot.display_name()` call) is
                // an INDEPENDENT derivation from the merged-listing one
                // `session_rows_carry_the_alias_in_host_name` (hosts.rs)
                // pins — asserting only `Created { .. }` above would still
                // pass if that line were deleted while alias-based
                // RESOLUTION kept working, since resolution and the
                // reply's own host name are two different pieces of code.
                assert_eq!(
                    session.host.as_deref(),
                    Some("builder-alias"),
                    "the reply must name the host by its alias, not its destination"
                );
            }
            other => panic!(
                "the alias must resolve to the same host the raw destination used to name: {other:?}"
            ),
        }
        assert_eq!(
            seen.lock().expect("seen mutex").len(),
            1,
            "the create must have actually reached the remote host, not merely been accepted"
        );
    }

    /// In a refusal, Farhelm's own words name an aliased host by its alias
    /// (R-SD8RV), and what SSH printed after a sign-in question is left out
    /// (R-9AFPY).
    ///
    /// Why: `sessions::refusal_text` builds the refusal from the same state the
    /// app shows, so a sentence written for the Hosts panel reaches agents too.
    /// Specified, for an action on a session of an aliased host: when the host
    /// runs another Farhelm version, the refusal says so and names the alias;
    /// when sign-in failed after a question, it is the fixed sentence, although
    /// Hosts has SSH's text. The address is in neither.
    #[farhelm_testtrace::test]
    async fn a_refusal_about_an_aliased_host_keeps_its_address_and_sign_in_output_back() {
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".to_string()),
                sessions: vec![session("asker", 1)],
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".to_string()),
                    sessions: vec![session("far", 2)],
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        trust_without_asking(&h).await;
        h.store
            .update_alias(remote, Some("Build box"))
            .await
            .unwrap();
        h.manager.sync_registry().await.unwrap();
        let far = full_id(&h, remote, "far");
        let refusal = async || {
            let outcome = HelmAgentRequests::for_state(&h.state)
                .handle(
                    origin_of(&h, local),
                    "asker",
                    AgentVerb::Rename {
                        session_id: Some(far.clone()),
                        expected_title: Some("far".to_string()),
                        title: "renamed".to_string(),
                    },
                )
                .await;
            match outcome {
                AgentOutcome::Err {
                    kind: ErrorKind::Conflict,
                    message,
                } => message,
                other => panic!("a disconnected host refuses the rename: {other:?}"),
            }
        };

        h.fleet.edit(remote, |script| {
            script.protocol = farhelm_proto::PROTOCOL_VERSION - 1
        });
        h.fleet.kill_connection(remote);
        h.await_state(remote, |state| {
            matches!(state, crate::manager::HostState::VersionSkew { .. })
        })
        .await;
        let skewed = refusal().await;
        assert!(
            skewed.contains("update the farhelm binary on Build box"),
            "{skewed}"
        );
        assert!(!skewed.contains("user@builder"), "{skewed}");

        h.fleet.edit(remote, |script| {
            script.sign_in_failure = Some("private sign-in evidence for user@builder");
        });
        assert!(h.manager.retry_now(remote).await.unwrap());
        h.await_state(remote, |state| {
            matches!(state, crate::manager::HostState::SignInNeeded)
        })
        .await;
        let shown = h
            .manager
            .snapshots()
            .into_iter()
            .find(|row| row.id == remote)
            .and_then(|row| row.connection_failure)
            .expect("premise: Hosts has the failed sign-in");
        assert!(
            shown.detail.contains("private sign-in evidence"),
            "premise: Hosts shows what SSH printed: {}",
            shown.detail
        );
        let unsigned = refusal().await;
        assert!(unsigned.contains("SSH sign-in needed"), "{unsigned}");
        assert!(!unsigned.contains("private"), "{unsigned}");
        assert!(!unsigned.contains("user@builder"), "{unsigned}");
    }

    /// Spec: once a host is aliased, its RAW destination stops resolving —
    /// the alias replaces it as the display name rather than adding a
    /// second name for the same host — and the refusal's known-hosts list
    /// shows the alias, since that is genuinely the only name left that
    /// would have worked. This is host-aliases' one deliberate behavior
    /// change to existing name resolution, so it gets its own test rather
    /// than riding along with the alias-resolves case above.
    #[farhelm_testtrace::test]
    async fn create_on_the_raw_destination_is_refused_once_aliased() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let _seen = spawn_create_responder(peer, None);
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .update_alias(remote, Some("builder-alias"))
            .await
            .expect("alias the remote host");
        // A direct store write, unlike the REST route, does not itself
        // reach the manager's live snapshot — `set_alias`'s handler
        // explicitly resyncs afterward (hosts.rs), and `resolve_host` reads
        // `host_views`, which is built from that snapshot rather than the
        // store. Skipping this would leave the alias written but invisible
        // to resolution, silently testing nothing.
        h.manager
            .sync_registry()
            .await
            .expect("resync the manager after aliasing directly through the store");

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                command_create("user@builder", "/srv/work", "sh", None, None),
            )
            .await;
        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::NotFound);
                assert!(
                    message.contains("user@builder"),
                    "the refusal quotes the name that failed: {message}"
                );
                let known_hosts_part = message
                    .split_once("known hosts: ")
                    .map(|(_, rest)| rest)
                    .expect("the refusal must list known hosts");
                assert!(
                    known_hosts_part.contains("builder-alias"),
                    "the known-hosts list must show the ALIAS: {message}"
                );
                assert!(
                    !known_hosts_part.contains("user@builder"),
                    "the raw destination must no longer appear as a resolvable name: {message}"
                );
            }
            other => panic!("expected a NotFound refusal, got {other:?}"),
        }
    }

    /// A guarded agent launch whose stored prefix came from the source session.
    /// Clone and inheritance cannot tell who chose that prefix originally,
    /// so both must take the agent-supplied approval path even though the
    /// compiled launch itself is safe from the ordinary YOLO refusal.
    fn copied_wrapped_claude_launch() -> farhelm_proto::SessionLaunch {
        let launch = crate::launches::compile(farhelm_proto::LaunchSelection {
            custom_agent: None,
            permission_flags: None,
            harness: farhelm_proto::LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: Some(farhelm_proto::LaunchPermission::Guarded),
            wrapper_prefix: Some(vec!["with-endpoint".to_string(), "--".to_string()]),
            container: None,
            workspace_trust: None,
        })
        .expect("compose a guarded wrapped Claude launch");
        assert_eq!(launch.yolo(), Some(false), "premise: this is not YOLO");
        launch
    }

    /// Spec: `farhelm agent clone` sends the source's stored launch to the
    /// target verbatim, for a command launch and for an agent launch alike.
    ///
    /// Why: the clone must run what the source runs, with the same YOLO
    /// answer, declared agent type and resume command, not something the
    /// helm rebuilds. The agent case is an older no-permission-field launch
    /// with a start command today's catalog would not compose. It must be
    /// refused on a host that asks before YOLO launches, rather than becoming
    /// guarded during admission. A clone that recompiled the selection instead
    /// of copying would fail it. The source deliberately differs from the
    /// caller and the destination is another host, proving neither identity
    /// is inferred. The copied Grok launch uses the current hook setup consent without changing its stored command.
    #[farhelm_testtrace::test]
    async fn clone_sends_the_source_launch_verbatim() {
        let command = farhelm_proto::SessionLaunch::Command(farhelm_proto::CommandLaunch {
            custom_agent: None,
            command: "sh -c 'echo hi' {farhelm_args}".to_string(),
            yolo: false,
            agent: Some(farhelm_proto::LaunchHarness::Claude),
            resume: Some("sh -c 'echo hi' --resume {conversation} {farhelm_args}".to_string()),
        });
        let agent = farhelm_proto::SessionLaunch::Agent {
            custom_reporting: None,
            selection: farhelm_proto::LaunchSelection {
                custom_agent: None,
                permission_flags: None,
                harness: farhelm_proto::LaunchHarness::GrokBuild,
                model: None,
                effort: None,
                permissions: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            },
            start: ["grok", "--from-an-older-catalog", "{farhelm_args}"]
                .map(String::from)
                .to_vec(),
            resume: None,
        };
        for (launch, setup) in [(command, false), (agent, true)] {
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let seen = spawn_create_responder(peer, None);

            let source = SessionInfo {
                cwd: "/srv/project".to_string(),
                canonical_cwd: None,
                invocation: launch.display_command(),
                agent_kind: launch.agent_kind(),
                launch: launch.clone(),
                ..session("source", 1)
            };
            let (h, local, remote) = creating_fleet(client_side, vec![source]).await;
            h.store
                .set_agent_hook_setup(farhelm_proto::AgentKind::Grok, true)
                .await
                .unwrap();

            let handler = HelmAgentRequests::for_state(&h.state);
            // The older no-flag agent must not be recompiled into guarded
            // intent by clone admission. A refusal sends nothing and creates
            // no approval card; allowing the host afterwards preserves its
            // exact stored command in the successful copy below.
            h.store
                .set_yolo_without_asking(remote, false)
                .await
                .unwrap();
            assert!(seen.lock().unwrap().is_empty(), "premise: no creates yet");
            let refused = handler
                .handle(
                    origin_of(&h, local),
                    "asker",
                    AgentVerb::Clone {
                        source_session_id: Some(full_id(&h, local, "source")),
                        host: Some("user@builder".to_string()),
                        cwd: None,
                        title: None,
                        intent_key: None,
                        confirm_yolo: false,
                    },
                )
                .await;
            assert!(
                matches!(
                    refused,
                    AgentOutcome::Err {
                        kind: ErrorKind::Unauthorized,
                        ..
                    }
                ),
                "{refused:?}"
            );
            assert!(seen.lock().unwrap().is_empty());
            assert!(h.state.approvals.list().is_empty());
            h.store.set_yolo_without_asking(remote, true).await.unwrap();
            let outcome = handler
                .handle(
                    origin_of(&h, local),
                    "asker",
                    AgentVerb::Clone {
                        source_session_id: Some(full_id(&h, local, "source")),
                        host: Some("user@builder".to_string()),
                        cwd: None,
                        title: None,
                        intent_key: Some("clone-key".to_string()),
                        confirm_yolo: false,
                    },
                )
                .await;
            assert!(
                matches!(
                    outcome,
                    AgentOutcome::Ok {
                        reply: AgentReply::Created { .. }
                    }
                ),
                "the clone must succeed: {outcome:?}"
            );

            let seen = seen.lock().expect("seen mutex").clone();
            assert_eq!(seen.len(), 1);
            assert_eq!(
                seen[0].launch,
                Some(launch.clone()),
                "the launch reaches the target whole, with nothing added"
            );
            assert_eq!(seen[0].setup_persistent_hooks, setup);
            assert_eq!(
                seen[0].cwd, "/srv/project",
                "the clone copies the source's directory"
            );
            assert_eq!(seen[0].title.as_deref(), Some("source"));
            assert_eq!(
                seen[0].intent_key,
                asker_scoped_intent_key(
                    &h.store.registry_namespace().await.unwrap(),
                    &h.manager.status(local).unwrap().entry_uuid,
                    "asker",
                    Some("clone-key".to_string())
                ),
                "the target stores the key scoped to the registry, asking host and session"
            );
        }
    }

    /// A cloned wrapper is untrusted even when its source is a structured
    /// agent launch and the requesting host may run ordinary commands without
    /// asking. The source may have obtained that prefix from an agent, so the
    /// copy needs a direct Allow on the exact launch shown to the user.
    #[farhelm_testtrace::test]
    async fn a_cloned_wrapper_forces_a_card_before_dispatch() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let launch = copied_wrapped_claude_launch();
        let source = SessionInfo {
            cwd: "/srv/project".to_string(),
            canonical_cwd: None,
            invocation: launch.display_command(),
            launch: launch.clone(),
            ..session("source", 1)
        };
        let (h, local, remote) =
            creating_fleet(client_side, vec![source, session("asker", 1)]).await;
        h.store
            .set_yolo_without_asking(remote, false)
            .await
            .unwrap();
        let asking_host = h
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == local)
            .expect("the requesting host exists");
        assert!(
            asking_host.commands_without_asking,
            "premise: an ordinary card would be skipped"
        );
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let target_id = full_id(&h, local, "source");
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Clone {
                        source_session_id: Some(target_id.clone()),
                        host: Some("user@builder".to_string()),
                        cwd: None,
                        title: None,
                        intent_key: None,
                        confirm_yolo: false,
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        match card.action {
            ApprovalAction::LaunchWithAgentWrapper {
                verb,
                launch: card_launch,
                source,
                ..
            } => {
                assert_eq!(verb, LaunchVerb::Clone);
                assert_eq!(card_launch, launch);
                assert_eq!(
                    source.expect("the clone names its source").id,
                    full_id(&h, local, "source")
                );
            }
            other => panic!("a forced cloned-wrapper card, got {other:?}"),
        }
        assert!(seen.lock().unwrap().is_empty(), "no create before Allow");
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        assert!(
            matches!(
                task.await.unwrap(),
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "the direct Allow must release the clone"
        );
        let created = seen.lock().unwrap();
        assert_eq!(created.len(), 1);
        assert_eq!(created[0].launch.as_ref(), Some(&launch));
    }

    /// Clone composes from the current switch, including a plain directory
    /// and a source with the opposite choice. The destination host pins the
    /// directory shown for a trusted approval.
    #[farhelm_testtrace::test]
    async fn agent_clone_normalizes_trust_for_the_target_before_dispatch() {
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection};
        for (enabled, managed, source_trust) in [
            (false, false, Some(true)),
            (false, true, Some(true)),
            (true, false, Some(true)),
            (true, true, Some(false)),
        ] {
            let selection = LaunchSelection {
                custom_agent: None,
                harness: LaunchHarness::Codex,
                model: None,
                effort: None,
                permissions: Some(LaunchPermission::Guarded),
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: source_trust,
            };
            let source_launch = crate::launches::compile(selection.clone()).unwrap();
            let mut expected_selection = selection;
            expected_selection.workspace_trust = enabled.then_some(true);
            let expected = crate::launches::compile(expected_selection).unwrap();
            let mut source = session("source", 1);
            source.cwd = "/source-checkout".into();
            source.invocation = source_launch.display_command();
            source.launch = source_launch;
            source.agent_kind = farhelm_proto::AgentKind::Codex;
            source.working_copy = Some(farhelm_proto::WorkingCopyInfo {
                id: "source-working-copy".into(),
                repo: farhelm_proto::parse_github_repo("acme/repo").unwrap(),
                canonical_path: source.cwd.clone(),
                origin_session_id: source.id.clone(),
            });
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let (seen, browsed) = spawn_create_responder_with_membership(peer, None, None, managed);
            let (h, local, remote) = creating_fleet(client_side, vec![source]).await;
            h.store
                .set_agent_trust(LaunchHarness::Codex, enabled)
                .await
                .unwrap();
            h.store
                .set_yolo_without_asking(remote, false)
                .await
                .unwrap();
            assert_eq!(
                h.store
                    .resolve_checkout_config(None)
                    .await
                    .unwrap()
                    .codex_trust,
                enabled
            );
            assert!(seen.lock().unwrap().is_empty());
            assert!(browsed.lock().unwrap().is_empty());
            let outcome = HelmAgentRequests::for_state(&h.state)
                .handle(
                    origin_of(&h, local),
                    "asker",
                    AgentVerb::Clone {
                        source_session_id: Some(full_id(&h, local, "source")),
                        host: Some("user@builder".into()),
                        cwd: Some("/target-directory".into()),
                        title: None,
                        intent_key: None,
                        confirm_yolo: false,
                    },
                )
                .await;
            assert!(
                matches!(
                    outcome,
                    AgentOutcome::Ok {
                        reply: AgentReply::Created { .. }
                    }
                ),
                "{outcome:?}"
            );
            let creates = seen.lock().unwrap();
            assert_eq!(creates.len(), 1);
            assert_eq!(creates[0].cwd, "/target-directory");
            assert_eq!(creates[0].launch.as_ref(), Some(&expected));
            assert_eq!(
                *browsed.lock().unwrap(),
                if enabled {
                    vec!["/target-directory".to_string()]
                } else {
                    vec![]
                }
            );
        }
    }

    /// Approval covers the composed launch as shown. A switch flipped while
    /// the card waits applies to the next composition, not this approved
    /// clone; dispatch must not silently re-read and replace the trust choice.
    #[farhelm_testtrace::test]
    async fn agent_clone_keeps_the_trust_choice_shown_before_approval() {
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection};
        let selection = LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Guarded),
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let source_launch = crate::launches::compile(selection.clone()).unwrap();
        let mut expected_selection = selection;
        expected_selection.workspace_trust = Some(true);
        let expected = crate::launches::compile(expected_selection).unwrap();
        let source = SessionInfo {
            invocation: source_launch.display_command(),
            agent_kind: farhelm_proto::AgentKind::Codex,
            launch: source_launch,
            ..session("source", 1)
        };
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let (seen, browsed) = spawn_create_responder_with_membership(peer, None, None, true);
        let (h, local, remote) = creating_fleet(client_side, vec![source]).await;
        h.store
            .set_agent_trust(LaunchHarness::Codex, true)
            .await
            .unwrap();
        h.store
            .set_yolo_without_asking(remote, false)
            .await
            .unwrap();
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let target_id = full_id(&h, local, "source");
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Clone {
                        source_session_id: Some(target_id.clone()),
                        host: Some("user@builder".into()),
                        cwd: Some("/target-directory".into()),
                        title: None,
                        intent_key: None,
                        confirm_yolo: false,
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        let ApprovalAction::Launch { launch, .. } = card.action else {
            panic!("clone approval")
        };
        assert_eq!(
            launch, expected,
            "premise: approval shows the normalized trusted launch"
        );
        assert!(
            seen.lock().unwrap().is_empty(),
            "approval must precede dispatch"
        );
        h.store
            .set_agent_trust(LaunchHarness::Codex, false)
            .await
            .unwrap();
        assert!(
            !h.store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .codex_trust
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
            .await
            .unwrap()
            .unwrap();
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{outcome:?}"
        );
        let creates = seen.lock().unwrap();
        assert_eq!(creates.len(), 1);
        assert_eq!(creates[0].launch.as_ref(), Some(&expected));
        assert_eq!(
            *browsed.lock().unwrap(),
            vec!["/target-directory".to_string()],
            "dispatch must retain the original ownership observation"
        );
    }

    /// Trust normalization must not launder a forged source into a vouched
    /// launch. The original guard refuses before even destination discovery;
    /// otherwise this source would reach the trust-boundary edit and fail as
    /// a different error, or a full recompilation would hide its forged argv.
    #[farhelm_testtrace::test]
    async fn agent_clone_checks_forged_source_before_trust_normalization() {
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection, SessionLaunch};
        let mut launch = crate::launches::compile(LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Guarded),
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: Some(true),
        })
        .unwrap();
        let SessionLaunch::Agent { start, .. } = &mut launch else {
            panic!("agent")
        };
        *start = vec![
            "codex".into(),
            "--dangerously-bypass-approvals-and-sandbox".into(),
            "{farhelm_args}".into(),
        ];
        assert_ne!(
            crate::launches::compile(launch.agent_selection().unwrap().clone()).unwrap(),
            launch,
            "premise: safe-looking selection does not prove the source argv"
        );
        let source = SessionInfo {
            launch,
            ..session("source", 1)
        };
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let (seen, browsed) = spawn_create_responder_with_membership(peer, None, None, false);
        let (h, local, remote) = creating_fleet(client_side, vec![source]).await;
        h.store
            .set_agent_trust(LaunchHarness::Codex, true)
            .await
            .unwrap();
        h.store
            .set_yolo_without_asking(remote, false)
            .await
            .unwrap();
        assert!(
            !h.store
                .list_hosts()
                .await
                .unwrap()
                .into_iter()
                .find(|host| host.id == remote)
                .unwrap()
                .yolo_without_asking
        );
        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Clone {
                    source_session_id: Some(full_id(&h, local, "source")),
                    host: Some("user@builder".into()),
                    cwd: Some("/target-directory".into()),
                    title: None,
                    intent_key: None,
                    confirm_yolo: false,
                },
            )
            .await;
        assert!(
            matches!(
                outcome,
                AgentOutcome::Err {
                    kind: ErrorKind::Unauthorized,
                    ..
                }
            ),
            "original source must fail the host guard: {outcome:?}"
        );
        assert!(
            seen.lock().unwrap().is_empty(),
            "a forged source must not dispatch"
        );
        assert!(
            browsed.lock().unwrap().is_empty(),
            "the guard must precede trust normalization"
        );
        assert!(h.state.approvals.list().is_empty());
    }

    /// Spec: a keyed clone retried with the same source, host and overrides
    /// sends the same request digest and key even after the source's stored
    /// launch and title changed, while copying the source as it is now; an
    /// override that names a value, even the source's own, is another
    /// request and another digest.
    ///
    /// Why: the target replays a keyed clone by that digest (R-9XRNS),
    /// so the retry gets the first copy back rather
    /// than a key-reuse refusal after the source was edited; an override the
    /// agent spelled out differs from one it left to the source.
    #[farhelm_testtrace::test]
    async fn a_keyed_clone_sends_its_request_digest_across_a_source_change() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let source = |command: &str, title: &str| {
            let launch = farhelm_proto::SessionLaunch::plain_command(command);
            SessionInfo {
                cwd: "/srv/project".to_string(),
                canonical_cwd: None,
                invocation: launch.display_command(),
                launch,
                title: title.to_string(),
                ..session("source", 1)
            }
        };
        let (h, local, _remote) = creating_fleet(client_side, vec![source("sh", "before")]).await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let clone = |title: Option<&str>| AgentVerb::Clone {
            source_session_id: Some(full_id(&h, local, "source")),
            host: Some("user@builder".to_string()),
            cwd: None,
            title: title.map(str::to_string),
            intent_key: Some("clone-key".to_string()),
            confirm_yolo: false,
        };
        let created = |outcome: &AgentOutcome| {
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            )
        };
        let first = handler
            .handle(origin_of(&h, local), "asker", clone(None))
            .await;
        assert!(created(&first), "{first:?}");
        h.fleet.edit(local, |script| {
            script.sessions = vec![source("bash", "after")];
        });
        let retry = handler
            .handle(origin_of(&h, local), "asker", clone(None))
            .await;
        assert!(created(&retry), "{retry:?}");
        let spelled = handler
            .handle(origin_of(&h, local), "asker", clone(Some("after")))
            .await;
        assert!(created(&spelled), "{spelled:?}");

        let seen = seen.lock().expect("seen mutex").clone();
        assert_eq!(seen.len(), 3, "{seen:?}");
        assert!(seen[0].request_fingerprint.is_some());
        assert_eq!(seen[0].intent_key, seen[1].intent_key);
        assert_eq!(seen[0].request_fingerprint, seen[1].request_fingerprint);
        assert_eq!(
            (seen[0].title.as_deref(), seen[1].title.as_deref()),
            (Some("before"), Some("after")),
            "each attempt copies the source as it is now"
        );
        assert_ne!(
            seen[2].request_fingerprint, seen[1].request_fingerprint,
            "a title spelled out is another request than one left to the source"
        );
    }

    /// A clone refuses when its selected source pair disappears during the live read.
    ///
    /// The held list reply is a snapshot from the original owner. While it is
    /// in flight, the original entry loses that member and the destination
    /// starts reporting the same bare suffix. The new pair is routable before
    /// the old reply is released. A clone must recheck its original pair and
    /// refuse, rather than treating the other entry's session as the source.
    #[farhelm_testtrace::test]
    async fn clone_refuses_when_the_source_owner_changes_after_its_live_read() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let source = SessionInfo {
            cwd: "/srv/source".to_string(),
            canonical_cwd: None,
            invocation: "agent --source".to_string(),
            ..session("source", 1)
        };
        let (h, local, remote) =
            creating_fleet(client_side, vec![source.clone(), session("asker", 2)]).await;
        let (old_claim, _) =
            crate::sessions::route_session(&h.state, &SessionKey::new(local, "source"))
                .await
                .expect("the source starts on the asking host");
        assert_eq!(old_claim.host, local, "the fixture starts with one owner");
        let (new_claim, _) = crate::sessions::host_client(&h.state, remote)
            .expect("the destination host is connected");

        // The first two list requests are the fleet's initial refreshes.
        // Holding the next one parks clone_for_agent's live source read after
        // the harness has already built its reply from the old owner's row.
        let release_old_read = h.fleet.hold_next_list(local);
        let state = Arc::clone(&h.state);
        let origin = origin_of(&h, local);
        let target_id = full_id(&h, local, "source");
        let clone = tokio::spawn(async move {
            HelmAgentRequests::for_state(&state)
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Clone {
                        source_session_id: Some(target_id.clone()),
                        host: Some("user@builder".to_string()),
                        cwd: None,
                        title: None,
                        intent_key: Some("owner-race".to_string()),
                        confirm_yolo: false,
                    },
                )
                .await
        });
        h.fleet.await_list_requests(3).await;

        h.manager
            .forget_session(&old_claim, "source")
            .await
            .expect("remove the old ownership claim");
        h.manager
            .remember_session(
                &new_claim,
                &crate::store::CachedRow::new(new_claim.host, (source).clone()).unwrap(),
            )
            .await
            .expect("publish the new ownership claim");
        let (moved_claim, _) =
            crate::sessions::route_session(&h.state, &SessionKey::new(remote, "source"))
                .await
                .expect("the moved source is routable");
        assert_eq!(
            moved_claim.host, remote,
            "the owner changes before the stale read completes"
        );
        assert!(
            !h.store
                .has_cached_session(&SessionKey::new(local, "source"))
                .await
                .unwrap(),
            "premise: the original source pair disappeared before its stale read is released"
        );
        assert!(
            seen.lock().expect("seen mutex").is_empty(),
            "premise: no create was dispatched while the source read waited"
        );

        release_old_read
            .send(())
            .expect("the clone still owns the held read");
        let outcome = clone.await.expect("the clone task must not panic");
        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::NotFound);
                assert_eq!(message, "no such session on this host entry");
            }
            other => panic!("an owner-changing clone must be refused, got {other:?}"),
        }
        assert!(
            seen.lock().expect("seen mutex").is_empty(),
            "the destination must not receive a create from a stale source read"
        );
    }

    /// Spec: a create the TARGET supervisor refuses — a directory that does
    /// not exist there is the case this stands for — reaches the agent as
    /// that supervisor's own refusal text, verbatim.
    ///
    /// R-K5YDV requires it in those words ("a directory
    /// that does not exist on the target is that supervisor's own refusal,
    /// reported verbatim rather than paraphrased on the way back"), and it
    /// is worth pinning because this side has every
    /// opportunity to paraphrase: the helm knows the host name, the
    /// directory and the verb, and a friendlier sentence assembled here
    /// would replace the only description of what actually went wrong on a
    /// machine nobody is looking at. A sentinel string is what proves the
    /// exact bytes crossed both hops, the same technique
    /// [`rename_refusal_reaches_the_agent_verbatim`] uses.
    #[farhelm_testtrace::test]
    async fn a_create_refusal_from_the_target_reaches_the_agent_verbatim() {
        const SENTINEL: &str = "SENTINEL-agent-create: no such directory: /srv/absent";

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, Some(SENTINEL.to_string()));
        let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;

        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                command_create("user@builder", "/srv/absent", "claude", None, None),
            )
            .await;

        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::InvalidRequest);
                // The COMPLETE message, not a `contains`: a substring
                // check passes against a helm that wrapped the refusal in
                // a paragraph of its own invention, which is exactly the
                // failure this test exists to catch. The one addition
                // this side is allowed is the host prefix `on_host` adds,
                // because the target's own sentence says "this host" and
                // an agent that named one of several needs to know which.
                assert_eq!(
                    message,
                    format!("on host \"user@builder\": {SENTINEL}"),
                    "the target's own refusal arrives whole, under the host name it came from"
                );
            }
            other => panic!("expected the target's refusal, got {other:?}"),
        }
        assert_eq!(
            seen.lock().expect("seen mutex").len(),
            1,
            "the create really was attempted on the target before it refused"
        );
    }

    /// Answer every `CreateSession` with a `SessionCreated` carrying exactly
    /// `id`, however malformed.
    ///
    /// [`spawn_create_responder`] cannot stand in: it always mints a
    /// well-formed id of its own, and the malformed id IS the fixture here.
    /// Loops rather than answering once so a single responder serves a whole
    /// table of shapes; nothing joins it, exactly as that function documents.
    fn spawn_created_id_responder(peer: tokio::io::DuplexStream, id: String) {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            while let Ok(Some(frame)) = reader.read_frame().await {
                let ControlMsg::CreateSession { req_id, .. } =
                    parse_control(&frame).expect("decode request")
                else {
                    continue;
                };
                let reply = ControlMsg::SessionCreated {
                    req_id,
                    session: SessionInfo {
                        id: id.clone(),
                        ..session("placeholder", 100)
                    },
                };
                if writer.write_control(&reply).await.is_err() {
                    return;
                }
            }
        });
    }

    /// An identityless peer takes the in-memory create path, but its reply
    /// still names only its own entry. Prefix-like suffixes are opaque data.
    #[farhelm_testtrace::test]
    async fn identityless_create_cannot_select_another_entry_with_its_reply_id() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let (suffix_tx, suffix_rx) = tokio::sync::oneshot::channel::<String>();
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::CreateSession { req_id, .. } = request else {
                panic!("{request:?}");
            };
            let suffix = suffix_rx.await.unwrap();
            writer
                .write_control(&ControlMsg::SessionCreated {
                    req_id,
                    session: session(&suffix, 10),
                })
                .await
                .unwrap();
        });
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".into()),
                sessions: vec![session("asker", 1)],
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: None,
                    peer: Some(client_side),
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        trust_without_asking(&h).await;
        let (creating_claim, _) = crate::sessions::host_client(&h.state, remote).unwrap();
        assert!(
            creating_claim.identity.is_none(),
            "premise: no installation identity"
        );
        let suffix = full_id(&h, local, "x");
        suffix_tx.send(suffix.clone()).unwrap();
        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                "asker",
                command_create("user@builder", "/srv/work", "agent", None, None),
            )
            .await;
        join_responder(responder, &outcome).await;
        let AgentOutcome::Ok {
            reply: AgentReply::Created { session: created },
        } = outcome
        else {
            panic!("identityless create must succeed with an entry-bound reply: {outcome:?}");
        };
        let parsed: SessionRef = created.id.parse().unwrap();
        assert_eq!(
            parsed.entry_uuid(),
            h.manager.status(remote).unwrap().entry_uuid
        );
        assert_eq!(parsed.bare_id(), suffix);
        assert_ne!(
            created.id, suffix,
            "the peer cannot return the caller entry's full ID directly"
        );
    }

    /// Removing and recreating a destination while Stop waits cannot redirect
    /// the existing card, even when the replacement advertises the same suffix.
    #[farhelm_testtrace::test]
    async fn a_waiting_stop_never_reaches_a_removed_entries_replacement() {
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".into()),
                sessions: vec![session("asker", 1)],
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-original".into()),
                    sessions: vec![session("target", 2)],
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        let target = full_id(&h, remote, "target");
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let selected = target.clone();
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Stop {
                        session_id: Some(selected),
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert!(
            matches!(card.action, ApprovalAction::Stop { target: ref shown } if shown.id == target)
        );
        h.store.remove_ssh_host(remote).await.unwrap();
        h.manager.sync_registry().await.unwrap();
        let replacement = h
            .store
            .add_ssh_host("user@builder", None, None)
            .await
            .unwrap();
        h.fleet.edit(replacement, |script| {
            script.identity = Some("identity-replacement".into());
            script.sessions = vec![session("target", 3)];
        });
        h.manager.sync_registry().await.unwrap();
        h.await_refreshed(replacement).await;
        assert_ne!(replacement, remote, "premise: a fresh registry entry");
        assert_ne!(
            full_id(&h, replacement, "target"),
            target,
            "premise: the same suffix has a new prefix"
        );
        assert!(
            crate::sessions::route_session(&h.state, &SessionKey::new(replacement, "target"))
                .await
                .is_ok(),
            "premise: the replacement session is routable under its own pair"
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task).await
            .expect("a removed pair must refuse before dispatch; this standalone peer never answers StopSession").unwrap();
        assert!(
            matches!(
                outcome,
                AgentOutcome::Err {
                    kind: ErrorKind::NotFound,
                    ..
                }
            ),
            "{outcome:?}"
        );
        assert!(
            h.manager.status(replacement).unwrap().client.is_some(),
            "premise: replacement remains connected"
        );
    }

    /// Spec: a target that answers a create with a `SessionCreated` whose id
    /// this helm must refuse leaves the agent with `Timeout` and the
    /// check-before-retrying remedy — never a bare `Internal` — for every
    /// shape the ingress rules reject.
    ///
    /// The refusal itself belongs to `client::created_session`; what this
    /// test is about is what the refusal COSTS the caller. The target
    /// accepted the create and almost certainly started the session: it
    /// answered with the very variant that says so. The one thing that could
    /// address that session afterwards is the id the helm just threw away,
    /// so an agent told "internal error" retries an unkeyed create and ends
    /// up with a second real session while the first runs on under an id
    /// nobody will ever be told. The end-to-end `AgentOutcome` is the
    /// assertion (not the helper's error) because the classification travels
    /// through three layers — the typed transport error, `transport_outcome`,
    /// and the verb's own mutating flag — and only the last of them is what
    /// an agent reads.
    #[farhelm_testtrace::test]
    async fn an_unusable_created_session_id_is_outcome_unknown_for_every_shape() {
        let oversized = "x".repeat(crate::session_cache::MAX_SESSION_ID_BYTES + 1);
        for (shape, id) in [
            ("an empty id", String::new()),
            ("an id past the ingress cap", oversized),
            (
                "an id carrying a control character",
                "sess\nforged".to_string(),
            ),
            ("a dot segment", "..".to_string()),
        ] {
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            spawn_created_id_responder(peer, id.clone());
            let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;

            let outcome = HelmAgentRequests::for_state(&h.state)
                .handle(
                    origin_of(&h, local),
                    "asker",
                    command_create("user@builder", "/srv/work", "agent", None, None),
                )
                .await;

            let AgentOutcome::Err { kind, message } = outcome else {
                panic!("{shape} must not be reported as a created session");
            };
            assert_eq!(
                kind,
                ErrorKind::Timeout,
                "{shape}: the create was sent and answered, so its outcome is unknown rather \
                 than an internal fault: {message}"
            );
            assert!(
                message.contains(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY),
                "{shape}: and the agent must be told to look before retrying: {message}"
            );
            // The words for the launcher's user are not the agent's: the
            // remedy already says what to do.
            assert!(
                message.starts_with(
                    "The host \"user@builder\" didn't confirm the launch: the supervisor answered \
                     CreateSession"
                ) && !message.contains("may still start"),
                "{shape}: {message}"
            );
            // The refused id is the peer's own bytes: quoting it would put an
            // unbounded — and, for the control-character shape, terminal-
            // forging — value into the frame the agent prints.
            if !id.is_empty() {
                assert!(
                    !message.contains(&id),
                    "{shape}: the refused id must not be echoed back: {message}"
                );
            }
        }
    }

    /// Spec: the known-host list an unknown-name refusal carries stays
    /// inside its byte budget, caps each name on its own, and says how many
    /// it left out.
    ///
    /// The budget is not cosmetic. This string is built from the WHOLE
    /// registry and ends up inside an `AgentOutcome` that has to fit in one
    /// 8 MiB frame; a reply that does not fit is discarded and reaches the
    /// agent as a generic `Internal`, so an unbounded diagnostic destroys
    /// exactly the refusal it was trying to make useful. The per-name cap is
    /// the second half of the same argument: without it one pathological
    /// name spends the whole allowance and every other host disappears —
    /// which is worse than a truncated list, because the omission would be
    /// invisible. Hence the count.
    #[farhelm_testtrace::test]
    fn the_known_host_list_is_bounded_and_says_what_it_left_out() {
        assert_eq!(known_hosts(&[]), "none");
        assert_eq!(
            known_hosts(&["this machine", "user@builder"]),
            "this machine, user@builder",
            "an ordinary fleet is listed whole"
        );

        let long = "n".repeat(500);
        let capped = known_hosts(&[&long]);
        assert!(
            capped.chars().count() < 200 && capped.ends_with('…'),
            "one enormous name is cut on its own, visibly: {capped:?}"
        );

        // Enough names that the total cannot fit, each individually short.
        let many: Vec<String> = (0..500)
            .map(|n| format!("host-{n:04}-{}", "x".repeat(40)))
            .collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        let listed = known_hosts(&many);
        assert!(
            listed.len() < 8 * 1024,
            "the list stays far inside a frame: {} bytes",
            listed.len()
        );
        assert!(
            listed.contains("more"),
            "a cut list says how many hosts it did not name: {listed}"
        );
    }

    /// Spec: a fleet holding a host whose display name carries a control
    /// character says so in the unknown-name refusal.
    ///
    /// Such a host is visible in the listing (escaped) and permanently
    /// unreachable, because the relay refuses a `--host` value containing a
    /// control character. Without this sentence an agent has no way to tell
    /// "I typed the name wrong" from "that host cannot be named at all",
    /// and the fix — a rename — is not a verb it has.
    #[farhelm_testtrace::test]
    fn the_unknown_host_refusal_names_hosts_that_can_never_be_targeted() {
        assert_eq!(unnameable_hosts(&["this machine", "user@builder"]), None);
        let warned = unnameable_hosts(&["ok", "bad\nname"]).expect("one host is unnameable");
        assert!(
            warned.contains('1') && warned.contains("control characters"),
            "the sentence counts them and says why: {warned}"
        );
    }

    /// Both existing identities are forbidden clone results, while an
    /// unrelated child is accepted.
    ///
    /// Source and caller can live on different hosts and must remain separate
    /// all the way to the replay fence. Testing distinct IDs prevents a check
    /// of only one from accidentally satisfying both cases.
    #[farhelm_testtrace::test]
    fn clone_replay_refuses_both_source_and_caller_ids() {
        for replayed in ["caller", "source"] {
            let row = session(replayed, 1);
            let error = reject_clone_replay(
                &SessionKey::new(1, "caller"),
                &SessionKey::new(1, "source"),
                1,
                &row,
            )
            .expect_err("an existing participant is not a new child");
            assert_eq!(crate::error_kind(&error), ErrorKind::Conflict);
        }
        reject_clone_replay(
            &SessionKey::new(1, "caller"),
            &SessionKey::new(1, "source"),
            1,
            &session("child", 1),
        )
        .expect("an unrelated child is a valid clone result");
        reject_clone_replay(
            &SessionKey::new(1, "caller"),
            &SessionKey::new(1, "source"),
            2,
            &session("caller", 1),
        )
        .expect("the same suffix on another entry is a different session");
    }

    /// Spec: a clone whose target replays the ASKING session — because the
    /// idempotency key was the one that created it — is refused as a
    /// `Conflict`, not reported as a new session.
    ///
    /// Reachable by ordinary means, which is why it is guarded at all. A
    /// same-host clone with no overrides rebuilds precisely the fingerprint
    /// that created the asking session: same directory, same title, same
    /// command. An agent that reuses the key its own create
    /// used therefore triggers a legitimate reservation replay at the
    /// target, which answers with the ORIGINAL session. Reporting that as
    /// `Created` would hand the caller its own id as a new one — with
    /// `current: true`, no less — and the caller's next move is to act on
    /// what it believes is a copy.
    ///
    /// The second half of the test is about WHEN the refusal happens, and it
    /// is the half with durable consequences. Refusing after
    /// `do_create_session`'s bookkeeping still refuses, but by then the
    /// replayed row has been seeded into the cache and its revision published
    /// — effects of a create the agent is simultaneously being told did not
    /// occur. The replayed payload carries a title the cache has never seen,
    /// which is what makes "the row was not seeded" observable at all.
    #[farhelm_testtrace::test]
    async fn a_clone_that_replays_the_asking_session_is_refused() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let source = SessionInfo {
            cwd: "/srv/project".to_string(),
            canonical_cwd: None,
            title: "the original".to_string(),
            ..session("asker", 1)
        };
        // A target that REPLAYS: it answers the create with the very
        // session the clone was made from, exactly as a reservation lookup
        // under an already-spent key would. Written inline rather than
        // through `spawn_create_responder` because the replayed id is the
        // whole fixture, and that responder always mints a fresh one.
        //
        // The title differs from the cached row's on purpose — a replay
        // reports the session as the TARGET knows it now, which need not
        // match the last snapshot this helm drained. It is the tell for
        // whether the row was seeded.
        let replayed = SessionInfo {
            title: "renamed since the helm last looked".to_string(),
            ..source.clone()
        };
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            while let Ok(Some(frame)) = reader.read_frame().await {
                if let ControlMsg::CreateSession { req_id, .. } =
                    parse_control(&frame).expect("decode request")
                {
                    writer
                        .write_control(&ControlMsg::SessionCreated {
                            req_id,
                            session: replayed.clone(),
                        })
                        .await
                        .expect("write reply");
                    return;
                }
            }
        });
        let h = crate::rest_harness::spliced_helm_listing(client_side, vec![source]).await;
        let local = local_id(&h.store).await;
        trust_without_asking(&h).await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let listing_before = agent_sessions(&handler, origin_of(&h, local), "asker").await;
        let revision_before = h.manager.events().revision();

        let outcome = handler
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Clone {
                    source_session_id: Some("asker".to_string()),
                    host: Some("this machine".to_string()),
                    cwd: None,
                    title: None,
                    intent_key: Some("the-key-that-made-me".to_string()),
                    confirm_yolo: false,
                },
            )
            .await;
        responder.abort();

        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::Conflict);
                assert!(
                    message.contains("no copy was made"),
                    "the refusal must say plainly that nothing new exists: {message}"
                );
            }
            other => panic!("a replayed self must not be reported as a clone, got {other:?}"),
        }

        assert_eq!(
            h.manager.events().revision(),
            revision_before,
            "a clone that made nothing must not wake every client with a fleet revision for it"
        );
        assert_eq!(
            agent_sessions(&handler, origin_of(&h, local), "asker").await,
            listing_before,
            "nor seed the replayed row into the cache — the title it carried must not appear"
        );
    }

    /// The fleet listing as the agent surface itself reports it — the
    /// cache's contents, read the way a test can compare two moments of it.
    async fn agent_sessions(
        handler: &std::sync::Arc<dyn AgentRequestHandler>,
        origin: AgentOrigin,
        asking: &str,
    ) -> Vec<AgentSession> {
        match handler.handle(origin, asking, AgentVerb::Sessions {}).await {
            AgentOutcome::Ok {
                reply: AgentReply::Sessions { sessions, .. },
            } => sessions,
            other => panic!("the listing verb must answer with a listing, got {other:?}"),
        }
    }

    /// Discovery must retain both cached entries reporting the same suffix,
    /// while marking only the asking entry's row as current. Otherwise an agent
    /// could mistake the other entry for itself despite having distinct full IDs.
    #[farhelm_testtrace::test]
    async fn same_suffix_cached_entries_have_distinct_ids_and_one_current_row() {
        use crate::rest_harness;

        let (builder, remote) = rest_harness::FleetBuilder::new()
            .await
            .local(rest_harness::HostScript {
                identity: Some("local-install".into()),
                sessions: vec![session("shared", 100)],
                ..Default::default()
            })
            .await
            .ssh(
                "remote.example",
                rest_harness::HostScript {
                    identity: Some("remote-install".into()),
                    sessions: vec![session("shared", 100)],
                    ..Default::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        for host in [local, remote] {
            assert!(
                h.store
                    .has_cached_session(&SessionKey::new(host, "shared"))
                    .await
                    .unwrap(),
                "premise: both entries have durable membership"
            );
        }
        let handler = HelmAgentRequests::for_state(&h.state);
        let sessions = agent_sessions(&handler, origin_of(&h, local), "shared").await;
        assert_eq!(sessions.len(), 2);
        let own = sessions
            .iter()
            .find(|row| row.id == h.session_ref(local, "shared"))
            .unwrap();
        let other = sessions
            .iter()
            .find(|row| row.id == h.session_ref(remote, "shared"))
            .unwrap();
        assert!(own.current);
        assert!(!other.current);
        assert_ne!(own.id, other.id);
    }

    /// Spec: `create --command` succeeds through the shared agent path,
    /// sending the command launch exactly as the agent wrote it.
    ///
    /// The other create tests here reach the target only in refusal or
    /// host-resolution cases. A regression that dropped raw routing — or
    /// seeded the cache wrongly for it, or projected the reply from the
    /// wrong side — would leave all of them green.
    #[farhelm_testtrace::test]
    async fn create_from_a_raw_invocation_reaches_the_target_whole() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;

        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                "asker",
                command_create(
                    "user@builder",
                    "/srv/raw",
                    "sh -c 'sleep 1'",
                    Some("raw one"),
                    Some("raw-key"),
                ),
            )
            .await;

        match outcome {
            AgentOutcome::Ok {
                reply: AgentReply::Created { session },
            } => {
                assert_eq!(session.host.as_deref(), Some("user@builder"));
                assert_eq!(session.cwd, "/srv/raw");
                assert_eq!(session.title, "raw one");
                assert!(!session.current);
            }
            other => panic!("expected a Created reply, got {other:?}"),
        }

        let seen = seen.lock().expect("seen mutex").clone();
        assert_eq!(seen.len(), 1);
        assert_eq!(
            seen[0].launch,
            Some(farhelm_proto::SessionLaunch::plain_command(
                "sh -c 'sleep 1'"
            )),
            "the command launch reaches the target whole, with nothing added"
        );
        assert_eq!(
            seen[0].intent_key,
            asker_scoped_intent_key(
                &h.store.registry_namespace().await.unwrap(),
                &h.manager.status(local).unwrap().entry_uuid,
                "asker",
                Some("raw-key".to_string())
            ),
            "the target stores the key scoped to the registry, asking host and session"
        );
    }

    /// Spec: `farhelm agent clone` of a legacy source (created before
    /// launch kinds) is refused with a remedy and dispatches nothing. The
    /// remedy names Clone and never Replace with.
    ///
    /// Why: a legacy launch has no YOLO answer and was never classified, so
    /// an agent copying it would start an unclassified launch on its own
    /// authority; the remedy names what a person can do instead. Replace with
    /// deletes the original session, so advice to use it would steer the user
    /// from a copy toward a destructive action (R-EY4Z6).
    #[farhelm_testtrace::test]
    async fn clone_of_a_legacy_source_is_refused_with_a_remedy() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let source = SessionInfo {
            invocation: "claude --model opus".to_string(),
            launch: farhelm_proto::SessionLaunch::Legacy {
                invocation: "claude --model opus".to_string(),
                agent_kind: farhelm_proto::AgentKind::Claude,
                resume_template: None,
            },
            ..session("source", 1)
        };
        let (h, local, _remote) = creating_fleet(client_side, vec![source]).await;
        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Clone {
                    source_session_id: Some(full_id(&h, local, "source")),
                    host: Some("user@builder".to_string()),
                    cwd: None,
                    title: None,
                    intent_key: Some("clone-key".to_string()),
                    confirm_yolo: false,
                },
            )
            .await;
        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::InvalidRequest);
                assert!(message.contains("before launch kinds"), "{message}");
                assert!(message.contains("with Clone"), "{message}");
                assert!(!message.contains("Replace with"), "{message}");
            }
            other => panic!("expected a refusal, got {other:?}"),
        }
        assert!(
            seen.lock().expect("seen mutex").is_empty(),
            "nothing may be dispatched for a refused clone"
        );
    }

    /// A saved command with no hint of the agent in its text. Copy eligibility
    /// has to come from the declaration, even on an environment host.
    fn retired_source(id: &str, harness: farhelm_proto::LaunchHarness) -> SessionInfo {
        let launch = farhelm_proto::SessionLaunch::Command(farhelm_proto::CommandLaunch {
            command: "wrapper {farhelm_args}".into(),
            agent: Some(harness),
            custom_agent: None,
            resume: None,
            yolo: false,
        });
        launch
            .validate_new()
            .expect("valid pre-upgrade declaration");
        SessionInfo {
            invocation: launch.display_command(),
            agent_kind: launch.agent_kind(),
            restart_offer: if harness.is_old_grok() {
                RestartOffer::NoResumeCommand
            } else {
                RestartOffer::NoConversationReporting
            },
            launch,
            ..session(id, 2)
        }
    }

    /// Old agents may still use the flag, copy a command declaration
    /// without a flag, or name a template that predates retirement. None
    /// of those requests can be approved. Show the remedy before a card
    /// and keep the old template intact, even on a shortcut-only edit.
    #[farhelm_testtrace::test]
    async fn cursor_requests_are_refused_before_agent_approval() {
        check_retired_requests(farhelm_proto::LaunchHarness::Cursor, "new session").await;
    }

    /// An explicit old Grok choice and an inherited declaration both have
    /// to fail before approval. A command that never opted into Resume
    /// must get that reason even though its agent is also retired.
    #[farhelm_testtrace::test]
    async fn grok_requests_are_refused_before_agent_approval() {
        check_retired_requests(
            farhelm_proto::LaunchHarness::Grok,
            "no stored resume command",
        )
        .await;
    }

    /// Leave the UI seat occupied but never answer any card. A request
    /// that reaches approval would otherwise look like an ordinary refusal
    /// because there is no window.
    async fn check_retired_requests(harness: farhelm_proto::LaunchHarness, restart_reason: &str) {
        use farhelm_proto::SpawnPlacement;
        use farhelm_proto::launcher::{TemplateDestination, TemplateFields};

        let source = retired_source("source", harness);
        let launch = source.launch.clone();
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let (observe, peer) = crate::rest_harness::silent_supervisor(peer);
        let (h, local) = spliced_local_fleet(client, vec![source, session("asker", 1)]).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let folder = TemplateFields {
            destination: Some(TemplateDestination::Folder("/work".into())),
            ..Default::default()
        };
        let flags = TemplateFields {
            agent: Some(harness),
            ..folder.clone()
        };
        put_template(&h, "old", flags.clone()).await;
        let before = h.store.launch_templates().await.unwrap();
        assert_eq!(before[0].fields, flags);
        let preferences = h.store.preferences().await.unwrap();
        let create = |edits, spawn: Option<SpawnPlacement>| AgentVerb::Create {
            conversation: None,
            host: spawn.is_none().then(|| "this machine".into()),
            templates: Vec::new(),
            edits,
            intent_key: None,
            confirm_yolo: false,
            spawn,
        };
        for (asker, verb, remedy) in [
            ("asker", create(flags.clone(), None), "--agent"),
            (
                "asker",
                create(flags.clone(), Some(SpawnPlacement::default())),
                "--agent",
            ),
            (
                "source",
                create(
                    folder,
                    Some(SpawnPlacement {
                        inherit_agent: true,
                        inherited_launch: Some(Box::new(launch)),
                    }),
                ),
                "--inherit-agent",
            ),
            (
                "asker",
                AgentVerb::Clone {
                    source_session_id: Some(full_id(&h, local, "source")),
                    host: Some("this machine".into()),
                    cwd: None,
                    title: None,
                    intent_key: None,
                    confirm_yolo: false,
                },
                // Literal rather than CLONE_REMEDY, so a change to the
                // shared remedy's wording cannot pass unnoticed here.
                "start a copy with Clone, which chooses a launch",
            ),
            (
                "asker",
                AgentVerb::Restart {
                    session_id: Some(full_id(&h, local, "source")),
                    stop_if_running: true,
                },
                restart_reason,
            ),
            ("asker", template_create(&["old"], None), "Change or remove"),
            (
                "asker",
                AgentVerb::TemplateCreate {
                    name: "new".into(),
                    fields: flags,
                    shortcuts: Default::default(),
                    host: None,
                },
                "Choose another --agent for an Agent template",
            ),
            (
                "asker",
                AgentVerb::TemplateCreate {
                    name: "command".into(),
                    fields: TemplateFields {
                        agent: Some(harness),
                        ..command_template("wrapper {farhelm_args}")
                    },
                    shortcuts: Default::default(),
                    host: None,
                },
                "omit --agent on create",
            ),
            (
                "asker",
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    name: "old".into(),
                    fields: Default::default(),
                    shortcuts: TemplateShortcutEdit {
                        quick_launch: Some(true),
                        ..Default::default()
                    },
                    host: None,
                },
                "Choose another --agent for an Agent template",
            ),
        ] {
            let request = format!("{verb:?}");
            let old_grok_restart =
                harness.is_old_grok() && matches!(&verb, AgentVerb::Restart { .. });
            // A clone was asked for a copy, so its remedy must not point at
            // Replace with, which deletes the source (R-33S1Z, R-FZD2N).
            let clone = matches!(&verb, AgentVerb::Clone { .. });
            let outcome =
                tokio::time::timeout(RESPONDER_JOIN_BUDGET, handler.handle(origin, asker, verb))
                    .await
                    .unwrap_or_else(|_| {
                        panic!("expected a refusal without approval for {request}")
                    });
            let (kind, message) = refused(outcome);
            if old_grok_restart {
                assert_eq!(kind, ErrorKind::Conflict, "{request}: {message}");
                assert!(
                    !message.contains("saved command and permissions"),
                    "{message}"
                );
            } else {
                assert_eq!(kind, ErrorKind::InvalidRequest, "{request}: {message}");
                assert!(
                    message.contains(harness.display_name()),
                    "{request}: {message}"
                );
            }
            assert!(message.contains(remedy), "{request}: {message}");
            assert!(
                !clone || !message.contains("Replace with"),
                "{request}: {message}"
            );
            assert!(h.state.approvals.list().is_empty(), "{request}");
        }
        assert_eq!(h.store.launch_templates().await.unwrap(), before);
        assert_eq!(h.store.preferences().await.unwrap(), preferences);
        observe.send(()).expect("start post-request observation");
        peer.await.unwrap();
    }

    /// Clearing a pre-upgrade mark through the CLI still saves the template.
    /// Refuse before approval and keep both the mark and the saved choice.
    /// A saved command needs the Templates dialog to remove its declaration.
    /// Omitting --agent on edit would leave that declaration in place. The
    /// refusal also says that a command left to run on its own must drop
    /// `{farhelm_args}` and its resume command, which the save would accept
    /// but launch would refuse, so the user is not sent round a second time.
    #[farhelm_testtrace::test]
    async fn clearing_a_cursor_templates_quick_launch_mark_requires_a_valid_agent_edit() {
        check_shortcut_only_edit(farhelm_proto::LaunchHarness::Cursor).await;
    }

    /// A shortcut-only edit writes the whole template. It cannot silently
    /// remove or upgrade an old Grok declaration.
    #[farhelm_testtrace::test]
    async fn clearing_an_old_grok_templates_quick_launch_mark_requires_a_valid_agent_edit() {
        check_shortcut_only_edit(farhelm_proto::LaunchHarness::Grok).await;
    }

    /// Store an incompatible template and its binding below the save checks
    /// so the test can distinguish a refused edit from a partial unbind.
    async fn check_shortcut_only_edit(harness: farhelm_proto::LaunchHarness) {
        let (h, local, _) = two_host_fleet().await;
        let fields = farhelm_proto::launcher::TemplateFields {
            agent: Some(harness),
            ..command_template("wrapper {farhelm_args}")
        };
        put_template(&h, "old", fields.clone()).await;
        h.store
            .update_preferences(crate::store::PreferencePatch {
                quick_launch_template: Some(Some("old".into())),
                ..Default::default()
            })
            .await
            .unwrap();
        let before = h.store.preferences().await.unwrap();
        assert_eq!(before.quick_launch_template.as_deref(), Some("old"));
        assert_eq!(h.store.launch_templates().await.unwrap()[0].fields, fields);
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let verb = AgentVerb::TemplateEdit {
            clear: Default::default(),
            name: "old".into(),
            fields: Default::default(),
            host: None,
            shortcuts: TemplateShortcutEdit {
                quick_launch: Some(false),
                ..Default::default()
            },
        };
        let outcome = tokio::time::timeout(
            RESPONDER_JOIN_BUDGET,
            handler.handle(origin_of(&h, local), "local-live", verb),
        )
        .await
        .expect("refusal before approval");
        let (kind, message) = refused(outcome);
        assert_eq!(kind, ErrorKind::InvalidRequest);
        assert!(
            message.contains(harness.display_name())
                && message.contains("remove the saved agent type in the Templates dialog")
                && message.contains("also remove {farhelm_args} and any resume command"),
            "{message}"
        );
        assert!(h.state.approvals.list().is_empty());
        assert_eq!(h.store.preferences().await.unwrap(), before);
        assert_eq!(h.store.launch_templates().await.unwrap()[0].fields, fields);
    }

    /// Spec: a create that names neither an agent type nor a command, and
    /// applies no template that does, is refused naming `--agent` before
    /// any target is contacted.
    ///
    /// Why: this pins the authoritative helm boundary independently of
    /// clap. An agent's create never borrows the GUI's remembered agent
    /// type (R-64YSH), so the helm must not choose an agent on its behalf.
    #[farhelm_testtrace::test]
    async fn create_with_no_launch_is_refused() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;

        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Create {
                    conversation: None,
                    host: Some("user@builder".to_string()),
                    templates: Vec::new(),
                    edits: farhelm_proto::launcher::TemplateFields {
                        destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                            "/srv/work".to_string(),
                        )),
                        ..Default::default()
                    },
                    intent_key: None,
                    confirm_yolo: false,
                    spawn: None,
                },
            )
            .await;

        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::InvalidRequest);
                assert!(
                    message.contains("--agent is required"),
                    "the refusal must name what is missing: {message}"
                );
            }
            other => panic!("expected a refusal, got {other:?}"),
        }
        assert!(
            seen.lock().expect("seen mutex").is_empty(),
            "an omitted-command request is refused before anything is sent to the host"
        );
    }

    // -----------------------------------------------------------------
    // The approval gate (R-RS4TZ)
    // -----------------------------------------------------------------

    /// Answer the one waiting card over the real REST route.
    async fn answer_card(h: &Harness, answer: &str) -> axum::http::StatusCode {
        use tower::ServiceExt;
        let id = h
            .state
            .approvals
            .list()
            .into_iter()
            .next()
            .expect("premise: a card is waiting")
            .id;
        h.router()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri(format!("/api/approvals/{id}"))
                    .header("host", "127.0.0.1:7433")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({ "answer": answer }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap()
            .status()
    }

    /// Wait (bounded) for a card to be listed while `task` is still waiting,
    /// failing with the task's outcome if it ended without one.
    async fn await_card(
        h: &Harness,
        task: &tokio::task::JoinHandle<AgentOutcome>,
    ) -> farhelm_proto::approvals::PendingApproval {
        let mut changes = h.state.manager.events().subscribe();
        let card = tokio::time::timeout(std::time::Duration::from_secs(20), async {
            loop {
                if let Some(card) = h.state.approvals.list().into_iter().next() {
                    return Some(card);
                }
                if task.is_finished() {
                    return None;
                }
                // The feed wakes this when a card appears; the tick only notices
                // a request that ended without one, which bumps nothing.
                tokio::select! {
                    _ = changes.changed() => {}
                    // sleep-ok: polling interval for the task's own ending, beside the feed wake-up.
                    () = tokio::time::sleep(std::time::Duration::from_millis(50)) => {}
                }
            }
        })
        .await
        .expect("a card or an ending within the bound");
        card.unwrap_or_else(|| panic!("the request ended without a card"))
    }

    /// [`await_card`], but a request that ends without a card fails the test
    /// with its own outcome, which is the diagnosis the bare panic lacks.
    async fn await_card_or_outcome(
        h: &Harness,
        task: &mut tokio::task::JoinHandle<AgentOutcome>,
    ) -> farhelm_proto::approvals::PendingApproval {
        let mut changes = h.state.manager.events().subscribe();
        let card = tokio::time::timeout(std::time::Duration::from_secs(20), async {
            loop {
                if let Some(card) = h.state.approvals.list().into_iter().next() {
                    return Some(card);
                }
                if task.is_finished() {
                    return None;
                }
                tokio::select! {
                    _ = changes.changed() => {}
                    // sleep-ok: polling interval for the task's own ending, beside the feed wake-up.
                    () = tokio::time::sleep(std::time::Duration::from_millis(50)) => {}
                }
            }
        })
        .await
        .expect("a card or an ending within the bound");
        match card {
            Some(card) => card,
            None => panic!("the request ended without a card: {:?}", task.await),
        }
    }

    /// Poll `check` every 20 ms until it yields a value, failing after 20
    /// seconds with what `failure` says then. For facts that have no change
    /// signal of their own to wait on (see each caller).
    async fn poll_until<T, Fut>(
        mut check: impl FnMut() -> Fut,
        failure: impl FnOnce() -> String,
    ) -> T
    where
        Fut: std::future::Future<Output = Option<T>>,
    {
        let polled = tokio::time::timeout(std::time::Duration::from_secs(20), async {
            loop {
                if let Some(value) = check().await {
                    return value;
                }
                // sleep-ok: polling interval, bounded by the timeout above.
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        })
        .await;
        polled.unwrap_or_else(|_| panic!("{}", failure()))
    }

    /// Ordinary agent create and spawn both compose choices rather than
    /// inheriting a stored launch. Approval and dispatch must receive the
    /// same destination-normalized trust, including when an old client's
    /// trust bit disagrees with the setting or the target is unmanaged.
    /// A switch flip while that card waits must not change its dispatch. An Antigravity opt-in also requires the
    /// target's directory lookup before the card, just as Codex does.
    #[farhelm_testtrace::test]
    async fn ordinary_agent_create_and_spawn_normalize_trust_before_approval_and_dispatch() {
        use farhelm_proto::launcher::{LauncherKind, TemplateDestination, TemplateFields};
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection, SpawnPlacement};

        for spawned in [false, true] {
            for (harness, enabled, managed, incoming_trust) in [
                (LaunchHarness::Codex, true, true, false),
                (LaunchHarness::Codex, true, false, true),
                (LaunchHarness::Codex, false, true, true),
                (LaunchHarness::Antigravity, true, false, false),
                (LaunchHarness::Antigravity, false, false, true),
            ] {
                let (client_side, peer) = tokio::io::duplex(64 * 1024);
                let (seen, browsed) =
                    spawn_create_responder_with_membership(peer, None, None, managed);
                let (h, local, remote) =
                    creating_fleet(client_side, vec![session("asker", 1)]).await;
                let origin_host = if spawned { remote } else { local };
                h.store.set_agent_trust(harness, enabled).await.unwrap();
                h.store
                    .set_yolo_without_asking(remote, false)
                    .await
                    .unwrap();
                h.store
                    .set_commands_without_asking(origin_host, false)
                    .await
                    .unwrap();
                let config = h.store.resolve_checkout_config(None).await.unwrap();
                assert_eq!(
                    crate::launches::workspace_trust_enabled(harness, &config),
                    enabled
                );
                let target_before = h.manager.status(remote).unwrap();
                let target_connection = target_before.client.as_ref().unwrap().connection_id();
                assert!(seen.lock().unwrap().is_empty());
                assert!(browsed.lock().unwrap().is_empty());
                let expected = crate::launches::compile(LaunchSelection {
                    custom_agent: None,
                    harness,
                    model: None,
                    effort: None,
                    permissions: Some(LaunchPermission::Guarded),
                    permission_flags: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: enabled.then_some(true),
                })
                .unwrap();
                let request = AgentVerb::Create {
                    conversation: None,
                    host: (!spawned).then(|| "user@builder".to_string()),
                    templates: vec![],
                    edits: TemplateFields {
                        kind: Some(LauncherKind::Agent),
                        agent: Some(harness),
                        permissions: Some(Some(LaunchPermission::Guarded)),
                        workspace_trust: Some(Some(incoming_trust)),
                        destination: Some(TemplateDestination::Folder("/target-directory".into())),
                        ..Default::default()
                    },
                    intent_key: None,
                    confirm_yolo: false,
                    spawn: spawned.then(SpawnPlacement::default),
                };
                let _gui = h.manager.ui_seat().hold();
                let handler = HelmAgentRequests::for_state(&h.state);
                let origin = origin_of(&h, origin_host);
                let task =
                    tokio::spawn(async move { handler.handle(origin, "asker", request).await });
                let card = await_card(&h, &task).await;
                let ApprovalAction::Launch {
                    verb,
                    host_name,
                    cwd,
                    launch,
                    ..
                } = card.action
                else {
                    panic!("ordinary composition must show its launch card");
                };
                assert_eq!(
                    verb,
                    if spawned {
                        LaunchVerb::Spawn
                    } else {
                        LaunchVerb::Create
                    }
                );
                assert_eq!(host_name, "user@builder");
                assert_eq!(cwd, "/target-directory");
                assert_eq!(
                    launch, expected,
                    "{harness:?}, spawned {spawned}, setting {enabled}, managed {managed}"
                );
                let expected_browses: &[_] = if enabled { &["/target-directory"] } else { &[] };
                assert_eq!(browsed.lock().unwrap().as_slice(), expected_browses);
                assert!(
                    seen.lock().unwrap().is_empty(),
                    "approval must precede target dispatch"
                );
                h.store.set_agent_trust(harness, !enabled).await.unwrap();
                let config = h.store.resolve_checkout_config(None).await.unwrap();
                assert_eq!(
                    crate::launches::workspace_trust_enabled(harness, &config),
                    !enabled,
                    "premise: the setting changed while the normalized card waited",
                );
                assert_eq!(
                    answer_card(&h, "allow").await,
                    axum::http::StatusCode::NO_CONTENT
                );
                let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
                    .await
                    .expect("ordinary approved composition must settle")
                    .unwrap();
                assert!(
                    matches!(
                        outcome,
                        AgentOutcome::Ok {
                            reply: AgentReply::Created { .. }
                        }
                    ),
                    "{outcome:?}"
                );
                let target_after = h.manager.status(remote).unwrap();
                assert_eq!(target_after.incarnation, target_before.incarnation);
                assert_eq!(
                    target_after.client.as_ref().unwrap().connection_id(),
                    target_connection
                );
                let creates = seen.lock().unwrap();
                assert_eq!(creates.len(), 1);
                assert_eq!(creates[0].launch.as_ref(), Some(&expected));
                assert_eq!(creates[0].cwd, "/target-directory");
                assert_eq!(browsed.lock().unwrap().as_slice(), expected_browses);
            }
        }
    }

    /// A trusted directory answer belongs to the connection that checked it.
    /// Even after approval, dispatch refuses a successor connection that
    /// could have a different directory at that path.
    #[farhelm_testtrace::test]
    async fn ordinary_agent_create_dispatch_rechecks_the_composition_incarnation() {
        use farhelm_proto::launcher::{LauncherKind, TemplateDestination, TemplateFields};
        use farhelm_proto::{LaunchHarness, LaunchPermission};

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let (seen, browsed) = spawn_create_responder_with_membership(peer, None, None, true);
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .set_agent_trust(LaunchHarness::Codex, true)
            .await
            .unwrap();
        let origin = origin_of(&h, local);
        let request = LaunchEditsRequest {
            conversation: None,
            host: Some("user@builder".into()),
            templates: vec![],
            edits: TemplateFields {
                kind: Some(LauncherKind::Agent),
                agent: Some(LaunchHarness::Codex),
                permissions: Some(Some(LaunchPermission::Guarded)),
                destination: Some(TemplateDestination::Folder("/target-directory".into())),
                ..Default::default()
            },
            spawn: None,
        };
        let mut resolved = resolve_agent_create(&h.state, origin, AgentScope::Fleet, &request)
            .await
            .unwrap();
        let (claim, client) = crate::sessions::host_client(&h.state, resolved.host).unwrap();
        let launch = normalize_launch_workspace_trust(
            &h.state,
            resolved.resolution.launch,
            TrustDestination::HostSettings,
        )
        .await
        .unwrap();
        launch
            .pin_trusted_approval_cwd(&client, &mut resolved.resolution.cwd)
            .await
            .unwrap();
        let resolved = ResolvedCreate {
            host: resolved.host,
            host_name: resolved.host_name,
            template_identity: resolved.template_identity,
            resolution: crate::agent_launch::Resolution {
                launch,
                prompt: resolved.resolution.prompt,
                cwd: resolved.resolution.cwd,
                github_repo: resolved.resolution.github_repo,
                agent_wrapper_supplied: resolved.resolution.agent_wrapper_supplied,
                title: resolved.resolution.title,
                title_kind: resolved.resolution.title_kind,
                template_host: resolved.resolution.template_host,
            },
        };
        assert_eq!(
            resolved
                .resolution
                .launch
                .as_launch()
                .agent_selection()
                .unwrap()
                .workspace_trust,
            Some(true)
        );
        assert_eq!(
            *browsed.lock().unwrap(),
            vec!["/target-directory".to_string()]
        );
        assert!(
            seen.lock().unwrap().is_empty(),
            "premise: composition did not dispatch"
        );
        h.fleet.kill_connection(remote);
        h.await_refreshed_after(remote, claim.incarnation).await;
        let current = h.manager.status(remote).unwrap();
        assert_ne!(
            current.incarnation, claim.incarnation,
            "premise: destination reconnected"
        );
        assert_ne!(
            current.client.as_ref().unwrap().connection_id(),
            client.connection_id()
        );
        let refused = dispatch_agent_create(
            &h.state,
            origin,
            "asker",
            resolved,
            AgentCreateDispatch {
                named_start: None,
                intent_key: None,
                spawned: false,
                request_fingerprint: None,
                expected_incarnation: Some(claim.incarnation),
                agent_wrapper_supplied: false,
                wrapper_approved: false,
            },
        )
        .await
        .expect_err("a composed launch must not reach a successor destination connection");
        assert!(
            crate::precondition::is_stale(&refused),
            "the final incarnation check must cause the refusal: {refused:#}"
        );
        assert!(
            seen.lock().unwrap().is_empty(),
            "neither destination may receive a create"
        );
    }

    /// A plain command launch has no earlier folder pin. Its final dispatch
    /// must carry the connection from approval until it has a routing claim.
    #[farhelm_testtrace::test]
    async fn agent_create_keeps_the_approved_connection_through_dispatch() {
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, target) = creating_fleet(client, vec![session("asker", 1)]).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.manager.ui_seat().hold();
        let origin = origin_of(&h, local);
        let incarnation = h.manager.status(target).unwrap().incarnation;
        let handler = HelmAgentRequests::for_state(&h.state);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    command_create("user@builder", "~", "true", None, None),
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert!(matches!(card.action, ApprovalAction::Launch { .. }));
        let gate = h.state.approvals.install_host_write_gate(target);
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let reached = tokio::time::timeout(RESPONDER_JOIN_BUDGET, gate.reached.notified()).await;
        assert!(
            reached.is_ok(),
            "the approved create missed its dispatch boundary (request finished: {})",
            task.is_finished()
        );
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let replacement = spawn_create_responder(peer, None);
        h.fleet.edit(target, |script| script.peer = Some(client));
        h.fleet.kill_connection(target);
        h.await_refreshed_after(target, incarnation).await;
        assert_ne!(h.manager.status(target).unwrap().incarnation, incarnation);
        assert_eq!(origin_of(&h, local).connection, origin.connection);
        gate.release.notify_one();
        let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
            .await
            .unwrap()
            .unwrap();
        let (_, message) = refused(outcome);
        assert!(
            message.contains("not the connection this request was prepared against"),
            "{message}"
        );
        assert!(seen.lock().unwrap().is_empty());
        assert!(replacement.lock().unwrap().is_empty());
    }

    /// Spec: a create the user allowed is refused, and nothing is sent to its target, when the asking host's connection
    /// is gone by the time the helm acts on the answer (R-YB868, R-XC261).
    ///
    /// Why: the Allow was for a request from that connection. Every later check looks at the target, which is connected
    /// the whole time here, so without this one the create goes out for an asker that is no longer there.
    #[farhelm_testtrace::test]
    async fn an_approved_create_is_refused_when_its_asking_host_goes_away() {
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, target) = creating_fleet(client, vec![session("asker", 1)]).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.manager.ui_seat().hold();
        let origin = origin_of(&h, local);
        let target_connection = origin_of(&h, target).connection;
        let gate = h.state.approvals.install_host_write_gate(local);
        let handler = HelmAgentRequests::for_state(&h.state);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    command_create("user@builder", "~", "true", None, None),
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert!(matches!(card.action, ApprovalAction::Launch { .. }));
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let reached = tokio::time::timeout(RESPONDER_JOIN_BUDGET, gate.reached.notified()).await;
        assert!(
            reached.is_ok(),
            "the allowed create missed the check of its asking host (request finished: {})",
            task.is_finished()
        );
        h.fleet.take_down(local);
        h.await_state(local, |state| state.phase() != "connected")
            .await;
        assert!(
            !origin_is_live(&h.state, origin),
            "premise: the asking connection is gone"
        );
        assert_eq!(
            origin_of(&h, target).connection,
            target_connection,
            "premise: the target is still on the connection the card was about"
        );
        gate.release.notify_one();
        let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
            .await
            .expect("the request ends once it is let go")
            .unwrap();
        let (kind, message) = refused(outcome);
        assert_eq!(kind, ErrorKind::Unavailable, "{message}");
        assert_eq!(message, crate::approvals::ORIGIN_GONE_REFUSAL);
        assert!(seen.lock().unwrap().is_empty(), "the target saw no create");
    }

    /// The create event's asking-session field uses visible escapes for
    /// nonprinting characters that the session-reference grammar still accepts.
    #[farhelm_testtrace::test]
    async fn ordinary_agent_create_escapes_the_asking_id_in_its_log() {
        let asking = "asker\u{202e}one";
        let events = crate::test_capture::current();
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let _seen = spawn_create_responder(peer, None);
        let (h, local, _) = creating_fleet(client, vec![session(asking, 1)]).await;
        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                asking,
                command_create("user@builder", "~", "true", None, None),
            )
            .await;
        assert!(matches!(outcome, AgentOutcome::Ok { .. }), "{outcome:?}");
        let logged = crate::test_capture::matching(&events, "an agent is creating a session");
        assert_eq!(logged.len(), 1);
        assert_eq!(logged[0].field("asking"), Some(r"asker\u{202e}one"));
    }

    /// Plain folders also need to keep the trusted destination shown for
    /// approval. Repoint a real symlink while the card waits and verify both
    /// Create and Clone dispatch the original directory with the shown trust.
    #[cfg(unix)]
    #[farhelm_testtrace::test]
    async fn trusted_agent_create_and_clone_pin_a_plain_alias_before_approval() {
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        use farhelm_proto::launcher::{LauncherKind, TemplateDestination, TemplateFields};
        use farhelm_proto::{ControlMsg, LaunchHarness, LaunchPermission, LaunchSelection};

        for cloning in [false, true] {
            let directory = tempfile::tempdir().unwrap();
            let original = directory.path().join("original");
            let replacement = directory.path().join("replacement");
            let alias = directory.path().join("selected-alias");
            std::fs::create_dir(&original).unwrap();
            std::fs::create_dir(&replacement).unwrap();
            std::os::unix::fs::symlink(&original, &alias).unwrap();
            let canonical = std::fs::canonicalize(&original).unwrap();
            let canonical_replacement = std::fs::canonicalize(&replacement).unwrap();
            assert_eq!(std::fs::canonicalize(&alias).unwrap(), canonical);
            let selected = alias.to_str().unwrap().to_string();
            let canonical_text = canonical.to_str().unwrap().to_string();
            let mut selection = LaunchSelection {
                custom_agent: None,
                harness: LaunchHarness::Codex,
                model: None,
                effort: None,
                permissions: Some(LaunchPermission::Guarded),
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            };
            let source_launch = crate::launches::compile(selection.clone()).unwrap();
            selection.workspace_trust = Some(true);
            let expected = crate::launches::compile(selection).unwrap();
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let peer_alias = alias.clone();
            let peer_selected = selected.clone();
            let peer_canonical = canonical_text.clone();
            let expected_dispatch = expected.clone();
            let responder = tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                let message = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::BrowseDirectory {
                    req_id,
                    cwd,
                    membership_only: true,
                } = message
                else {
                    panic!(
                        "trusted approval must check the directory without listing it: {message:?}"
                    );
                };
                assert_eq!(cwd, peer_selected);
                assert_eq!(
                    std::fs::canonicalize(&cwd).unwrap().to_str().unwrap(),
                    peer_canonical
                );
                writer
                    .write_control(&ControlMsg::DirectoryListing {
                        req_id,
                        cwd: peer_canonical.clone(),
                        parent: None,
                        children: vec![],
                        truncated: false,
                        managed_checkout: false,
                    })
                    .await
                    .unwrap();
                let message = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::CreateSession {
                    req_id,
                    cwd,
                    launch: Some(launch),
                    named_start: None,
                    ..
                } = message
                else {
                    panic!(
                        "approval must dispatch the frozen canonical destination without another lookup: {message:?}"
                    );
                };
                assert_eq!(
                    std::fs::canonicalize(&peer_alias).unwrap(),
                    canonical_replacement,
                    "premise: the alias now points to a different plain folder"
                );
                assert_eq!(
                    cwd, peer_canonical,
                    "never attach trusted argv to the repointed alias"
                );
                assert_eq!(launch, expected_dispatch);
                writer
                    .write_control(&ControlMsg::SessionCreated {
                        req_id,
                        session: SessionInfo {
                            cwd,
                            invocation: launch.display_command(),
                            launch,
                            ..session("alias-pinned-child", 2)
                        },
                    })
                    .await
                    .unwrap();
            });
            let source = SessionInfo {
                invocation: source_launch.display_command(),
                agent_kind: farhelm_proto::AgentKind::Codex,
                launch: source_launch,
                ..session("source", 1)
            };
            let (h, local, remote) = creating_fleet(client_side, vec![source]).await;
            h.store
                .set_agent_trust(LaunchHarness::Codex, true)
                .await
                .unwrap();
            h.store
                .set_yolo_without_asking(remote, false)
                .await
                .unwrap();
            h.store
                .set_commands_without_asking(local, false)
                .await
                .unwrap();
            assert!(
                h.store
                    .resolve_checkout_config(None)
                    .await
                    .unwrap()
                    .codex_trust
            );
            let request = if cloning {
                AgentVerb::Clone {
                    source_session_id: Some(full_id(&h, local, "source")),
                    host: Some("user@builder".into()),
                    cwd: Some(selected),
                    title: None,
                    intent_key: None,
                    confirm_yolo: false,
                }
            } else {
                AgentVerb::Create {
                    conversation: None,
                    host: Some("user@builder".into()),
                    templates: vec![],
                    edits: TemplateFields {
                        kind: Some(LauncherKind::Agent),
                        agent: Some(LaunchHarness::Codex),
                        permissions: Some(Some(LaunchPermission::Guarded)),
                        destination: Some(TemplateDestination::Folder(selected)),
                        ..Default::default()
                    },
                    intent_key: None,
                    confirm_yolo: false,
                    spawn: None,
                }
            };
            let _gui = h.manager.ui_seat().hold();
            let handler = HelmAgentRequests::for_state(&h.state);
            let origin = origin_of(&h, local);
            let task = tokio::spawn(async move { handler.handle(origin, "asker", request).await });
            let card = await_card(&h, &task).await;
            let ApprovalAction::Launch { cwd, launch, .. } = card.action else {
                panic!("launch approval")
            };
            assert_eq!(
                cwd, canonical_text,
                "approval must name the checked directory"
            );
            assert_eq!(launch, expected);
            assert!(!task.is_finished());
            assert!(
                !responder.is_finished(),
                "the peer must still be waiting for approval's mutation"
            );
            std::fs::remove_file(&alias).unwrap();
            std::os::unix::fs::symlink(&replacement, &alias).unwrap();
            assert_eq!(
                std::fs::canonicalize(&alias).unwrap(),
                std::fs::canonicalize(&replacement).unwrap()
            );
            assert_eq!(
                answer_card(&h, "allow").await,
                axum::http::StatusCode::NO_CONTENT
            );
            let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
                .await
                .expect("the approved canonical create must settle")
                .unwrap();
            assert!(
                matches!(
                    outcome,
                    AgentOutcome::Ok {
                        reply: AgentReply::Created { .. }
                    }
                ),
                "{outcome:?}"
            );
            join_responder(responder, &outcome).await;
        }
    }

    /// Spec: with the requesting host's "run farhelm commands without asking"
    /// setting off and a GUI connected, an agent's create waits for a card
    /// showing the target host, folder and whole launch. Denying it refuses
    /// the request as declined and sends nothing to the target; allowing the
    /// next one creates the session.
    ///
    /// Why: this is the guarantee the permission prompts exist for. A create
    /// reaching the target before the user's answer, or after a denial, is an
    /// agent acting on the fleet without the user (R-6QGPK).
    #[farhelm_testtrace::test]
    async fn an_agent_create_waits_for_approval_and_a_denial_sends_nothing() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, _remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let create = || command_create("user@builder", "/srv/w", "echo hi", Some("t"), None);

        let asking = Arc::clone(&handler);
        let task = tokio::spawn(async move { asking.handle(origin, "asker", create()).await });
        let card = await_card(&h, &task).await;
        match &card.action {
            ApprovalAction::Launch {
                verb,
                host_name,
                cwd,
                launch,
                ..
            } => {
                assert_eq!(*verb, LaunchVerb::Create);
                assert_eq!(host_name, "user@builder");
                assert_eq!(cwd, "/srv/w");
                assert_eq!(launch.display_command(), "echo hi");
            }
            other => panic!("a launch card, got {other:?}"),
        }
        assert_eq!(card.session.id, full_id(&h, local, "asker"));
        assert!(
            seen.lock().unwrap().is_empty(),
            "nothing is sent while it waits"
        );
        assert_eq!(
            answer_card(&h, "deny").await,
            axum::http::StatusCode::NO_CONTENT
        );
        match task.await.unwrap() {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::Unauthorized);
                assert!(message.contains("declined"), "{message}");
            }
            other => panic!("declined, got {other:?}"),
        }
        assert!(seen.lock().unwrap().is_empty(), "a denial sends nothing");

        let asking = Arc::clone(&handler);
        let task = tokio::spawn(async move { asking.handle(origin, "asker", create()).await });
        await_card(&h, &task).await;
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = task.await.unwrap();
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{outcome:?}"
        );
        assert_eq!(seen.lock().unwrap().len(), 1);
    }

    /// A prompt is authorized as full message data, then sent unchanged beside
    /// the reusable launch. The scripted peer proves transport, not delivery
    /// to an installed vendor agent; the supervisor argv tests own that boundary.
    #[farhelm_testtrace::test]
    async fn initial_prompt_create_cards_show_and_dispatch_the_same_message() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, _) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        const MESSAGE: &str = "--literal\n{farhelm_args}\n\tlast line";
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Create {
                        conversation: None,
                        host: Some("user@builder".into()),
                        templates: vec![],
                        edits: farhelm_proto::launcher::TemplateFields {
                            agent: Some(farhelm_proto::LaunchHarness::Codex),
                            prompt: Some(MESSAGE.into()),
                            destination: Some(
                                farhelm_proto::launcher::TemplateDestination::Folder(
                                    "/work".into(),
                                ),
                            ),
                            ..Default::default()
                        },
                        intent_key: None,
                        confirm_yolo: false,
                        spawn: None,
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert!(
            matches!(&card.action, ApprovalAction::LaunchWithPrompt { prompt, .. } if prompt == MESSAGE)
        );
        assert!(
            seen.lock().unwrap().is_empty(),
            "no dispatch before approval"
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = tokio::time::timeout(std::time::Duration::from_secs(20), task)
            .await
            .unwrap()
            .unwrap();
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{outcome:?}"
        );
        let sent = seen.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].prompt.as_deref(), Some(MESSAGE));
        assert!(
            !serde_json::to_string(&sent[0].launch)
                .unwrap()
                .contains("--literal")
        );
    }

    /// An agent can send a first message into existing history even when the
    /// command looks like a fresh start. Every named card must show exactly
    /// the selector and message sent to the supervisor, keep the wrapper's
    /// direct Allow, and be unreadable by a window that could hide the target.
    #[farhelm_testtrace::test]
    async fn named_launch_cards_show_and_dispatch_the_same_conversation() {
        use LaunchVerb::{Create, Spawn};
        use farhelm_proto::LaunchHarness::{AntigravityAcp, Codex};
        use farhelm_proto::launcher::{TemplateDestination, TemplateFields};
        use farhelm_proto::{ControlMsg, LaunchPermission, SpawnPlacement};

        // An older window accepts extra fields on any launch kind it knows.
        #[derive(serde::Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum OlderAction {
            Launch {},
            LaunchWithPrompt {},
            LaunchWithAgentWrapper {},
            LaunchEnvironment {},
        }

        const ID: &str = "design-review-123";
        const MESSAGE: Option<&str> = Some("Check the changes\n--literal");
        for (agent, verb, prompt, wrapped) in [
            (AntigravityAcp, Create, None, false),
            (AntigravityAcp, Spawn, MESSAGE, false),
            (AntigravityAcp, Create, None, true),
            (AntigravityAcp, Spawn, MESSAGE, true),
            // A terminal agent also shows the selector in its command.
            (Codex, Create, None, false),
        ] {
            let target = session("target", 2);
            let (client, peer) = tokio::io::duplex(64 * 1024);
            let (observed, stop, responder) = own_host_matrix_peer(peer, target.clone());
            let (h, local, remote) =
                own_host_matrix_fleet(client, target, session("source", 3)).await;
            let spawned = verb == Spawn;
            let asker = if spawned { remote } else { local };
            h.store
                .set_yolo_without_asking(remote, false)
                .await
                .unwrap();
            // Give the agent every ordinary command permission in the wrapper
            // cases. Only the wrapper rule can make those requests wait.
            h.store
                .set_commands_without_asking(asker, wrapped)
                .await
                .unwrap();
            assert!(!host_row(&h, remote).await.unwrap().yolo_without_asking);
            assert_eq!(
                host_row(&h, asker).await.unwrap().commands_without_asking,
                wrapped
            );

            let request = AgentVerb::Create {
                conversation: Some(ID.into()),
                host: (!spawned).then(|| "user@builder".into()),
                templates: vec![],
                edits: TemplateFields {
                    agent: Some(agent),
                    permissions: Some(Some(LaunchPermission::Guarded)),
                    wrapper_prefix: wrapped
                        .then(|| Some(vec!["with-endpoint".into(), "--".into()])),
                    prompt: prompt.map(str::to_owned),
                    destination: Some(TemplateDestination::Folder("/work".into())),
                    ..Default::default()
                },
                intent_key: None,
                confirm_yolo: false,
                spawn: spawned.then(SpawnPlacement::default),
            };
            let _gui = h.manager.ui_seat().hold();
            let handler = HelmAgentRequests::for_state(&h.state);
            let origin = origin_of(&h, asker);
            let mut task =
                tokio::spawn(async move { handler.handle(origin, "asker", request).await });
            let card = await_card_or_outcome(&h, &mut task).await;
            let wire = serde_json::to_value(&card.action).unwrap();
            assert_eq!(wire["kind"], "launch_with_conversation");
            // With only the old tag restored, the same decoder would offer
            // approval while silently ignoring the conversation.
            let old_kind = match (wrapped, prompt) {
                (true, _) => "launch_with_agent_wrapper",
                (false, Some(_)) => "launch_with_prompt",
                (false, None) => "launch",
            };
            let mut old_card = wire.clone();
            old_card["kind"] = old_kind.into();
            serde_json::from_value::<OlderAction>(old_card).expect("known launch kind");
            assert!(serde_json::from_value::<OlderAction>(wire.clone()).is_err());
            assert_eq!(
                serde_json::from_value::<ApprovalAction>(wire).unwrap(),
                card.action
            );
            let ApprovalAction::LaunchWithConversation {
                verb: shown_verb,
                conversation,
                prompt: shown_prompt,
                launch,
                ..
            } = &card.action
            else {
                panic!("expected a named launch, got {:?}", card.action);
            };
            assert_eq!(*shown_verb, verb);
            assert_eq!(conversation, ID);
            assert_eq!(shown_prompt.as_deref(), prompt);
            assert_eq!(card.action.requires_direct_allow(), wrapped);
            assert_eq!(card.own_host_session_action, spawned && !wrapped);
            if wrapped {
                assert_eq!(
                    answer_card(&h, "always_allow").await,
                    axum::http::StatusCode::CONFLICT
                );
            }
            assert!(
                observed.lock().unwrap().is_empty(),
                "no create before Allow"
            );
            assert_eq!(
                answer_card(&h, "allow").await,
                axum::http::StatusCode::NO_CONTENT
            );
            let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
                .await
                .unwrap()
                .unwrap();
            assert!(
                matches!(
                    outcome,
                    AgentOutcome::Ok {
                        reply: AgentReply::Created { .. }
                    }
                ),
                "{outcome:?}"
            );
            stop.send(())
                .expect("peer stayed connected through the create");
            join_responder(responder, &outcome).await;

            let sent = observed.lock().unwrap();
            let [
                ControlMsg::CreateSession {
                    named_start: Some(named),
                    launch: Some(reusable),
                    prompt: sent_prompt,
                    ..
                },
            ] = sent.as_slice()
            else {
                panic!("expected one named create, got {sent:?}");
            };
            assert_eq!(&named.conversation, conversation);
            assert_eq!(named.argv, launch.start_argv().unwrap());
            if reusable.resumable_without_cli_template() {
                assert_eq!(launch, reusable);
            } else {
                assert!(named.argv.contains(conversation));
            }
            assert_eq!(sent_prompt, shown_prompt);
            assert!(!serde_json::to_string(reusable).unwrap().contains(ID));
        }
    }

    /// A pending checkout accepted while the host was permissive has no
    /// wrapper Allow to reuse. If that host now asks before YOLO, the retry
    /// must show the original stored command and directory before recovery
    /// can start it, even when normal command cards are skipped.
    #[farhelm_testtrace::test]
    async fn guarded_wrapper_checkout_retry_cards_the_retained_launch() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let original = copied_wrapped_claude_launch();
        let repo = farhelm_proto::parse_github_repo("owner/project").unwrap();
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let messages = Arc::new(std::sync::Mutex::new(Vec::new()));
        let observed = Arc::clone(&messages);
        let original_for_peer = original.clone();
        let repo_for_peer = repo.clone();
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            loop {
                let Some(frame) = reader.read_frame().await.unwrap() else {
                    break;
                };
                let reply = match parse_control(&frame).unwrap() {
                    ControlMsg::ReconcileGithubCheckout {
                        req_id,
                        inspect_only,
                        expected_fingerprint,
                        approve_wrapper_recovery,
                        ..
                    } => {
                        observed.lock().unwrap().push((
                            inspect_only,
                            expected_fingerprint.clone(),
                            approve_wrapper_recovery,
                        ));
                        if inspect_only {
                            ControlMsg::GithubCheckoutReconciled {
                                req_id,
                                session: None,
                                snapshot: Some(Box::new(farhelm_proto::GithubCheckoutRecovery {
                                    launch: original_for_peer.clone(),
                                    prompt: None,
                                    title: Some("project".into()),
                                    repo: repo_for_peer.clone(),
                                    cwd: "/checkouts/project".into(),
                                    fingerprint: "original snapshot".into(),
                                    agent_wrapper_supplied: true,
                                    wrapper_approved: false,
                                })),
                            }
                        } else {
                            assert_eq!(expected_fingerprint.as_deref(), Some("original snapshot"));
                            assert!(approve_wrapper_recovery, "Allow must be retained");
                            ControlMsg::GithubCheckoutReconciled {
                                req_id,
                                session: Some(session("recovered-child", 100)),
                                snapshot: None,
                            }
                        }
                    }
                    other => panic!("recovery must not preview or create: {other:?}"),
                };
                writer.write_control(&reply).await.unwrap();
            }
        });
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store.set_checkout_root(None, "/checkouts").await.unwrap();
        h.store.set_yolo_without_asking(remote, true).await.unwrap();
        assert!(
            h.store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == remote && row.yolo_without_asking),
            "premise: the retained attempt was accepted without a wrapper card"
        );
        h.store
            .set_yolo_without_asking(remote, false)
            .await
            .unwrap();
        assert!(
            h.store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == remote && !row.yolo_without_asking),
            "premise: recovery now needs the wrapper guard"
        );
        let asking_host = h
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == local)
            .unwrap();
        assert!(
            asking_host.commands_without_asking,
            "premise: normal cards are skipped"
        );
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let request = AgentVerb::Create {
            conversation: None,
            host: Some("user@builder".into()),
            templates: vec![],
            edits: farhelm_proto::launcher::TemplateFields {
                agent: Some(farhelm_proto::LaunchHarness::Claude),
                permissions: Some(Some(farhelm_proto::LaunchPermission::Guarded)),
                wrapper_prefix: Some(Some(vec!["with-endpoint".into(), "--".into()])),
                container: None,
                destination: Some(farhelm_proto::launcher::TemplateDestination::Github(
                    "owner/project".into(),
                )),
                name: Some("project".into()),
                ..Default::default()
            },
            intent_key: Some("retry-key".into()),
            confirm_yolo: false,
            spawn: None,
        };
        let origin = origin_of(&h, local);
        let task = tokio::spawn(async move { handler.handle(origin, "asker", request).await });
        let card = await_card(&h, &task).await;
        let ApprovalAction::LaunchWithAgentWrapper {
            launch, cwd, repo, ..
        } = card.action
        else {
            panic!("a pending unapproved wrapper needs its own card");
        };
        assert_eq!(launch, original, "the card must show the retained command");
        assert_eq!(cwd, "/checkouts/project");
        assert_eq!(repo.as_deref(), Some("owner/project"));
        assert_eq!(
            messages.lock().unwrap().len(),
            1,
            "only inspection preceded Allow"
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = task.await.unwrap();
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{outcome:?}"
        );
        assert_eq!(
            messages.lock().unwrap().as_slice(),
            &[
                (true, None, false),
                (false, Some("original snapshot".into()), true),
            ]
        );
        drop(h);
        responder.await.unwrap();
    }

    /// The helm may finish a pending Cursor checkout only against the
    /// fingerprint that binds its original launch and prompt. The template
    /// now resolves to a guarded launch, so only a check of the retained
    /// command can catch that recovery would still start a YOLO session.
    #[farhelm_testtrace::test]
    async fn checkout_retry_recovers_the_accepted_cursor_launch_after_a_template_edit() {
        check_retired_checkout_recovery(
            serde_json::json!({
                "kind": "agent",
                "selection": {
                    "harness": "cursor", "permissions": "yolo", "model": null, "effort": null
                },
                "start": ["cursor-agent", "--force", "{farhelm_args}"],
                "resume": null
            }),
            "custom",
        )
        .await;
    }

    /// A changed template cannot turn a keyed retry into a launch of a new
    /// agent. Only the supervisor can tell if the old Grok session started
    /// and can be replayed, or if recovery must record a refusal.
    #[farhelm_testtrace::test]
    async fn checkout_retry_replays_the_accepted_grok_launch_after_a_template_edit() {
        check_retired_checkout_recovery(serde_json::json!({
            "kind": "agent",
            "selection": {
                "harness": "grok", "permissions": "yolo", "model": null, "effort": null
            },
            "start": ["grok", "--no-leader", "--always-approve", "{farhelm_args}"],
            "resume": ["grok", "--no-leader", "--always-approve", "--resume", "{conversation}", "{farhelm_args}"]
        }), "grok").await;
    }

    /// Inspect an accepted launch that today's helm cannot compile. The
    /// supervisor returns the original session on exact reconciliation,
    /// as it would if the first request had finished since inspection.
    async fn check_retired_checkout_recovery(launch: serde_json::Value, label: &str) {
        use crate::rest_harness::FakeSupervisor;
        use farhelm_proto::launcher::{LauncherKind, TemplateDestination, TemplateFields};
        use farhelm_proto::{ControlMsg, GithubCheckoutRecovery, LaunchHarness, LaunchPermission};

        // The old helm compiled the launch. The supervisor owns the prompt
        // separately and binds both to the fingerprint it hands back.
        let pending = GithubCheckoutRecovery {
            launch: serde_json::from_value(launch).unwrap(),
            prompt: Some("Review the original changes".into()),
            title: Some("review".into()),
            repo: farhelm_proto::parse_github_repo("owner/project").unwrap(),
            cwd: "/checkouts/project-review".into(),
            fingerprint: "accepted launch and prompt".into(),
            agent_wrapper_supplied: false,
            wrapper_approved: false,
        };
        pending.launch.validate_new().unwrap();
        pending
            .launch
            .validate_initial_prompt(pending.prompt.as_deref(), false)
            .unwrap();
        assert_eq!(pending.launch.yolo(), Some(true));
        // Even with a stored resume template the accepted launch cannot
        // be selected for new work or for a one-time named start.
        for refusal in [
            crate::launches::compile(pending.launch.agent_selection().unwrap().clone())
                .unwrap_err(),
            crate::launches::named_start(&pending.launch, "saved-id".into()).unwrap_err(),
        ] {
            assert!(refusal.contains("no longer offered"), "{refusal}");
        }

        let (client, peer) = tokio::io::duplex(64 * 1024);
        let ((h, local, remote), mut target) = tokio::join!(
            creating_fleet(client, vec![session("asker", 1)]),
            FakeSupervisor::accept(peer)
        );
        // A fresh create from this caller would wait for a card. No one
        // answers one here, so only the approved checkout can succeed.
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let caller = h
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == local)
            .unwrap();
        assert!(!caller.commands_without_asking);
        let _gui = h.manager.ui_seat().hold();
        let edited = TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Claude),
            permissions: Some(Some(LaunchPermission::Guarded)),
            prompt: Some("Review a different change".into()),
            destination: Some(TemplateDestination::Github("owner/project".into())),
            name: Some("review".into()),
            ..Default::default()
        };
        put_template(&h, "review", edited.clone()).await;
        assert_eq!(h.store.launch_templates().await.unwrap()[0].fields, edited);
        let key = asker_scoped_intent_key(
            &h.store.registry_namespace().await.unwrap(),
            &caller.entry_uuid,
            "asker",
            Some("retry-key".into()),
        )
        .unwrap();
        let respond = async {
            // Both retries inspect. Only the permissive host can recover,
            // and only by returning the opaque token for the original pair.
            for inspecting in [true, true, false] {
                let ControlMsg::ReconcileGithubCheckout {
                    req_id,
                    intent_key,
                    client_identity,
                    inspect_only,
                    expected_fingerprint,
                    approve_wrapper_recovery,
                    refuse_unknown,
                    ..
                } = target.recv().await
                else {
                    panic!("recovery must never preview or create another checkout");
                };
                assert_eq!(intent_key, key);
                // Frozen agent_create_v1 digest for --host user@builder
                // --template review. Neither version of the template enters it.
                assert_eq!(
                    client_identity,
                    "be5722019497a901ce27b6f54d0b30677cc43dec6ab478a417969bf1e69ac3f0"
                );
                assert_eq!(inspect_only, inspecting);
                assert!(!approve_wrapper_recovery && !refuse_unknown);
                assert_eq!(
                    expected_fingerprint.as_ref(),
                    (!inspecting).then_some(&pending.fingerprint)
                );
                target
                    .send(&ControlMsg::GithubCheckoutReconciled {
                        req_id,
                        snapshot: inspecting.then(|| Box::new(pending.clone())),
                        session: (!inspecting).then(|| SessionInfo {
                            launch: pending.launch.clone(),
                            agent_kind: pending.launch.agent_kind(),
                            invocation: pending.launch.display_command(),
                            title: pending.title.clone().unwrap(),
                            cwd: pending.cwd.clone(),
                            github_repo: Some(pending.repo.clone()),
                            ..session("original-child", 100)
                        }),
                    })
                    .await;
            }
        };
        let retry = async {
            let handler = HelmAgentRequests::for_state(&h.state);
            let origin = origin_of(&h, local);
            let request = AgentVerb::Create {
                conversation: None,
                host: Some("user@builder".into()),
                templates: vec!["review".into()],
                edits: Default::default(),
                intent_key: Some("retry-key".into()),
                confirm_yolo: false,
                spawn: None,
            };
            h.store
                .set_yolo_without_asking(remote, false)
                .await
                .unwrap();
            let refused = handler.handle(origin, "asker", request.clone()).await;
            assert!(
                matches!(&refused, AgentOutcome::Err { kind: ErrorKind::Unauthorized, message }
                if message.contains("asks before YOLO launches")),
                "{refused:?}"
            );
            h.store.set_yolo_without_asking(remote, true).await.unwrap();
            let recovered = handler.handle(origin, "asker", request).await;
            let AgentOutcome::Ok {
                reply: AgentReply::Created { session: child, .. },
            } = recovered
            else {
                panic!("expected the approved session: {recovered:?}");
            };
            assert_eq!(child.id, full_id(&h, remote, "original-child"));
            assert_eq!(child.agent, label);
            assert_eq!(child.cwd, pending.cwd);
            assert!(h.state.approvals.list().is_empty());
        };
        tokio::time::timeout(RESPONDER_JOIN_BUDGET, async {
            tokio::join!(respond, retry);
        })
        .await
        .expect("an approved retry must not wait for a new card");
    }

    /// A template Base searches occupied previews before approval, and the
    /// approved name/path are the ones dispatched. A keyed replay must return
    /// that child without another preview or card. The same scripted peer
    /// proves that Fixed/explicit titles, non-occupancy errors and the shared
    /// cap never turn into another automatic create. The Command launch's
    /// checkout payload leaves Claude's settings alone even with its switch on.
    #[farhelm_testtrace::test]
    async fn template_base_checkout_names_are_previewed_before_approval_and_replayed() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        use farhelm_proto::launcher::{TemplateDestination, TemplateFields, TemplateNameKind};

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let previews = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let observed = Arc::clone(&previews);
        let (finished_tx, mut finished_rx) = tokio::sync::oneshot::channel();
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let mut accepted = None::<(String, String, SessionInfo)>;
            let mut creates = 0;
            let mut lookups = 0;
            loop {
                let frame = tokio::select! {
                    _ = &mut finished_rx => break,
                    frame = reader.read_frame() => frame.unwrap().expect("live target connection"),
                };
                let reply = match parse_control(&frame).unwrap() {
                    ControlMsg::ReconcileGithubCheckout {
                        req_id,
                        intent_key,
                        client_identity,
                        ..
                    } => {
                        lookups += 1;
                        let session = accepted.as_ref().and_then(|(key, identity, child)| {
                            (key == &intent_key && identity == &client_identity)
                                .then(|| child.clone())
                        });
                        ControlMsg::GithubCheckoutReconciled {
                            req_id,
                            session,
                            snapshot: None,
                        }
                    }
                    ControlMsg::GithubCheckoutPreview { req_id, request } => {
                        let title = request.title.expect("all fixture templates set a name");
                        observed.lock().unwrap().push(title.clone());
                        if title == "review" || title.starts_with("cap") || title == "invalid" {
                            ControlMsg::Error {
                                req_id,
                                create_unaccepted: false,
                                kind: if title == "invalid" {
                                    ErrorKind::InvalidRequest
                                } else {
                                    ErrorKind::Conflict
                                },
                                // Deliberately unrelated prose: only the typed
                                // occupied classification may advance a name.
                                message: "fixture preview refusal".into(),
                            }
                        } else {
                            let basename = format!("project-{title}");
                            ControlMsg::GithubCheckoutPreviewed {
                                req_id,
                                preview: farhelm_proto::GithubPreviewResponse {
                                    canonical_root: "/checkouts".into(),
                                    cwd: format!("/checkouts/{basename}"),
                                    basename,
                                    config_revision: request.config_revision.unwrap(),
                                    claim_context: farhelm_proto::ClaimContext {
                                        host: request.host.unwrap(),
                                        incarnation: request.expected_incarnation.unwrap(),
                                    },
                                },
                            }
                        }
                    }
                    ControlMsg::CreateSession {
                        req_id,
                        title,
                        cwd,
                        intent_key,
                        github_checkout,
                        ..
                    } => {
                        creates += 1;
                        assert!(accepted.is_none(), "only the approved create may dispatch");
                        assert_eq!(title.as_deref(), Some("review-2"));
                        // Fresh managed admission deliberately ignores the
                        // ordinary cwd field; only the accepted binding may
                        // choose the directory on the target supervisor.
                        assert!(cwd.is_empty());
                        let checkout = github_checkout.expect("managed payload");
                        assert!(
                            !checkout.claude_trust,
                            "a managed checkout for a Command launch carries no Claude trust"
                        );
                        assert_eq!(checkout.preview.basename, "project-review-2");
                        assert_eq!(checkout.preview.cwd, "/checkouts/project-review-2");
                        let mut child = session("numbered-child", 100);
                        child.title = title.unwrap();
                        child.cwd = checkout.preview.cwd;
                        accepted =
                            Some((intent_key.unwrap(), checkout.client_identity, child.clone()));
                        ControlMsg::SessionCreated {
                            req_id,
                            session: child,
                        }
                    }
                    other => panic!("unexpected target request: {other:?}"),
                };
                writer.write_control(&reply).await.unwrap();
            }
            (creates, lookups)
        });
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        h.store.set_checkout_root(None, "/checkouts").await.unwrap();
        h.store.set_claude_trust(true).await.unwrap();
        let before_approval = h.store.resolve_checkout_config(None).await.unwrap();
        assert!(before_approval.claude_trust);
        let _gui = h.manager.ui_seat().hold();
        let fields = TemplateFields {
            name: Some("review".into()),
            destination: Some(TemplateDestination::Github("owner/project".into())),
            ..command_template("echo hi")
        };
        put_template(&h, "named", fields.clone()).await;
        let stored = h.store.launch_templates().await.unwrap();
        assert_eq!(stored[0].fields, fields, "premise: old-format name is Base");
        assert!(previews.lock().unwrap().is_empty());
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let request = AgentVerb::Create {
            conversation: None,
            host: Some("user@builder".into()),
            templates: vec!["named".into()],
            edits: Default::default(),
            intent_key: Some("numbered-key".into()),
            confirm_yolo: false,
            spawn: None,
        };
        let asking = Arc::clone(&handler);
        let first_request = request.clone();
        let task = tokio::spawn(async move { asking.handle(origin, "asker", first_request).await });
        let card = await_card(&h, &task).await;
        let ApprovalAction::Launch {
            title, cwd, repo, ..
        } = card.action
        else {
            panic!("ordinary create card")
        };
        assert_eq!(title.as_deref(), Some("review-2"));
        assert_eq!(cwd, "/checkouts/project-review-2");
        assert_eq!(repo.as_deref(), Some("owner/project"));
        assert_eq!(previews.lock().unwrap().as_slice(), &["review", "review-2"]);
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let first = task.await.unwrap();
        let AgentOutcome::Ok {
            reply: AgentReply::Created { session: child, .. },
        } = first
        else {
            panic!("approved create: {first:?}")
        };
        assert_eq!(child.id, full_id(&h, remote, "numbered-child"));
        assert_eq!(child.title, "review-2");
        assert_eq!(child.cwd, "/checkouts/project-review-2");
        let replay = tokio::time::timeout(
            std::time::Duration::from_secs(20),
            handler.handle(origin, "asker", request.clone()),
        )
        .await
        .expect("replay must not wait on approval");
        assert!(
            matches!(replay, AgentOutcome::Ok { reply: AgentReply::Created { session, .. } } if session.id == child.id)
        );
        assert!(h.state.approvals.list().is_empty());
        assert_eq!(
            previews.lock().unwrap().as_slice(),
            &["review", "review-2"],
            "recovery precedes preview"
        );

        // These are fresh requests, so they cannot borrow the successful
        // key's recovery and bypass the naming/error rules under test.
        for (base, kind, explicit, expected_count, expected_error) in [
            ("review", None, true, 1, ErrorKind::Conflict),
            (
                "review",
                Some(TemplateNameKind::Fixed),
                false,
                1,
                ErrorKind::Conflict,
            ),
            ("invalid", None, false, 1, ErrorKind::InvalidRequest),
            ("cap", None, false, 50, ErrorKind::Conflict),
        ] {
            put_template(
                &h,
                "named",
                TemplateFields {
                    name: Some(base.into()),
                    name_kind: kind,
                    ..fields.clone()
                },
            )
            .await;
            let mut fresh = request.clone();
            let AgentVerb::Create {
                edits, intent_key, ..
            } = &mut fresh
            else {
                unreachable!()
            };
            *intent_key = None;
            if explicit {
                edits.name = Some(base.into());
            }
            let before = previews.lock().unwrap().len();
            let refused = tokio::time::timeout(
                std::time::Duration::from_secs(20),
                handler.handle(origin, "asker", fresh),
            )
            .await
            .expect("refusal must not ask for approval");
            assert!(
                matches!(refused, AgentOutcome::Err { kind, .. } if kind == expected_error),
                "{base}, {kind:?}"
            );
            let seen = previews.lock().unwrap();
            assert_eq!(seen.len() - before, expected_count);
            assert_eq!(seen[before], base);
            if base == "cap" {
                assert_eq!(seen.last().map(String::as_str), Some("cap-50"));
            }
            assert!(h.state.approvals.list().is_empty());
        }
        finished_tx.send(()).unwrap();
        assert_eq!(
            responder.await.unwrap(),
            (1, 2),
            "one create and two keyed inspections only"
        );
    }

    /// Only the originating host can recover its approved managed create.
    /// A second live host repeats the exact session ID, key and request: it
    /// must get its own approval card, not the first host's recorded child.
    /// The scripted target records a reservation only after the first card
    /// is allowed, and a same-host retry proves that recovery remains usable.
    #[farhelm_testtrace::test]
    async fn managed_checkout_recovery_cannot_borrow_another_hosts_approval() {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let recorded = Arc::new(std::sync::Mutex::new(None::<(String, String)>));
        let reservation = Arc::clone(&recorded);
        let (finished_tx, mut finished_rx) = tokio::sync::oneshot::channel();
        let responder = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let mut lookups = Vec::new();
            let mut creates = 0;
            loop {
                let frame = tokio::select! {
                    _ = &mut finished_rx => break,
                    frame = reader.read_frame() => frame.unwrap().expect("live target connection"),
                };
                let reply = match parse_control(&frame).unwrap() {
                    ControlMsg::ReconcileGithubCheckout {
                        req_id,
                        intent_key,
                        client_identity,
                        ..
                    } => {
                        let matched = reservation.lock().unwrap().as_ref()
                            == Some(&(intent_key.clone(), client_identity.clone()));
                        lookups.push(intent_key);
                        ControlMsg::GithubCheckoutReconciled {
                            req_id,
                            session: matched.then(|| session("approved-child", 100)),
                            snapshot: None,
                        }
                    }
                    ControlMsg::GithubCheckoutPreview { req_id, request } => {
                        ControlMsg::GithubCheckoutPreviewed {
                            req_id,
                            preview: farhelm_proto::GithubPreviewResponse {
                                canonical_root: "/checkouts".into(),
                                basename: "project".into(),
                                cwd: "/checkouts/project".into(),
                                config_revision: request.config_revision.unwrap(),
                                claim_context: farhelm_proto::ClaimContext {
                                    host: request.host.unwrap(),
                                    incarnation: request.expected_incarnation.unwrap(),
                                },
                            },
                        }
                    }
                    ControlMsg::CreateSession {
                        req_id,
                        intent_key,
                        github_checkout,
                        ..
                    } => {
                        creates += 1;
                        let key = intent_key.expect("keyed managed create");
                        let checkout = github_checkout.expect("managed payload");
                        assert!(
                            reservation.lock().unwrap().is_none(),
                            "only one approved dispatch"
                        );
                        *reservation.lock().unwrap() = Some((key, checkout.client_identity));
                        ControlMsg::SessionCreated {
                            req_id,
                            session: session("approved-child", 100),
                        }
                    }
                    other => panic!("unexpected target request: {other:?}"),
                };
                writer.write_control(&reply).await.unwrap();
            }
            (creates, lookups)
        });
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        for host in [local, remote] {
            h.store
                .set_commands_without_asking(host, false)
                .await
                .unwrap();
        }
        h.store.set_checkout_root(None, "/checkouts").await.unwrap();
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let create = || {
            let mut request = command_create(
                "user@builder",
                "/unused",
                "echo hi",
                Some("project"),
                Some("shared-key"),
            );
            let AgentVerb::Create { edits, .. } = &mut request else {
                unreachable!()
            };
            edits.destination = Some(farhelm_proto::launcher::TemplateDestination::Github(
                "owner/project".into(),
            ));
            request
        };
        let first_origin = origin_of(&h, local);
        let second_origin = origin_of(&h, remote);
        assert_ne!(first_origin.host, second_origin.host);
        assert!(
            recorded.lock().unwrap().is_none(),
            "premise: no approved attempt yet"
        );
        let asking = Arc::clone(&handler);
        let first =
            tokio::spawn(async move { asking.handle(first_origin, "asker", create()).await });
        await_card(&h, &first).await;
        assert!(
            recorded.lock().unwrap().is_none(),
            "waiting must not record a create"
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let first = first.await.unwrap();
        assert!(
            matches!(
                first,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{first:?}"
        );
        assert!(
            recorded.lock().unwrap().is_some(),
            "premise: approved reservation exists"
        );

        // A recovery bypasses a second card only for the same live origin.
        let retry = tokio::time::timeout(
            std::time::Duration::from_secs(20),
            handler.handle(first_origin, "asker", create()),
        )
        .await
        .expect("same-host recovery must not wait for another approval");
        assert!(
            matches!(
                retry,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{retry:?}"
        );
        assert!(h.state.approvals.list().is_empty());
        let asking = Arc::clone(&handler);
        let second =
            tokio::spawn(async move { asking.handle(second_origin, "asker", create()).await });
        let card = await_card(&h, &second).await;
        assert_eq!(
            card.session.id,
            full_id(&h, second_origin.host, "asker"),
            "the hostile host repeats the claimed session ID"
        );
        assert_eq!(
            answer_card(&h, "deny").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let second = second.await.unwrap();
        assert!(
            matches!(
                second,
                AgentOutcome::Err {
                    kind: ErrorKind::Unauthorized,
                    ..
                }
            ),
            "{second:?}"
        );
        assert!(
            !responder.is_finished(),
            "the target must still be observing leaked dispatches"
        );
        finished_tx.send(()).unwrap();
        let (creates, lookups) = responder.await.unwrap();
        assert_eq!(
            creates, 1,
            "only the explicitly approved request was dispatched"
        );
        assert_eq!(
            lookups.len(),
            3,
            "initial inspection, same-host recovery, other-host inspection"
        );
        assert_eq!(lookups[0], lookups[1]);
        assert_ne!(
            lookups[0], lookups[2],
            "a second host cannot name the first reservation"
        );
    }

    /// Spec: on a host that asks before YOLO launches, an agent's command
    /// launch is refused at once whatever its YOLO assertion says, and so is
    /// a YOLO agent launch, with no card and nothing sent, even when the
    /// request carries the old `confirm_yolo` override; an agent launch that
    /// is not YOLO gets the ordinary card.
    ///
    /// Why: Farhelm cannot check a command's assertion, and R-8C1PK lets an
    /// agent start on such a host only what runs the way the user approved.
    /// The override was the agent's own word, which the rule replaces.
    #[farhelm_testtrace::test]
    async fn the_agent_yolo_rule_refuses_without_a_card() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        h.store
            .set_yolo_without_asking(remote, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);

        let agent_launch = |permissions| AgentVerb::Create {
            conversation: None,
            host: Some("user@builder".to_string()),
            templates: Vec::new(),
            edits: farhelm_proto::launcher::TemplateFields {
                kind: Some(farhelm_proto::launcher::LauncherKind::Agent),
                agent: Some(farhelm_proto::LaunchHarness::Claude),
                permissions: Some(permissions),
                destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                    "/srv/w".to_string(),
                )),
                ..Default::default()
            },
            intent_key: None,
            confirm_yolo: true,
            spawn: None,
        };
        let mut overridden = command_create("user@builder", "/srv/w", "sh", None, None);
        if let AgentVerb::Create { confirm_yolo, .. } = &mut overridden {
            *confirm_yolo = true;
        }
        for refused in [
            command_create("user@builder", "/srv/w", "sh", None, None),
            overridden,
            agent_launch(Some(farhelm_proto::LaunchPermission::Yolo)),
        ] {
            match handler.handle(origin, "asker", refused).await {
                AgentOutcome::Err { kind, message } => {
                    assert_eq!(kind, ErrorKind::Unauthorized);
                    assert!(message.contains("may not start a YOLO launch"), "{message}");
                    assert!(message.contains("user@builder"), "{message}");
                }
                other => panic!("refused, got {other:?}"),
            }
            assert!(
                h.state.approvals.list().is_empty(),
                "no card for a refused launch"
            );
        }
        assert!(seen.lock().unwrap().is_empty());

        let asking = Arc::clone(&handler);
        let task =
            tokio::spawn(async move { asking.handle(origin, "asker", agent_launch(None)).await });
        let card = await_card(&h, &task).await;
        assert!(matches!(card.action, ApprovalAction::Launch { .. }));
        task.abort();
    }

    /// Spec: a lifecycle verb on a session no host knows is refused as not
    /// found before any card is shown, and a stop of a known session waits
    /// for a card naming its target, after which a denial refuses it.
    ///
    /// Why: a card for a session that does not exist asks the user a question
    /// with no right answer; and the stop, like every acting verb, must wait
    /// for the user (R-RS4TZ).
    #[farhelm_testtrace::test]
    async fn a_stop_waits_for_approval_and_an_unknown_target_gets_no_card() {
        let (h, local, _remote) = two_host_fleet().await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        match handler
            .handle(
                origin,
                "local-live",
                AgentVerb::Stop {
                    session_id: Some(full_id(&h, local, "ghost")),
                },
            )
            .await
        {
            AgentOutcome::Err { kind, .. } => assert_eq!(kind, ErrorKind::NotFound),
            other => panic!("not found, got {other:?}"),
        }
        assert!(h.state.approvals.list().is_empty());

        let asking = Arc::clone(&handler);
        let target_id = full_id(&h, local, "local-old");
        let task = tokio::spawn(async move {
            asking
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::Stop {
                        session_id: Some(target_id.clone()),
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        match card.action {
            ApprovalAction::Stop { target } => {
                assert_eq!(target.id, full_id(&h, local, "local-old"));
                assert!(target.title.is_some(), "the cache knows the target");
            }
            other => panic!("a stop card, got {other:?}"),
        }
        assert_eq!(
            answer_card(&h, "deny").await,
            axum::http::StatusCode::NO_CONTENT
        );
        assert!(matches!(
            task.await.unwrap(),
            AgentOutcome::Err {
                kind: ErrorKind::Unauthorized,
                ..
            }
        ));
    }

    /// A routable session can be absent from the helm cache. Stop reads the
    /// target's current description in that case, and a lost description
    /// read leaves neutral display metadata. Delete's stopped-shell card
    /// describes the exact no-process consent from the live row.
    #[farhelm_testtrace::test]
    async fn approval_cards_name_uncached_running_and_ended_shells() {
        use farhelm_proto::DeleteGuard;

        let h = FleetBuilder::new()
            .await
            .local(HostScript {
                sessions: vec![
                    session("asker", 1),
                    scripted_shell("bash-target", "bash", SessionStatus::Running),
                    scripted_shell(
                        "zsh-target",
                        "zsh",
                        SessionStatus::Exited { exit_code: Some(0) },
                    ),
                ],
                ..HostScript::default()
            })
            .await
            .start()
            .await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        let _gui = h.state.manager.ui_seat().hold();
        let origin = origin_of(&h, local);
        let handler = HelmAgentRequests::for_state(&h.state);

        for (id, title) in [
            ("bash-target", "Running shell"),
            ("zsh-target", "Ended shell"),
        ] {
            let key = SessionKey::new(local, id);
            assert!(
                !h.store.has_cached_session(&key).await.unwrap(),
                "the display cache must miss {id}"
            );
            // Change the live title after refresh. Only the request's own
            // lookup sees it, so the card distinguishes live from cached data.
            h.fleet.edit(local, |script| {
                script
                    .sessions
                    .iter_mut()
                    .find(|info| info.id == id)
                    .unwrap()
                    .title = title.into();
            });
            let full = full_id(&h, local, id);
            let caller = Arc::clone(&handler);
            let request_id = full.clone();
            let mut task = tokio::spawn(async move {
                caller
                    .handle(
                        origin,
                        "asker",
                        AgentVerb::Stop {
                            session_id: Some(request_id),
                        },
                    )
                    .await
            });
            let card = await_card_or_outcome(&h, &mut task).await;
            assert!(matches!(card.action, ApprovalAction::Stop { target }
                if target.id == full && target.title.as_deref() == Some(title)
                    && target.launch_kind == Some(ApprovalLaunchKind::Shell)));
            assert_eq!(
                answer_card(&h, "deny").await,
                axum::http::StatusCode::NO_CONTENT
            );
            assert!(matches!(
                task.await.unwrap(),
                AgentOutcome::Err {
                    kind: ErrorKind::Unauthorized,
                    ..
                }
            ));
        }

        let ended = full_id(&h, local, "zsh-target");
        let request_id = ended.clone();
        let caller = Arc::clone(&handler);
        let mut task = tokio::spawn(async move {
            caller
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Delete {
                        session_id: Some(request_id),
                        stop_if_running: false,
                    },
                )
                .await
        });
        let card = await_card_or_outcome(&h, &mut task).await;
        assert!(matches!(card.action, ApprovalAction::Delete {
                target,
                guard: DeleteGuard::NothingAlive,
                managed_checkout: Some(false),
            }
            if target.id == ended && target.title.as_deref() == Some("Ended shell")
                && target.launch_kind == Some(ApprovalLaunchKind::Shell)));
        assert_eq!(
            answer_card(&h, "deny").await,
            axum::http::StatusCode::NO_CONTENT
        );
        assert!(matches!(
            task.await.unwrap(),
            AgentOutcome::Err {
                kind: ErrorKind::Unauthorized,
                ..
            }
        ));

        // Lose the peer after routing to exercise a failed best-effort read.
        let key = SessionKey::new(local, "zsh-target");
        let (claim, client) = crate::sessions::route_active_session(&h.state, &key)
            .await
            .unwrap();
        h.fleet.take_down(local);
        tokio::time::timeout(RESPONDER_JOIN_BUDGET, client.closed())
            .await
            .expect("the routed client closed");
        let target = describe_stop_target(&h.state, &key, &claim.entry_uuid, &client).await;
        assert_eq!(target.id, ended);
        assert_eq!(target.title, None);
        assert_eq!(target.launch_kind, None);
    }

    /// Inherited spawn composes with current Settings even in a plain folder.
    /// Approval freezes the trust choice and the directory returned by the target for dispatch.
    #[farhelm_testtrace::test]
    async fn inherited_spawn_normalizes_trust_before_approval_and_dispatch() {
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection};
        for harness in [
            LaunchHarness::Claude,
            LaunchHarness::Codex,
            LaunchHarness::Muse,
            LaunchHarness::Pi,
            LaunchHarness::Antigravity,
        ] {
            for (enabled, managed, source_trust) in [
                (false, false, Some(true)),
                (false, true, Some(true)),
                (true, false, Some(true)),
                (true, true, Some(false)),
            ] {
                let selection = LaunchSelection {
                    custom_agent: None,
                    harness,
                    model: None,
                    effort: None,
                    // Pi offers only YOLO; the other harnesses exercise the
                    // guarded path. The fixture host permits Pi's offered mode.
                    permissions: harness.request_permission(Some(LaunchPermission::Guarded)),
                    permission_flags: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: source_trust,
                };
                let inherited = crate::launches::compile(selection.clone()).unwrap();
                assert_eq!(inherited.yolo(), Some(harness.offers_only_yolo()));
                let mut expected_selection = selection;
                expected_selection.workspace_trust = enabled.then_some(true);
                let expected = crate::launches::compile(expected_selection).unwrap();
                let (client_side, peer) = tokio::io::duplex(64 * 1024);
                let (seen, browsed) = spawn_create_responder_with_directory(
                    peer,
                    None,
                    None,
                    managed,
                    Some("/resolved-directory"),
                );
                let (h, _local, remote) =
                    creating_fleet(client_side, vec![session("asker", 1)]).await;
                h.store.set_agent_trust(harness, enabled).await.unwrap();
                h.store
                    .set_yolo_without_asking(remote, harness.offers_only_yolo())
                    .await
                    .unwrap();
                h.store
                    .set_commands_without_asking(remote, false)
                    .await
                    .unwrap();
                assert_eq!(
                    crate::launches::workspace_trust_enabled(
                        harness,
                        &h.store.resolve_checkout_config(None).await.unwrap()
                    ),
                    enabled,
                    "premise: the destination trust setting is installed"
                );
                assert!(seen.lock().unwrap().is_empty());
                assert!(browsed.lock().unwrap().is_empty());
                let _gui = h.manager.ui_seat().hold();
                let handler = HelmAgentRequests::for_state(&h.state);
                let origin = origin_of(&h, remote);
                let task = tokio::spawn(async move {
                    handler
                        .handle(
                            origin,
                            "asker",
                            AgentVerb::Create {
                                conversation: None,
                                host: None,
                                templates: Vec::new(),
                                edits: farhelm_proto::launcher::TemplateFields {
                                    destination: Some(
                                        farhelm_proto::launcher::TemplateDestination::Folder(
                                            "/target-directory".into(),
                                        ),
                                    ),
                                    ..Default::default()
                                },
                                intent_key: Some("inherited-trust".into()),
                                confirm_yolo: false,
                                spawn: Some(farhelm_proto::SpawnPlacement {
                                    inherit_agent: true,
                                    inherited_launch: Some(Box::new(inherited)),
                                }),
                            },
                        )
                        .await
                });
                let card = await_card(&h, &task).await;
                let ApprovalAction::Launch {
                    verb, launch, cwd, ..
                } = card.action
                else {
                    panic!("inherited spawn approval")
                };
                assert_eq!(verb, LaunchVerb::SpawnInherited);
                let expected_cwd = if enabled {
                    "/resolved-directory"
                } else {
                    "/target-directory"
                };
                assert_eq!(cwd, expected_cwd);
                assert_eq!(launch, expected, "approval must show destination trust");
                assert!(seen.lock().unwrap().is_empty(), "no create before Allow");
                h.store.set_agent_trust(harness, !enabled).await.unwrap();
                assert_eq!(
                    answer_card(&h, "allow").await,
                    axum::http::StatusCode::NO_CONTENT
                );
                let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
                    .await
                    .unwrap()
                    .unwrap();
                assert!(
                    matches!(
                        outcome,
                        AgentOutcome::Ok {
                            reply: AgentReply::Created { .. }
                        }
                    ),
                    "{outcome:?}"
                );
                let creates = seen.lock().unwrap();
                assert_eq!(creates.len(), 1);
                assert_eq!(creates[0].cwd, expected_cwd);
                assert_eq!(creates[0].launch.as_ref(), Some(&expected));
                assert_eq!(
                    creates[0].request_fingerprint, None,
                    "inherited retries use the normalized launch fingerprint"
                );
                assert_eq!(
                    *browsed.lock().unwrap(),
                    if enabled {
                        vec!["/target-directory".to_string()]
                    } else {
                        vec![]
                    }
                );
            }
        }
    }

    /// A malformed inherited trust segment must never reach dispatch. A host
    /// that asks before YOLO must reject the original forged command first;
    /// permitting YOLO leaves the trust normalizer's structural refusal.
    #[farhelm_testtrace::test]
    async fn inherited_spawn_checks_original_launch_before_trust_rewrite() {
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection, SessionLaunch};
        let mut inherited = crate::launches::compile(LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Guarded),
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: Some(true),
        })
        .unwrap();
        let SessionLaunch::Agent { start, .. } = &mut inherited else {
            panic!("agent")
        };
        *start = vec![
            "codex".into(),
            "--dangerously-bypass-approvals-and-sandbox".into(),
            "{farhelm_args}".into(),
        ];
        assert_ne!(
            inherited,
            crate::launches::compile(inherited.agent_selection().unwrap().clone()).unwrap(),
            "premise: safe-looking selection does not vouch for the inherited words"
        );
        for (allow_yolo, expected_kind) in [
            (false, ErrorKind::Unauthorized),
            (true, ErrorKind::InvalidRequest),
        ] {
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let (seen, browsed) = spawn_create_responder_with_membership(peer, None, None, false);
            let (h, _local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
            h.store
                .set_agent_trust(LaunchHarness::Codex, false)
                .await
                .unwrap();
            h.store
                .set_yolo_without_asking(remote, allow_yolo)
                .await
                .unwrap();
            let outcome = HelmAgentRequests::for_state(&h.state)
                .handle(
                    origin_of(&h, remote),
                    "asker",
                    AgentVerb::Create {
                        conversation: None,
                        host: None,
                        templates: Vec::new(),
                        edits: farhelm_proto::launcher::TemplateFields {
                            destination: Some(
                                farhelm_proto::launcher::TemplateDestination::Folder(
                                    "/target-directory".into(),
                                ),
                            ),
                            ..Default::default()
                        },
                        intent_key: None,
                        confirm_yolo: false,
                        spawn: Some(farhelm_proto::SpawnPlacement {
                            inherit_agent: true,
                            inherited_launch: Some(Box::new(inherited.clone())),
                        }),
                    },
                )
                .await;
            assert!(
                matches!(outcome, AgentOutcome::Err { kind, .. } if kind == expected_kind),
                "{outcome:?}"
            );
            assert!(
                seen.lock().unwrap().is_empty(),
                "refused launch must not dispatch"
            );
            assert!(
                browsed.lock().unwrap().is_empty(),
                "the off switch needs no browse"
            );
            assert!(h.state.approvals.list().is_empty());
        }
    }

    /// Spec: `farhelm spawn --inherit-agent`, as its supervisor relays it with
    /// the session's stored launch filled in, creates that launch on the
    /// asking session's own host, in the folder and with the title the CLI
    /// gave; one that also names a template is refused. An older no-flag
    /// launch is refused when that host asks before YOLO launches; changing
    /// the host to allow it does not add guarded flags to the inherited copy.
    ///
    /// Why: inheritance now goes through the helm so the user is asked, and
    /// R-D5BQ2 and R-FJYK7 keep `--inherit-agent` exclusive with every launch flag and
    /// on the asking host only.
    #[farhelm_testtrace::test]
    async fn an_inherited_spawn_creates_the_supplied_launch_on_its_own_host() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, _local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let inherited = farhelm_proto::SessionLaunch::Agent {
            custom_reporting: None,
            selection: farhelm_proto::LaunchSelection {
                custom_agent: None,
                permission_flags: None,
                harness: farhelm_proto::LaunchHarness::Claude,
                model: None,
                effort: None,
                permissions: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            },
            start: vec!["claude".into(), "{farhelm_args}".into()],
            resume: None,
        };
        let spawn = |templates: Vec<String>| AgentVerb::Create {
            conversation: None,
            host: None,
            templates,
            edits: farhelm_proto::launcher::TemplateFields {
                destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                    "/srv/child".to_string(),
                )),
                name: Some("child".to_string()),
                ..Default::default()
            },
            intent_key: None,
            confirm_yolo: false,
            spawn: Some(farhelm_proto::SpawnPlacement {
                inherit_agent: true,
                inherited_launch: Some(Box::new(inherited.clone())),
            }),
        };
        assert_eq!(
            inherited.yolo(),
            Some(true),
            "premise: the inherited launch predates guarded flags"
        );
        h.store
            .set_yolo_without_asking(remote, false)
            .await
            .unwrap();
        let refused = handler
            .handle(origin_of(&h, remote), "asker", spawn(Vec::new()))
            .await;
        assert!(
            matches!(
                refused,
                AgentOutcome::Err {
                    kind: ErrorKind::Unauthorized,
                    ..
                }
            ),
            "{refused:?}"
        );
        assert!(
            seen.lock().unwrap().is_empty(),
            "the refused inherit must dispatch no create"
        );
        assert!(h.state.approvals.list().is_empty());
        h.store.set_yolo_without_asking(remote, true).await.unwrap();
        let outcome = handler
            .handle(origin_of(&h, remote), "asker", spawn(Vec::new()))
            .await;
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "{outcome:?}"
        );
        {
            let seen = seen.lock().unwrap();
            assert_eq!(seen.len(), 1);
            assert_eq!(seen[0].launch.as_ref(), Some(&inherited));
            assert_eq!(seen[0].cwd, "/srv/child");
            assert_eq!(seen[0].title.as_deref(), Some("child"));
        }
        match handler
            .handle(origin_of(&h, remote), "asker", spawn(vec!["t".to_string()]))
            .await
        {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::InvalidRequest);
                assert!(message.contains("exclusive"), "{message}");
            }
            other => panic!("refused, got {other:?}"),
        }
        assert_eq!(seen.lock().unwrap().len(), 1);
    }

    /// An inheriting spawn copies an opaque stored prefix, so a guarded
    /// launch still needs a direct Allow despite the asking host's command
    /// shortcut. The card must show the exact inherited launch before the
    /// supervisor receives a create, and approval must preserve those words.
    #[farhelm_testtrace::test]
    async fn an_inherited_wrapper_forces_a_card_before_dispatch() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, _local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .set_yolo_without_asking(remote, false)
            .await
            .unwrap();
        let asking_host = h
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == remote)
            .expect("the requesting host exists");
        assert!(
            asking_host.commands_without_asking,
            "premise: an ordinary card would be skipped"
        );
        let _gui = h.state.manager.ui_seat().hold();
        let launch = copied_wrapped_claude_launch();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, remote);
        let inherited = launch.clone();
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Create {
                        conversation: None,
                        host: None,
                        templates: Vec::new(),
                        edits: farhelm_proto::launcher::TemplateFields {
                            destination: Some(
                                farhelm_proto::launcher::TemplateDestination::Folder(
                                    "/srv/child".to_string(),
                                ),
                            ),
                            ..Default::default()
                        },
                        intent_key: None,
                        confirm_yolo: false,
                        spawn: Some(farhelm_proto::SpawnPlacement {
                            inherit_agent: true,
                            inherited_launch: Some(Box::new(inherited)),
                        }),
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        match card.action {
            ApprovalAction::LaunchWithAgentWrapper {
                verb,
                launch: card_launch,
                ..
            } => {
                assert_eq!(verb, LaunchVerb::SpawnInherited);
                assert_eq!(card_launch, launch);
            }
            other => panic!("a forced inherited-wrapper card, got {other:?}"),
        }
        assert!(seen.lock().unwrap().is_empty(), "no create before Allow");
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        assert!(
            matches!(
                task.await.unwrap(),
                AgentOutcome::Ok {
                    reply: AgentReply::Created { .. }
                }
            ),
            "the direct Allow must release the inherited spawn"
        );
        let created = seen.lock().unwrap();
        assert_eq!(created.len(), 1);
        assert_eq!(created[0].launch.as_ref(), Some(&launch));
    }

    /// Spec: the agent YOLO rule is applied again when the user approves: a
    /// command launch carded while its target allowed YOLO launches is refused,
    /// and nothing is sent, if the target was set to ask before the answer.
    ///
    /// Why: R-KMZV5 has the helm judge the setting as it stands when the user
    /// approves; a launch carried out on the strength of a setting the user
    /// has since turned off would start what the host now says not to.
    #[farhelm_testtrace::test]
    async fn the_yolo_rule_is_applied_again_after_approval() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let (h, local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let asking = Arc::clone(&handler);
        let task = tokio::spawn(async move {
            asking
                .handle(
                    origin,
                    "asker",
                    command_create("user@builder", "/srv/w", "sh", None, None),
                )
                .await
        });
        await_card(&h, &task).await;
        h.store
            .set_yolo_without_asking(remote, false)
            .await
            .unwrap();
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        match task.await.unwrap() {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::Unauthorized);
                assert!(message.contains("may not start a YOLO launch"), "{message}");
            }
            other => panic!("refused, got {other:?}"),
        }
        assert!(seen.lock().unwrap().is_empty(), "nothing is sent");
    }

    /// Spec: an inheriting spawn is carded as one, showing the inherited
    /// launch; on a host that asks before YOLO launches, an inheriting spawn
    /// whose launch is a command launch is refused without a card.
    ///
    /// Why: `--inherit-agent` used to be answered by the session's own
    /// supervisor with nobody asked; it now goes through the same gate and
    /// the same agent YOLO rule as every other spawn (R-8C1PK).
    #[farhelm_testtrace::test]
    async fn an_inherited_spawn_is_carded_and_held_to_the_yolo_rule() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let _seen = spawn_create_responder(peer, None);
        let (h, _local, remote) = creating_fleet(client_side, vec![session("asker", 1)]).await;
        h.store
            .set_commands_without_asking(remote, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, remote);
        let spawn = || AgentVerb::Create {
            conversation: None,
            host: None,
            templates: Vec::new(),
            edits: farhelm_proto::launcher::TemplateFields {
                destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                    "/srv/child".to_string(),
                )),
                ..Default::default()
            },
            intent_key: None,
            confirm_yolo: false,
            spawn: Some(farhelm_proto::SpawnPlacement {
                inherit_agent: true,
                inherited_launch: Some(Box::new(farhelm_proto::SessionLaunch::plain_command(
                    "inherited-agent",
                ))),
            }),
        };
        let asking = Arc::clone(&handler);
        let task = tokio::spawn(async move { asking.handle(origin, "asker", spawn()).await });
        let card = await_card(&h, &task).await;
        match card.action {
            ApprovalAction::Launch { verb, launch, .. } => {
                assert_eq!(verb, LaunchVerb::SpawnInherited);
                assert_eq!(launch.display_command(), "inherited-agent");
            }
            other => panic!("a launch card, got {other:?}"),
        }
        assert_eq!(
            answer_card(&h, "deny").await,
            axum::http::StatusCode::NO_CONTENT
        );
        task.await.unwrap();

        h.store
            .set_yolo_without_asking(remote, false)
            .await
            .unwrap();
        match handler.handle(origin, "asker", spawn()).await {
            AgentOutcome::Err { kind, .. } => assert_eq!(kind, ErrorKind::Unauthorized),
            other => panic!("refused, got {other:?}"),
        }
        assert!(
            h.state.approvals.list().is_empty(),
            "no card for a refused launch"
        );
    }

    // -----------------------------------------------------------------
    // Template writes (R-XNJQT)
    // -----------------------------------------------------------------

    fn template_fields(command: &str) -> farhelm_proto::launcher::TemplateFields {
        farhelm_proto::launcher::TemplateFields {
            kind: Some(farhelm_proto::launcher::LauncherKind::Command),
            command: Some(command.to_string()),
            yolo: Some(false),
            ..Default::default()
        }
    }

    /// A shortcut move must name its former holder, and a clear must belong
    /// to the edited template. Keys may still select partial templates.
    ///
    /// This keeps the card's account of a move tied to the preference
    /// snapshot that the write transaction later compares. An agent should
    /// not get a successful empty clear or take ⚡ with an unusable template.
    /// A previously marked template that fails the active-kind rule can still
    /// clear its own mark, so the stricter rule does not trap an old assignment.
    #[test]
    fn shortcut_edits_obey_the_template_and_binding_rules() {
        use farhelm_proto::launcher::{LauncherKind, TemplateFields};

        let before = TemplateBindings {
            quick_launch: Some("old".into()),
            keys: [("1".into(), "old".into()), ("2".into(), "new".into())]
                .into_iter()
                .collect(),
        };
        let edit = TemplateShortcutEdit {
            quick_launch: Some(true),
            key: Some(TemplateKeyEdit::Set("1".into())),
        };
        let (after, card) =
            apply_template_shortcuts("new", &template_fields("run"), &edit, false, &before)
                .unwrap();
        assert_eq!(after.quick_launch.as_deref(), Some("new"));
        assert_eq!(after.keys.get("1").map(String::as_str), Some("new"));
        assert_eq!(after.keys.len(), 1, "the old key on new was replaced");
        let card = card.unwrap();
        assert_eq!(
            card.quick_launch,
            Some(QuickLaunchCard::Set {
                moved_from: Some("old".into())
            })
        );
        assert_eq!(
            card.key,
            Some(TemplateKeyCard::Set {
                key: "1".into(),
                replaced_key: Some("2".into()),
                moved_from: Some("old".into()),
            })
        );

        let partial = TemplateFields::default();
        assert!(
            apply_template_shortcuts(
                "partial",
                &partial,
                &TemplateShortcutEdit {
                    key: Some(TemplateKeyEdit::Set("0".into())),
                    ..Default::default()
                },
                true,
                &before,
            )
            .is_ok()
        );
        assert_eq!(
            apply_template_shortcuts(
                "partial",
                &partial,
                &TemplateShortcutEdit {
                    quick_launch: Some(true),
                    ..Default::default()
                },
                true,
                &before,
            )
            .unwrap_err(),
            "⚡ needs a built-in or registered custom agent for an agent launch, or a nonblank command for a command launch"
        );
        let empty_command_with_agent = TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(farhelm_proto::LaunchHarness::Codex),
            command: Some(" \t".into()),
            ..Default::default()
        };
        assert_eq!(
            apply_template_shortcuts("new", &empty_command_with_agent, &edit, false, &before,)
                .unwrap_err(),
            "⚡ needs a built-in or registered custom agent for an agent launch, or a nonblank command for a command launch"
        );
        let already_marked = TemplateBindings {
            quick_launch: Some("new".into()),
            keys: Default::default(),
        };
        assert!(
            apply_template_shortcuts(
                "new",
                &partial,
                &TemplateShortcutEdit::default(),
                false,
                &already_marked,
            )
            .unwrap_err()
            .contains("nonblank command")
        );
        let (cleared, card) = apply_template_shortcuts(
            "new",
            &empty_command_with_agent,
            &TemplateShortcutEdit {
                quick_launch: Some(false),
                ..Default::default()
            },
            false,
            &already_marked,
        )
        .unwrap();
        assert_eq!(cleared.quick_launch, None);
        assert_eq!(card.unwrap().quick_launch, Some(QuickLaunchCard::Clear));
        assert!(
            apply_template_shortcuts(
                "new",
                &partial,
                &TemplateShortcutEdit {
                    quick_launch: Some(false),
                    ..Default::default()
                },
                false,
                &before,
            )
            .unwrap_err()
            .contains("old")
        );
        assert!(
            apply_template_shortcuts(
                "partial",
                &partial,
                &TemplateShortcutEdit {
                    key: Some(TemplateKeyEdit::Clear),
                    ..Default::default()
                },
                false,
                &before,
            )
            .unwrap_err()
            .contains("holds none")
        );
    }

    /// An agent type alone must keep its meaning when applied from the command
    /// tab; beside command fields it instead declares the command's agent.
    /// A command choice without an agent also pins the command tab, so a
    /// YOLO- or resume-only template can switch away from the agent tab.
    /// Explicit kinds stay authoritative; common placement edits remain
    /// usable under either launch kind.
    #[test]
    fn template_create_infers_kind_without_reinterpreting_command_agents() {
        use farhelm_proto::launcher::{LauncherKind, TemplateFields};
        let agent = TemplateFields {
            agent: Some(farhelm_proto::LaunchHarness::Claude),
            ..Default::default()
        };
        assert_eq!(
            with_launch_kind(agent.clone()).kind,
            Some(LauncherKind::Agent)
        );
        let explicit = TemplateFields {
            kind: Some(LauncherKind::Command),
            ..agent.clone()
        };
        assert_eq!(with_launch_kind(explicit.clone()), explicit);
        for fields in [
            TemplateFields {
                command: Some("claude {farhelm_args}".into()),
                ..agent.clone()
            },
            TemplateFields {
                yolo: Some(false),
                ..agent.clone()
            },
            TemplateFields {
                resume_command: Some(None),
                ..agent
            },
            TemplateFields {
                yolo: Some(false),
                ..Default::default()
            },
            TemplateFields {
                resume_command: Some(Some("resume {conversation}".into())),
                ..Default::default()
            },
        ] {
            let inferred = with_launch_kind(fields.clone());
            assert_eq!(inferred.kind, Some(LauncherKind::Command));
            assert_eq!(
                inferred,
                TemplateFields {
                    kind: Some(LauncherKind::Command),
                    ..fields
                }
            );
        }
        let placement = TemplateFields {
            name: Some("review".into()),
            ..Default::default()
        };
        assert_eq!(with_launch_kind(placement.clone()), placement);
    }

    /// Old trust values must not create a launch-kind constraint or survive
    /// an agent's sparse edit. The old definition remains available unchanged
    /// for the approval precondition while only the outgoing fields lose trust.
    #[test]
    fn agent_template_helpers_drop_legacy_trust_before_kind_checks() {
        use farhelm_proto::launcher::{LauncherKind, TemplateFields};
        for trust in [
            serde_json::json!(true),
            serde_json::json!(false),
            serde_json::Value::Null,
        ] {
            let legacy: TemplateFields =
                serde_json::from_value(serde_json::json!({"workspace_trust":trust})).unwrap();
            assert_eq!(legacy.workspace_trust, Some(trust.as_bool()));
            assert_eq!(with_launch_kind(legacy.clone()), TemplateFields::default());
            let command = TemplateFields {
                command: Some("echo review".into()),
                yolo: Some(false),
                ..legacy.clone()
            };
            let normalized = with_launch_kind(command.clone());
            assert_eq!(normalized.workspace_trust, None);
            assert_eq!(normalized.kind, Some(LauncherKind::Command));
            assert!(!mixes_launch_kinds(&normalized));
            let edited = merge_template_fields(
                command.clone(),
                TemplateFields {
                    name: Some("review".into()),
                    ..legacy
                },
                Default::default(),
            );
            assert_eq!(edited.workspace_trust, None);
            assert_eq!(edited.name.as_deref(), Some("review"));
            assert_eq!(edited.command, command.command);
            assert!(!mixes_launch_kinds(&edited));
            assert_eq!(
                command.workspace_trust,
                Some(trust.as_bool()),
                "the raw old value is still suitable for the conditional write"
            );
        }
    }

    /// Agent creates follow the new-name rule: one word, without a separator,
    /// which the app itself could not address in a path (R-G1759). Editing a
    /// stored name that breaks it must stay possible. Keeping this at the verb
    /// boundary also leaves the store available for legacy saves and GUI
    /// delete undo.
    #[farhelm_testtrace::test]
    async fn agent_template_create_refuses_whitespace_but_edit_preserves_legacy_names() {
        use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};
        let (h, local, _remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        for (name, refused) in [
            ("new name", "cannot contain whitespace"),
            ("new\u{a0}name", "cannot contain whitespace"),
            ("new/name", "cannot contain / or \\"),
            ("new\\name", "cannot contain / or \\"),
        ] {
            let outcome = handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::TemplateCreate {
                        shortcuts: Default::default(),
                        name: name.into(),
                        fields: TemplateFields::default(),
                        host: None,
                    },
                )
                .await;
            match outcome {
                AgentOutcome::Err {
                    kind: ErrorKind::InvalidRequest,
                    message,
                } => {
                    assert!(message.contains(refused), "{message}");
                }
                other => panic!("expected a name refusal, got {other:?}"),
            }
            assert!(
                h.store
                    .launch_templates()
                    .await
                    .unwrap()
                    .iter()
                    .all(|t| t.name != name)
            );
        }
        for name in ["old name", "old/name"] {
            h.store
                .put_launch_template(LaunchTemplate {
                    name: name.into(),
                    fields: TemplateFields::default(),
                })
                .await
                .unwrap();
            assert!(
                h.store
                    .launch_templates()
                    .await
                    .unwrap()
                    .iter()
                    .any(|t| t.name == name)
            );
            let edited = handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::TemplateEdit {
                        clear: Default::default(),
                        shortcuts: Default::default(),
                        name: name.into(),
                        host: None,
                        fields: TemplateFields {
                            name: Some("review".into()),
                            ..Default::default()
                        },
                    },
                )
                .await;
            match edited {
                AgentOutcome::Ok {
                    reply: AgentReply::TemplateWritten { template },
                } => {
                    assert_eq!(template.name, name);
                    assert_eq!(template.fields.name.as_deref(), Some("review"));
                }
                other => panic!("legacy edit refused: {other:?}"),
            }
        }
    }

    /// Remove the fixture's standing grant so a valid write would ask.
    /// Each request helper holds the window seat for its whole request.
    async fn template_fleet() -> (Harness, AgentOrigin) {
        let (h, local, _remote) = two_host_fleet().await;
        assert!(
            h.store
                .set_commands_without_asking(local, false)
                .await
                .unwrap()
        );
        let origin = origin_of(&h, local);
        (h, origin)
    }

    /// Require one refusal with every expected remedy and no approval or
    /// store change. Nobody answers a card here, so bound the wait too.
    async fn refused_template_write(
        h: &Harness,
        origin: AgentOrigin,
        verb: AgentVerb,
        expected: &[&str],
    ) -> String {
        let _gui = h.state.manager.ui_seat().hold();
        let before = h.store.launch_templates().await.unwrap();
        let handler = HelmAgentRequests::for_state(&h.state);
        let outcome = tokio::time::timeout(
            std::time::Duration::from_secs(20),
            handler.handle(origin, "local-live", verb),
        )
        .await
        .unwrap_or_else(|_| {
            panic!(
                "write did not finish, cards: {:?}",
                h.state.approvals.list()
            )
        });
        assert!(h.state.approvals.list().is_empty());
        assert_eq!(h.store.launch_templates().await.unwrap(), before);
        let AgentOutcome::Err {
            kind: ErrorKind::InvalidRequest,
            message,
        } = outcome
        else {
            panic!("expected an invalid template refusal, got {outcome:?}");
        };
        for &part in expected {
            assert!(message.contains(part), "missing {part:?} in {message}");
        }
        message
    }

    /// Require the card and the subsequent write to agree on the whole
    /// result, including any saved fields the request left alone.
    async fn approve_template_write(
        h: &Harness,
        origin: AgentOrigin,
        verb: AgentVerb,
        expected: farhelm_proto::launcher::TemplateFields,
    ) {
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let mut task =
            tokio::spawn(async move { handler.handle(origin, "local-live", verb).await });
        let card = await_card_or_outcome(h, &mut task).await;
        let ApprovalAction::TemplateWrite { fields, name, .. } = card.action else {
            panic!("expected a template write card, got {:?}", card.action);
        };
        assert_eq!(fields, expected);
        assert_eq!(
            answer_card(h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = task.await.unwrap();
        assert!(
            matches!(
                outcome,
                AgentOutcome::Ok {
                    reply: AgentReply::TemplateWritten { .. }
                }
            ),
            "{outcome:?}"
        );
        assert_eq!(
            find_template(&h.state, &name)
                .await
                .unwrap()
                .unwrap()
                .fields,
            expected
        );
    }

    /// A field edit with no shortcut or host changes, so any change on
    /// the approval card must come from the fields or their clears.
    fn edit_template(
        name: &str,
        fields: farhelm_proto::launcher::TemplateFields,
        clear: TemplateFieldClear,
    ) -> AgentVerb {
        AgentVerb::TemplateEdit {
            name: name.into(),
            fields,
            clear,
            shortcuts: Default::default(),
            host: None,
        }
    }

    /// A create must explain all incompatible choices before asking the
    /// user. A mistyped effort should get the choices for that model,
    /// since the CLI accepts free text for custom agents.
    /// Only edits can clear fields. Partial templates and unknown
    /// model IDs remain useful for stacking and must still save.
    #[farhelm_testtrace::test]
    async fn agent_template_creates_report_all_bad_values_before_approval() {
        use farhelm_proto::launcher::{LauncherKind, TemplateDestination::Folder, TemplateFields};
        use farhelm_proto::{LaunchHarness, LaunchPermission};
        let (h, origin) = template_fleet().await;
        let create = |fields| AgentVerb::TemplateCreate {
            name: "new".into(),
            fields,
            shortcuts: Default::default(),
            host: None,
        };
        let shell = TemplateFields {
            agent: Some(LaunchHarness::Bash),
            model: Some(None),
            effort: Some(None),
            permissions: Some(None),
            prompt: Some("review".into()),
            destination: Some(Folder(".".into())),
            ..Default::default()
        };
        let message = refused_template_write(
            &h,
            origin,
            create(shell),
            &[
                "omit --model",
                "omit --effort",
                "omit --permissions",
                "omit --prompt",
                "--cwd",
                "~/",
            ],
        )
        .await;
        assert!(!message.contains("--clear-"), "{message}");
        let typo = TemplateFields {
            agent: Some(LaunchHarness::Codex),
            model: Some(Some("gpt-6.2-sol".into())),
            effort: Some(Some(farhelm_proto::LaunchEffortValue::Custom("hgh".into()))),
            ..Default::default()
        };
        refused_template_write(
            &h,
            origin,
            create(typo),
            &["low, medium, high. Otherwise omit --effort"],
        )
        .await;
        for (agent, mode) in [
            (LaunchHarness::Pi, LaunchPermission::Yolo),
            (LaunchHarness::Codex, LaunchPermission::Chat),
        ] {
            let fields = TemplateFields {
                agent: Some(agent),
                permissions: Some(Some(mode)),
                ..Default::default()
            };
            refused_template_write(&h, origin, create(fields), &["omit --permissions"]).await;
        }
        for (agent, model, why) in [
            (Some(LaunchHarness::Claude), " gpt-6.2-sol ", "Codex"),
            (None, "two words", "whitespace"),
            (None, "  ", "nonblank"),
        ] {
            let fields = TemplateFields {
                agent,
                model: Some(Some(model.into())),
                ..Default::default()
            };
            refused_template_write(&h, origin, create(fields), &["omit --model", why]).await;
        }
        for (path, why) in [
            ("work", "~/"),
            ("~user/work", "does not support ~user"),
            ("", "empty"),
        ] {
            let fields = TemplateFields {
                destination: Some(Folder(path.into())),
                ..Default::default()
            };
            refused_template_write(&h, origin, create(fields), &["--cwd", why]).await;
        }
        let partial = TemplateFields {
            model: Some(Some(" future-id ".into())),
            ..Default::default()
        };
        approve_template_write(
            &h,
            origin,
            create(partial),
            TemplateFields {
                kind: Some(LauncherKind::Agent),
                model: Some(Some("future-id".into())),
                ..Default::default()
            },
        )
        .await;
    }

    /// A shortcut edit still writes the whole template. A switch to or
    /// from a registered agent must name every retained choice that no
    /// longer fits, even when the shape check would stop at the first.
    #[farhelm_testtrace::test]
    async fn agent_template_edits_check_retained_fields_before_approval() {
        use farhelm_proto::launcher::{TemplateDestination::Folder, TemplateFields};
        use farhelm_proto::{LaunchEffortValue, LaunchHarness};
        let (h, origin) = template_fleet().await;
        let registration = crate::custom_agents::create(
            axum::extract::State(h.state.clone()),
            axum::Json(farhelm_proto::custom_agents::CustomAgent {
                id: "review-code".into(),
                display_name: "Review Code".into(),
                command: "review-code-wrapper".into(),
                supports_resumption: true,
                supports_reporting: false,
            }),
        )
        .await;
        assert_eq!(registration.status(), axum::http::StatusCode::CREATED);
        let custom = TemplateFields {
            agent: Some(LaunchHarness::Custom),
            custom_agent: Some(Some("review-code".into())),
            ..Default::default()
        };
        put_template(
            &h,
            "legacy",
            TemplateFields {
                effort: Some(Some(LaunchEffortValue::Custom("long_run".into()))),
                model: Some(Some("model".into())),
                destination: Some(Folder("relative".into())),
                ..custom.clone()
            },
        )
        .await;
        let shortcuts = AgentVerb::TemplateEdit {
            name: "legacy".into(),
            fields: Default::default(),
            host: None,
            clear: Default::default(),
            shortcuts: TemplateShortcutEdit {
                key: Some(TemplateKeyEdit::Set("1".into())),
                ..Default::default()
            },
        };
        refused_template_write(&h, origin, shortcuts, &["--cwd", "~/"]).await;
        let switch = TemplateFields {
            agent: Some(LaunchHarness::GrokBuild),
            ..Default::default()
        };
        refused_template_write(
            &h,
            origin,
            edit_template("legacy", switch, Default::default()),
            &["--clear-effort", "--clear-model", "--cwd", "~/"],
        )
        .await;
        put_template(
            &h,
            "built-in",
            TemplateFields {
                agent: Some(LaunchHarness::Codex),
                model: Some(Some("gpt-6.2-sol".into())),
                ..Default::default()
            },
        )
        .await;
        refused_template_write(
            &h,
            origin,
            edit_template("built-in", custom, Default::default()),
            &["--clear-model", "lowercase"],
        )
        .await;
    }

    /// Clearing the last agent-only choice must not smuggle a command
    /// into a kindless agent template. For an existing mixed template,
    /// the refusal should name the clear that preserves its unseen command.
    #[farhelm_testtrace::test]
    async fn clearing_agent_choices_cannot_switch_a_templates_launch_kind() {
        use farhelm_proto::launcher::TemplateFields;
        let (h, origin) = template_fleet().await;
        let agent = TemplateFields {
            model: Some(Some("model".into())),
            ..Default::default()
        };
        put_template(&h, "agent", agent.clone()).await;
        let clear = || TemplateFieldClear {
            model: true,
            ..Default::default()
        };
        let command = TemplateFields {
            yolo: Some(true),
            ..template_fields("c")
        };
        refused_template_write(
            &h,
            origin,
            edit_template("agent", command.clone(), clear()),
            &["launch kind"],
        )
        .await;
        put_template(
            &h,
            "mixed",
            TemplateFields {
                model: agent.model,
                ..command.clone()
            },
        )
        .await;
        let title = TemplateFields {
            name: Some("renamed".into()),
            ..Default::default()
        };
        let refusal = refused_template_write(
            &h,
            origin,
            edit_template("mixed", title, Default::default()),
            &["--clear-model"],
        )
        .await;
        assert!(!refusal.contains("delete"), "{refusal}");
        approve_template_write(
            &h,
            origin,
            edit_template("mixed", Default::default(), clear()),
            command,
        )
        .await;
    }

    /// A legacy template keeps its missing kind and still accepts an
    /// unrelated edit. Trimming its model must reach both card and store
    /// without changing the raw precondition. Switching agents must not
    /// discard an incompatible model or Custom permissions on the user's
    /// behalf. Clearing permissions must also remove the old agent's flags.
    #[farhelm_testtrace::test]
    async fn agent_template_edits_clear_only_the_requested_choices() {
        use farhelm_proto::launcher::TemplateFields;
        use farhelm_proto::{LaunchHarness, LaunchPermission};
        let (h, origin) = template_fleet().await;
        let old = TemplateFields {
            agent: Some(LaunchHarness::Codex),
            model: Some(Some(" gpt-6.2-sol ".into())),
            effort: Some(None),
            permissions: Some(Some(LaunchPermission::Custom)),
            permission_flags: Some(vec!["--trust".into()]),
            prompt: Some("review".into()),
            ..Default::default()
        };
        put_template(&h, "legacy", old.clone()).await;
        assert_eq!(
            find_template(&h.state, "legacy")
                .await
                .unwrap()
                .unwrap()
                .fields,
            old,
            "the store must still hold the untrimmed model before the edit"
        );
        let title = TemplateFields {
            name: Some("renamed".into()),
            ..Default::default()
        };
        let trimmed = TemplateFields {
            model: Some(Some("gpt-6.2-sol".into())),
            name: title.name.clone(),
            ..old
        };
        approve_template_write(
            &h,
            origin,
            edit_template("legacy", title.clone(), Default::default()),
            trimmed.clone(),
        )
        .await;
        let goose = TemplateFields {
            agent: Some(LaunchHarness::Goose),
            ..Default::default()
        };
        refused_template_write(
            &h,
            origin,
            edit_template("legacy", goose, Default::default()),
            &["--clear-permissions", "--clear-prompt"],
        )
        .await;
        let switch = TemplateFields {
            agent: Some(LaunchHarness::Claude),
            ..Default::default()
        };
        refused_template_write(
            &h,
            origin,
            edit_template("legacy", switch.clone(), Default::default()),
            &["--clear-model", "Codex"],
        )
        .await;
        let clear_model = TemplateFieldClear {
            model: true,
            ..Default::default()
        };
        let switched = TemplateFields {
            model: None,
            agent: switch.agent,
            ..trimmed
        };
        approve_template_write(
            &h,
            origin,
            edit_template("legacy", switch.clone(), clear_model),
            switched,
        )
        .await;
        let rest = TemplateFieldClear {
            effort: true,
            permissions: true,
            prompt: true,
            ..Default::default()
        };
        approve_template_write(
            &h,
            origin,
            edit_template("legacy", Default::default(), rest),
            TemplateFields {
                agent: switch.agent,
                ..title
            },
        )
        .await;
    }

    /// A peer can bypass clap. Even a reset is a setting, so accepting
    /// it alongside a clear would leave the intended result ambiguous.
    #[farhelm_testtrace::test]
    async fn agent_template_edits_refuse_setting_and_clearing_the_same_field() {
        use farhelm_proto::launcher::TemplateFields;
        let (h, origin) = template_fleet().await;
        put_template(&h, "t", TemplateFields::default()).await;
        let fields = TemplateFields {
            model: Some(None),
            effort: Some(None),
            permissions: Some(None),
            prompt: Some("review".into()),
            ..Default::default()
        };
        for (flag, clear) in [
            (
                "--clear-model",
                TemplateFieldClear {
                    model: true,
                    ..Default::default()
                },
            ),
            (
                "--clear-effort",
                TemplateFieldClear {
                    effort: true,
                    ..Default::default()
                },
            ),
            (
                "--clear-permissions",
                TemplateFieldClear {
                    permissions: true,
                    ..Default::default()
                },
            ),
            (
                "--clear-prompt",
                TemplateFieldClear {
                    prompt: true,
                    ..Default::default()
                },
            ),
        ] {
            refused_template_write(
                &h,
                origin,
                edit_template("t", fields.clone(), clear),
                &[flag, "either"],
            )
            .await;
        }
    }

    /// Why: `farhelm agent template create --command ... --agent antigravity-acp` used to pass every check, put an
    /// approval card in front of the user and store a template that application refuses on every use (R-MDN9D,
    /// R-YHNGN). Specified: with approval required and the desktop app attached, a create declaring
    /// Antigravity (Farhelm) or Bash beside a command, and an edit adding Antigravity (Farhelm) to a stored command
    /// template, are refused as invalid requests in application's words, with no card shown and the store unchanged.
    #[farhelm_testtrace::test]
    async fn agent_template_writes_refuse_an_undeclarable_command_agent_before_any_card() {
        use farhelm_proto::LaunchHarness;
        use farhelm_proto::launcher::{LaunchTemplate, LauncherKind, TemplateFields};
        let (h, origin) = template_fleet().await;
        let stored = LaunchTemplate {
            name: "tool".into(),
            fields: TemplateFields {
                kind: Some(LauncherKind::Command),
                agent: Some(LaunchHarness::Codex),
                command: Some("tool {farhelm_args}".into()),
                ..Default::default()
            },
        };
        h.store.put_launch_template(stored.clone()).await.unwrap();
        assert_eq!(h.store.launch_templates().await.unwrap(), [stored]);
        let command = |agent| TemplateFields {
            agent: Some(agent),
            command: Some("tool {farhelm_args}".into()),
            yolo: Some(true),
            ..Default::default()
        };
        let writes = [
            (
                AgentVerb::TemplateCreate {
                    shortcuts: Default::default(),
                    name: "acp".into(),
                    fields: command(LaunchHarness::AntigravityAcp),
                    host: None,
                },
                "Antigravity (Farhelm) runs only as an agent launch. Choose it on the Agent tab.",
            ),
            (
                AgentVerb::TemplateCreate {
                    shortcuts: Default::default(),
                    name: "shell".into(),
                    fields: command(LaunchHarness::Bash),
                    host: None,
                },
                "Bash and Zsh are shell session types. Choose one on the Agent tab.",
            ),
            (
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    shortcuts: Default::default(),
                    name: "tool".into(),
                    host: None,
                    fields: TemplateFields {
                        agent: Some(LaunchHarness::AntigravityAcp),
                        ..Default::default()
                    },
                },
                "Antigravity (Farhelm) runs only as an agent launch. Choose it on the Agent tab.",
            ),
        ];
        for (verb, reason) in writes {
            refused_template_write(&h, origin, verb, &[reason]).await;
        }
    }

    /// Both agent write verbs accept the old wire grammar without reviving
    /// trust. Editing a historical command template must also pass kind
    /// validation and compare against its unnormalized stored definition.
    #[farhelm_testtrace::test]
    async fn agent_template_writes_accept_and_drop_legacy_trust() {
        use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};
        let (h, local, _remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        for (index, trust) in [
            serde_json::json!(true),
            serde_json::json!(false),
            serde_json::Value::Null,
        ]
        .into_iter()
        .enumerate()
        {
            let fields: TemplateFields = serde_json::from_value(serde_json::json!({
                "command":"echo historical", "yolo":false, "workspace_trust":trust
            }))
            .unwrap();
            assert_eq!(fields.workspace_trust, Some(trust.as_bool()));
            let created_name = format!("created-{index}");
            let created = handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::TemplateCreate {
                        shortcuts: Default::default(),
                        name: created_name.clone(),
                        fields: fields.clone(),
                        host: None,
                    },
                )
                .await;
            match created {
                AgentOutcome::Ok {
                    reply: AgentReply::TemplateWritten { template },
                } => assert_eq!(template.fields.workspace_trust, None),
                other => panic!("legacy create accepted, got {other:?}"),
            }
            let old_name = format!("historical-{index}");
            h.store
                .put_launch_template(LaunchTemplate {
                    name: old_name.clone(),
                    fields: fields.clone(),
                })
                .await
                .unwrap();
            assert_eq!(
                h.store
                    .launch_templates()
                    .await
                    .unwrap()
                    .into_iter()
                    .find(|t| t.name == old_name)
                    .unwrap()
                    .fields,
                fields,
                "premise: old stored data still contains trust"
            );
            let edited = handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::TemplateEdit {
                        clear: Default::default(),
                        shortcuts: Default::default(),
                        name: old_name.clone(),
                        fields: TemplateFields {
                            name: Some("review".into()),
                            ..Default::default()
                        },
                        host: None,
                    },
                )
                .await;
            match edited {
                AgentOutcome::Ok {
                    reply: AgentReply::TemplateWritten { template },
                } => assert_eq!(template.fields.workspace_trust, None),
                other => panic!("legacy edit accepted, got {other:?}"),
            }
            let saved = h.store.launch_templates().await.unwrap();
            for name in [&created_name, &old_name] {
                let fields = &saved
                    .iter()
                    .find(|template| &template.name == name)
                    .unwrap()
                    .fields;
                assert_eq!(fields.workspace_trust, None);
                assert_eq!(fields.command.as_deref(), Some("echo historical"));
            }
        }
    }

    /// A title-only edit preserves Fixed, while a kind-only edit changes an
    /// existing name and Base normalizes out of storage and the write reply.
    /// Validating after merge matters: an edit may rely on the saved name,
    /// but a create or edit with no name must never store an orphan policy.
    #[farhelm_testtrace::test]
    async fn template_name_kind_edits_preserve_omission_and_validate_the_merged_name() {
        use farhelm_proto::launcher::{TemplateFields, TemplateNameKind};
        let (h, local, _remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let ask = |verb| {
            let handler = Arc::clone(&handler);
            async move { handler.handle(origin, "local-live", verb).await }
        };
        let created = ask(AgentVerb::TemplateCreate {
            name: "named".into(),
            fields: TemplateFields {
                name: Some("review".into()),
                name_kind: Some(TemplateNameKind::Fixed),
                ..Default::default()
            },
            host: None,
            shortcuts: Default::default(),
        })
        .await;
        assert!(matches!(created, AgentOutcome::Ok { .. }), "{created:?}");
        for (name, kind, expected_kind) in [
            (Some("renamed"), None, Some(TemplateNameKind::Fixed)),
            (None, Some(TemplateNameKind::Base), None),
            (
                None,
                Some(TemplateNameKind::Fixed),
                Some(TemplateNameKind::Fixed),
            ),
        ] {
            let outcome = ask(AgentVerb::TemplateEdit {
                clear: Default::default(),
                name: "named".into(),
                fields: TemplateFields {
                    name: name.map(str::to_string),
                    name_kind: kind,
                    ..Default::default()
                },
                host: None,
                shortcuts: Default::default(),
            })
            .await;
            let AgentOutcome::Ok {
                reply: AgentReply::TemplateWritten { template },
            } = outcome
            else {
                panic!("edit: {outcome:?}")
            };
            assert_eq!(template.fields.name.as_deref(), Some("renamed"));
            assert_eq!(template.fields.name_kind, expected_kind);
            let saved = h.store.launch_templates().await.unwrap();
            let saved = saved
                .iter()
                .find(|template| template.name == "named")
                .unwrap();
            assert_eq!(saved.fields.name.as_deref(), Some("renamed"));
            assert_eq!(saved.fields.name_kind, expected_kind);
        }

        let nameless = ask(AgentVerb::TemplateCreate {
            name: "nameless".into(),
            fields: TemplateFields {
                agent: Some(farhelm_proto::LaunchHarness::Codex),
                ..Default::default()
            },
            host: None,
            shortcuts: Default::default(),
        })
        .await;
        assert!(matches!(nameless, AgentOutcome::Ok { .. }), "{nameless:?}");
        for kind in [TemplateNameKind::Base, TemplateNameKind::Fixed] {
            let fields = TemplateFields {
                name_kind: Some(kind),
                ..Default::default()
            };
            for verb in [
                AgentVerb::TemplateCreate {
                    name: "orphan".into(),
                    fields: fields.clone(),
                    host: None,
                    shortcuts: Default::default(),
                },
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    name: "nameless".into(),
                    fields,
                    host: None,
                    shortcuts: Default::default(),
                },
            ] {
                let outcome = ask(verb).await;
                assert!(
                    matches!(&outcome, AgentOutcome::Err { kind: ErrorKind::InvalidRequest, message } if message.contains("name kind needs a session name")),
                    "{outcome:?}"
                );
            }
        }
        let saved = h.store.launch_templates().await.unwrap();
        assert_eq!(saved.len(), 2, "refused creates write nothing");
        assert_eq!(
            saved
                .iter()
                .find(|template| template.name == "nameless")
                .unwrap()
                .fields
                .name_kind,
            None
        );
    }

    /// Spec: `template create` stores the template with its host written as
    /// that host's install identity and refuses a taken name; `template edit`
    /// sets only the fields it is given, keeping the command text the agent
    /// never saw; `template delete` removes it; a template naming its host
    /// directly is refused; a managed-checkout destination is stored and can
    /// be changed without dropping the unseen command. An agent-type-only
    /// create pins the agent kind, so a later command edit is refused rather
    /// than reinterpreting the template as a different launch.
    ///
    /// Why: these are R-62JFN's and R-FVC4K's template verbs for agents. An edit that
    /// replaced the whole template would silently drop command text the
    /// listing withholds, and a template whose host field an agent could set
    /// itself could pin launches to an install the helm never resolved.
    #[farhelm_testtrace::test]
    async fn template_writes_create_merge_and_delete() {
        let (h, local, _remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let ask = |verb| {
            let handler = Arc::clone(&handler);
            async move { handler.handle(origin, "local-live", verb).await }
        };
        let created = ask(AgentVerb::TemplateCreate {
            shortcuts: Default::default(),
            name: "t".to_string(),
            fields: template_fields("secret-tool --go"),
            host: Some("this machine".to_string()),
        })
        .await;
        match created {
            AgentOutcome::Ok {
                reply: AgentReply::TemplateWritten { template },
            } => {
                assert!(template.sets_command);
                assert_eq!(
                    template.fields.command, None,
                    "the reply withholds command text"
                );
                assert_eq!(template.host_name.as_deref(), Some("this machine"));
            }
            other => panic!("created, got {other:?}"),
        }
        let stored = h.store.launch_templates().await.unwrap();
        assert_eq!(stored[0].fields.host.as_deref(), Some("identity-local"));

        let checkout = farhelm_proto::launcher::TemplateDestination::Github("o/r".into());
        let created_checkout = ask(AgentVerb::TemplateCreate {
            shortcuts: Default::default(),
            name: "checkout".into(),
            fields: farhelm_proto::launcher::TemplateFields {
                destination: Some(checkout.clone()),
                ..template_fields("checkout-command")
            },
            host: None,
        })
        .await;
        assert!(
            matches!(created_checkout, AgentOutcome::Ok { .. }),
            "{created_checkout:?}"
        );
        let edited_checkout = ask(AgentVerb::TemplateEdit {
            clear: Default::default(),
            shortcuts: Default::default(),
            name: "checkout".into(),
            fields: farhelm_proto::launcher::TemplateFields {
                destination: Some(farhelm_proto::launcher::TemplateDestination::Github(
                    "o/next".into(),
                )),
                ..Default::default()
            },
            host: None,
        })
        .await;
        assert!(
            matches!(edited_checkout, AgentOutcome::Ok { .. }),
            "{edited_checkout:?}"
        );
        let saved_checkout = h
            .store
            .launch_templates()
            .await
            .unwrap()
            .into_iter()
            .find(|template| template.name == "checkout")
            .unwrap();
        assert_eq!(
            saved_checkout.fields.destination,
            Some(farhelm_proto::launcher::TemplateDestination::Github(
                "o/next".into()
            ))
        );
        assert_eq!(
            saved_checkout.fields.command.as_deref(),
            Some("checkout-command")
        );

        let taken = ask(AgentVerb::TemplateCreate {
            shortcuts: Default::default(),
            name: "t".to_string(),
            fields: template_fields("other"),
            host: None,
        })
        .await;
        assert!(
            matches!(
                &taken,
                AgentOutcome::Err {
                    kind: ErrorKind::Conflict,
                    ..
                }
            ),
            "{taken:?}"
        );

        let edited = ask(AgentVerb::TemplateEdit {
            clear: Default::default(),
            shortcuts: Default::default(),
            name: "t".to_string(),
            fields: farhelm_proto::launcher::TemplateFields {
                name: Some("titled".to_string()),
                ..Default::default()
            },
            host: None,
        })
        .await;
        assert!(matches!(edited, AgentOutcome::Ok { .. }), "{edited:?}");
        let stored = h
            .store
            .launch_templates()
            .await
            .unwrap()
            .into_iter()
            .find(|template| template.name == "t")
            .unwrap();
        assert_eq!(stored.fields.command.as_deref(), Some("secret-tool --go"));
        assert_eq!(stored.fields.name.as_deref(), Some("titled"));
        assert_eq!(stored.fields.host.as_deref(), Some("identity-local"));

        // Use the real create path: its newly inferred kind must also make
        // the existing edit refusal apply to an agent-type-only template.
        let agent_created = ask(AgentVerb::TemplateCreate {
            shortcuts: Default::default(),
            name: "agent-kind".into(),
            fields: farhelm_proto::launcher::TemplateFields {
                agent: Some(farhelm_proto::LaunchHarness::Claude),
                ..Default::default()
            },
            host: None,
        })
        .await;
        assert!(
            matches!(agent_created, AgentOutcome::Ok { .. }),
            "{agent_created:?}"
        );
        let agent_stored = h
            .store
            .launch_templates()
            .await
            .unwrap()
            .into_iter()
            .find(|template| template.name == "agent-kind")
            .expect("the successful create stored its template");
        assert_eq!(
            agent_stored.fields.kind,
            Some(farhelm_proto::launcher::LauncherKind::Agent)
        );
        // Each refusal is told apart by its kind and its own wording, so a
        // case that is refused for some other reason fails here.
        let refusals: Vec<(AgentVerb, ErrorKind, &str)> = vec![
            (
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    shortcuts: Default::default(),
                    name: "missing".to_string(),
                    fields: template_fields("x"),
                    host: None,
                },
                ErrorKind::NotFound,
                "missing",
            ),
            (
                AgentVerb::TemplateCreate {
                    shortcuts: Default::default(),
                    name: "pinned".to_string(),
                    fields: farhelm_proto::launcher::TemplateFields {
                        host: Some("identity-local".to_string()),
                        ..template_fields("x")
                    },
                    host: None,
                },
                ErrorKind::InvalidRequest,
                "with --host",
            ),
            (
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    shortcuts: Default::default(),
                    name: "t".to_string(),
                    fields: Default::default(),
                    host: None,
                },
                ErrorKind::InvalidRequest,
                "at least one field",
            ),
            (
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    shortcuts: Default::default(),
                    name: "t".to_string(),
                    fields: farhelm_proto::launcher::TemplateFields {
                        command: Some("new-command".to_string()),
                        ..Default::default()
                    },
                    host: None,
                },
                ErrorKind::InvalidRequest,
                "--command needs --yolo or --no-yolo",
            ),
            (
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    shortcuts: Default::default(),
                    name: "t".to_string(),
                    fields: farhelm_proto::launcher::TemplateFields {
                        resume_command: Some(Some("new-command {conversation}".to_string())),
                        ..Default::default()
                    },
                    host: None,
                },
                ErrorKind::InvalidRequest,
                "--resume-command needs --yolo or --no-yolo. That choice covers the template's \
                 command too, if set. Use --yolo if either bypasses safety checks",
            ),
            (
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    shortcuts: Default::default(),
                    name: "t".to_string(),
                    fields: farhelm_proto::launcher::TemplateFields {
                        model: Some(Some("opus".to_string())),
                        ..Default::default()
                    },
                    host: None,
                },
                ErrorKind::InvalidRequest,
                "launch kind",
            ),
            // An explicit kind is never replaced, even when the result
            // would hold nothing contradictory (`agent` is both kinds').
            (
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    shortcuts: Default::default(),
                    name: "agent-kind".to_string(),
                    fields: template_fields("claude {farhelm_args}"),
                    host: None,
                },
                ErrorKind::InvalidRequest,
                "launch kind",
            ),
        ];
        for (verb, expected_kind, fragment) in refusals {
            match ask(verb).await {
                AgentOutcome::Err { kind, message } => {
                    assert_eq!(kind, expected_kind, "{message}");
                    assert!(message.contains(fragment), "{fragment:?} in {message}");
                }
                other => panic!("refused, got {other:?}"),
            }
        }
        assert_eq!(
            h.store.launch_templates().await.unwrap().len(),
            3,
            "refused writes preserve all three created templates"
        );
        let after_refusal = h
            .store
            .launch_templates()
            .await
            .unwrap()
            .into_iter()
            .find(|template| template.name == "agent-kind")
            .expect("the refused edit preserves the template");
        assert_eq!(
            after_refusal, agent_stored,
            "the refused edit wrote nothing"
        );

        let deleted = ask(AgentVerb::TemplateDelete {
            name: "t".to_string(),
        })
        .await;
        assert!(
            matches!(
                deleted,
                AgentOutcome::Ok {
                    reply: AgentReply::TemplateDeleted {}
                }
            ),
            "{deleted:?}"
        );
        assert_eq!(
            h.store.launch_templates().await.unwrap().len(),
            2,
            "the agent-kind and checkout fixtures are left"
        );
    }

    /// An agent may create bindings with a template and edit only those bindings later. The listing must report the
    /// current assignment, on the template that has it and no other, while continuing to withhold the command text.
    ///
    /// This exercises the helm path, including the new transaction, rather than only the shortcut resolver used to
    /// prepare the approval card. The listing is read both while the bindings are there and after they are cleared: a
    /// listing that never reported them, or put them on the wrong template, would pass a check of the cleared state
    /// alone.
    #[farhelm_testtrace::test]
    async fn agent_template_shortcut_only_edit_and_listing() {
        let (h, local, _remote) = two_host_fleet().await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let ask = |verb| {
            let handler = Arc::clone(&handler);
            async move { handler.handle(origin, "local-live", verb).await }
        };
        let created = ask(AgentVerb::TemplateCreate {
            name: "fast".into(),
            fields: template_fields("private-command"),
            host: None,
            shortcuts: TemplateShortcutEdit {
                quick_launch: Some(true),
                key: Some(TemplateKeyEdit::Set("3".into())),
            },
        })
        .await;
        assert!(matches!(created, AgentOutcome::Ok { .. }), "{created:?}");
        put_template(&h, "plain", template_fields("other-command")).await;
        let listed = ask(AgentVerb::Templates {}).await;
        let AgentOutcome::Ok {
            reply: AgentReply::Templates { templates, .. },
        } = listed
        else {
            panic!("templates listing, got {listed:?}")
        };
        for (name, quick_launch, key) in [("fast", true, Some("3")), ("plain", false, None)] {
            let row = templates.iter().find(|row| row.name == name).unwrap();
            assert_eq!(row.quick_launch, quick_launch, "{row:?}");
            assert_eq!(row.key.as_deref(), key, "{row:?}");
        }
        let edited = ask(AgentVerb::TemplateEdit {
            clear: Default::default(),
            name: "fast".into(),
            fields: Default::default(),
            host: None,
            shortcuts: TemplateShortcutEdit {
                quick_launch: Some(false),
                key: Some(TemplateKeyEdit::Clear),
            },
        })
        .await;
        assert!(matches!(edited, AgentOutcome::Ok { .. }), "{edited:?}");
        let listed = ask(AgentVerb::Templates {}).await;
        match listed {
            AgentOutcome::Ok {
                reply: AgentReply::Templates { templates, .. },
            } => {
                let row = templates.iter().find(|row| row.name == "fast").unwrap();
                assert!(!row.quick_launch);
                assert_eq!(row.key, None);
                assert!(row.sets_command);
                assert_eq!(row.fields.command, None);
            }
            other => panic!("templates listing, got {other:?}"),
        }
        let stored = h.store.launch_templates().await.unwrap();
        let fast = stored.iter().find(|template| template.name == "fast");
        assert_eq!(
            fast.unwrap().fields.command.as_deref(),
            Some("private-command"),
            "the shortcut-only edit preserves the stored command"
        );
    }

    /// A shortcut move's card names both former holders. A later preference
    /// edit invalidates that whole card, including an unrelated key, so an
    /// Allow cannot overwrite a binding the user never saw it change.
    #[farhelm_testtrace::test]
    async fn a_shortcut_card_shows_moves_and_refuses_stale_bindings() {
        use farhelm_proto::launcher::LaunchTemplate;
        let (h, local, _remote) = two_host_fleet().await;
        for name in ["old", "new", "other"] {
            h.store
                .put_launch_template(LaunchTemplate {
                    name: name.into(),
                    fields: template_fields("run"),
                })
                .await
                .unwrap();
        }
        h.store
            .update_preferences(
                serde_json::from_value(serde_json::json!({
                    "quick_launch_template": "old",
                    "template_shortcuts": {"1":"old", "2":"new"}
                }))
                .unwrap(),
            )
            .await
            .unwrap();
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::TemplateEdit {
                        clear: Default::default(),
                        name: "new".into(),
                        fields: Default::default(),
                        host: None,
                        shortcuts: TemplateShortcutEdit {
                            quick_launch: Some(true),
                            key: Some(TemplateKeyEdit::Set("1".into())),
                        },
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert_eq!(
            card.action,
            ApprovalAction::TemplateWriteWithShortcuts {
                name: "new".into(),
                replaces_existing: true,
                fields: template_fields("run"),
                host_name: None,
                shortcuts: TemplateShortcutCard {
                    quick_launch: Some(QuickLaunchCard::Set {
                        moved_from: Some("old".into())
                    }),
                    key: Some(TemplateKeyCard::Set {
                        key: "1".into(),
                        replaced_key: Some("2".into()),
                        moved_from: Some("old".into()),
                    }),
                },
            }
        );
        h.store
            .update_preferences(
                serde_json::from_value(serde_json::json!({
                    "template_shortcuts": {"1":"old", "2":"new", "0":"other"}
                }))
                .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        match task.await.unwrap() {
            AgentOutcome::Err {
                kind: ErrorKind::Conflict,
                message,
            } => {
                assert!(message.contains("shortcut bindings changed"), "{message}");
            }
            other => panic!("stale binding refusal, got {other:?}"),
        }
        assert_eq!(
            h.store
                .preferences()
                .await
                .unwrap()
                .quick_launch_template
                .as_deref(),
            Some("old")
        );
        assert_eq!(h.store.launch_templates().await.unwrap().len(), 3);
    }

    /// Spec: with the host asking, a template edit waits for a card that
    /// shows the whole resulting template, the existing command text
    /// included, and a denial leaves the template as it was.
    ///
    /// Why: a template's command line may later run on any host, and the
    /// agent never saw it (the listing withholds it); the card is the one
    /// place the user can see what the write would leave behind. Historical
    /// trust remains in a denied edit's stored data, but never appears as an
    /// active choice on the proposed replacement's card.
    #[farhelm_testtrace::test]
    async fn a_template_write_card_shows_the_whole_template() {
        let (h, local, _remote) = two_host_fleet().await;
        h.store
            .put_launch_template(farhelm_proto::launcher::LaunchTemplate {
                name: "t".to_string(),
                fields: farhelm_proto::launcher::TemplateFields {
                    workspace_trust: Some(Some(true)),
                    ..template_fields("hidden-command --flag")
                },
            })
            .await
            .unwrap();
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let asking = Arc::clone(&handler);
        let task = tokio::spawn(async move {
            asking
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::TemplateEdit {
                        clear: Default::default(),
                        shortcuts: Default::default(),
                        name: "t".to_string(),
                        fields: farhelm_proto::launcher::TemplateFields {
                            name: Some("new title".to_string()),
                            workspace_trust: Some(Some(false)),
                            ..Default::default()
                        },
                        host: None,
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        match card.action {
            ApprovalAction::TemplateWrite {
                name,
                replaces_existing,
                fields,
                ..
            } => {
                assert_eq!(name, "t");
                assert!(replaces_existing);
                assert_eq!(fields.command.as_deref(), Some("hidden-command --flag"));
                assert_eq!(fields.name.as_deref(), Some("new title"));
                assert_eq!(
                    fields.workspace_trust, None,
                    "the card shows only choices that will be saved"
                );
            }
            other => panic!("a template card, got {other:?}"),
        }
        assert_eq!(
            answer_card(&h, "deny").await,
            axum::http::StatusCode::NO_CONTENT
        );
        match task.await.unwrap() {
            AgentOutcome::Err { message, .. } => {
                assert!(message.contains("declined"), "{message}");
            }
            other => panic!("declined, got {other:?}"),
        }
        assert_eq!(
            h.store.launch_templates().await.unwrap()[0].fields.name,
            None,
            "a denied edit writes nothing"
        );
        assert_eq!(
            h.store.launch_templates().await.unwrap()[0]
                .fields
                .workspace_trust,
            Some(Some(true)),
            "a denied edit preserves historical raw data"
        );
    }

    /// A template stores one YOLO answer for both of its command lines, and a
    /// plain Restart runs the resume command without another check. An edit
    /// that brought a new resume command under the old "not YOLO" would make
    /// Farhelm vouch for a command nobody gave that answer for (R-HC4R4).
    ///
    /// Spec, with the host asking: an edit that gives a resume command and no
    /// answer is refused before any card, also when it repeats the stored
    /// command, and changes nothing. With an answer it reaches a card that
    /// shows that answer, whichever one the template held. An edit that
    /// removes the resume command, or gives a blank one, needs no answer and
    /// keeps the stored one.
    #[farhelm_testtrace::test]
    async fn a_template_edits_resume_command_needs_its_own_yolo_answer() {
        const STORED: &str = "tool --resume {conversation} {farhelm_args}";
        const NEW: &str = "tool --fast --resume {conversation} {farhelm_args}";
        let (h, local, _remote) = two_host_fleet().await;
        let stored = farhelm_proto::launcher::TemplateFields {
            agent: Some(farhelm_proto::LaunchHarness::Claude),
            resume_command: Some(Some(STORED.to_string())),
            ..template_fields("tool {farhelm_args}")
        };
        assert_eq!(stored.yolo, Some(false), "premise: the stored answer is no");
        h.store
            .put_launch_template(farhelm_proto::launcher::LaunchTemplate {
                name: "t".to_string(),
                fields: stored.clone(),
            })
            .await
            .unwrap();
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let edit = |resume: Option<&str>, yolo| {
            let handler = Arc::clone(&handler);
            let fields = farhelm_proto::launcher::TemplateFields {
                resume_command: Some(resume.map(str::to_string)),
                yolo,
                ..Default::default()
            };
            tokio::spawn(async move {
                let verb = AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    shortcuts: Default::default(),
                    name: "t".to_string(),
                    fields,
                    host: None,
                };
                handler.handle(origin, "local-live", verb).await
            })
        };

        for given in [NEW, STORED] {
            // Nobody answers a card here, so one would leave this waiting.
            let refused =
                tokio::time::timeout(std::time::Duration::from_secs(20), edit(Some(given), None))
                    .await
                    .expect("refused before any card")
                    .unwrap();
            match refused {
                AgentOutcome::Err {
                    kind: ErrorKind::InvalidRequest,
                    message,
                } => {
                    for part in ["--yolo", "--no-yolo", "covers the template's command too"] {
                        assert!(message.contains(part), "{part:?} in {message}");
                    }
                }
                other => panic!("refused for its missing answer, got {other:?}"),
            }
        }
        assert_eq!(h.store.launch_templates().await.unwrap()[0].fields, stored);

        for (resume, given, shown) in [
            (Some(NEW), Some(true), Some(true)),
            (Some(STORED), Some(false), Some(false)),
            (Some(" "), None, Some(false)),
            (None, None, Some(false)),
        ] {
            let mut task = edit(resume, given);
            let card = await_card_or_outcome(&h, &mut task).await;
            match card.action {
                ApprovalAction::TemplateWrite { fields, .. } => {
                    assert_eq!(fields.yolo, shown, "{resume:?} with {given:?}");
                    assert_eq!(fields.resume_command, Some(resume.map(str::to_string)));
                    assert_eq!(fields.command, stored.command);
                }
                other => panic!("a template card, got {other:?}"),
            }
            assert_eq!(
                answer_card(&h, "allow").await,
                axum::http::StatusCode::NO_CONTENT
            );
            let written = task.await.unwrap();
            assert!(matches!(written, AgentOutcome::Ok { .. }), "{written:?}");
        }
    }

    /// A resume-only template can add a command to another template's
    /// launch. Require its own answer before approval and tell agents
    /// taught the older syntax which flags to use (R-6W088). A blank
    /// value or an explicit reset supplies no command to answer for.
    #[farhelm_testtrace::test]
    async fn a_template_creates_resume_command_needs_its_own_yolo_answer() {
        use farhelm_proto::launcher::{LauncherKind, TemplateFields};
        const RESUME: &str = "tool --resume {conversation} {farhelm_args}";
        let (h, origin) = template_fleet().await;
        let create = |name: &str, fields| AgentVerb::TemplateCreate {
            name: name.into(),
            fields,
            host: None,
            shortcuts: Default::default(),
        };
        let fields = |resume: Option<&str>, yolo| TemplateFields {
            resume_command: Some(resume.map(str::to_owned)),
            yolo,
            ..Default::default()
        };
        refused_template_write(
            &h,
            origin,
            create("unanswered", fields(Some(RESUME), None)),
            &[
                "--resume-command",
                "--yolo",
                "--no-yolo",
                "covers the template's command too",
            ],
        )
        .await;
        for (name, given) in [
            ("yes", fields(Some(RESUME), Some(true))),
            ("no", fields(Some(RESUME), Some(false))),
            ("blank", fields(Some(" "), None)),
            ("reset", fields(None, None)),
        ] {
            approve_template_write(
                &h,
                origin,
                create(name, given.clone()),
                TemplateFields {
                    kind: Some(LauncherKind::Command),
                    ..given
                },
            )
            .await;
        }
    }

    /// Spec: an approved template write or delete lands only on the template
    /// its card showed. Two creates of one name waiting at once both get
    /// cards, but only the first allowed is written; the second is refused
    /// as changed. An edit or delete whose template the GUI changed while
    /// the card waited is refused the same way, and the GUI's version stays.
    ///
    /// Why: R-EAS4J lets the GUI's own template writes win last, but an
    /// agent's write was approved against a specific card. Without the
    /// condition, the second create would silently replace the first (the
    /// store upserts) and an approved delete could remove a definition the
    /// user never saw on any card. The helm enforces this inside the store
    /// transaction that writes (`HelmStore::put_launch_template_if`), whose
    /// comparison `conditional_template_writes_refuse_any_other_template` in
    /// the store tests pins; this test pins that the agent verbs use it. That
    /// the comparison and the write share one transaction is structural and
    /// not exercised by a forced interleaving here.
    #[farhelm_testtrace::test]
    async fn an_approved_template_write_lands_only_on_what_its_card_showed() {
        use tower::ServiceExt;
        let (h, local, _remote) = two_host_fleet().await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let ask = |verb: AgentVerb| {
            let handler = Arc::clone(&handler);
            tokio::spawn(async move { handler.handle(origin, "local-live", verb).await })
        };
        let changed = |outcome: AgentOutcome| match outcome {
            AgentOutcome::Err {
                kind: ErrorKind::Conflict,
                message,
                ..
            } => assert!(message.contains("changed"), "{message}"),
            other => panic!("refused as changed, got {other:?}"),
        };
        // The GUI's own write: the REST editor, which has no precondition.
        let gui_put = |command: &'static str| {
            let router = h.router();
            async move {
                let status = router
                    .oneshot(
                        axum::http::Request::builder()
                            .method("PUT")
                            .uri("/api/templates/t")
                            .header("host", "127.0.0.1:7433")
                            .header("content-type", "application/json")
                            .body(axum::body::Body::from(
                                serde_json::to_string(&template_fields(command)).unwrap(),
                            ))
                            .unwrap(),
                    )
                    .await
                    .unwrap()
                    .status();
                assert_eq!(status, axum::http::StatusCode::OK);
            }
        };

        // Two creates of one name, both waiting on cards.
        let first = ask(AgentVerb::TemplateCreate {
            shortcuts: Default::default(),
            name: "t".to_string(),
            fields: template_fields("first"),
            host: None,
        });
        await_card(&h, &first).await;
        let second = ask(AgentVerb::TemplateCreate {
            shortcuts: Default::default(),
            name: "t".to_string(),
            fields: template_fields("second"),
            host: None,
        });
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(20);
        while h.state.approvals.list().len() < 2 {
            assert!(
                tokio::time::Instant::now() < deadline && !second.is_finished(),
                "premise: both creates wait on cards"
            );
            // sleep-ok: polling interval while the second card is listed.
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcomes = [first.await.unwrap(), second.await.unwrap()];
        let written = outcomes
            .iter()
            .filter(|outcome| matches!(outcome, AgentOutcome::Ok { .. }))
            .count();
        assert_eq!(written, 1, "exactly one create lands: {outcomes:?}");
        for outcome in outcomes {
            if !matches!(outcome, AgentOutcome::Ok { .. }) {
                changed(outcome);
            }
        }
        let after_creates = h.store.launch_templates().await.unwrap();
        assert_eq!(after_creates.len(), 1);

        // An edit whose template the GUI rewrites while the card waits.
        let edit = ask(AgentVerb::TemplateEdit {
            clear: Default::default(),
            shortcuts: Default::default(),
            name: "t".to_string(),
            fields: farhelm_proto::launcher::TemplateFields {
                name: Some("agent title".to_string()),
                ..Default::default()
            },
            host: None,
        });
        await_card(&h, &edit).await;
        gui_put("gui-edit").await;
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        changed(edit.await.unwrap());
        let stored = h.store.launch_templates().await.unwrap();
        assert_eq!(stored[0].fields, template_fields("gui-edit"));

        // A delete whose template the GUI rewrites while the card waits.
        let delete = ask(AgentVerb::TemplateDelete {
            name: "t".to_string(),
        });
        await_card(&h, &delete).await;
        gui_put("gui-again").await;
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        changed(delete.await.unwrap());
        let stored = h.store.launch_templates().await.unwrap();
        assert_eq!(
            stored[0].fields,
            template_fields("gui-again"),
            "the GUI's version survives an approved delete of the old one"
        );
    }

    // -----------------------------------------------------------------
    // Host edit and remove (R-RFQ34, R-ZXC3S)
    // -----------------------------------------------------------------

    /// This machine plus a CONNECTED ssh host, each with a session that can
    /// ask, and both hosts set to run farhelm commands without asking.
    ///
    /// Connected rather than taken down (unlike [`two_host_fleet`]) because
    /// the own-host refusal needs a request arriving on the ssh host's live
    /// connection, and removal is only interesting for a host that has an
    /// actor to stop. The setting is on so that every test built on this
    /// fixture also shows it never lets a host change through.
    async fn host_fleet() -> (Harness, HostId, HostId) {
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".to_string()),
                sessions: vec![scripted("local-live", 30, farhelm_proto::AgentKind::Claude)],
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".to_string()),
                    sessions: vec![scripted("remote-a", 40, farhelm_proto::AgentKind::Claude)],
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        trust_without_asking(&h).await;
        (h, local, remote)
    }

    // -----------------------------------------------------------------
    // Agents and environments (`CONTRACT/agent-cli-environments.md`)
    // -----------------------------------------------------------------

    /// A Podman provider that says every container is running and asks for no
    /// connection resources: just enough for a planted container row to dial
    /// its scripted supervisor, as the real Tensorlake service's "dial
    /// anyway" policy already lets a planted sandbox row do.
    ///
    /// For the launch tests it also offers one container place once `place`
    /// is set, and refuses every image build, counting the attempts: a launch
    /// the user allowed reaches the launcher's real task and fails there, so a
    /// test can tell "Allow ran the launch" from "nothing ran" without a real
    /// container. Every other operation fails the test.
    #[derive(Default)]
    struct RunningContainers {
        place: std::sync::OnceLock<HostId>,
        /// Park one place read so a test can change the claim after Allow
        /// while registration is still pending.
        next_place_read: std::sync::Mutex<Option<Arc<tokio::sync::Barrier>>>,
        builds: std::sync::atomic::AtomicUsize,
        /// When set, a build waits here once counted, before it is refused, so
        /// a test can act while an allowed launch is still being set up.
        build_gate: std::sync::Mutex<Option<Arc<ProviderGate>>>,
        /// Makes `destroy` fail, for the environment Delete's failure path.
        fail_destroy: std::sync::atomic::AtomicBool,
        /// How many times `destroy` was asked, failed or not.
        destroys: std::sync::atomic::AtomicUsize,
        /// When set, `destroy` waits here once counted (and before failing,
        /// if `fail_destroy` says so), so a test can hold a destruction past
        /// the host reply bound and then let it end.
        destroy_gate: std::sync::Mutex<Option<Arc<ProviderGate>>>,
    }

    /// Where [`RunningContainers`]' build or `destroy` waits while a test holds
    /// it: it signals `entered` on arrival and goes on once `release` is
    /// signalled. Both are `Notify` permits, so either side may come first.
    #[derive(Default)]
    struct ProviderGate {
        entered: tokio::sync::Notify,
        release: tokio::sync::Notify,
    }

    /// What the stand-in's refused build says, so a test can find it in the
    /// launch's failure.
    const STAND_IN_BUILD_REFUSAL: &str = "the stand-in container provider builds no images";

    #[async_trait::async_trait]
    impl crate::environment::EnvironmentProvider for RunningContainers {
        async fn rebuild_recipe(
            &self,
            _: &str,
            _: farhelm_proto::Place,
            _: Arc<crate::feed::FleetEvents>,
        ) -> anyhow::Result<()> {
            unreachable!("agent-request fixture")
        }
        async fn clean_recipe(
            &self,
            _: &str,
            _: &crate::environment::build::DeleteGuard,
        ) -> anyhow::Result<()> {
            unreachable!("agent-request fixture")
        }
        async fn places(&self) -> anyhow::Result<Vec<crate::environment::EnvironmentPlace>> {
            let gate = self.next_place_read.lock().unwrap().take();
            if let Some(gate) = gate {
                gate.wait().await;
                gate.wait().await;
            }
            Ok(self
                .place
                .get()
                .map(|host| crate::environment::EnvironmentPlace {
                    place: farhelm_proto::Place::PodmanHost(*host),
                    reason: None,
                    creation: Default::default(),
                })
                .into_iter()
                .collect())
        }
        async fn ensure_prepared(
            &self,
            _: &str,
            _: &crate::environment::recipes::Recipe,
            _: farhelm_proto::Place,
            _: Arc<crate::feed::FleetEvents>,
            _: &dyn crate::environment::PreparationProgress,
        ) -> anyhow::Result<crate::environment::PreparedArtifact> {
            self.builds
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let gate = self.build_gate.lock().unwrap().clone();
            if let Some(gate) = gate {
                gate.entered.notify_one();
                gate.release.notified().await;
            }
            anyhow::bail!(STAND_IN_BUILD_REFUSAL)
        }
        async fn create(
            &self,
            _: &crate::environment::EnvironmentBinding,
            _: Option<crate::environment::PreparedArtifact>,
            _: &dyn crate::environment::PreparationProgress,
        ) -> anyhow::Result<crate::environment::CreatedEnvironment> {
            unreachable!("agent-request fixture")
        }
        async fn list_owned(
            &self,
            _: farhelm_proto::Place,
        ) -> anyhow::Result<Vec<crate::environment::OwnedEnvironment>> {
            unreachable!("agent-request fixture")
        }
        async fn status(
            &self,
            _: &crate::environment::EnvironmentBinding,
        ) -> Result<crate::environment::EnvironmentStatus, crate::environment::StatusUnanswered>
        {
            Ok(crate::environment::EnvironmentStatus::Running)
        }
        async fn change_lifecycle(
            &self,
            _: crate::environment::lifecycle::Change<'_>,
        ) -> anyhow::Result<()> {
            unreachable!("agent-request fixture")
        }
        /// A launch the stand-in refused to build never created a
        /// container, so its cleanup's proof is the never-created one.
        async fn destroy(
            &self,
            binding: &crate::environment::EnvironmentBinding,
        ) -> anyhow::Result<crate::environment::Destroyed> {
            self.destroys
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let gate = self.destroy_gate.lock().unwrap().clone();
            if let Some(gate) = gate {
                gate.entered.notify_one();
                gate.release.notified().await;
            }
            if self.fail_destroy.load(std::sync::atomic::Ordering::SeqCst) {
                anyhow::bail!("the stand-in container host refused the removal");
            }
            Ok(binding.handle.never_created(binding.host))
        }
        async fn connected(
            &self,
            _: &crate::store::HostRow,
            _: Arc<crate::client::SupervisorClient>,
            _: Arc<crate::feed::FleetEvents>,
        ) -> crate::environment::ConnectedResources {
            crate::environment::ConnectedResources::default()
        }
    }

    /// [`host_fleet`] with [`RunningContainers`] in the Podman slot, so a
    /// test can add a connected environment of either provider beside it.
    async fn environment_fleet() -> (Harness, HostId, HostId) {
        let (h, local, remote, _) = container_fleet().await;
        (h, local, remote)
    }

    /// [`environment_fleet`], also returning its stand-in provider, whose one
    /// container place is the local host with a verified store claim.
    async fn container_fleet() -> (Harness, HostId, HostId, Arc<RunningContainers>) {
        container_fleet_from(FleetBuilder::new().await).await
    }

    /// [`container_fleet`] on a builder that a test has already set up further.
    async fn container_fleet_from(
        builder: FleetBuilder,
    ) -> (Harness, HostId, HostId, Arc<RunningContainers>) {
        let containers = Arc::new(RunningContainers::default());
        let (builder, remote) = builder
            .podman(Arc::clone(&containers) as Arc<dyn crate::environment::EnvironmentProvider>)
            .local(HostScript {
                identity: Some("identity-local".to_string()),
                sessions: vec![scripted("local-live", 30, farhelm_proto::AgentKind::Claude)],
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".to_string()),
                    sessions: vec![scripted("remote-a", 40, farhelm_proto::AgentKind::Claude)],
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        containers.place.set(local).unwrap();
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        claim_fixture_container_place(&h, local, 1000).await;
        trust_without_asking(&h).await;
        (h, local, remote, containers)
    }

    /// The stand-in reports available places without probing a machine. Give
    /// it the durable ownership evidence a real successful probe records.
    async fn claim_fixture_container_place(h: &Harness, host: HostId, uid: u32) {
        let row = h
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        let claim = crate::store::PodmanPlaceIdentity::from_parts(&"1".repeat(32), uid).unwrap();
        assert_eq!(
            h.store
                .claim_podman_place(&row, claim.clone(), row.host_identity.clone(), None)
                .await
                .unwrap(),
            Some(crate::store::PlaceClaim::Owned { displaced: None })
        );
        assert_eq!(
            h.store.podman_place_identity(host).await.unwrap(),
            Some(claim)
        );
    }

    /// What a scripted environment supervisor was asked to do, in order:
    /// `create:<cwd>` for each `CreateSession`, `delete:<id>` for each
    /// `DeleteSession`, `prompt-target:<id>` for each `PromptTargetInfo` and
    /// `prompt:<id>:<text>` for each `PromptSession`.
    type EnvironmentRequests = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

    /// Script the supervisor inside a stand-in environment: it creates every
    /// session it is asked for (echoing the folder), deletes every session it
    /// is asked to, reporting its checkout as left at `/work/<id>`, and accepts
    /// every prompt, recording each request. Listing
    /// and other housekeeping is the splice's, from the host script's
    /// sessions.
    ///
    /// Spawned before the fleet dials the environment, for the ordering
    /// reason [`spliced_local_fleet`] documents; nothing joins it, for the
    /// reason [`spawn_create_responder`] gives.
    fn spawn_environment_responder(peer: tokio::io::DuplexStream) -> EnvironmentRequests {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let seen: EnvironmentRequests = Default::default();
        let recorded = std::sync::Arc::clone(&seen);
        tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            let mut created = 0usize;
            while let Ok(Some(frame)) = reader.read_frame().await {
                let reply = match parse_control(&frame).expect("decode request") {
                    ControlMsg::CreateSession {
                        req_id,
                        cwd,
                        launch,
                        title,
                        ..
                    } => {
                        recorded.lock().unwrap().push(format!("create:{cwd}"));
                        created += 1;
                        ControlMsg::SessionCreated {
                            req_id,
                            session: SessionInfo {
                                cwd,
                                title: title.unwrap_or_default(),
                                launch: launch.unwrap_or_else(|| {
                                    farhelm_proto::SessionLaunch::plain_command("")
                                }),
                                ..session(&format!("env-created-{created}"), 100)
                            },
                        }
                    }
                    ControlMsg::DeleteSession {
                        req_id, session_id, ..
                    } => {
                        recorded
                            .lock()
                            .unwrap()
                            .push(format!("delete:{session_id}"));
                        // A managed checkout left behind, as a supervisor
                        // reports it, so an agent Delete's notice can be
                        // followed to the bell.
                        ControlMsg::SessionDeleted {
                            req_id,
                            notice: Some(format!(
                                "checkout left at /work/{session_id}; inspect it before removing it"
                            )),
                            archived: false,
                        }
                    }
                    ControlMsg::PromptTargetInfo { req_id, session_id } => {
                        recorded
                            .lock()
                            .unwrap()
                            .push(format!("prompt-target:{session_id}"));
                        ControlMsg::PromptTarget {
                            req_id,
                            session: session(&session_id, 100),
                            attached: false,
                        }
                    }
                    ControlMsg::PromptSession {
                        req_id,
                        session_id,
                        prompt,
                    } => {
                        recorded
                            .lock()
                            .unwrap()
                            .push(format!("prompt:{session_id}:{prompt}"));
                        ControlMsg::SessionPrompted { req_id }
                    }
                    _ => continue,
                };
                if writer.write_control(&reply).await.is_err() {
                    return;
                }
            }
        });
        seen
    }

    /// Stand up a connected session-owned host of `provider` beside
    /// [`host_fleet`]'s ordinary hosts, its supervisor spliced to `peer` and
    /// listing `sessions`.
    ///
    /// Each provider's row is registered through its own store path, so the
    /// confinement tests run once per provider through the one provider-neutral
    /// check. The container's place is the local host, as a launch would choose.
    /// "Run farhelm commands without asking" is turned on for the environment
    /// so tests about scope are not held by cards; the permission defaults
    /// themselves are checked where they matter.
    async fn owned_environment(
        h: &Harness,
        provider: farhelm_proto::ProviderKind,
        peer: tokio::io::DuplexStream,
        sessions: Vec<SessionInfo>,
    ) -> HostId {
        let local = local_id(&h.store).await;
        let owned = match provider {
            farhelm_proto::ProviderKind::Tensorlake => {
                let owned = h
                    .store
                    .register_session_sandbox(crate::store::NewTensorlakeHost {
                        destination: crate::tensorlake::ssh::destination("farhelm-sess-test-owned"),
                        entry: crate::store::NewHostEntry::new(None).unwrap(),
                        sandbox: "farhelm-sess-test-owned".into(),
                        recipe: "dev".into(),
                        resources: farhelm_proto::tensorlake::recipes::RecipeSize {
                            cpus: 1,
                            memory_gb: 1,
                            disk_gb: 10,
                        },
                    })
                    .await
                    .unwrap();
                h.store
                    .admit_tensorlake_install(owned, "/fixture/farhelm", "/fixture/state")
                    .await
                    .unwrap();
                owned
            }
            farhelm_proto::ProviderKind::Podman => {
                let owned = h
                    .store
                    .register_session_container(crate::store::NewPodmanHost {
                        name: "farhelm-sess-test-owned".into(),
                        recipe: "dev".into(),
                        place_host: local,
                        user: "developer".into(),
                        home: "/home/developer".into(),
                        uid: 1000,
                    })
                    .await
                    .unwrap();
                assert!(
                    h.store
                        .set_podman_container_id(owned, &"c".repeat(64))
                        .await
                        .unwrap()
                );
                let guard =
                    crate::store::PodmanInstallGuard::of(&host_row(h, owned).await.unwrap())
                        .unwrap();
                assert!(
                    h.store
                        .admit_podman_install(guard, "/fixture/farhelm", "/fixture/state")
                        .await
                        .unwrap()
                );
                owned
            }
        };
        h.store
            .set_commands_without_asking(owned, true)
            .await
            .unwrap();
        h.fleet.edit(owned, |script| {
            *script = HostScript {
                identity: Some("owned-install".into()),
                sessions,
                peer: Some(peer),
                ..HostScript::default()
            }
        });
        h.manager.sync_registry().await.unwrap();
        h.await_refreshed(owned).await;
        let status = h.manager.status(owned).unwrap();
        assert!(status.is_session_owned, "premise: a session-owned row");
        assert!(
            status.client.is_some(),
            "premise: its supervisor is connected"
        );
        owned
    }

    /// The display name the hosts listing gives `host`, which is what an
    /// agent passes as `--host`.
    async fn listed_name(h: &Harness, host: HostId) -> String {
        crate::hosts::host_views(&h.state)
            .await
            .unwrap()
            .into_iter()
            .find(|view| view.id == host)
            .unwrap()
            .name
    }

    /// An agent in a sandbox or container session reaches its own
    /// environment and nothing else (R-53E06):
    /// this is the whole trust boundary that lifting the old blanket refusal
    /// rests on, so every verb family is checked, for both providers, and each
    /// refusal must happen before any card or any supervisor contact elsewhere.
    ///
    /// Spec: host and session listings show only the environment, under its exact resource name so it can be passed
    /// back as `--host`, while agent discovery includes the helm's custom choices. Spawn, create with no host and
    /// create naming the environment create there. Delete of a sibling is session-only (the row survives); every other
    /// host, template, clone and host verb is refused with the one scope sentence, and the stored templates stay as
    /// they were.
    #[farhelm_testtrace::test]
    async fn confined_agents_reach_only_their_own_environment() {
        for provider in [
            farhelm_proto::ProviderKind::Tensorlake,
            farhelm_proto::ProviderKind::Podman,
        ] {
            let (h, local, remote) = environment_fleet().await;
            let registration = crate::custom_agents::create(
                axum::extract::State(h.state.clone()),
                axum::Json(farhelm_proto::custom_agents::CustomAgent {
                    id: "review-code".into(),
                    display_name: "Review Code".into(),
                    command: "review-code-wrapper".into(),
                    supports_resumption: true,
                    supports_reporting: false,
                }),
            )
            .await;
            assert_eq!(
                registration.status(),
                axum::http::StatusCode::CREATED,
                "premise: the helm has a registered custom agent"
            );
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let seen = spawn_environment_responder(peer);
            let owned = owned_environment(
                &h,
                provider,
                client_side,
                vec![session("asker", 50), session("sibling", 51)],
            )
            .await;
            let _gui = h.manager.ui_seat().hold();
            let handler = HelmAgentRequests::for_state(&h.state);
            let origin = origin_of(&h, owned);
            let own_name = listed_name(&h, owned).await;
            let remote_name = listed_name(&h, remote).await;
            put_template(
                &h,
                "elsewhere",
                farhelm_proto::launcher::TemplateFields {
                    host: Some("identity-builder".into()),
                    ..command_template("true")
                },
            )
            .await;
            put_template(
                &h,
                "recipe-template",
                farhelm_proto::launcher::TemplateFields {
                    recipe: Some("dev".into()),
                    ..command_template("true")
                },
            )
            .await;

            let AgentOutcome::Ok {
                reply: AgentReply::Hosts { hosts, .. },
            } = handler.handle(origin, "asker", AgentVerb::Hosts {}).await
            else {
                panic!("{provider:?}: a confined origin lists its own host")
            };
            assert_eq!(hosts.len(), 1, "{provider:?}: {hosts:?}");
            assert_eq!(hosts[0].name, own_name);
            assert_eq!(hosts[0].name, "farhelm-sess-test-owned");
            assert!(hosts[0].current);
            let AgentOutcome::Ok {
                reply:
                    AgentReply::Agents {
                        agents,
                        caller_host_id,
                    },
            } = handler.handle(origin, "asker", AgentVerb::Agents {}).await
            else {
                panic!("{provider:?}: a confined origin can discover agent choices")
            };
            assert_eq!(caller_host_id, hosts[0].id);
            assert!(
                agents.iter().any(|agent| agent.id == "codex"),
                "{provider:?}: built-in choices are visible"
            );
            assert!(
                agents.iter().any(|agent| {
                    agent.id == "review-code"
                        && agent.kind == farhelm_proto::AgentListingKind::Custom
                }),
                "{provider:?}: registered custom choices are visible"
            );
            let AgentOutcome::Ok {
                reply: AgentReply::Sessions { sessions, .. },
            } = handler
                .handle(origin, "asker", AgentVerb::Sessions {})
                .await
            else {
                panic!("{provider:?}: a confined origin lists its own sessions")
            };
            let mut listed: Vec<_> = sessions.iter().map(|row| row.id.clone()).collect();
            listed.sort();
            let mut expected = vec![full_id(&h, owned, "asker"), full_id(&h, owned, "sibling")];
            expected.sort();
            assert_eq!(
                listed, expected,
                "{provider:?}: only this environment's sessions"
            );

            let local_before = h.fleet.host_requests(local);
            let remote_before = h.fleet.host_requests(remote);
            let templates_before = h.store.launch_templates().await.unwrap();
            let elsewhere = full_id(&h, local, "local-live");
            let with_template = |name: &str| {
                let mut create = command_create(&own_name, "/work", "true", None, None);
                if let AgentVerb::Create { templates, .. } = &mut create {
                    templates.push(name.into());
                }
                create
            };
            for verb in [
                AgentVerb::Stop {
                    session_id: Some(elsewhere.clone()),
                },
                AgentVerb::Rename {
                    session_id: Some(full_id(&h, remote, "remote-a")),
                    expected_title: Some(String::new()),
                    title: "renamed".into(),
                },
                AgentVerb::Restart {
                    session_id: Some(elsewhere.clone()),
                    stop_if_running: true,
                },
                AgentVerb::Delete {
                    session_id: Some(elsewhere.clone()),
                    stop_if_running: true,
                },
                AgentVerb::Clone {
                    source_session_id: Some(full_id(&h, owned, "sibling")),
                    host: Some(own_name.clone()),
                    cwd: None,
                    title: None,
                    intent_key: None,
                    confirm_yolo: false,
                },
                AgentVerb::Templates {},
                AgentVerb::TemplateCreate {
                    name: "new".into(),
                    fields: command_template("true"),
                    host: None,
                    shortcuts: Default::default(),
                },
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    name: "elsewhere".into(),
                    fields: farhelm_proto::launcher::TemplateFields {
                        name: Some("edited".into()),
                        ..Default::default()
                    },
                    host: None,
                    shortcuts: Default::default(),
                },
                AgentVerb::TemplateDelete {
                    name: "elsewhere".into(),
                },
                AgentVerb::HostAdd {
                    destination: "user@other".into(),
                    alias: None,
                    tailscale: false,
                },
                AgentVerb::HostEdit {
                    host: remote_name.clone(),
                    alias: Some(HostAliasEdit::Set("renamed".into())),
                    icon: None,
                    color: None,
                },
                AgentVerb::HostRemove {
                    host: remote_name.clone(),
                },
                command_create(&remote_name, "/work", "true", None, None),
                with_template("elsewhere"),
                with_template("recipe-template"),
                AgentVerb::CreateEnvironment {
                    recipe: "dev".into(),
                    container_host: None,
                    templates: Vec::new(),
                    edits: command_template("true"),
                },
            ] {
                let shown = format!("{verb:?}");
                let (kind, message) = refused(handler.handle(origin, "asker", verb).await);
                assert_eq!(kind, ErrorKind::Unauthorized, "{provider:?}: {shown}");
                assert_eq!(message, ENVIRONMENT_SCOPE_REFUSAL, "{provider:?}: {shown}");
                assert!(
                    h.state.approvals.list().is_empty(),
                    "{provider:?}: no card for {shown}"
                );
            }
            assert_eq!(h.fleet.host_requests(local), local_before, "{provider:?}");
            assert_eq!(h.fleet.host_requests(remote), remote_before, "{provider:?}");
            assert_eq!(
                h.store.launch_templates().await.unwrap(),
                templates_before,
                "{provider:?}: no template was created, edited or deleted"
            );
            assert!(
                seen.lock().unwrap().is_empty(),
                "{provider:?}: nothing reached the environment"
            );

            let mut spawn = command_create("unused", "/spawned", "true", None, None);
            if let AgentVerb::Create { host, spawn, .. } = &mut spawn {
                *host = None;
                *spawn = Some(farhelm_proto::SpawnPlacement::default());
            }
            let mut no_host = command_create("unused", "/no-host", "true", None, None);
            if let AgentVerb::Create { host, .. } = &mut no_host {
                *host = None;
            }
            for verb in [
                spawn,
                no_host,
                command_create(&own_name, "/named", "true", None, Some("key")),
            ] {
                let shown = format!("{verb:?}");
                let AgentOutcome::Ok {
                    reply: AgentReply::Created { session },
                } = handler.handle(origin, "asker", verb).await
                else {
                    panic!("{provider:?}: {shown} creates in the environment")
                };
                assert_eq!(
                    session.host_id,
                    crate::hosts::registry_row(&h.state, owned)
                        .await
                        .unwrap()
                        .entry_uuid,
                    "{provider:?}: {shown}"
                );
            }
            let AgentOutcome::Ok {
                reply: AgentReply::Deleted { outcome },
            } = handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Delete {
                        session_id: Some(full_id(&h, owned, "sibling")),
                        stop_if_running: true,
                    },
                )
                .await
            else {
                panic!("{provider:?}: a sibling in the same environment can be deleted")
            };
            // The leftover checkout reaches the asking agent and, whatever the
            // agent does with it, the user's notices bell.
            let left = "checkout left at /work/sibling; inspect it before removing it";
            assert_eq!(outcome.notice.as_deref(), Some(left), "{provider:?}");
            assert_late_delete_notice(&h, owned, left).await;
            assert_eq!(
                *seen.lock().unwrap(),
                [
                    "create:/spawned",
                    "create:/no-host",
                    "create:/named",
                    "delete:sibling"
                ],
                "{provider:?}"
            );
            assert!(
                host_row(&h, owned).await.is_some(),
                "{provider:?}: deleting a sibling is session-only and keeps the environment"
            );
            assert!(h.state.approvals.list().is_empty(), "{provider:?}");
        }
    }

    /// Prompt types into another session's running agent, which makes it the
    /// most dangerous verb an agent can aim across hosts, and its confinement
    /// rests only on the scoped target resolution in its own arm. Production
    /// refuses every prompt ahead of that arm while [`AGENT_PROMPTS_ENABLED`]
    /// is off, so [`confined_agents_reach_only_their_own_environment`], which
    /// uses the production handler, never reaches it. This test runs the
    /// handler with prompts enabled so that re-enabling them cannot ship a
    /// cross-host prompt from inside an environment.
    ///
    /// Spec: with agent prompts enabled, a Prompt from an agent in a sandbox
    /// or container to a session on another host (this machine or an SSH
    /// host) is refused with the one scope sentence, before any card and
    /// before any request to either supervisor; a Prompt to a sibling in its
    /// own environment is delivered there. Both providers.
    #[farhelm_testtrace::test]
    async fn confined_prompts_reach_only_their_own_environment() {
        for provider in [
            farhelm_proto::ProviderKind::Tensorlake,
            farhelm_proto::ProviderKind::Podman,
        ] {
            let (h, local, remote) = environment_fleet().await;
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let seen = spawn_environment_responder(peer);
            let owned = owned_environment(
                &h,
                provider,
                client_side,
                vec![session("asker", 50), session("sibling", 51)],
            )
            .await;
            let _gui = h.manager.ui_seat().hold();
            let handler = HelmAgentRequests::with_prompts_enabled(&h.state);
            let origin = origin_of(&h, owned);
            let prompt = |target: String| AgentVerb::Prompt {
                session_id: Some(target),
                prompt: "continue".into(),
            };

            // Both other hosts run farhelm commands without asking
            // (`environment_fleet`), so an unconfined prompt would reach
            // their supervisors at once; only the scope check stops it.
            let local_before = h.fleet.host_requests(local);
            let remote_before = h.fleet.host_requests(remote);
            for target in [
                full_id(&h, local, "local-live"),
                full_id(&h, remote, "remote-a"),
            ] {
                let (kind, message) = refused(
                    handler
                        .handle(origin, "asker", prompt(target.clone()))
                        .await,
                );
                assert_eq!(kind, ErrorKind::Unauthorized, "{provider:?}: {target}");
                assert_eq!(message, ENVIRONMENT_SCOPE_REFUSAL, "{provider:?}: {target}");
                assert!(
                    h.state.approvals.list().is_empty(),
                    "{provider:?}: no card for {target}"
                );
            }
            assert_eq!(h.fleet.host_requests(local), local_before, "{provider:?}");
            assert_eq!(h.fleet.host_requests(remote), remote_before, "{provider:?}");
            assert!(
                seen.lock().unwrap().is_empty(),
                "{provider:?}: nothing reached the environment"
            );

            let outcome = handler
                .handle(origin, "asker", prompt(full_id(&h, owned, "sibling")))
                .await;
            assert!(
                matches!(
                    outcome,
                    AgentOutcome::Ok {
                        reply: AgentReply::Prompted {}
                    }
                ),
                "{provider:?}: a sibling in the same environment can be prompted: {outcome:?}"
            );
            assert_eq!(
                *seen.lock().unwrap(),
                ["prompt-target:sibling", "prompt:sibling:continue"],
                "{provider:?}"
            );
        }
    }

    /// A confined origin's acting verbs still go through the ordinary card,
    /// decided by the environment host's own settings: lifting the blanket
    /// refusal must not lift approval with it. With "run farhelm commands
    /// without asking" off on the environment (its default), a spawn into the
    /// environment waits for a card naming the environment as the asking host,
    /// and Deny creates nothing.
    #[farhelm_testtrace::test]
    async fn confined_requests_still_ask_on_the_environment_hosts_card() {
        for provider in [
            farhelm_proto::ProviderKind::Tensorlake,
            farhelm_proto::ProviderKind::Podman,
        ] {
            let (h, _, _) = environment_fleet().await;
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let seen = spawn_environment_responder(peer);
            let owned =
                owned_environment(&h, provider, client_side, vec![session("asker", 50)]).await;
            h.store
                .set_commands_without_asking(owned, false)
                .await
                .unwrap();
            assert!(
                host_row(&h, owned).await.unwrap().yolo_without_asking,
                "{provider:?}: premise: environment hosts start allowing YOLO launches"
            );
            let _gui = h.manager.ui_seat().hold();
            let handler = HelmAgentRequests::for_state(&h.state);
            let origin = origin_of(&h, owned);
            let mut spawn = command_create("unused", "/spawned", "true", None, None);
            if let AgentVerb::Create { host, spawn, .. } = &mut spawn {
                *host = None;
                *spawn = Some(farhelm_proto::SpawnPlacement::default());
            }
            let task = tokio::spawn(async move { handler.handle(origin, "asker", spawn).await });
            let card = await_card(&h, &task).await;
            assert_eq!(
                card.host_id, owned,
                "{provider:?}: the environment host asks"
            );
            assert!(
                card.own_host_session_action,
                "{provider:?}: a same-host spawn"
            );
            assert_eq!(
                answer_card(&h, "deny").await,
                axum::http::StatusCode::NO_CONTENT
            );
            let (kind, message) = refused(task.await.unwrap());
            assert!(message.contains("declined"), "{provider:?}: {message}");
            assert_eq!(kind, ErrorKind::Unauthorized, "{provider:?}");
            assert!(
                seen.lock().unwrap().is_empty(),
                "{provider:?}: Deny created nothing"
            );
        }
    }

    /// Agents on ordinary hosts keep their limits on other sessions' environments: only the user deletes one, no create
    /// can aim at an environment's host entry, whether by its name or through a template that holds its install's
    /// identity, and recipe templates stay out of the agent template verbs. Checked for both providers because the rule
    /// rests on the session-owned row, not on a provider.
    #[farhelm_testtrace::test]
    async fn ordinary_agents_cannot_delete_or_target_other_environments() {
        for provider in [
            farhelm_proto::ProviderKind::Tensorlake,
            farhelm_proto::ProviderKind::Podman,
        ] {
            let (h, local, _) = environment_fleet().await;
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let seen = spawn_environment_responder(peer);
            let owned = owned_environment(
                &h,
                provider,
                client_side,
                vec![session("owned-session", 50)],
            )
            .await;
            let _gui = h.manager.ui_seat().hold();
            let handler = HelmAgentRequests::for_state(&h.state);
            let ordinary = origin_of(&h, local);
            let own_name = listed_name(&h, owned).await;
            put_template(
                &h,
                "recipe-template",
                farhelm_proto::launcher::TemplateFields {
                    recipe: Some("dev".into()),
                    ..command_template("true")
                },
            )
            .await;
            let (kind, message) = refused(
                handler
                    .handle(
                        ordinary,
                        "local-live",
                        AgentVerb::Delete {
                            session_id: Some(full_id(&h, owned, "owned-session")),
                            stop_if_running: true,
                        },
                    )
                    .await,
            );
            assert_eq!(kind, ErrorKind::Unauthorized, "{provider:?}");
            assert_eq!(
                message, "Only the user can delete a sandbox or container session in Farhelm",
                "{provider:?}"
            );
            let (kind, message) = refused(
                handler
                    .handle(
                        ordinary,
                        "local-live",
                        command_create(&own_name, "/work", "true", None, None),
                    )
                    .await,
            );
            assert_eq!(kind, ErrorKind::NotFound, "{provider:?}: {message}");

            // A template names its host by install identity, so one can hold the identity of an environment's install.
            let owned_view = crate::hosts::host_views(&h.state)
                .await
                .unwrap()
                .into_iter()
                .find(|view| view.id == owned)
                .unwrap();
            assert!(owned_view.is_session_owned, "premise: {provider:?}");
            assert_eq!(
                owned_view.identity.as_deref(),
                Some("owned-install"),
                "premise: {provider:?}: the template below names this install"
            );
            put_template(
                &h,
                "at-environment",
                farhelm_proto::launcher::TemplateFields {
                    host: Some("owned-install".into()),
                    ..command_template("true")
                },
            )
            .await;
            let (kind, message) = refused(
                handler
                    .handle(
                        ordinary,
                        "local-live",
                        template_create(&["at-environment"], None),
                    )
                    .await,
            );
            assert_eq!(kind, ErrorKind::InvalidRequest, "{provider:?}: {message}");
            assert!(
                message.contains("names an install no host here has"),
                "{provider:?}: {message}"
            );
            for verb in [
                AgentVerb::TemplateDelete {
                    name: "recipe-template".into(),
                },
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    name: "recipe-template".into(),
                    fields: farhelm_proto::launcher::TemplateFields {
                        name: Some("edited".into()),
                        ..Default::default()
                    },
                    host: None,
                    shortcuts: Default::default(),
                },
            ] {
                let (kind, message) = refused(handler.handle(ordinary, "local-live", verb).await);
                assert_eq!(kind, ErrorKind::Unauthorized, "{provider:?}");
                assert_eq!(
                    message,
                    "Manage recipe templates in Farhelm's GUI. From an ordinary host, launch one with `farhelm agent create --template`.",
                    "{provider:?}"
                );
            }
            let AgentOutcome::Ok {
                reply: AgentReply::Hosts { hosts, .. },
            } = handler
                .handle(ordinary, "local-live", AgentVerb::Hosts {})
                .await
            else {
                panic!("{provider:?}: an ordinary origin lists ordinary hosts")
            };
            assert!(
                !hosts.iter().any(|host| host.name == own_name),
                "{provider:?}"
            );
            let AgentOutcome::Ok {
                reply: AgentReply::Templates { templates, .. },
            } = handler
                .handle(ordinary, "local-live", AgentVerb::Templates {})
                .await
            else {
                panic!("{provider:?}: an ordinary origin lists ordinary templates")
            };
            assert!(
                !templates
                    .iter()
                    .any(|template| template.name == "recipe-template"),
                "{provider:?}"
            );
            assert!(h.state.approvals.list().is_empty(), "{provider:?}");
            assert!(seen.lock().unwrap().is_empty(), "{provider:?}");
            assert!(host_row(&h, owned).await.is_some(), "{provider:?}");
        }
    }

    /// Store the managed-Ubuntu fixture recipe as `name`, which every provider
    /// can run, so a launch test can target it at the stand-in container place.
    async fn put_recipe(h: &Harness, name: &str) {
        assert!(
            h.store
                .create_tensorlake_recipe(
                    name.into(),
                    crate::environment::recipes::tests_support::save()
                )
                .await
                .unwrap()
                .is_ok(),
            "premise: the fixture recipe is stored"
        );
    }

    /// The session-owned rows the registry holds: what a launch would have
    /// registered before building anything.
    async fn owned_rows(h: &Harness) -> Vec<HostId> {
        h.store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .filter(|row| row.is_session_owned())
            .map(|row| row.id)
            .collect()
    }

    /// A command launch into a new environment's home, the flags every
    /// environment-launch test sends.
    fn environment_edits() -> farhelm_proto::launcher::TemplateFields {
        environment_edits_with("true")
    }

    /// [`environment_edits`] running `command` instead of `true`.
    fn environment_edits_with(command: &str) -> farhelm_proto::launcher::TemplateFields {
        farhelm_proto::launcher::TemplateFields {
            destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                "~".into(),
            )),
            ..command_template(command)
        }
    }

    /// A new environment requested by an agent always waits for the user's
    /// own Allow, even from a host the user lets run every command without
    /// asking: the card is the creation confirmation for a new machine, and
    /// for Tensorlake a bill (R-4DZPF, R-VC2HW). If any
    /// host setting could skip it, an agent could create machines silently.
    ///
    /// Spec: `create --recipe` with `--container-host`, a plain create naming
    /// a recipe template, and a clone of a container session each show one
    /// `LaunchEnvironment` card that requires a direct Allow and carries the
    /// scope for that recipe and place, without the recipe's sandbox size
    /// (R-XRQAT); Deny creates nothing (no environment row, no build).
    #[farhelm_testtrace::test]
    async fn environment_launches_always_ask_and_deny_creates_nothing() {
        let (h, local, _, containers) = container_fleet().await;
        assert!(
            h.store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .find(|row| row.id == local)
                .unwrap()
                .commands_without_asking,
            "premise: the asking host runs every command without asking"
        );
        put_recipe(&h, "dev").await;
        put_template(
            &h,
            "dev-container",
            farhelm_proto::launcher::TemplateFields {
                target: Some(farhelm_proto::LaunchTarget::Environment {
                    recipe: "dev".into(),
                    place: farhelm_proto::Place::PodmanHost(local),
                }),
                ..environment_edits()
            },
        )
        .await;
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let _seen = spawn_environment_responder(peer);
        let owned = owned_environment(
            &h,
            farhelm_proto::ProviderKind::Podman,
            client_side,
            vec![session("contained", 50)],
        )
        .await;
        let before = owned_rows(&h).await;
        let _gui = h.manager.ui_seat().hold();
        let local_name = listed_name(&h, local).await;
        let mut from_template = command_create("unused", "~", "true", None, None);
        if let AgentVerb::Create {
            host, templates, ..
        } = &mut from_template
        {
            *host = None;
            templates.push("dev-container".into());
        }
        for (verb, expected_verb, copies) in [
            (
                AgentVerb::CreateEnvironment {
                    recipe: "dev".into(),
                    container_host: Some(local_name.clone()),
                    templates: Vec::new(),
                    edits: environment_edits(),
                },
                LaunchVerb::Create,
                false,
            ),
            (from_template, LaunchVerb::Create, false),
            (
                AgentVerb::Clone {
                    source_session_id: Some(full_id(&h, owned, "contained")),
                    host: None,
                    cwd: None,
                    title: None,
                    intent_key: None,
                    confirm_yolo: false,
                },
                LaunchVerb::Clone,
                true,
            ),
        ] {
            let shown = format!("{verb:?}");
            let handler = HelmAgentRequests::for_state(&h.state);
            let origin = origin_of(&h, local);
            let mut task =
                tokio::spawn(async move { handler.handle(origin, "local-live", verb).await });
            let card = await_card_or_outcome(&h, &mut task).await;
            let ApprovalAction::LaunchEnvironment {
                verb,
                scope,
                place_name,
                source,
                ..
            } = &card.action
            else {
                panic!("{shown}: an environment launch card, got {:?}", card.action)
            };
            assert_eq!(*verb, expected_verb, "{shown}");
            assert_eq!(
                *scope,
                CreationScope {
                    recipe: "dev".into(),
                    place: farhelm_proto::Place::PodmanHost(local),
                    ownership: CreationOwnership::Session,
                    size: None,
                    billed: false,
                    allow_build: true,
                    allow_prepare: true,
                },
                "{shown}"
            );
            assert_eq!(place_name.as_deref(), Some(local_name.as_str()), "{shown}");
            assert_eq!(source.is_some(), copies, "{shown}");
            assert!(card.action.requires_direct_allow(), "{shown}");
            assert!(!card.own_host_session_action, "{shown}");
            assert_eq!(
                answer_card(&h, "deny").await,
                axum::http::StatusCode::NO_CONTENT
            );
            let (kind, message) = refused(task.await.unwrap());
            assert_eq!(kind, ErrorKind::Unauthorized, "{shown}: {message}");
            assert!(message.contains("declined"), "{shown}: {message}");
            assert_eq!(
                owned_rows(&h).await,
                before,
                "{shown}: Deny registered nothing"
            );
        }
        assert_eq!(
            containers.builds.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "Deny started no build"
        );
    }

    /// Allow on an environment card runs the launcher's own launch task, the
    /// one path that registers, builds and cleans up environments; an agent
    /// must not get a second, weaker implementation of it.
    ///
    /// Spec: a container-only recipe needs no sandbox size, including on
    /// the agent path. After Allow the task registers the environment, asks the
    /// provider to prepare the recipe (here refused by the stand-in), and on
    /// that failure removes the environment it registered and reports
    /// "Not launched." with the provider's reason to the agent.
    #[farhelm_testtrace::test]
    async fn an_allowed_environment_launch_runs_the_launch_task() {
        let (h, local, _, containers) = container_fleet().await;
        let ended = h.state.provisioning.observe_launch_end();
        let mut save = crate::environment::recipes::tests_support::save();
        save.base = farhelm_proto::recipes::RecipeBase::ContainerImage {
            reference: "example.test/team/dev".into(),
            user: "dev".into(),
        };
        save.size = None;
        let saved = h
            .store
            .create_tensorlake_recipe("dev".into(), save)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(saved.size, None);
        let before = owned_rows(&h).await;
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let local_name = listed_name(&h, local).await;
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::CreateEnvironment {
                        recipe: "dev".into(),
                        container_host: Some(local_name),
                        templates: Vec::new(),
                        edits: environment_edits(),
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert!(matches!(
            card.action,
            ApprovalAction::LaunchEnvironment { .. }
        ));
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let (_, message) = refused(task.await.unwrap());
        assert!(message.contains("Not launched."), "{message}");
        assert!(message.contains(STAND_IN_BUILD_REFUSAL), "{message}");
        // The agent got the reason directly. No duplicate in the bell.
        ended.await;
        assert!(h.store.notices().await.unwrap().notices.is_empty());
        assert_eq!(
            containers.builds.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "Allow reached the provider's preparation exactly once"
        );
        assert_eq!(
            owned_rows(&h).await,
            before,
            "the failed launch removed the environment it registered"
        );
    }

    /// Spec: when the user allows an agent's launch in a new container and the launch succeeds, the agent is answered
    /// with the ID of the new session, under the host entry the launch made for that container (R-J2P84, R-4K56R).
    ///
    /// Why: the ID tells the agent which session is the one it asked for. The stand-in provider of the other launch
    /// tests here refuses every build, so this one runs the real container provider over the provisioning fixture's
    /// scripted Podman commands.
    #[farhelm_testtrace::test]
    async fn an_allowed_container_launch_answers_with_the_new_session() {
        let fixture = crate::provisioning::session_launch_failure_tests::Fixture::new().await;
        let h = &fixture.harness;
        let _gui = h.manager.ui_seat().hold();
        // The container's supervisor can only be scripted once the launch has registered the container's host, so its
        // start waits for that.
        fixture.commands.gate_session();
        let origin = origin_of(h, fixture.place);
        let place = listed_name(h, fixture.place).await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::CreateEnvironment {
                        recipe: "dev".into(),
                        container_host: Some(place),
                        templates: Vec::new(),
                        edits: environment_edits(),
                    },
                )
                .await
        });
        let card = await_card(h, &task).await;
        assert!(matches!(
            card.action,
            ApprovalAction::LaunchEnvironment { .. }
        ));
        assert_eq!(
            answer_card(h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let container = fixture.at_session_run().await;
        let supervisor = fixture.peer(container, false, false);
        fixture.commands.release_session();
        let outcome = tokio::time::timeout(std::time::Duration::from_secs(20), task)
            .await
            .expect("the launch ends once its container may start")
            .unwrap();
        let AgentOutcome::Ok {
            reply: AgentReply::Created { session },
        } = outcome
        else {
            panic!("the allowed launch succeeds, got {outcome:?}")
        };
        assert_eq!(session.id, h.session_ref(container, "initial"));
        supervisor
            .await
            .expect("the scripted supervisor saw the create it expects");
    }

    /// Spec: for a Tensorlake sandbox the user's Allow is enough to start the launch, also when automatic creation is
    /// off (R-VC2HW).
    ///
    /// Why: with that setting off, the launcher refuses a launch until the user has confirmed the charges. The card
    /// already asked, so an agent that got that refusal after an Allow would have no way on. The account here is
    /// offline, so the launch fails once it has started. Its own "Not launched." is what shows that it did.
    #[farhelm_testtrace::test]
    async fn an_allowed_tensorlake_launch_needs_no_second_confirmation() {
        let (h, local, _, _) = container_fleet().await;
        built_agent_recipe(&h, false).await;
        h.state.tensorlake.ensure_host_key().await.unwrap();
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::CreateEnvironment {
                        recipe: "dev".into(),
                        container_host: None,
                        templates: Vec::new(),
                        edits: environment_edits(),
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert!(matches!(
            card.action,
            ApprovalAction::LaunchEnvironment { .. }
        ));
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = tokio::time::timeout(std::time::Duration::from_secs(20), task)
            .await
            .expect("the offline account ends the launch")
            .unwrap();
        let (_, message) = refused(outcome);
        assert!(
            message.starts_with("Not launched."),
            "the launch started: {message}"
        );
        assert!(
            message.contains("this helm cannot make outbound connections"),
            "the offline Tensorlake account ended it, not the stand-in container provider: {message}"
        );
        assert!(!message.contains("Confirm the charges"), "{message}");
    }

    /// An environment launch held while it is being set up, for the tests of
    /// what ends the helm's wait for one.
    struct HeldLaunch {
        /// The supervisor of the asking session's host. It answers nothing by
        /// itself, so a test decides when a Delete of the asker ends, as the
        /// real one's request fence would.
        supervisor: crate::rest_harness::FakeSupervisor,
        /// The asking agent's request.
        request: tokio::task::JoinHandle<AgentOutcome>,
        /// Holds the launch's image build.
        build: Arc<ProviderGate>,
        /// The session-owned rows from before the launch registered its own.
        rows_before: Vec<HostId>,
    }

    /// Have `remote-a` on `remote` ask for a new container on the local host,
    /// allow it, and return once its image build is being held. The caller
    /// holds the UI seat, without which no card is shown.
    async fn hold_environment_launch(
        h: &Harness,
        remote: HostId,
        containers: &RunningContainers,
    ) -> HeldLaunch {
        use crate::rest_harness::FakeSupervisor;

        // The fleet's scripted host only lists sessions, so the asker's host
        // reconnects to a supervisor that this test answers for.
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let supervisor = tokio::spawn(FakeSupervisor::accept(peer_side));
        let incarnation = h.manager.status(remote).unwrap().incarnation;
        h.fleet
            .edit(remote, |script| script.peer = Some(client_side));
        h.fleet.kill_connection(remote);
        h.await_refreshed_after(remote, incarnation).await;
        let supervisor = supervisor.await.unwrap();

        put_recipe(h, "dev").await;
        let build = Arc::new(ProviderGate::default());
        *containers.build_gate.lock().unwrap() = Some(Arc::clone(&build));
        let rows_before = owned_rows(h).await;
        let place = listed_name(h, local_id(&h.store).await).await;
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(h, remote);
        let request = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "remote-a",
                    AgentVerb::CreateEnvironment {
                        recipe: "dev".into(),
                        container_host: Some(place),
                        templates: Vec::new(),
                        edits: environment_edits(),
                    },
                )
                .await
        });
        await_card(h, &request).await;
        assert_eq!(
            answer_card(h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        tokio::time::timeout(std::time::Duration::from_secs(20), build.entered.notified())
            .await
            .expect("the allowed launch reached its image build");
        assert!(
            !request.is_finished(),
            "premise: the agent is waiting for the launch"
        );
        HeldLaunch {
            supervisor,
            request,
            build,
            rows_before,
        }
    }

    /// The asking agent missed this failure and the environment host is
    /// gone. The single app-wide entry has to stand on its own.
    async fn assert_failed_launch_notice(h: &Harness) {
        let notices = h.store.notices().await.unwrap().notices;
        assert_eq!(notices.len(), 1, "{notices:?}");
        let notice = &notices[0];
        assert!(notice.host.is_none() && !notice.read && !notice.resolved);
        let farhelm_proto::notices::NoticeContent::AgentEnvironmentLaunchFailed {
            recipe,
            provider,
            place_name,
            reason,
        } = &notice.content
        else {
            panic!("expected the agent launch failure, got {notice:?}");
        };
        assert_eq!(recipe, "dev");
        assert_eq!(*provider, farhelm_proto::ProviderKind::Podman);
        let place = listed_name(h, local_id(&h.store).await).await;
        assert_eq!(place_name.as_ref(), Some(&place));
        assert!(reason.contains(STAND_IN_BUILD_REFUSAL), "{reason}");
        assert!(!reason.contains("Not launched."), "{reason}");
    }

    /// A lost connection leaves the mutation running. Retire it during
    /// the build and require the wait to end before allowing that build
    /// to fail. Only clean removal leaves the bell to report the failure.
    #[farhelm_testtrace::test]
    async fn retiring_the_asking_connection_ends_the_wait_for_an_environment_launch() {
        for cleanup_fails in [false, true] {
            let (h, _, remote, containers) = container_fleet().await;
            let _gui = h.manager.ui_seat().hold();
            let HeldLaunch {
                supervisor: _supervisor,
                request,
                build,
                rows_before,
            } = hold_environment_launch(&h, remote, &containers).await;
            containers
                .fail_destroy
                .store(cleanup_fails, std::sync::atomic::Ordering::SeqCst);
            let ended = h.state.provisioning.observe_launch_end();
            h.manager.status(remote).unwrap().client.unwrap().retire();
            let outcome = tokio::time::timeout(std::time::Duration::from_secs(20), request)
                .await
                .expect("retirement ends the wait with the build held")
                .unwrap();
            assert_eq!(refused(outcome).0, ErrorKind::Timeout);
            assert_eq!(owned_rows(&h).await.len(), rows_before.len() + 1);
            build.release.notify_one();
            ended.await;
            assert_eq!(
                containers
                    .destroys
                    .load(std::sync::atomic::Ordering::SeqCst),
                1
            );
            if cleanup_fails {
                assert_eq!(owned_rows(&h).await.len(), rows_before.len() + 1);
                assert!(h.store.notices().await.unwrap().notices.is_empty());
            } else {
                assert_eq!(owned_rows(&h).await, rows_before);
                assert_failed_launch_notice(&h).await;
            }
        }
    }

    /// Why: the supervisor makes a user's Delete wait until the helm answers
    /// the command the session's agent has in flight, and an environment can
    /// take half an hour to set up. A user who deletes or replaces the session
    /// must not wait for that, and the environment they allowed must not be
    /// lost either.
    ///
    /// Spec: with an allowed launch still being set up, the user's Delete of
    /// the asking session, and the Delete inside a Replace of it, end the
    /// agent's wait before the supervisor has answered that Delete. The agent
    /// hears an unknown outcome (`Timeout`) that says the launch carries on and
    /// names no number of minutes. The launch does carry on: its environment
    /// stays registered, and once the build is let go the launch task runs to
    /// its own end (here a failure, which removes the environment and
    /// leaves the reason in the bell).
    #[farhelm_testtrace::test]
    async fn a_users_delete_or_replace_ends_the_wait_for_an_environment_launch() {
        use farhelm_proto::ControlMsg;
        use tower::ServiceExt as _;

        for replace in [false, true] {
            let (h, _, remote, containers) = container_fleet().await;
            let _gui = h.manager.ui_seat().hold();
            let HeldLaunch {
                mut supervisor,
                request,
                build,
                rows_before,
            } = hold_environment_launch(&h, remote, &containers).await;

            let asker = h.session_ref(remote, "remote-a");
            let (method, uri, body) = if replace {
                ("POST", format!("/api/sessions/{asker}/replace"), "{}")
            } else {
                ("DELETE", format!("/api/sessions/{asker}"), "")
            };
            let router = h.router();
            let deletion = tokio::spawn(
                router.oneshot(
                    axum::http::Request::builder()
                        .method(method)
                        .uri(uri)
                        .header("host", "127.0.0.1:7433")
                        .header("content-type", "application/json")
                        .body(axum::body::Body::from(body))
                        .unwrap(),
                ),
            );
            if replace {
                let ControlMsg::CreateSession { req_id, cwd, .. } = supervisor.recv().await else {
                    panic!("Replace creates its new session first");
                };
                supervisor
                    .send(&ControlMsg::SessionCreated {
                        req_id,
                        session: SessionInfo {
                            cwd,
                            ..session("replacement", 100)
                        },
                    })
                    .await;
            }
            let ControlMsg::DeleteSession {
                req_id, session_id, ..
            } = supervisor.recv().await
            else {
                panic!("replace {replace}: expected the asking session's Delete");
            };
            assert_eq!(session_id, "remote-a");

            let outcome = tokio::time::timeout(std::time::Duration::from_secs(20), request)
                .await
                .expect("the wait ends while the Delete is still unanswered")
                .unwrap();
            let (kind, message) = refused(outcome);
            assert_eq!(kind, ErrorKind::Timeout, "replace {replace}: {message}");
            assert!(message.contains("it carries on"), "{message}");
            assert!(!message.contains("minutes"), "{message}");
            assert_eq!(
                owned_rows(&h).await.len(),
                rows_before.len() + 1,
                "replace {replace}: the launch still holds its environment"
            );

            supervisor
                .send(&ControlMsg::SessionDeleted {
                    req_id,
                    archived: false,
                    notice: None,
                })
                .await;
            assert_eq!(
                deletion.await.unwrap().unwrap().status(),
                axum::http::StatusCode::OK,
                "replace {replace}"
            );
            let ended = h.state.provisioning.observe_launch_end();
            build.release.notify_one();
            ended.await;
            assert_eq!(owned_rows(&h).await, rows_before);
            assert_failed_launch_notice(&h).await;
            assert_eq!(
                containers.builds.load(std::sync::atomic::Ordering::SeqCst),
                1,
                "replace {replace}: one launch ran, once"
            );
        }
    }

    /// Why: an agent's Delete of a session with a command in flight is refused
    /// rather than made to wait (R-91RPV). If it also ended the wait, the
    /// target's agent would lose the result of its launch to a Delete that
    /// deleted nothing.
    ///
    /// Spec: another agent's Delete reaches the target's supervisor, which
    /// refuses it as it does while the fence is held. The launch's agent then
    /// still gets the launch's own result, not the unknown outcome.
    #[farhelm_testtrace::test]
    async fn an_agents_delete_leaves_the_wait_for_an_environment_launch_running() {
        use farhelm_proto::ControlMsg;

        let (h, local, remote, containers) = container_fleet().await;
        let _gui = h.manager.ui_seat().hold();
        let HeldLaunch {
            mut supervisor,
            request,
            build,
            ..
        } = hold_environment_launch(&h, remote, &containers).await;

        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let target = h.session_ref(remote, "remote-a");
        let deletion = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::Delete {
                        session_id: Some(target),
                        stop_if_running: true,
                    },
                )
                .await
        });
        let ControlMsg::DeleteSession {
            req_id,
            refuse_if_agent_request_in_flight,
            ..
        } = supervisor.recv().await
        else {
            panic!("expected the agent's Delete");
        };
        assert!(
            refuse_if_agent_request_in_flight,
            "premise: an agent's Delete asks not to wait"
        );
        supervisor
            .send(&ControlMsg::Error {
                req_id,
                kind: ErrorKind::Conflict,
                message: "the target session has a Farhelm command in flight".into(),
                create_unaccepted: false,
            })
            .await;
        let (kind, message) = refused(deletion.await.unwrap());
        assert_eq!(kind, ErrorKind::Conflict, "{message}");

        build.release.notify_one();
        let outcome = tokio::time::timeout(std::time::Duration::from_secs(20), request)
            .await
            .expect("the launch ends")
            .unwrap();
        let (kind, message) = refused(outcome);
        assert_ne!(kind, ErrorKind::Timeout, "{message}");
        assert!(message.contains(STAND_IN_BUILD_REFUSAL), "{message}");
    }

    /// Allow stays bound to the container host through registration. A
    /// separate requesting host lets the target reconnect while its durable
    /// claim stays the same, independently of changes to the claim itself.
    #[farhelm_testtrace::test]
    async fn changed_container_place_refuses_agent_launch_before_registration() {
        enum Change {
            ClaimWhileWaiting,
            ClaimAfterAllow,
            ReconnectWhileWaiting,
        }
        for change in [
            Change::ClaimWhileWaiting,
            Change::ClaimAfterAllow,
            Change::ReconnectWhileWaiting,
        ] {
            let (h, local, remote, containers) = container_fleet().await;
            put_recipe(&h, "dev").await;
            let before = owned_rows(&h).await;
            let origin = origin_of(&h, remote);
            let incarnation = h.manager.status(local).unwrap().incarnation;
            let claim = h.store.podman_place_identity(local).await.unwrap().unwrap();
            let place = listed_name(&h, local).await;
            let _gui = h.manager.ui_seat().hold();
            let handler = HelmAgentRequests::for_state(&h.state);
            let task = tokio::spawn(async move {
                handler
                    .handle(
                        origin,
                        "remote-a",
                        AgentVerb::CreateEnvironment {
                            recipe: "dev".into(),
                            container_host: Some(place),
                            templates: Vec::new(),
                            edits: environment_edits(),
                        },
                    )
                    .await
            });
            let card = await_card(&h, &task).await;
            assert!(
                matches!(&card.action, ApprovalAction::LaunchEnvironment { scope, .. }
                if scope.place == farhelm_proto::Place::PodmanHost(local))
            );
            let gate = Arc::new(tokio::sync::Barrier::new(2));
            match change {
                Change::ClaimWhileWaiting => {
                    claim_fixture_container_place(&h, local, 1001).await;
                }
                Change::ClaimAfterAllow => {
                    *containers.next_place_read.lock().unwrap() = Some(Arc::clone(&gate));
                }
                Change::ReconnectWhileWaiting => {
                    h.fleet.kill_connection(local);
                    h.await_refreshed_after(local, incarnation).await;
                    assert_ne!(h.manager.status(local).unwrap().incarnation, incarnation);
                    assert_eq!(
                        h.store.podman_place_identity(local).await.unwrap(),
                        Some(claim)
                    );
                }
            }
            assert_eq!(
                answer_card(&h, "allow").await,
                axum::http::StatusCode::NO_CONTENT
            );
            if matches!(change, Change::ClaimAfterAllow) {
                tokio::time::timeout(std::time::Duration::from_secs(5), async {
                    gate.wait().await;
                    assert!(!task.is_finished());
                    claim_fixture_container_place(&h, local, 1001).await;
                    gate.wait().await;
                })
                .await
                .expect("the approved task reached the preregistration place read");
            }
            let (kind, message) = refused(task.await.unwrap());
            assert_eq!(kind, ErrorKind::Unavailable);
            let expected = if matches!(change, Change::ClaimAfterAllow) {
                "changed before launch"
            } else {
                "waited for approval"
            };
            assert!(message.contains(expected), "{message}");
            assert_eq!(owned_rows(&h).await, before);
            assert_eq!(
                containers.builds.load(std::sync::atomic::Ordering::SeqCst),
                0
            );
        }
    }

    /// The refusals that keep an environment launch honest come before any
    /// card: a key a retry could never find, a `--conversation` that a new
    /// environment's fresh agent could not resume, overrides a copy into a new
    /// environment cannot honor, retired agents (including a clone's saved
    /// declaration), and a place that cannot run one. A card for
    /// any of these would ask the user to approve something that then fails
    /// or quietly does something else.
    #[farhelm_testtrace::test]
    async fn environment_launches_refuse_what_they_cannot_honor_without_a_card() {
        let (h, local, remote, containers) = container_fleet().await;
        put_recipe(&h, "dev").await;
        put_template(
            &h,
            "dev-container",
            farhelm_proto::launcher::TemplateFields {
                target: Some(farhelm_proto::LaunchTarget::Environment {
                    recipe: "dev".into(),
                    place: farhelm_proto::Place::PodmanHost(local),
                }),
                ..environment_edits()
            },
        )
        .await;
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let _seen = spawn_environment_responder(peer);
        let owned = owned_environment(
            &h,
            farhelm_proto::ProviderKind::Podman,
            client_side,
            vec![
                retired_source("contained", farhelm_proto::LaunchHarness::Cursor),
                retired_source("old-grok", farhelm_proto::LaunchHarness::Grok),
            ],
        )
        .await;
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let remote_name = listed_name(&h, remote).await;
        let own_name = listed_name(&h, owned).await;
        let mut keyed = command_create("unused", "~", "true", None, Some("key"));
        if let AgentVerb::Create {
            host, templates, ..
        } = &mut keyed
        {
            *host = None;
            templates.push("dev-container".into());
        }
        let named = AgentVerb::Create {
            conversation: Some("ab850620-df01-4899-b536-8479835f6dc0".into()),
            host: None,
            templates: vec!["dev-container".into()],
            edits: farhelm_proto::launcher::TemplateFields {
                kind: Some(farhelm_proto::launcher::LauncherKind::Agent),
                agent: Some(farhelm_proto::LaunchHarness::Codex),
                ..Default::default()
            },
            intent_key: None,
            confirm_yolo: false,
            spawn: None,
        };
        let clone = |host: Option<&str>, cwd: Option<&str>, key: Option<&str>| AgentVerb::Clone {
            source_session_id: Some(full_id(&h, owned, "contained")),
            host: host.map(str::to_string),
            cwd: cwd.map(str::to_string),
            title: None,
            intent_key: key.map(str::to_string),
            confirm_yolo: false,
        };
        let on = |container_host: &str| AgentVerb::CreateEnvironment {
            recipe: "dev".into(),
            container_host: Some(container_host.to_string()),
            templates: Vec::new(),
            edits: environment_edits(),
        };
        let local_name = listed_name(&h, local).await;
        let retired = |harness| AgentVerb::CreateEnvironment {
            recipe: "dev".into(),
            container_host: Some(local_name.clone()),
            templates: Vec::new(),
            edits: farhelm_proto::launcher::TemplateFields {
                agent: Some(harness),
                command: Some("wrapper {farhelm_args}".into()),
                ..environment_edits()
            },
        };
        assert_eq!(owned_rows(&h).await, vec![owned]);
        for (verb, expected) in [
            (keyed, "an idempotency key cannot be used"),
            (named, "--conversation cannot be used"),
            (retired(farhelm_proto::LaunchHarness::Cursor), "Cursor"),
            (retired(farhelm_proto::LaunchHarness::Grok), "Grok (old)"),
            (
                AgentVerb::Clone {
                    source_session_id: Some(full_id(&h, owned, "old-grok")),
                    host: None,
                    cwd: None,
                    title: None,
                    intent_key: None,
                    confirm_yolo: false,
                },
                "Grok (old)",
            ),
            (clone(None, None, None), "Cursor"),
            (clone(Some(&remote_name), None, None), "takes no --host"),
            (clone(None, Some("/work"), None), "takes no --cwd"),
            (
                clone(None, None, Some("key")),
                "an idempotency key cannot be used",
            ),
            (
                on(&remote_name),
                "cannot run sandboxes or containers right now",
            ),
            (on(&own_name), "no host named"),
            (
                AgentVerb::Clone {
                    source_session_id: Some(full_id(&h, local, "local-live")),
                    host: None,
                    cwd: None,
                    title: None,
                    intent_key: None,
                    confirm_yolo: false,
                },
                "--host is required",
            ),
        ] {
            let shown = format!("{verb:?}");
            let (_, message) = refused(handler.handle(origin, "local-live", verb).await);
            assert!(message.contains(expected), "{shown}: {message}");
            assert!(h.state.approvals.list().is_empty(), "{shown}: no card");
        }
        assert_eq!(owned_rows(&h).await, vec![owned]);
        assert_eq!(
            containers.builds.load(std::sync::atomic::Ordering::SeqCst),
            0
        );
    }

    /// An agent's environment launch whose first create would exceed the
    /// 64 KiB combined create bound (R-34SJ0) is refused before any card,
    /// with no environment row and no build, although its title and command
    /// each fit their own limits and the request itself fits the asking
    /// supervisor's bound.
    ///
    /// Why it matters: the card would ask the user to approve a machine whose
    /// first session the new host's supervisor then refuses, after the
    /// environment exists (R-TQM8X). The asking supervisor's own 64 KiB bound
    /// covers only the request's own fields; a stored template merged in at
    /// the helm can push the create past the combined bound, which is the
    /// case here: the long command comes from a template and the request
    /// carries only the long title.
    #[farhelm_testtrace::test]
    async fn an_environment_launch_over_the_combined_create_bound_gets_no_card() {
        let (h, local, _, containers) = container_fleet().await;
        put_recipe(&h, "dev").await;
        let title = "t".repeat(40 * 1024);
        let command = format!("true #{}", "c".repeat(30 * 1024));
        put_template(&h, "long-command", environment_edits_with(&command)).await;
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let local_name = listed_name(&h, local).await;
        let before = owned_rows(&h).await;
        let edits = farhelm_proto::launcher::TemplateFields {
            name: Some(title.clone()),
            ..Default::default()
        };
        // Premises: each field fits its own limit, the request the asking
        // supervisor relays fits its bound, and only the merged create does
        // not.
        assert!(title.len() <= farhelm_proto::text::MAX_SESSION_TITLE_BYTES);
        assert!(serde_json::to_string(&edits).unwrap().len() <= farhelm_proto::CREATE_FIELD_CAP);
        assert!(title.len() + command.len() > farhelm_proto::CREATE_FIELD_CAP);
        let verb = AgentVerb::CreateEnvironment {
            recipe: "dev".into(),
            container_host: Some(local_name),
            templates: vec!["long-command".to_string()],
            edits,
        };
        // With the UI seat held, a regression would park the request on an
        // approval card; the timeout turns that into a failure, not a hang.
        let reply = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            handler.handle(origin, "local-live", verb),
        )
        .await
        .expect("refused before any card, not waiting on one");
        let (_, message) = refused(reply);
        assert!(
            message.contains("fields together")
                && message.contains("exceeding the 65536-byte limit"),
            "the combined bound refuses it: {message}"
        );
        assert!(h.state.approvals.list().is_empty(), "no card");
        assert_eq!(owned_rows(&h).await, before);
        assert_eq!(
            containers.builds.load(std::sync::atomic::Ordering::SeqCst),
            0
        );
    }

    /// Supply a built source and account without creating the local key.
    /// The test helm's provider is offline even with an API key configured.
    async fn built_agent_recipe(h: &Harness, skip: bool) {
        put_recipe(h, "dev").await;
        h.store
            .save_tensorlake_config(farhelm_proto::tensorlake::SaveSettings {
                api_key: Some("fixture-key".into()),
                create_without_asking: Some(skip),
                ..Default::default()
            })
            .await
            .ok()
            .unwrap();
        h.store
            .update_tensorlake_recipe_state("dev", |recipe, state| {
                state.snapshot = Some(crate::tensorlake::build::BuiltSnapshot {
                    id: "fixture-snapshot".into(),
                    base: recipe.base.clone(),
                    disk_gb: recipe.size.unwrap().disk_gb,
                    packages: recipe.packages.clone(),
                    ..Default::default()
                });
            })
            .await
            .unwrap()
            .unwrap();
        let settings = h.state.tensorlake.settings().await.unwrap();
        assert!(settings.api_key_set);
        assert_eq!(settings.create_without_asking, skip);
    }

    /// The user's saved skip cannot waive an agent's card or authorize a
    /// larger machine after the card opened. The card carries the size and
    /// the billed preparation that Allow covers (R-XRQAT), and even a direct
    /// Allow for that earlier size must fail before registration once the
    /// recipe has changed.
    #[farhelm_testtrace::test]
    async fn agent_allow_refuses_a_changed_size_even_with_skip_enabled() {
        let (h, local, _, _) = container_fleet().await;
        built_agent_recipe(&h, true).await;
        h.state.tensorlake.ensure_host_key().await.unwrap();
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::CreateEnvironment {
                        recipe: "dev".into(),
                        container_host: None,
                        templates: Vec::new(),
                        edits: environment_edits(),
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        let mut edit = crate::environment::recipes::tests_support::save();
        let old = edit.size;
        let ApprovalAction::LaunchEnvironment { scope, .. } = &card.action else {
            panic!("an environment launch card, got {:?}", card.action)
        };
        assert_eq!(
            *scope,
            CreationScope {
                recipe: "dev".into(),
                place: farhelm_proto::Place::TensorlakeAccount,
                ownership: CreationOwnership::Session,
                size: old,
                billed: true,
                allow_build: false,
                allow_prepare: true,
            }
        );
        edit.size.as_mut().unwrap().cpus += 1;
        let revised = h
            .store
            .update_tensorlake_recipe("dev".into(), edit)
            .await
            .unwrap()
            .unwrap();
        assert_ne!(revised.size, old);
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let (kind, reason) = refused(task.await.unwrap());
        assert_eq!(kind, ErrorKind::Conflict);
        assert!(
            reason.contains("changed while waiting for approval"),
            "{reason}"
        );
        assert!(owned_rows(&h).await.is_empty());
    }

    /// A smaller disk on the recipe leaves the old snapshot in place. An
    /// agent cannot ask the user to approve a launch the launcher already
    /// knows will fail, even with both keys available.
    #[farhelm_testtrace::test]
    async fn oversized_snapshot_refuses_agent_launch_before_the_card() {
        let (h, local, _, _) = container_fleet().await;
        built_agent_recipe(&h, false).await;
        h.state.tensorlake.ensure_host_key().await.unwrap();
        let mut edit = crate::environment::recipes::tests_support::save();
        edit.size.as_mut().unwrap().disk_gb = 10;
        h.store
            .update_tensorlake_recipe("dev".into(), edit)
            .await
            .unwrap()
            .unwrap();
        let (recipe, saved) = h.store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
        assert_eq!(recipe.size.unwrap().disk_gb, 10);
        assert_eq!(saved.snapshot.unwrap().disk_gb, 20);

        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let launch = handler.handle(
            origin_of(&h, local),
            "local-live",
            AgentVerb::CreateEnvironment {
                recipe: "dev".into(),
                container_host: None,
                templates: Vec::new(),
                edits: environment_edits(),
            },
        );
        let (kind, reason) = refused(
            tokio::time::timeout(std::time::Duration::from_secs(2), launch)
                .await
                .unwrap_or_else(|_| {
                    panic!(
                        "local disk check timed out, pending cards: {}",
                        h.state.approvals.list().len()
                    )
                }),
        );
        assert_eq!(kind, ErrorKind::InvalidRequest);
        assert!(reason.contains("at least 20 GB"), "{reason}");
        assert!(h.state.approvals.list().is_empty());
        assert!(owned_rows(&h).await.is_empty());
    }

    /// A valid Tensorlake recipe and account still need a local SSH key.
    /// Refuse while approval and host registration are both untouched.
    #[farhelm_testtrace::test]
    async fn tensorlake_agent_launch_with_no_local_key_refuses_before_the_card() {
        let (h, local, _, _) = container_fleet().await;
        built_agent_recipe(&h, false).await;
        let settings = h.state.tensorlake.settings().await.unwrap();
        assert!(!matches!(
            settings.ssh_key,
            farhelm_proto::tensorlake::SshKeyStatus::Ready { .. }
        ));

        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let launch = handler.handle(
            origin_of(&h, local),
            "local-live",
            AgentVerb::CreateEnvironment {
                recipe: "dev".into(),
                container_host: None,
                templates: Vec::new(),
                edits: environment_edits(),
            },
        );
        let (kind, reason) = refused(
            tokio::time::timeout(std::time::Duration::from_secs(2), launch)
                .await
                .expect("local SSH key preflight must answer without approval"),
        );
        assert_eq!(kind, ErrorKind::Unavailable);
        assert!(
            reason.contains("create and register Farhelm's SSH key"),
            "{reason}"
        );
        assert!(h.state.approvals.list().is_empty());
        assert!(owned_rows(&h).await.is_empty());
    }

    /// Spec: a launch task's session comes back to the agent under the full
    /// reference of the host the launch created, qualified exactly once; a
    /// reference naming another entry, or one that is not a reference, is an
    /// error rather than a reply.
    ///
    /// Why: the launch task answers with qualified IDs, as the launcher's
    /// route does, and the agent reply qualifies again. Doing that twice
    /// panicked on every real (36-byte) session ID after the environment was
    /// already built.
    #[farhelm_testtrace::test]
    fn a_launch_reply_is_qualified_once_by_its_own_entry() {
        let claim = crate::manager::SessionClaim {
            host: 7,
            is_session_owned: false,
            entry_uuid: "11111111-1111-4111-8111-111111111111".into(),
            incarnation: 1,
            identity: None,
        };
        let bare = "22222222-2222-4222-8222-222222222222";
        let qualified = SessionRef::new(&claim.entry_uuid, bare)
            .unwrap()
            .to_string();
        let answered = SessionInfo {
            id: qualified.clone(),
            ..session("unused", 1)
        };
        let back = unqualified_launch_session(&claim, answered).unwrap();
        assert_eq!(back.id, bare);
        assert_eq!(
            SessionRef::new(&claim.entry_uuid, &back.id)
                .unwrap()
                .to_string(),
            qualified,
            "the reply projection reproduces the launch's own reference"
        );
        let elsewhere = SessionRef::new("33333333-3333-4333-8333-333333333333", bare)
            .unwrap()
            .to_string();
        for id in [elsewhere, bare.to_string()] {
            let answered = SessionInfo {
                id,
                ..session("unused", 1)
            };
            assert!(unqualified_launch_session(&claim, answered).is_err());
        }
    }

    /// An invalid home-folder recipe title makes the launch impossible before approval.
    #[farhelm_testtrace::test]
    async fn recipe_home_title_is_checked_before_agent_approval() {
        let (h, local, _, containers) = container_fleet().await;
        put_recipe(&h, "dev").await;
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let local_name = listed_name(&h, local).await;
        let before = owned_rows(&h).await;
        for (title, expected) in [
            (
                "unfinished\nname".into(),
                "title must not contain control characters",
            ),
            (
                "a".repeat(farhelm_proto::text::MAX_SESSION_TITLE_BYTES + 1),
                "session title exceeds the 65536-byte limit",
            ),
        ] {
            let (_, message) = refused(
                tokio::time::timeout(
                    std::time::Duration::from_secs(5),
                    handler.handle(
                        origin_of(&h, local),
                        "local-live",
                        AgentVerb::CreateEnvironment {
                            recipe: "dev".into(),
                            container_host: Some(local_name.clone()),
                            templates: Vec::new(),
                            edits: farhelm_proto::launcher::TemplateFields {
                                name: Some(title),
                                name_kind: Some(farhelm_proto::launcher::TemplateNameKind::Fixed),
                                ..environment_edits()
                            },
                        },
                    ),
                )
                .await
                .expect("invalid title must resolve without an approval answer"),
            );
            assert!(message.contains(expected), "{message}");
        }
        assert!(h.state.approvals.list().is_empty());
        assert_eq!(owned_rows(&h).await, before);
        assert_eq!(
            containers.builds.load(std::sync::atomic::Ordering::SeqCst),
            0
        );
    }

    /// Spec: a recipe that cannot run at the chosen place is refused before
    /// any card (`CONTRACT/agent-cli-environments.md`; the launch task's own
    /// recipe checks, made early).
    ///
    /// Why: the card is a creation confirmation; asking the user to approve
    /// a launch the task will refuse at once wastes their answer and teaches
    /// them that Allow does not mean what it says.
    #[farhelm_testtrace::test]
    async fn a_recipe_that_cannot_run_there_is_refused_without_a_card() {
        let (h, local, _, containers) = container_fleet().await;
        let mut save = crate::environment::recipes::tests_support::save();
        save.base = farhelm_proto::tensorlake::recipes::RecipeBase::TensorlakeImage {
            image: "example/systemd".into(),
        };
        assert!(
            h.store
                .create_tensorlake_recipe("cloud-only".into(), save)
                .await
                .unwrap()
                .is_ok(),
            "premise: a recipe whose base only Tensorlake can run"
        );
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let local_name = listed_name(&h, local).await;
        let (_, message) = refused(
            handler
                .handle(
                    origin_of(&h, local),
                    "local-live",
                    AgentVerb::CreateEnvironment {
                        recipe: "cloud-only".into(),
                        container_host: Some(local_name),
                        templates: Vec::new(),
                        edits: environment_edits(),
                    },
                )
                .await,
        );
        assert!(message.contains("cannot run there"), "{message}");
        assert!(h.state.approvals.list().is_empty());
        assert_eq!(
            containers.builds.load(std::sync::atomic::Ordering::SeqCst),
            0
        );
    }

    /// Spec (R-VZRF9): `create --recipe` with no `--container-host`, for a
    /// recipe whose base a Tensorlake sandbox cannot run, is refused before any
    /// card. The refusal names the missing flag and where to find a host for
    /// it, and is the same with no Tensorlake API key saved as with the account
    /// ready to launch.
    ///
    /// Why: the missing key used to be reported first, which sent the user off
    /// to set up a billed account that could never run the recipe, and no
    /// refusal said what the agent had left out. A connected host that could
    /// hold the container is in the fleet and must not be picked instead,
    /// because nobody named it.
    #[farhelm_testtrace::test]
    async fn a_container_only_recipe_without_a_host_names_the_missing_flag() {
        for account_ready in [false, true] {
            let (h, local, _, containers) = container_fleet().await;
            if account_ready {
                built_agent_recipe(&h, false).await;
                h.state.tensorlake.ensure_host_key().await.unwrap();
            }
            let settings = h.state.tensorlake.settings().await.unwrap();
            assert_eq!(
                (
                    settings.api_key_set,
                    matches!(
                        settings.ssh_key,
                        farhelm_proto::tensorlake::SshKeyStatus::Ready { .. }
                    )
                ),
                (account_ready, account_ready),
                "premise: the account's state"
            );
            let mut save = crate::environment::recipes::tests_support::save();
            save.base = farhelm_proto::tensorlake::recipes::RecipeBase::ContainerImage {
                reference: "registry.example/dev:1".into(),
                user: "dev".into(),
            };
            assert!(
                h.store
                    .create_tensorlake_recipe("container-only".into(), save)
                    .await
                    .unwrap()
                    .is_ok(),
                "premise: a recipe whose base only a container can run"
            );
            let before = owned_rows(&h).await;
            let _gui = h.manager.ui_seat().hold();
            let handler = HelmAgentRequests::for_state(&h.state);
            let launch = handler.handle(
                origin_of(&h, local),
                "local-live",
                AgentVerb::CreateEnvironment {
                    recipe: "container-only".into(),
                    container_host: None,
                    templates: Vec::new(),
                    edits: environment_edits(),
                },
            );
            let (kind, message) = refused(
                tokio::time::timeout(std::time::Duration::from_secs(5), launch)
                    .await
                    .expect("the refusal must not wait for a card's answer"),
            );
            assert_eq!(kind, ErrorKind::InvalidRequest, "{message}");
            assert!(
                message.contains("--container-host") && message.contains("farhelm agent hosts"),
                "account ready: {account_ready}: {message}"
            );
            assert!(h.state.approvals.list().is_empty());
            assert_eq!(owned_rows(&h).await, before);
            assert_eq!(
                containers.builds.load(std::sync::atomic::Ordering::SeqCst),
                0
            );
        }
    }

    /// Script an environment supervisor that answers every create with an
    /// echo of it, recording the launch each create carried, so a test can
    /// compare what was dispatched with what was approved.
    fn spawn_launch_recording_responder(
        peer: tokio::io::DuplexStream,
    ) -> std::sync::Arc<std::sync::Mutex<Vec<Option<farhelm_proto::SessionLaunch>>>> {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let recorded = std::sync::Arc::clone(&seen);
        tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("handshake");
            while let Ok(Some(frame)) = reader.read_frame().await {
                // Heartbeats use data frames. Only control frames carry a launch.
                if frame.kind != farhelm_proto::FrameKind::Control {
                    continue;
                }
                let ControlMsg::CreateSession {
                    req_id,
                    cwd,
                    launch,
                    ..
                } = parse_control(&frame).expect("decode request")
                else {
                    continue;
                };
                recorded.lock().unwrap().push(launch.clone());
                let reply = ControlMsg::SessionCreated {
                    req_id,
                    session: SessionInfo {
                        cwd,
                        launch: launch
                            .unwrap_or_else(|| farhelm_proto::SessionLaunch::plain_command("")),
                        ..session("env-created", 100)
                    },
                };
                if writer.write_control(&reply).await.is_err() {
                    return;
                }
            }
        });
        seen
    }

    /// Spec: an environment clone carries its source's stored launch as stored (only destination trust may change),
    /// even when today's catalog would refuse to compose that selection: it gets its card, and the create in the new
    /// environment runs exactly that launch (R-NEFS8: the source's launch, as Clone copies it). The card of a clone
    /// whose source has a GitHub repository names that repository instead of a folder, since the copy gets its own
    /// checkout (R-PQX7A).
    ///
    /// Why: compiling a copied selection again refuses a session started
    /// under an older catalog, so an agent could not copy it into a new
    /// environment although ordinary clone and the GUI's Clone can. Both the
    /// pre-card check and the create itself used to compile it.
    #[farhelm_testtrace::test]
    async fn an_environment_clone_keeps_a_launch_todays_catalog_would_refuse() {
        let (h, local, _, _) = container_fleet().await;
        put_recipe(&h, "dev").await;
        let mut selection = farhelm_proto::LaunchSelection {
            custom_agent: None,
            harness: farhelm_proto::LaunchHarness::Codex,
            model: Some("gpt-6.2-astra".into()),
            effort: Some(farhelm_proto::LaunchEffort::High.into()),
            permissions: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let mut historical = crate::launches::compile(selection.clone()).unwrap();
        // The same commands, stored with an effort today's catalog does not
        // offer Codex at all: structurally valid, but not what today's
        // catalog composes. (This used to be medium on a high-only astra;
        // no catalog model is narrower than its harness any more.)
        selection.effort = Some(farhelm_proto::LaunchEffort::Xhigh.into());
        if let farhelm_proto::SessionLaunch::Agent {
            selection: stored, ..
        } = &mut historical
        {
            *stored = selection.clone();
        }
        assert!(
            !h.store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .codex_trust
        );
        let expected =
            crate::launches::with_workspace_trust(historical.clone(), Some(true)).unwrap();
        assert!(
            crate::sessions::resolve_launch_request(
                farhelm_proto::LaunchRequest::Agent {
                    selection: selection.clone()
                },
                None,
            )
            .is_err(),
            "premise: today's catalog refuses this stored selection"
        );
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let created = spawn_launch_recording_responder(peer);
        let source = SessionInfo {
            launch: historical.clone(),
            github_repo: Some(farhelm_proto::parse_github_repo("owner/project").unwrap()),
            ..session("contained", 50)
        };
        let owned = owned_environment(
            &h,
            farhelm_proto::ProviderKind::Podman,
            client_side,
            vec![source.clone()],
        )
        .await;
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let source_ref = full_id(&h, owned, "contained");
        let mut task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::Clone {
                        source_session_id: Some(source_ref),
                        host: None,
                        cwd: None,
                        title: None,
                        intent_key: None,
                        confirm_yolo: false,
                    },
                )
                .await
        });
        let card = await_card_or_outcome(&h, &mut task).await;
        let ApprovalAction::LaunchEnvironment {
            launch, repo, cwd, ..
        } = &card.action
        else {
            panic!("an environment launch card, got {:?}", card.action)
        };
        assert_eq!(
            launch, &expected,
            "the recipe card adds disposable trust before the host exists and keeps historical choices"
        );
        assert_eq!(repo.as_deref(), Some("owner/project"));
        assert_eq!(cwd, "", "a checkout has no folder before the host exists");
        assert_eq!(
            answer_card(&h, "deny").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let _ = task.await.unwrap();

        // The create half, through the launch task's own entry point on a planted environment: what the supervisor is
        // asked to run is the approved launch itself. It leaves out the source's repository: a create with one first
        // asks the supervisor to preview a checkout, which the scripted one here does not answer. So only the card
        // above shows the repository.
        let approved =
            normalize_launch_workspace_trust(&h.state, historical, TrustDestination::Disposable)
                .await
                .unwrap();
        let request = crate::sessions::CreateReq::for_agent_environment(
            approved,
            false,
            None,
            Some("copy".into()),
            None,
        )
        .unwrap();
        let created_session =
            crate::sessions::create_in_session_sandbox(&h.state, owned, request, None)
                .await
                .unwrap();
        assert_eq!(created_session.launch, expected);
        assert_eq!(*created.lock().unwrap(), [Some(expected)]);
    }

    /// Spec: an environment clone acts on its source read only while the same
    /// owner still has the same source: a source gone by the time the user
    /// answers refuses the clone after Allow, and nothing is registered or
    /// built (R-8W6MT).
    ///
    /// Why: the read is what the new environment runs, and approval can take
    /// minutes; launching from a read of a session that no longer exists, or
    /// that another installation now answers for, would copy a launch and
    /// repository nobody is looking at any more.
    #[farhelm_testtrace::test]
    async fn an_environment_clone_rechecks_its_source_owner_after_the_allow() {
        let (h, local, _, containers) = container_fleet().await;
        put_recipe(&h, "dev").await;
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let _seen = spawn_environment_responder(peer);
        let owned = owned_environment(
            &h,
            farhelm_proto::ProviderKind::Podman,
            client_side,
            vec![session("contained", 50)],
        )
        .await;
        let before = owned_rows(&h).await;
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let source = full_id(&h, owned, "contained");
        let mut task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::Clone {
                        source_session_id: Some(source),
                        host: None,
                        cwd: None,
                        title: None,
                        intent_key: None,
                        confirm_yolo: false,
                    },
                )
                .await
        });
        let card = await_card_or_outcome(&h, &mut task).await;
        assert!(matches!(
            card.action,
            ApprovalAction::LaunchEnvironment { .. }
        ));
        let key = SessionKey::new(owned, "contained");
        let (claim, _) = crate::sessions::route_session(&h.state, &key)
            .await
            .unwrap();
        h.manager
            .forget_session(&claim, "contained")
            .await
            .expect("remove the source's ownership while the card waits");
        assert!(
            crate::sessions::route_session(&h.state, &key)
                .await
                .is_err(),
            "premise: the source pair is gone before the Allow"
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let (_, message) = refused(task.await.unwrap());
        assert!(
            !message.contains(STAND_IN_BUILD_REFUSAL),
            "the launch never started: {message}"
        );
        assert_eq!(
            containers.builds.load(std::sync::atomic::Ordering::SeqCst),
            0
        );
        assert_eq!(
            owned_rows(&h).await,
            before,
            "no environment was registered"
        );
    }

    /// The registry row for `host`, which these tests read to see what a
    /// host verb wrote (or did not).
    async fn host_row(h: &Harness, host: HostId) -> Option<crate::store::HostRow> {
        h.store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
    }

    /// Send one host settings write the way the GUI's settings dialog does,
    /// over the real REST route, and require it to succeed.
    async fn gui_host_write(h: &Harness, host: HostId, route: &str, body: serde_json::Value) {
        use tower::ServiceExt;
        let status = h
            .router()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri(format!("/api/hosts/{host}/{route}"))
                    .header("host", "127.0.0.1:7433")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap()
            .status();
        assert_eq!(
            status,
            axum::http::StatusCode::OK,
            "the GUI's {route} write"
        );
    }

    /// Send a complete add answer through the real router. Owning the router
    /// lets tests park the HTTP task independently of the requesting handler.
    async fn host_add_answer(
        router: axum::Router,
        id: String,
        body: serde_json::Value,
    ) -> axum::http::StatusCode {
        use tower::ServiceExt;
        router
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri(format!("/api/approvals/{id}"))
                    .header("host", "127.0.0.1:7433")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap()
            .status()
    }

    /// An add always waits despite command permission, rejects malformed
    /// edits without spending the card, and elects exactly one continuation.
    /// The approved edited destination is the reply; approval itself registers
    /// nothing, because discovery remains the answering GUI's next action.
    #[farhelm_testtrace::test]
    async fn host_add_validates_edits_and_has_one_receipted_winner() {
        let (h, local, _) = host_fleet().await;
        assert!(host_row(&h, local).await.unwrap().commands_without_asking);
        let before = h.store.list_hosts().await.unwrap().len();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::HostAdd {
                        destination: "user@original".into(),
                        alias: Some("  build  ".into()),
                        tailscale: false,
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert_eq!(
            card.action,
            ApprovalAction::HostAdd {
                destination: "user@original".into(),
                alias: Some("build".into()),
                tailscale: false,
            }
        );
        assert!(card.action.requires_direct_allow());
        for body in [
            serde_json::json!({"answer":"allow"}),
            serde_json::json!({"answer":"allow", "host_add":{"destination":" ", "tailscale":false}}),
            serde_json::json!({"answer":"allow", "host_add":{"destination":"x\ny", "tailscale":false}}),
            serde_json::json!({"answer":"deny", "host_add":{"destination":"user@edited", "tailscale":false}}),
            serde_json::json!({"answer":"allow", "host_add":{"destination":"user@edited", "tailscale":false, "alias":"foreign"}}),
        ] {
            assert!(
                !host_add_answer(h.router(), card.id.clone(), body)
                    .await
                    .is_success()
            );
            assert_eq!(
                h.state.approvals.list()[0].id,
                card.id,
                "invalid answers preserve the card"
            );
            assert!(!task.is_finished(), "invalid payload did not approve");
        }
        let (one, two) = tokio::join!(
            host_add_answer(
                h.router(),
                card.id.clone(),
                serde_json::json!({"answer":"allow", "host_add":{"destination":"user@one", "tailscale":false}})
            ),
            host_add_answer(
                h.router(),
                card.id.clone(),
                serde_json::json!({"answer":"allow", "host_add":{"destination":"user@two", "tailscale":false}})
            )
        );
        assert!(
            one == axum::http::StatusCode::NO_CONTENT || two == axum::http::StatusCode::NO_CONTENT
        );
        // The receipt is the acceptance boundary. Retiring the origin now
        // cannot turn that already accepted continuation into a refusal.
        h.fleet.take_down(local);
        h.await_state(local, |state| state.phase() != "connected")
            .await;
        let accepted = match task.await.unwrap() {
            AgentOutcome::Ok {
                reply:
                    AgentReply::HostAddAccepted {
                        destination,
                        tailscale: false,
                    },
            } => destination,
            other => panic!("expected accepted add, got {other:?}"),
        };
        if one == axum::http::StatusCode::NO_CONTENT {
            assert_eq!(two, axum::http::StatusCode::GONE);
            assert_eq!(accepted, "user@one");
        } else {
            assert_eq!(one, axum::http::StatusCode::GONE);
            assert_eq!(two, axum::http::StatusCode::NO_CONTENT);
            assert_eq!(accepted, "user@two");
        }
        assert_eq!(h.store.list_hosts().await.unwrap().len(), before);
    }

    /// Spec: with `--tailscale`, a destination Tailscale mode cannot use (an
    /// `ssh://` URL, a port) is refused before any card, with the Add host
    /// dialog's own Tailscale guidance, while a usable one raises a card that
    /// carries the request. On that card, an answer pairing Tailscale with an
    /// unusable destination is refused and leaves the card answerable; the
    /// same destination without Tailscale is accepted, and the reply reports
    /// the user's choice (here Tailscale switched off), not the request. An
    /// Allow with Tailscale on is accepted with 204 and reported as a
    /// Tailscale host, both for a Tailscale request approved as asked and for
    /// a plain request the user switched to Tailscale.
    ///
    /// Why: a card for a destination the dialog's probe must refuse would ask
    /// the user to approve something guaranteed to fail. The helm checks the
    /// user's edit too rather than trusting the client to have done so, and
    /// the reply is the agent's only way to learn that the user unticked
    /// Tailscale before adding the host. Approving with Tailscale on is the
    /// feature's main path; without it covered, a validation that refused
    /// every Tailscale answer would pass the refusals above.
    #[farhelm_testtrace::test]
    async fn host_add_tailscale_is_checked_before_the_card_and_answered_by_the_user() {
        let (h, local, _) = host_fleet().await;
        let before = h.store.list_hosts().await.unwrap().len();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        for destination in ["ssh://user@dev", "user@dev:2222"] {
            let (kind, message) = refused(
                handler
                    .handle(
                        origin,
                        "local-live",
                        AgentVerb::HostAdd {
                            destination: destination.into(),
                            alias: None,
                            tailscale: true,
                        },
                    )
                    .await,
            );
            assert_eq!(kind, ErrorKind::InvalidRequest, "{destination}");
            assert!(message.contains("Tailscale mode needs"), "{message}");
            assert!(
                h.state.approvals.list().is_empty(),
                "no card for {destination}"
            );
        }
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::HostAdd {
                        destination: "user@dev".into(),
                        alias: None,
                        tailscale: true,
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert_eq!(
            card.action,
            ApprovalAction::HostAdd {
                destination: "user@dev".into(),
                alias: None,
                tailscale: true,
            }
        );
        assert_eq!(
            host_add_answer(
                h.router(),
                card.id.clone(),
                serde_json::json!({"answer":"allow", "host_add":{"destination":"ssh://user@dev", "tailscale":true}}),
            )
            .await,
            axum::http::StatusCode::BAD_REQUEST
        );
        assert_eq!(
            h.state.approvals.list()[0].id,
            card.id,
            "the refused edit preserves the card"
        );
        assert_eq!(
            host_add_answer(
                h.router(),
                card.id.clone(),
                serde_json::json!({"answer":"allow", "host_add":{"destination":"ssh://user@dev", "tailscale":false}}),
            )
            .await,
            axum::http::StatusCode::NO_CONTENT
        );
        match task.await.unwrap() {
            AgentOutcome::Ok {
                reply:
                    AgentReply::HostAddAccepted {
                        destination,
                        tailscale,
                    },
            } => {
                assert_eq!(destination, "ssh://user@dev");
                assert!(!tailscale, "the reply reports the user's choice");
            }
            other => panic!("expected accepted add, got {other:?}"),
        }

        // The path the feature exists for: Allow with Tailscale on. A Tailscale request approved as asked, and a plain
        // one the user switched to Tailscale, both report Tailscale accepted, since the user's choice is what the
        // client then adds.
        for (requested, answered) in [(true, "user@tailnet"), (false, "user@plain")] {
            assert!(
                h.state.approvals.list().is_empty(),
                "premise: no card is left from the previous answer"
            );
            let handler = HelmAgentRequests::for_state(&h.state);
            let task = tokio::spawn(async move {
                handler
                    .handle(
                        origin,
                        "local-live",
                        AgentVerb::HostAdd {
                            destination: answered.into(),
                            alias: None,
                            tailscale: requested,
                        },
                    )
                    .await
            });
            let card = await_card(&h, &task).await;
            assert_eq!(
                card.action,
                ApprovalAction::HostAdd {
                    destination: answered.into(),
                    alias: None,
                    tailscale: requested,
                },
                "premise: the card carries the request"
            );
            assert_eq!(
                host_add_answer(
                    h.router(),
                    card.id.clone(),
                    serde_json::json!({"answer":"allow", "host_add":{"destination":answered, "tailscale":true}}),
                )
                .await,
                axum::http::StatusCode::NO_CONTENT,
                "requested tailscale={requested}"
            );
            match task.await.unwrap() {
                AgentOutcome::Ok {
                    reply:
                        AgentReply::HostAddAccepted {
                            destination,
                            tailscale,
                        },
                } => {
                    assert_eq!(destination, answered);
                    assert!(
                        tailscale,
                        "requested tailscale={requested}: the user chose Tailscale"
                    );
                }
                other => panic!("expected accepted add, got {other:?}"),
            }
        }
        assert_eq!(h.store.list_hosts().await.unwrap().len(), before);
    }

    /// A delivered verdict still cannot authorize the client's discovery when
    /// the origin is retired before the handler's final acceptance point.
    /// This gate distinguishes receipt semantics from send-success semantics.
    #[farhelm_testtrace::test]
    async fn host_add_origin_loss_before_receipt_refuses_both_sides() {
        let (h, local, _) = host_fleet().await;
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let gate = h.state.approvals.install_host_write_gate(local);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::HostAdd {
                        destination: "user@new".into(),
                        alias: None,
                        tailscale: false,
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        let answer = tokio::spawn(host_add_answer(
            h.router(),
            card.id,
            serde_json::json!({"answer":"allow", "host_add":{"destination":"user@edited", "tailscale":false}}),
        ));
        tokio::time::timeout(std::time::Duration::from_secs(20), gate.reached.notified())
            .await
            .unwrap();
        assert!(
            !answer.is_finished(),
            "POST waits for acceptance, not delivery"
        );
        h.fleet.take_down(local);
        h.await_state(local, |state| state.phase() != "connected")
            .await;
        assert!(
            !origin_is_live(&h.state, origin),
            "premise: original connection retired"
        );
        gate.release.notify_one();
        assert_eq!(answer.await.unwrap(), axum::http::StatusCode::GONE);
        let (kind, message) = refused(task.await.unwrap());
        assert_eq!(kind, ErrorKind::Unavailable);
        assert_eq!(message, crate::approvals::ORIGIN_GONE_REFUSAL);
    }

    /// A refusal's kind and message, or a panic naming what came instead.
    fn refused(outcome: AgentOutcome) -> (ErrorKind, String) {
        match outcome {
            AgentOutcome::Err { kind, message } => (kind, message),
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    /// Spec: a host edit waits for a card even though the requesting host
    /// runs farhelm commands without asking. The card shows each field the
    /// edit changes, old and new, with the alias as it will be stored and
    /// a field that already has the asked value left off. On Allow only
    /// the card's fields are written: a color the GUI changed while the
    /// card waited stays, and the reply names the host by its new alias.
    ///
    /// Why: R-P0GA9 never lets an agent's host change through on the
    /// host's setting, and an approval covers only what its card showed.
    /// The appearance write takes icon and color together, so an edit that
    /// wrote back the color it read before the card would silently undo the
    /// user's own change.
    #[farhelm_testtrace::test]
    async fn host_edit_always_asks_and_writes_only_the_cards_fields() {
        use farhelm_proto::host_appearance::{HostColor, HostIcon};
        let (h, local, remote) = host_fleet().await;
        let before = host_row(&h, remote).await.expect("premise: the ssh host");
        assert!(
            before.commands_without_asking,
            "premise: the host's setting would let an ordinary command through"
        );
        assert_eq!(before.alias, None, "premise: no alias yet");
        assert_eq!(before.icon, HostIcon::Cloud, "premise: the default icon");
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::HostEdit {
                        host: "user@builder".to_string(),
                        alias: Some(HostAliasEdit::Set("  baz  ".to_string())),
                        icon: Some(HostIcon::Rocket),
                        color: Some(before.color),
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert!(card.action.requires_direct_allow());
        assert_eq!(
            card.action,
            ApprovalAction::HostEdit {
                host_name: "user@builder".to_string(),
                destination: Some("user@builder".to_string()),
                alias: Some(HostFieldChange {
                    old: None,
                    new: Some("baz".to_string()),
                }),
                icon: Some(HostFieldChange {
                    old: HostIcon::Cloud,
                    new: HostIcon::Rocket,
                }),
                color: None,
            }
        );
        // The user restyles the host in the settings dialog meanwhile.
        gui_host_write(
            &h,
            remote,
            "appearance",
            serde_json::json!({ "icon": "cloud", "color": "teal" }),
        )
        .await;
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        match task.await.unwrap() {
            AgentOutcome::Ok {
                reply: AgentReply::HostEdited { host },
            } => {
                assert_eq!(host.name, "baz");
                assert!(!host.current, "the edited host is not the asking one");
            }
            other => panic!("an edited host, got {other:?}"),
        }
        let after = host_row(&h, remote).await.expect("the host stays");
        assert_eq!(after.alias.as_deref(), Some("baz"));
        assert_eq!(after.icon, HostIcon::Rocket);
        assert_eq!(after.color, HostColor::Teal, "the GUI's change survives");
        assert_eq!(after.destination, before.destination);
        assert_eq!(
            after.commands_without_asking, before.commands_without_asking,
            "an edit never touches a permission"
        );
    }

    /// Spec: a host edit or remove card refuses Always allow (409) and stays
    /// answerable, without turning the host's setting on; a Deny then
    /// refuses the request and changes nothing.
    ///
    /// Why: Always allow would turn on the very setting R-P0GA9 says never
    /// covers host changes, and approve this one change with it.
    #[farhelm_testtrace::test]
    async fn host_cards_refuse_always_allow_and_a_denial_changes_nothing() {
        use farhelm_proto::host_appearance::HostIcon;
        let (h, local, remote) = host_fleet().await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        for verb in [
            AgentVerb::HostAdd {
                destination: "user@new".into(),
                alias: Some("new".into()),
                tailscale: false,
            },
            AgentVerb::HostEdit {
                host: "user@builder".to_string(),
                alias: None,
                icon: Some(HostIcon::Rocket),
                color: None,
            },
            AgentVerb::HostRemove {
                host: "user@builder".to_string(),
            },
        ] {
            let asking = Arc::clone(&handler);
            let task = tokio::spawn(async move { asking.handle(origin, "local-live", verb).await });
            let card = await_card(&h, &task).await;
            assert_eq!(
                answer_card(&h, "always_allow").await,
                axum::http::StatusCode::CONFLICT
            );
            assert_eq!(
                h.state.approvals.list().first().map(|waiting| &waiting.id),
                Some(&card.id),
                "the card stays answerable"
            );
            assert!(
                !host_row(&h, local).await.unwrap().commands_without_asking,
                "Always allow did not turn the setting on"
            );
            assert_eq!(
                answer_card(&h, "deny").await,
                axum::http::StatusCode::NO_CONTENT
            );
            let (kind, message) = refused(task.await.unwrap());
            assert_eq!(kind, ErrorKind::Unauthorized);
            assert!(message.contains("declined"), "{message}");
            let row = host_row(&h, remote)
                .await
                .expect("a denied remove keeps the host");
            assert_eq!(row.icon, HostIcon::Cloud, "a denied edit writes nothing");
        }
    }

    /// Spec: with no Farhelm window open, a host edit or remove is refused
    /// at once as having no window to ask in, even from a host that runs
    /// farhelm commands without asking. An edit that names nothing to change
    /// is refused before anything else, and so is one whose fields already
    /// have the asked values: refused as having nothing to change, with no
    /// card and no success reply.
    ///
    /// Why: the no-window refusal is the observable proof that the host's
    /// setting did not let the change through on its own (it would have
    /// succeeded). An edit with nothing to approve has nothing a card could
    /// show, and answering it with success would be the one host edit that
    /// succeeds without the user's explicit Allow.
    #[farhelm_testtrace::test]
    async fn host_verbs_are_refused_without_a_gui_whatever_the_host_setting() {
        use farhelm_proto::host_appearance::HostIcon;
        let (h, local, remote) = host_fleet().await;
        assert!(
            host_row(&h, local).await.unwrap().commands_without_asking,
            "premise: the asking host runs commands without asking"
        );
        assert!(
            !h.state.manager.ui_seat().is_held(),
            "premise: no GUI is connected"
        );
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        for verb in [
            AgentVerb::HostAdd {
                destination: "user@new".into(),
                alias: None,
                tailscale: false,
            },
            AgentVerb::HostEdit {
                host: "user@builder".to_string(),
                alias: Some(HostAliasEdit::Set("baz".to_string())),
                icon: None,
                color: None,
            },
            AgentVerb::HostRemove {
                host: "user@builder".to_string(),
            },
        ] {
            let (kind, message) = refused(handler.handle(origin, "local-live", verb).await);
            assert_eq!(kind, ErrorKind::Unavailable);
            assert_eq!(message, crate::approvals::NO_GUI_REFUSAL);
        }
        let row = host_row(&h, remote).await.expect("the host stays");
        assert_eq!(row.alias, None, "nothing was written");

        let (kind, message) = refused(
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::HostEdit {
                        host: "user@builder".to_string(),
                        alias: None,
                        icon: None,
                        color: None,
                    },
                )
                .await,
        );
        assert_eq!(kind, ErrorKind::InvalidRequest);
        assert!(message.contains("--alias"), "{message}");

        assert_eq!(row.icon, HostIcon::Cloud, "premise: the icon asked below");
        let (kind, message) = refused(
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::HostEdit {
                        host: "user@builder".to_string(),
                        alias: Some(HostAliasEdit::Clear),
                        icon: Some(HostIcon::Cloud),
                        color: None,
                    },
                )
                .await,
        );
        assert_eq!(kind, ErrorKind::InvalidRequest);
        assert!(message.contains("nothing to change"), "{message}");
        assert!(h.state.approvals.list().is_empty(), "no card was shown");
    }

    /// Spec: an agent cannot remove this machine (the remove route's own
    /// refusal for the local row) or the host its own session runs on, and
    /// both are refused without a card, even with a window open to ask in.
    ///
    /// Why: removing the asking host would stop the connection the request
    /// is waiting on, and a card for this machine would ask the user to
    /// approve something that cannot happen.
    #[farhelm_testtrace::test]
    async fn host_remove_refuses_this_machine_and_the_asking_host_without_a_card() {
        let (h, local, remote) = host_fleet().await;
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let bounded = |outcome| async move {
            tokio::time::timeout(std::time::Duration::from_secs(20), outcome)
                .await
                .expect("refused at once rather than waiting on a card")
        };
        let (kind, message) = refused(
            bounded(handler.handle(
                origin_of(&h, remote),
                "remote-a",
                AgentVerb::HostRemove {
                    host: "this machine".to_string(),
                },
            ))
            .await,
        );
        assert_eq!(kind, ErrorKind::Conflict);
        assert_eq!(
            message,
            crate::store::HostStoreError::LocalHostImmutable.to_string()
        );
        let (kind, message) = refused(
            bounded(handler.handle(
                origin_of(&h, remote),
                "remote-a",
                AgentVerb::HostRemove {
                    host: "user@builder".to_string(),
                },
            ))
            .await,
        );
        assert_eq!(kind, ErrorKind::InvalidRequest);
        assert!(message.contains("its own host"), "{message}");
        assert!(h.state.approvals.list().is_empty(), "no card was shown");
        assert!(host_row(&h, local).await.is_some());
        assert!(host_row(&h, remote).await.is_some());
    }

    /// Spec: an agent's remove of a Tensorlake host is refused at once,
    /// naming the host and saying only the user can delete a sandbox; no
    /// card is shown and the host stays.
    ///
    /// Why: removing a Tensorlake host deletes its sandbox, files and
    /// sessions included (D6), and an agent may ask for a sandbox but never
    /// delete one (R-7S8S4); the ordinary remove card would describe a forget
    /// that cannot happen.
    #[farhelm_testtrace::test]
    async fn host_remove_refuses_a_tensorlake_host_without_a_card() {
        let (h, _local, remote) = host_fleet().await;
        let sandbox = crate::tensorlake::hosts::test_support::plant(
            &h.store,
            "gpu dev",
            "farhelm-host-k7q2-gpu-dev-m3x9",
            "gpu-dev",
            Some("sbx-1"),
        )
        .await;
        h.state.manager.sync_registry().await.unwrap();
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let (kind, message) = refused(
            tokio::time::timeout(
                std::time::Duration::from_secs(20),
                handler.handle(
                    origin_of(&h, remote),
                    "remote-a",
                    AgentVerb::HostRemove {
                        host: "gpu dev".to_string(),
                    },
                ),
            )
            .await
            .expect("refused at once rather than waiting on a card"),
        );
        assert_eq!(kind, ErrorKind::InvalidRequest);
        assert!(
            message.contains("gpu dev") && message.contains("Tensorlake sandbox"),
            "{message}"
        );
        assert!(h.state.approvals.list().is_empty(), "no card was shown");
        assert!(host_row(&h, sandbox).await.is_some());
    }

    /// Spec: an allowed host remove does what the GUI's remove does: the
    /// registry row and its cached sessions go and the connection actor
    /// stops. The card names the host and its destination.
    ///
    /// Why: R-ZXC3S has the agent's remove be the GUI's remove, with its
    /// remove-merely-forgets contract, rather than a second implementation
    /// that could leave an actor dialing a host the registry has forgotten.
    #[farhelm_testtrace::test]
    async fn an_allowed_host_remove_forgets_the_host_as_the_gui_does() {
        let (h, local, remote) = host_fleet().await;
        assert!(
            !h.store.cached_sessions(remote).await.unwrap().is_empty(),
            "premise: the host has cached sessions to forget"
        );
        assert!(h.manager.status(remote).is_some(), "premise: an actor runs");
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::HostRemove {
                        host: "user@builder".to_string(),
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert_eq!(
            card.action,
            ApprovalAction::HostRemove {
                host_name: "user@builder".to_string(),
                destination: "user@builder".to_string(),
            }
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        assert_eq!(
            task.await.unwrap(),
            AgentOutcome::Ok {
                reply: AgentReply::HostRemoved {}
            }
        );
        assert!(host_row(&h, remote).await.is_none(), "the row is gone");
        assert!(h.store.cached_sessions(remote).await.unwrap().is_empty());
        assert!(h.manager.status(remote).is_none(), "the actor stopped");
    }

    /// Allow the waiting card, then land `competing` (a GUI write) while the
    /// approved change is parked after the Allow and before it takes the
    /// host's locks, and let it go on.
    ///
    /// That window is where the change's comparison against its card used
    /// to sit, unprotected: a GUI write landing there passed the comparison
    /// and was then overwritten or acted on. Only the test-only gate
    /// ([`crate::approvals::HostWriteGate`]) can put a write there reliably.
    /// The competing write's own success is asserted by `competing`; each
    /// caller also reads back that it landed.
    async fn allow_with_a_gui_write_at_the_gate(
        h: &Harness,
        host: HostId,
        task: &tokio::task::JoinHandle<AgentOutcome>,
        competing: impl std::future::Future<Output = ()>,
    ) {
        let gate = h.state.approvals.install_host_write_gate(host);
        assert_eq!(
            answer_card(h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let reached =
            tokio::time::timeout(std::time::Duration::from_secs(20), gate.reached.notified()).await;
        assert!(
            reached.is_ok(),
            "the approved change never reached its gate (request finished: {})",
            task.is_finished()
        );
        competing.await;
        gate.release.notify_one();
    }

    /// Spec: an allowed host remove whose host the GUI retargeted after the
    /// Allow, before the removal took the host's locks, is refused as
    /// changed, and the host stays registered at its new destination.
    ///
    /// Why: the card named the old destination, and the approval covers
    /// only that. Without the comparison under the lock every destination
    /// change holds, the agent would forget the machine the user had just
    /// pointed the host at, on an approval given for another one.
    #[farhelm_testtrace::test]
    async fn a_host_remove_racing_a_gui_retarget_is_refused() {
        let (h, local, remote) = host_fleet().await;
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::HostRemove {
                        host: "user@builder".to_string(),
                    },
                )
                .await
        });
        await_card(&h, &task).await;
        let competing = async {
            gui_host_write(
                &h,
                remote,
                "destination",
                serde_json::json!({ "ssh": "user@elsewhere" }),
            )
            .await;
            assert_eq!(
                host_row(&h, remote).await.unwrap().destination.as_deref(),
                Some("user@elsewhere"),
                "the GUI's retarget landed"
            );
        };
        allow_with_a_gui_write_at_the_gate(&h, remote, &task, competing).await;
        let (kind, message) = refused(task.await.unwrap());
        assert_eq!(kind, ErrorKind::Conflict);
        assert!(
            message.contains("changed while this request waited"),
            "{message}"
        );
        let row = host_row(&h, remote)
            .await
            .expect("the retargeted host is not removed");
        assert_eq!(row.destination.as_deref(), Some("user@elsewhere"));
    }

    /// Spec: an allowed icon-only host edit racing a GUI color change after
    /// the Allow writes the icon and keeps the GUI's color.
    ///
    /// Why: the appearance write takes icon and color together, so an edit
    /// that took the color it writes back from a read made before the
    /// host's lock would silently undo the user's change to a field the
    /// card never mentioned.
    #[farhelm_testtrace::test]
    async fn an_icon_edit_racing_a_gui_color_change_keeps_the_color() {
        use farhelm_proto::host_appearance::{HostColor, HostIcon};
        let (h, local, remote) = host_fleet().await;
        let before = host_row(&h, remote).await.expect("premise: the ssh host");
        assert_eq!(before.icon, HostIcon::Cloud, "premise: the default icon");
        assert_ne!(before.color, HostColor::Teal, "premise: not yet teal");
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::HostEdit {
                        host: "user@builder".to_string(),
                        alias: None,
                        icon: Some(HostIcon::Rocket),
                        color: None,
                    },
                )
                .await
        });
        await_card(&h, &task).await;
        let competing = async {
            gui_host_write(
                &h,
                remote,
                "appearance",
                serde_json::json!({ "icon": "cloud", "color": "teal" }),
            )
            .await;
            assert_eq!(
                host_row(&h, remote).await.unwrap().color,
                HostColor::Teal,
                "the GUI's color landed"
            );
        };
        allow_with_a_gui_write_at_the_gate(&h, remote, &task, competing).await;
        assert!(
            matches!(
                task.await.unwrap(),
                AgentOutcome::Ok {
                    reply: AgentReply::HostEdited { .. }
                }
            ),
            "the icon edit succeeds"
        );
        let after = host_row(&h, remote).await.expect("the host stays");
        assert_eq!(after.icon, HostIcon::Rocket, "the approved icon");
        assert_eq!(after.color, HostColor::Teal, "the GUI's color survives");
    }

    /// Spec: an allowed host edit is refused as changed, and the GUI's value
    /// stays, if the GUI changed a field the card shows changing after the
    /// Allow, before the edit took the host's locks.
    ///
    /// Why: the user approved "this alias, from that one"; writing the
    /// agent's alias over a newer one the user chose would apply an answer
    /// to a question nobody asked. The comparison must be made under the
    /// locks the GUI's alias write takes, or a change landing just after it
    /// is overwritten anyway.
    #[farhelm_testtrace::test]
    async fn a_host_edit_whose_shown_field_changed_while_waiting_is_refused() {
        let (h, local, remote) = host_fleet().await;
        let _gui = h.state.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "local-live",
                    AgentVerb::HostEdit {
                        host: "user@builder".to_string(),
                        alias: Some(HostAliasEdit::Set("baz".to_string())),
                        icon: None,
                        color: None,
                    },
                )
                .await
        });
        await_card(&h, &task).await;
        let competing = async {
            gui_host_write(&h, remote, "alias", serde_json::json!({ "alias": "gui" })).await;
            assert_eq!(
                host_row(&h, remote).await.unwrap().alias.as_deref(),
                Some("gui"),
                "the GUI's alias landed"
            );
        };
        allow_with_a_gui_write_at_the_gate(&h, remote, &task, competing).await;
        let (kind, message) = refused(task.await.unwrap());
        assert_eq!(kind, ErrorKind::Conflict);
        assert!(
            message.contains("changed while this request waited"),
            "{message}"
        );
        assert_eq!(
            host_row(&h, remote).await.unwrap().alias.as_deref(),
            Some("gui")
        );
    }
    /// The covered verbs have separate resolution paths even when they share
    /// an approval kind. In particular, a first message changes a create's card
    /// kind, and spawn obtains its host from the authenticated origin.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum OwnHostMatrixVerb {
        Create,
        CreateWithPrompt,
        Spawn,
        Clone,
        Rename,
        Stop,
        Restart,
        Delete,
    }

    /// Answer mutations on one destination while retaining the actual wire
    /// requests. A successful handler reply then proves which operation crossed
    /// the supervisor boundary, rather than merely proving approval returned.
    ///
    /// Listings and connection setup belong to the fleet splice. Directory
    /// membership is answered here because structured agent creates can ask it
    /// while composing their launch. The stop channel keeps the peer alive
    /// through assertions that a waiting card dispatched nothing.
    fn own_host_matrix_peer(
        peer: tokio::io::DuplexStream,
        target: SessionInfo,
    ) -> (
        Arc<std::sync::Mutex<Vec<farhelm_proto::ControlMsg>>>,
        tokio::sync::oneshot::Sender<()>,
        tokio::task::JoinHandle<()>,
    ) {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let recorded = Arc::clone(&observed);
        let (stop, mut stopped) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("matrix peer handshake");
            loop {
                let frame = tokio::select! {
                    _ = &mut stopped => break,
                    frame = reader.read_frame() => frame.expect("matrix peer frame"),
                };
                let Some(frame) = frame else { break };
                let request = parse_control(&frame).expect("matrix peer control frame");
                if let ControlMsg::BrowseDirectory {
                    req_id,
                    cwd,
                    membership_only,
                } = &request
                {
                    assert!(*membership_only, "launch composition only needs ownership");
                    writer
                        .write_control(&ControlMsg::DirectoryListing {
                            req_id: *req_id,
                            cwd: cwd.clone(),
                            parent: Some("/".into()),
                            children: vec![],
                            truncated: false,
                            managed_checkout: false,
                        })
                        .await
                        .unwrap();
                    continue;
                }
                recorded.lock().unwrap().push(request.clone());
                let reply = match request {
                    ControlMsg::CreateSession {
                        req_id,
                        cwd,
                        title,
                        launch,
                        ..
                    } => {
                        let launch = launch.expect("the helm resolves a launch before dispatch");
                        ControlMsg::SessionCreated {
                            req_id,
                            session: SessionInfo {
                                cwd,
                                title: title.unwrap_or_default(),
                                invocation: launch.display_command(),
                                launch,
                                ..session("created", 100)
                            },
                        }
                    }
                    ControlMsg::RenameSession { req_id, title, .. } => ControlMsg::SessionRenamed {
                        req_id,
                        session: SessionInfo {
                            title,
                            ..target.clone()
                        },
                    },
                    ControlMsg::StopSession { req_id, .. } => ControlMsg::SessionStopped {
                        req_id,
                        notice: None,
                    },
                    ControlMsg::RestartSession { req_id, .. } => ControlMsg::SessionRestarted {
                        req_id,
                        session: target.clone(),
                    },
                    ControlMsg::DeleteSession { req_id, .. } => ControlMsg::SessionDeleted {
                        req_id,
                        notice: None,
                        archived: true,
                    },
                    other => panic!("unexpected matrix peer operation: {other:?}"),
                };
                writer
                    .write_control(&reply)
                    .await
                    .expect("matrix peer reply");
            }
        });
        (observed, stop, task)
    }

    /// Keep the destination fixed while varying the authenticated asking host.
    /// The remote needs cached source and target rows as well as the mutation
    /// peer; a standalone local source is enough because the splice owns lists.
    /// Every permission is assigned explicitly so a convenience fixture cannot
    /// silently turn the fleet-wide bypass into evidence for the narrow grant.
    async fn own_host_matrix_fleet(
        client: tokio::io::DuplexStream,
        target: SessionInfo,
        source: SessionInfo,
    ) -> (Harness, HostId, HostId) {
        let (builder, remote) = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("identity-local".into()),
                sessions: vec![session("asker", 1), source.clone()],
                ..HostScript::default()
            })
            .await
            .ssh(
                "user@builder",
                HostScript {
                    identity: Some("identity-builder".into()),
                    sessions: vec![session("asker", 1), target, source],
                    peer: Some(client),
                    ..HostScript::default()
                },
            )
            .await;
        let h = builder.start().await;
        let local = local_id(&h.store).await;
        h.await_refreshed(local).await;
        h.await_refreshed(remote).await;
        for host in [local, remote] {
            h.store
                .set_commands_without_asking(host, false)
                .await
                .unwrap();
            h.store
                .set_own_sessions_without_asking(host, false)
                .await
                .unwrap();
            h.store.set_yolo_without_asking(host, true).await.unwrap();
        }
        (h, local, remote)
    }

    /// Every covered handler must use helm-resolved host ownership for the
    /// narrow grant, while the default and fleet-wide permissions keep their
    /// existing behavior. Cards are answered with Allow, so asked cases also
    /// prove dispatch and the specific acknowledgement after approval.
    ///
    /// Clone varies its source independently of its destination: importing a
    /// foreign session must still ask even when the copy lands on the asking
    /// host. The two hosts deliberately list the same bare source ID, making
    /// the host-qualified reference load-bearing. Spawn has no foreign-target
    /// case because its destination is always its authenticated asking host.
    #[farhelm_testtrace::test]
    async fn own_host_permission_covers_each_resolved_session_verb() {
        use OwnHostMatrixVerb as Verb;
        use farhelm_proto::ControlMsg;

        const PROMPT: &str = "matrix first message\n--literal {farhelm_args}";
        let verbs = [
            Verb::Create,
            Verb::CreateWithPrompt,
            Verb::Spawn,
            Verb::Clone,
            Verb::Rename,
            Verb::Stop,
            Verb::Restart,
            Verb::Delete,
        ];
        for (mode, narrow, fleet) in [
            ("default", false, false),
            ("narrow", true, false),
            ("fleet", false, true),
        ] {
            for verb in verbs {
                for same_target in [true, false] {
                    if verb == Verb::Spawn && !same_target {
                        continue;
                    }
                    for foreign_source in [false, true] {
                        if foreign_source && (verb != Verb::Clone || !same_target) {
                            continue;
                        }
                        let case = format!(
                            "mode={mode}, verb={verb:?}, same_target={same_target}, foreign_source={foreign_source}"
                        );
                        let mut target =
                            session_info("target", SessionStatus::Exited { exit_code: Some(0) });
                        if verb == Verb::Restart {
                            target.launch = farhelm_proto::SessionLaunch::Command(
                                farhelm_proto::CommandLaunch {
                                    custom_agent: None,
                                    command: "matrix-agent {farhelm_args}".into(),
                                    yolo: false,
                                    agent: Some(farhelm_proto::LaunchHarness::Claude),
                                    resume: Some(
                                        "matrix-agent --resume {conversation} {farhelm_args}"
                                            .into(),
                                    ),
                                },
                            );
                            target.invocation = target.launch.display_command();
                            target.restart_offer = RestartOffer::Resume;
                            assert!(
                                target.restart_offer.can_restart(),
                                "premise: a valid restart target"
                            );
                        }
                        let source = SessionInfo {
                            cwd: "/matrix/source".into(),
                            invocation: "echo matrix-source".into(),
                            launch: farhelm_proto::SessionLaunch::plain_command(
                                "echo matrix-source",
                            ),
                            ..session("source", 3)
                        };
                        let (client, peer) = tokio::io::duplex(64 * 1024);
                        // The responder must exist before the fleet crosses its hello.
                        let (observed, stop, responder) =
                            own_host_matrix_peer(peer, target.clone());
                        let (h, local, destination) =
                            own_host_matrix_fleet(client, target.clone(), source.clone()).await;
                        let asking_host = if same_target { destination } else { local };
                        let source_host = if foreign_source { local } else { asking_host };
                        h.store
                            .set_own_sessions_without_asking(asking_host, narrow)
                            .await
                            .unwrap();
                        h.store
                            .set_commands_without_asking(asking_host, fleet)
                            .await
                            .unwrap();
                        let asking_row = host_row(&h, asking_host).await.unwrap();
                        assert_eq!(asking_row.own_sessions_without_asking, narrow, "{case}");
                        assert_eq!(asking_row.commands_without_asking, fleet, "{case}");
                        assert!(observed.lock().unwrap().is_empty(), "{case}");
                        assert!(h.state.approvals.list().is_empty(), "{case}");
                        assert!(
                            h.store
                                .has_cached_session(&SessionKey::new(destination, "target"))
                                .await
                                .unwrap(),
                            "{case}"
                        );
                        assert!(
                            h.store
                                .has_cached_session(&SessionKey::new(source_host, "source"))
                                .await
                                .unwrap(),
                            "{case}"
                        );

                        let target_id = full_id(&h, destination, "target");
                        let source_id = full_id(&h, source_host, "source");
                        let request = match verb {
                            Verb::Create => command_create(
                                "user@builder",
                                "/matrix/create",
                                "echo matrix-create",
                                Some("matrix title"),
                                None,
                            ),
                            Verb::CreateWithPrompt => AgentVerb::Create {
                                conversation: None,
                                host: Some("user@builder".into()),
                                templates: vec![],
                                edits: farhelm_proto::launcher::TemplateFields {
                                    agent: Some(farhelm_proto::LaunchHarness::Codex),
                                    prompt: Some(PROMPT.into()),
                                    destination: Some(
                                        farhelm_proto::launcher::TemplateDestination::Folder(
                                            "/matrix/create".into(),
                                        ),
                                    ),
                                    ..Default::default()
                                },
                                intent_key: None,
                                confirm_yolo: false,
                                spawn: None,
                            },
                            Verb::Spawn => AgentVerb::Create {
                                conversation: None,
                                host: None,
                                templates: vec![],
                                edits: command_template("echo matrix-create"),
                                intent_key: None,
                                confirm_yolo: false,
                                spawn: Some(farhelm_proto::SpawnPlacement::default()),
                            },
                            Verb::Clone => AgentVerb::Clone {
                                source_session_id: Some(source_id.clone()),
                                host: Some("user@builder".into()),
                                cwd: None,
                                title: None,
                                intent_key: None,
                                confirm_yolo: false,
                            },
                            Verb::Rename => AgentVerb::Rename {
                                session_id: Some(target_id.clone()),
                                expected_title: Some(target.title.clone()),
                                title: "matrix renamed".into(),
                            },
                            Verb::Stop => AgentVerb::Stop {
                                session_id: Some(target_id.clone()),
                            },
                            Verb::Restart => AgentVerb::Restart {
                                session_id: Some(target_id.clone()),
                                stop_if_running: false,
                            },
                            Verb::Delete => AgentVerb::Delete {
                                session_id: Some(target_id.clone()),
                                stop_if_running: false,
                            },
                        };
                        let _gui = h.manager.ui_seat().hold();
                        let handler = HelmAgentRequests::for_state(&h.state);
                        let origin = origin_of(&h, asking_host);
                        let task =
                            tokio::spawn(
                                async move { handler.handle(origin, "asker", request).await },
                            );
                        let automatic = fleet || (narrow && same_target && !foreign_source);
                        if !automatic {
                            let card = await_card(&h, &task).await;
                            assert_eq!(
                                card.session.id,
                                full_id(&h, asking_host, "asker"),
                                "{case}"
                            );
                            match (verb, &card.action) {
                                (
                                    Verb::Create | Verb::Spawn | Verb::Clone,
                                    ApprovalAction::Launch {
                                        verb: shown,
                                        host_name,
                                        source: shown_source,
                                        ..
                                    },
                                ) => {
                                    let expected = match verb {
                                        Verb::Create => LaunchVerb::Create,
                                        Verb::Spawn => LaunchVerb::Spawn,
                                        Verb::Clone => LaunchVerb::Clone,
                                        _ => unreachable!(),
                                    };
                                    assert_eq!(*shown, expected, "{case}");
                                    assert_eq!(host_name, "user@builder", "{case}");
                                    assert_eq!(
                                        shown_source.as_ref().map(|source| source.id.as_str()),
                                        (verb == Verb::Clone).then_some(source_id.as_str()),
                                        "{case}"
                                    );
                                }
                                (
                                    Verb::CreateWithPrompt,
                                    ApprovalAction::LaunchWithPrompt {
                                        verb: shown,
                                        prompt,
                                        host_name,
                                        ..
                                    },
                                ) => {
                                    assert_eq!(*shown, LaunchVerb::Create, "{case}");
                                    assert_eq!(prompt, PROMPT, "{case}");
                                    assert_eq!(host_name, "user@builder", "{case}");
                                }
                                (
                                    Verb::Rename,
                                    ApprovalAction::Rename {
                                        target: shown,
                                        title,
                                    },
                                ) => {
                                    assert_eq!(shown.id, target_id, "{case}");
                                    assert_eq!(title, "matrix renamed", "{case}");
                                }
                                (Verb::Stop, ApprovalAction::Stop { target: shown })
                                | (Verb::Delete, ApprovalAction::Delete { target: shown, .. }) => {
                                    assert_eq!(shown.id, target_id, "{case}");
                                }
                                (
                                    Verb::Restart,
                                    ApprovalAction::Restart {
                                        target: shown,
                                        launch,
                                        stop_if_running,
                                    },
                                ) => {
                                    assert_eq!(shown.id, target_id, "{case}");
                                    assert_eq!(launch.as_ref(), Some(&target.launch), "{case}");
                                    assert!(!*stop_if_running, "{case}");
                                }
                                (_, other) => panic!("wrong approval card for {case}: {other:?}"),
                            }
                            assert!(
                                observed.lock().unwrap().is_empty(),
                                "no mutation before Allow: {case}"
                            );
                            assert_eq!(
                                answer_card(&h, "allow").await,
                                axum::http::StatusCode::NO_CONTENT,
                                "{case}"
                            );
                        }
                        let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
                            .await
                            .unwrap_or_else(|_| panic!("handler did not finish: {case}"))
                            .unwrap();
                        assert!(h.state.approvals.list().is_empty(), "{case}");
                        let seen = observed.lock().unwrap().clone();
                        assert_eq!(seen.len(), 1, "one mutation: {case}; {seen:?}");
                        match (verb, &seen[0], &outcome) {
                            (
                                Verb::Create | Verb::CreateWithPrompt | Verb::Spawn | Verb::Clone,
                                ControlMsg::CreateSession {
                                    cwd,
                                    launch,
                                    prompt,
                                    ..
                                },
                                AgentOutcome::Ok {
                                    reply: AgentReply::Created { session: created },
                                },
                            ) => {
                                assert_eq!(
                                    created.id,
                                    full_id(&h, destination, "created"),
                                    "{case}"
                                );
                                assert!(!created.current, "{case}");
                                assert_eq!(
                                    prompt.as_deref(),
                                    (verb == Verb::CreateWithPrompt).then_some(PROMPT),
                                    "{case}"
                                );
                                let expected_cwd = match verb {
                                    Verb::Spawn => "/srv/t",
                                    Verb::Clone => source.cwd.as_str(),
                                    _ => "/matrix/create",
                                };
                                assert_eq!(cwd, expected_cwd, "{case}");
                                if verb == Verb::Clone {
                                    assert_eq!(launch.as_ref(), Some(&source.launch), "{case}");
                                    assert_eq!(created.title, source.title, "{case}");
                                } else if verb != Verb::CreateWithPrompt {
                                    assert_eq!(
                                        launch.as_ref().unwrap().display_command(),
                                        "echo matrix-create",
                                        "{case}"
                                    );
                                } else {
                                    assert!(
                                        !serde_json::to_string(launch)
                                            .unwrap()
                                            .contains("matrix first message"),
                                        "prompt must not enter the reusable launch: {case}"
                                    );
                                }
                            }
                            (
                                Verb::Rename,
                                ControlMsg::RenameSession {
                                    session_id,
                                    title,
                                    expected_title,
                                    ..
                                },
                                AgentOutcome::Ok {
                                    reply: AgentReply::Session { session: renamed },
                                },
                            ) => {
                                assert_eq!(session_id, "target", "{case}");
                                assert_eq!(title, "matrix renamed", "{case}");
                                assert_eq!(expected_title.as_ref(), Some(&target.title), "{case}");
                                assert_eq!(renamed.id, target_id, "{case}");
                                assert_eq!(renamed.title, "matrix renamed", "{case}");
                            }
                            (
                                Verb::Stop,
                                ControlMsg::StopSession {
                                    session_id,
                                    refuse_if_tabs_open,
                                    refuse_if_agent_running,
                                    ..
                                },
                                AgentOutcome::Ok {
                                    reply: AgentReply::Stopped {},
                                },
                            ) => {
                                assert_eq!(session_id, "target", "{case}");
                                assert!(
                                    !*refuse_if_tabs_open && !*refuse_if_agent_running,
                                    "{case}"
                                );
                            }
                            (
                                Verb::Restart,
                                ControlMsg::RestartSession {
                                    session_id,
                                    expected_launch,
                                    with,
                                    stop_if_running,
                                    ..
                                },
                                AgentOutcome::Ok {
                                    reply: AgentReply::Restarted { session: restarted },
                                },
                            ) => {
                                assert_eq!(session_id, "target", "{case}");
                                assert_eq!(
                                    expected_launch.as_ref(),
                                    Some(&target.launch),
                                    "{case}"
                                );
                                assert!(with.is_none() && !*stop_if_running, "{case}");
                                assert_eq!(restarted.id, target_id, "{case}");
                            }
                            (
                                Verb::Delete,
                                ControlMsg::DeleteSession {
                                    session_id,
                                    guard: farhelm_proto::DeleteGuard::NothingAlive,
                                    refuse_if_agent_request_in_flight,
                                    ..
                                },
                                AgentOutcome::Ok {
                                    reply: AgentReply::Deleted { outcome: deleted },
                                },
                            ) => {
                                assert_eq!(session_id, "target", "{case}");
                                assert!(*refuse_if_agent_request_in_flight, "{case}");
                                assert!(deleted.archived && deleted.notice.is_none(), "{case}");
                            }
                            (_, request, reply) => panic!(
                                "wrong dispatch or result for {case}: {request:?}; {reply:?}"
                            ),
                        }
                        stop.send(())
                            .expect("peer remains alive through assertions");
                        join_responder(responder, &outcome).await;
                    }
                }
            }
        }
    }

    /// The host-local permission cannot authorize edits to fleet configuration.
    /// Each valid write must still produce its own card, and denying it must
    /// leave both the templates and registry unchanged. Seeded definitions and
    /// actual field changes keep pre-validation from satisfying this test.
    #[farhelm_testtrace::test]
    async fn own_host_permission_keeps_template_and_host_changes_carded() {
        use farhelm_proto::host_appearance::HostIcon;

        let (h, local, remote) = host_fleet().await;
        h.store
            .set_commands_without_asking(local, false)
            .await
            .unwrap();
        h.store
            .set_own_sessions_without_asking(local, true)
            .await
            .unwrap();
        put_template(&h, "existing", template_fields("matrix existing command")).await;
        let before_templates = h.store.launch_templates().await.unwrap();
        let before_hosts = h.store.list_hosts().await.unwrap();
        let before_remote = host_row(&h, remote).await.unwrap();
        let origin_row = host_row(&h, local).await.unwrap();
        assert!(origin_row.own_sessions_without_asking);
        assert!(!origin_row.commands_without_asking);
        assert!(before_remote.alias.is_none());
        assert_eq!(before_remote.icon, HostIcon::Cloud);
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, local);
        for (label, request) in [
            (
                "template create",
                AgentVerb::TemplateCreate {
                    shortcuts: Default::default(),
                    name: "matrix-new-template".into(),
                    fields: template_fields("matrix new command"),
                    host: Some("this machine".into()),
                },
            ),
            (
                "template edit",
                AgentVerb::TemplateEdit {
                    clear: Default::default(),
                    shortcuts: Default::default(),
                    name: "existing".into(),
                    fields: farhelm_proto::launcher::TemplateFields {
                        name: Some("matrix changed title".into()),
                        ..Default::default()
                    },
                    host: None,
                },
            ),
            (
                "template delete",
                AgentVerb::TemplateDelete {
                    name: "existing".into(),
                },
            ),
            (
                "host add",
                AgentVerb::HostAdd {
                    destination: "user@new-host".into(),
                    alias: None,
                    tailscale: false,
                },
            ),
            (
                "host edit",
                AgentVerb::HostEdit {
                    host: "user@builder".into(),
                    alias: None,
                    icon: Some(HostIcon::Rocket),
                    color: None,
                },
            ),
            (
                "host remove",
                AgentVerb::HostRemove {
                    host: "user@builder".into(),
                },
            ),
        ] {
            assert!(h.state.approvals.list().is_empty(), "premise: {label}");
            let asking = Arc::clone(&handler);
            let task =
                tokio::spawn(async move { asking.handle(origin, "local-live", request).await });
            let card = await_card(&h, &task).await;
            assert_eq!(card.session.id, full_id(&h, local, "local-live"), "{label}");
            match (label, &card.action) {
                (
                    "template create",
                    ApprovalAction::TemplateWrite {
                        name,
                        replaces_existing,
                        ..
                    },
                ) => {
                    assert_eq!(name, "matrix-new-template");
                    assert!(!*replaces_existing);
                }
                (
                    "template edit",
                    ApprovalAction::TemplateWrite {
                        name,
                        replaces_existing,
                        ..
                    },
                ) => {
                    assert_eq!(name, "existing");
                    assert!(*replaces_existing);
                }
                ("template delete", ApprovalAction::TemplateDelete { name, .. }) => {
                    assert_eq!(name, "existing");
                }
                ("host add", ApprovalAction::HostAdd { destination, .. }) => {
                    assert_eq!(destination, "user@new-host");
                    assert!(card.action.requires_direct_allow());
                }
                ("host edit", ApprovalAction::HostEdit { host_name, .. })
                | ("host remove", ApprovalAction::HostRemove { host_name, .. }) => {
                    assert_eq!(host_name, "user@builder");
                    assert!(card.action.requires_direct_allow());
                }
                (_, other) => panic!("wrong card for {label}: {other:?}"),
            }
            assert_eq!(
                answer_card(&h, "deny").await,
                axum::http::StatusCode::NO_CONTENT,
                "{label}"
            );
            let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
                .await
                .unwrap_or_else(|_| panic!("denied request did not finish: {label}"))
                .unwrap();
            assert!(
                matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Unauthorized, ref message } if message.contains("declined")),
                "{label}: {outcome:?}"
            );
            assert_eq!(
                h.store.launch_templates().await.unwrap(),
                before_templates,
                "{label}"
            );
            let after_hosts = h.store.list_hosts().await.unwrap();
            assert_eq!(after_hosts.len(), before_hosts.len(), "{label}");
            let after_remote = host_row(&h, remote).await.expect("denial keeps the host");
            assert_eq!(after_remote.alias, before_remote.alias, "{label}");
            assert_eq!(after_remote.icon, before_remote.icon, "{label}");
            assert_eq!(after_remote.color, before_remote.color, "{label}");
            assert_eq!(
                after_remote.destination, before_remote.destination,
                "{label}"
            );
        }
    }

    /// The production prompt switch still refuses before any target contact.
    /// Even the dormant enabled path must ask under the host-local grant, so
    /// re-enabling prompts cannot accidentally inherit session-management
    /// authority. The peer distinguishes preflight from actual message input.
    #[farhelm_testtrace::test]
    async fn own_host_permission_does_not_authorize_agent_prompts() {
        use farhelm_proto::ControlMsg;

        for enabled in [false, true] {
            let target = session_info("target", SessionStatus::Running);
            let (client, peer, mut received, stop) = prompt_peer(target.clone(), false);
            let (h, local) = spliced_local_fleet(client, vec![session("asker", 1), target]).await;
            h.store
                .set_commands_without_asking(local, false)
                .await
                .unwrap();
            h.store
                .set_own_sessions_without_asking(local, true)
                .await
                .unwrap();
            let row = host_row(&h, local).await.unwrap();
            assert!(row.own_sessions_without_asking && !row.commands_without_asking);
            assert!(!peer.is_finished(), "premise: the prompt peer is connected");
            assert!(
                received.try_recv().is_err(),
                "premise: no target contact yet"
            );
            let _gui = h.manager.ui_seat().hold();
            let handler = if enabled {
                HelmAgentRequests::with_prompts_enabled(&h.state)
            } else {
                HelmAgentRequests::for_state(&h.state)
            };
            let origin = origin_of(&h, local);
            let target_id = full_id(&h, local, "target");
            let task = tokio::spawn(async move {
                handler
                    .handle(
                        origin,
                        "asker",
                        AgentVerb::Prompt {
                            session_id: Some(target_id),
                            prompt: "matrix prompt".into(),
                        },
                    )
                    .await
            });
            if enabled {
                let card = await_card(&h, &task).await;
                assert!(
                    matches!(&card.action, ApprovalAction::Prompt { target, prompt, .. } if target.id == full_id(&h, local, "target") && prompt == "matrix prompt")
                );
                assert!(
                    matches!(received.try_recv(), Ok(ControlMsg::PromptTargetInfo { session_id, .. }) if session_id == "target")
                );
                assert!(
                    received.try_recv().is_err(),
                    "no message input before an answer"
                );
                assert_eq!(
                    answer_card(&h, "deny").await,
                    axum::http::StatusCode::NO_CONTENT
                );
            }
            let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
                .await
                .unwrap()
                .unwrap();
            if enabled {
                assert!(
                    matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Unauthorized, ref message } if message.contains("declined")),
                    "{outcome:?}"
                );
            } else {
                assert!(
                    matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Unauthorized, ref message } if message == AGENT_PROMPTS_OFF_REFUSAL),
                    "{outcome:?}"
                );
            }
            assert!(h.state.approvals.list().is_empty());
            assert!(
                received.try_recv().is_err(),
                "neither path delivered a prompt"
            );
            stop.send(())
                .expect("peer stayed connected through the refusal");
            join_responder(peer, &outcome).await;
        }
    }

    /// A host that asks before YOLO launches still offers the ordinary card
    /// for an agent's Bash spawn. The approval authorizes the same plain
    /// shell command the supervisor receives, with no permission override.
    #[farhelm_testtrace::test]
    async fn spawning_a_shell_needs_only_the_ordinary_approval() {
        use farhelm_proto::{ControlMsg, LaunchHarness};

        let target = session_info("target", SessionStatus::Exited { exit_code: Some(0) });
        let source = session("source", 3);
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let (observed, stop, responder) = own_host_matrix_peer(peer, target.clone());
        let (h, _local, host) = own_host_matrix_fleet(client, target, source).await;
        h.store
            .set_own_sessions_without_asking(host, false)
            .await
            .unwrap();
        h.store
            .set_commands_without_asking(host, false)
            .await
            .unwrap();
        h.store.set_yolo_without_asking(host, false).await.unwrap();
        let row = host_row(&h, host).await.unwrap();
        assert!(
            !row.own_sessions_without_asking
                && !row.commands_without_asking
                && !row.yolo_without_asking
        );

        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, host);
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Create {
                        conversation: None,
                        host: None,
                        templates: vec![],
                        edits: farhelm_proto::launcher::TemplateFields {
                            agent: Some(LaunchHarness::Bash),
                            destination: Some(
                                farhelm_proto::launcher::TemplateDestination::Folder(
                                    "/srv/t".into(),
                                ),
                            ),
                            ..Default::default()
                        },
                        intent_key: None,
                        confirm_yolo: false,
                        spawn: Some(farhelm_proto::SpawnPlacement::default()),
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        let ApprovalAction::Launch {
            verb: LaunchVerb::Spawn,
            launch,
            ..
        } = &card.action
        else {
            panic!("expected an ordinary Spawn card: {:?}", card.action);
        };
        assert!(launch.is_shell());
        assert_eq!(launch.display_command(), "bash");
        assert_eq!(launch.yolo(), Some(false));
        assert!(
            observed.lock().unwrap().is_empty(),
            "no create before approval"
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(
            outcome,
            AgentOutcome::Ok {
                reply: AgentReply::Created { .. }
            }
        ));
        assert!(matches!(
            &observed.lock().unwrap()[..],
            [ControlMsg::CreateSession { launch: Some(applied), .. }] if applied == launch
        ));
        stop.send(())
            .expect("peer stayed connected through the create");
        join_responder(responder, &outcome).await;
    }

    /// Even an otherwise eligible same-host clone needs a direct Allow for
    /// its agent-supplied wrapper. Keeping the target's YOLO permission off
    /// selects the wrapper-specific card instead of a broad launch permission.
    #[farhelm_testtrace::test]
    async fn own_host_permission_cannot_approve_an_agent_supplied_wrapper() {
        use farhelm_proto::ControlMsg;

        let launch = copied_wrapped_claude_launch();
        let source = SessionInfo {
            cwd: "/srv/project".into(),
            invocation: launch.display_command(),
            launch: launch.clone(),
            ..session("source", 3)
        };
        let target = session_info("target", SessionStatus::Exited { exit_code: Some(0) });
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let (observed, stop, responder) = own_host_matrix_peer(peer, target.clone());
        let (h, _local, host) = own_host_matrix_fleet(client, target, source).await;
        h.store
            .set_own_sessions_without_asking(host, true)
            .await
            .unwrap();
        h.store
            .set_commands_without_asking(host, false)
            .await
            .unwrap();
        h.store.set_yolo_without_asking(host, false).await.unwrap();
        let row = host_row(&h, host).await.unwrap();
        assert!(
            row.own_sessions_without_asking
                && !row.commands_without_asking
                && !row.yolo_without_asking
        );
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, host);
        let source_id = full_id(&h, host, "source");
        let requested_source = source_id.clone();
        let task = tokio::spawn(async move {
            handler
                .handle(
                    origin,
                    "asker",
                    AgentVerb::Clone {
                        source_session_id: Some(requested_source),
                        host: Some("user@builder".into()),
                        cwd: None,
                        title: None,
                        intent_key: None,
                        confirm_yolo: false,
                    },
                )
                .await
        });
        let card = await_card(&h, &task).await;
        assert!(card.action.requires_direct_allow());
        assert!(
            matches!(&card.action, ApprovalAction::LaunchWithAgentWrapper { verb: LaunchVerb::Clone, launch: shown, source: Some(source), .. } if shown == &launch && source.id == source_id)
        );
        assert!(
            observed.lock().unwrap().is_empty(),
            "no create before direct Allow"
        );
        assert_eq!(
            answer_card(&h, "always_allow").await,
            axum::http::StatusCode::CONFLICT
        );
        assert_eq!(
            h.state.approvals.list().first().map(|waiting| &waiting.id),
            Some(&card.id)
        );
        assert!(!host_row(&h, host).await.unwrap().commands_without_asking);
        assert!(
            observed.lock().unwrap().is_empty(),
            "a rejected shortcut sends nothing"
        );
        assert_eq!(
            answer_card(&h, "allow").await,
            axum::http::StatusCode::NO_CONTENT
        );
        let outcome = tokio::time::timeout(RESPONDER_JOIN_BUDGET, task)
            .await
            .unwrap()
            .unwrap();
        assert!(
            matches!(&outcome, AgentOutcome::Ok { reply: AgentReply::Created { session } } if session.id == full_id(&h, host, "created")),
            "{outcome:?}"
        );
        let seen = observed.lock().unwrap().clone();
        assert_eq!(seen.len(), 1);
        assert!(
            matches!(&seen[0], ControlMsg::CreateSession { launch: Some(sent), .. } if sent == &launch)
        );
        stop.send(())
            .expect("peer stayed connected through direct approval");
        join_responder(responder, &outcome).await;
    }

    /// Host-local session authority never waives a destination's YOLO guard.
    /// Commands, explicit YOLO agents, copied launches and both spawn paths
    /// must refuse before a card or CreateSession. Plain Restart instead
    /// resumes an already chosen launch and remains exempt from that guard.
    #[farhelm_testtrace::test]
    async fn own_host_permission_preserves_yolo_refusals_and_plain_restart() {
        use farhelm_proto::ControlMsg;

        let launch = farhelm_proto::SessionLaunch::Command(farhelm_proto::CommandLaunch {
            custom_agent: None,
            command: "matrix-yolo {farhelm_args}".into(),
            yolo: true,
            agent: Some(farhelm_proto::LaunchHarness::Claude),
            resume: Some("matrix-yolo --resume {conversation} {farhelm_args}".into()),
        });
        let target = SessionInfo {
            invocation: launch.display_command(),
            launch: launch.clone(),
            restart_offer: RestartOffer::Resume,
            ..session_info("target", SessionStatus::Exited { exit_code: Some(0) })
        };
        let source = SessionInfo {
            invocation: launch.display_command(),
            launch: launch.clone(),
            ..session("source", 3)
        };
        assert_eq!(
            target.launch.yolo(),
            Some(true),
            "premise: restart is of a YOLO launch"
        );
        assert_eq!(target.restart_offer, RestartOffer::Resume);
        assert!(
            matches!(&target.launch, farhelm_proto::SessionLaunch::Command(command) if command.agent == Some(farhelm_proto::LaunchHarness::Claude) && command.resume.as_ref().is_some_and(|resume| resume.contains("{conversation}"))),
            "premise: the YOLO launch has an explicit resumable conversation command"
        );
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let (observed, stop, responder) = own_host_matrix_peer(peer, target.clone());
        let (h, _local, host) = own_host_matrix_fleet(client, target, source).await;
        h.store
            .set_own_sessions_without_asking(host, true)
            .await
            .unwrap();
        h.store
            .set_commands_without_asking(host, false)
            .await
            .unwrap();
        h.store.set_yolo_without_asking(host, false).await.unwrap();
        assert_eq!(
            cached_launch(&h.state, &SessionKey::new(host, "target")).await,
            Some(launch.clone()),
            "premise: the cached restart target holds that resumable YOLO launch"
        );
        let row = host_row(&h, host).await.unwrap();
        assert!(
            row.own_sessions_without_asking
                && !row.commands_without_asking
                && !row.yolo_without_asking
        );
        let _gui = h.manager.ui_seat().hold();
        let handler = HelmAgentRequests::for_state(&h.state);
        let origin = origin_of(&h, host);
        let source_id = full_id(&h, host, "source");
        let mut command_override =
            command_create("user@builder", "/srv/project", "matrix command", None, None);
        if let AgentVerb::Create { confirm_yolo, .. } = &mut command_override {
            *confirm_yolo = true;
        }
        for (label, request) in [
            (
                "command create",
                command_create("user@builder", "/srv/project", "matrix command", None, None),
            ),
            ("command override", command_override),
            (
                "YOLO create",
                AgentVerb::Create {
                    conversation: None,
                    host: Some("user@builder".into()),
                    templates: vec![],
                    edits: farhelm_proto::launcher::TemplateFields {
                        agent: Some(farhelm_proto::LaunchHarness::Claude),
                        permissions: Some(Some(farhelm_proto::LaunchPermission::Yolo)),
                        destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                            "/srv/project".into(),
                        )),
                        ..Default::default()
                    },
                    intent_key: None,
                    confirm_yolo: true,
                    spawn: None,
                },
            ),
            (
                "clone",
                AgentVerb::Clone {
                    source_session_id: Some(source_id),
                    host: Some("user@builder".into()),
                    cwd: None,
                    title: None,
                    intent_key: None,
                    confirm_yolo: true,
                },
            ),
            (
                "ordinary spawn",
                AgentVerb::Create {
                    conversation: None,
                    host: None,
                    templates: vec![],
                    edits: command_template("matrix command"),
                    intent_key: None,
                    confirm_yolo: true,
                    spawn: Some(farhelm_proto::SpawnPlacement::default()),
                },
            ),
            (
                "inherited spawn",
                AgentVerb::Create {
                    conversation: None,
                    host: None,
                    templates: vec![],
                    edits: farhelm_proto::launcher::TemplateFields {
                        destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                            "/srv/project".into(),
                        )),
                        ..Default::default()
                    },
                    intent_key: None,
                    confirm_yolo: true,
                    spawn: Some(farhelm_proto::SpawnPlacement {
                        inherit_agent: true,
                        inherited_launch: Some(Box::new(launch.clone())),
                    }),
                },
            ),
        ] {
            assert!(observed.lock().unwrap().is_empty(), "premise: {label}");
            let outcome = tokio::time::timeout(
                RESPONDER_JOIN_BUDGET,
                handler.handle(origin, "asker", request),
            )
            .await
            .unwrap_or_else(|_| panic!("YOLO refusal did not finish: {label}"));
            assert!(
                matches!(outcome, AgentOutcome::Err { kind: ErrorKind::Unauthorized, ref message } if message.contains("may not start a YOLO launch") && message.contains("user@builder")),
                "{label}: {outcome:?}"
            );
            assert!(
                h.state.approvals.list().is_empty(),
                "refusal must precede a card: {label}"
            );
            assert!(
                observed.lock().unwrap().is_empty(),
                "no refused launch reaches the peer: {label}"
            );
        }
        let outcome = tokio::time::timeout(
            RESPONDER_JOIN_BUDGET,
            handler.handle(
                origin,
                "asker",
                AgentVerb::Restart {
                    session_id: Some(full_id(&h, host, "target")),
                    stop_if_running: false,
                },
            ),
        )
        .await
        .expect("plain Restart must not wait for a card");
        assert!(
            matches!(&outcome, AgentOutcome::Ok { reply: AgentReply::Restarted { session } } if session.id == full_id(&h, host, "target")),
            "{outcome:?}"
        );
        assert!(h.state.approvals.list().is_empty());
        let seen = observed.lock().unwrap().clone();
        assert_eq!(seen.len(), 1);
        assert!(
            matches!(&seen[0], ControlMsg::RestartSession { session_id, expected_launch: Some(shown), with: None, .. } if session_id == "target" && shown == &launch)
        );

        // Turning on only the separate YOLO permission makes the refused
        // command admissible, proving the earlier boundary was its guard.
        h.store.set_yolo_without_asking(host, true).await.unwrap();
        let created = tokio::time::timeout(
            RESPONDER_JOIN_BUDGET,
            handler.handle(
                origin,
                "asker",
                command_create("user@builder", "/srv/project", "matrix command", None, None),
            ),
        )
        .await
        .expect("narrow permission releases this same-host command once YOLO is allowed");
        assert!(
            matches!(&created, AgentOutcome::Ok { reply: AgentReply::Created { session } } if session.id == full_id(&h, host, "created")),
            "{created:?}"
        );
        let seen = observed.lock().unwrap().clone();
        assert_eq!(seen.len(), 2);
        assert!(
            matches!(&seen[1], ControlMsg::CreateSession { launch: Some(sent), .. } if sent.display_command() == "matrix command")
        );
        assert!(h.state.approvals.list().is_empty());
        stop.send(())
            .expect("peer stayed connected through the positive controls");
        join_responder(responder, &created).await;
    }
    /// Clone must classify the live source before approval or destination create.
    /// A stored retired choice cannot become ordinary execution by recompilation.
    #[farhelm_testtrace::test]
    async fn clone_of_a_retired_container_source_dispatches_nothing() {
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let seen = spawn_create_responder(peer, None);
        let selection=serde_json::from_value(serde_json::json!({"harness":"codex","model":null,"effort":null,"permissions":null,"container":{"engine":"podman","image_file":"old.tar","api_proxy_port":43210}})).unwrap();
        let source = SessionInfo {
            launch: farhelm_proto::SessionLaunch::Agent {
                custom_reporting: None,
                selection,
                start: vec!["codex".into(), "{farhelm_args}".into()],
                resume: None,
            },
            ..session("source", 1)
        };
        let (h, local, _) = creating_fleet(client_side, vec![session("asker", 0), source]).await;
        let outcome = HelmAgentRequests::for_state(&h.state)
            .handle(
                origin_of(&h, local),
                "asker",
                AgentVerb::Clone {
                    source_session_id: Some(full_id(&h, local, "source")),
                    host: Some("user@builder".into()),
                    cwd: None,
                    title: None,
                    intent_key: Some("retired-clone".into()),
                    confirm_yolo: false,
                },
            )
            .await;
        match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::InvalidRequest);
                assert!(message.contains("Delete only"), "{message}");
            }
            other => panic!("expected retired source refusal, got {other:?}"),
        }
        assert!(seen.lock().expect("seen mutex").is_empty());
    }

    /// The user's Delete of a session in a sandbox or container (R-21Z2X,
    /// R-NE49M),
    /// through the protected REST route, against a scripted environment
    /// supervisor. Kept beside the confinement tests for their fixtures: a
    /// connected environment of either provider, and a container stand-in
    /// whose destruction can be made to fail.
    mod user_environment_delete {
        use super::*;
        use crate::manager::HostState;

        /// What the scripted environment supervisor answers to the
        /// environment Delete.
        #[derive(Clone, Copy)]
        enum Answer {
            Deleted(u32),
            DeletedWithNotice(&'static str),
            Sealed,
            NotFound,
        }

        /// Script an environment supervisor that answers every
        /// `DeleteSessionOrSeal` with `answer`, recording `seal-delete:<id>`
        /// for each. Listing is the splice's, as for
        /// [`spawn_environment_responder`].
        fn spawn_seal_responder(
            peer: tokio::io::DuplexStream,
            answer: Answer,
        ) -> EnvironmentRequests {
            spawn_seal_responder_holding(peer, answer, None).0
        }

        /// [`spawn_seal_responder`], except that with `release` given, each
        /// answer waits for a `release` permit while the responder keeps
        /// reading, so the helm's connection stays up and the request stays
        /// unanswered for as long as a test needs (past the host reply
        /// bound). The returned `Notify` gets a permit as each request
        /// arrives, after it is recorded.
        fn spawn_seal_responder_holding(
            peer: tokio::io::DuplexStream,
            answer: Answer,
            release: Option<Arc<tokio::sync::Notify>>,
        ) -> (EnvironmentRequests, Arc<tokio::sync::Notify>) {
            use farhelm_proto::ControlMsg;
            use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

            let seen: EnvironmentRequests = Default::default();
            let recorded = std::sync::Arc::clone(&seen);
            let arrived = Arc::new(tokio::sync::Notify::new());
            let arrivals = Arc::clone(&arrived);
            tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .expect("handshake");
                // Shared with the held answers' tasks, which write once
                // released while this loop goes on reading.
                let writer = Arc::new(tokio::sync::Mutex::new(writer));
                while let Ok(Some(frame)) = reader.read_frame().await {
                    // The helm's heartbeat is a data frame on channel 0, which
                    // falls due in a test that runs a paused clock past the
                    // bound; it is no control message. A control frame that
                    // does not decode still panics, so an encoding regression
                    // fails loudly. Other control messages are not ours.
                    if frame.kind != farhelm_proto::FrameKind::Control {
                        continue;
                    }
                    let ControlMsg::DeleteSessionOrSeal {
                        req_id,
                        session_id,
                        failed_run,
                    } = parse_control(&frame).expect("decode request")
                    else {
                        continue;
                    };
                    let request = match failed_run {
                        Some(run) => format!("seal-delete:{session_id}:{run}"),
                        None => format!("seal-delete:{session_id}"),
                    };
                    recorded.lock().unwrap().push(request);
                    arrivals.notify_one();
                    let reply = match answer {
                        Answer::Deleted(remaining) => ControlMsg::SessionDeletedOrSealed {
                            req_id,
                            outcome: farhelm_proto::SealOutcome::Deleted { remaining },
                            notice: None,
                        },
                        Answer::DeletedWithNotice(detail) => ControlMsg::SessionDeletedOrSealed {
                            req_id,
                            outcome: farhelm_proto::SealOutcome::Deleted { remaining: 1 },
                            notice: Some(detail.into()),
                        },
                        Answer::Sealed => ControlMsg::SessionDeletedOrSealed {
                            req_id,
                            outcome: farhelm_proto::SealOutcome::Sealed,
                            notice: None,
                        },
                        Answer::NotFound => ControlMsg::Error {
                            req_id,
                            kind: ErrorKind::NotFound,
                            message: format!("no such session: {session_id}"),
                            create_unaccepted: false,
                        },
                    };
                    match &release {
                        None => {
                            if writer.lock().await.write_control(&reply).await.is_err() {
                                return;
                            }
                        }
                        Some(release) => {
                            let release = Arc::clone(release);
                            let writer = Arc::clone(&writer);
                            tokio::spawn(async move {
                                release.notified().await;
                                let _ = writer.lock().await.write_control(&reply).await;
                            });
                        }
                    }
                }
            });
            (seen, arrived)
        }

        /// `DELETE /api/sessions/{ref}{query}` through the protected router:
        /// status, the "nothing decided" marker, and the body.
        async fn delete(
            h: &Harness,
            host: HostId,
            id: &str,
            query: &str,
        ) -> (axum::http::StatusCode, bool, String) {
            use tower::ServiceExt as _;
            let request = axum::http::Request::builder()
                .method("DELETE")
                .uri(format!("/api/sessions/{}{query}", h.session_ref(host, id)))
                .header("host", "127.0.0.1:7433")
                .body(axum::body::Body::empty())
                .unwrap();
            let response = h.router().oneshot(request).await.unwrap();
            let status = response.status();
            let unasked = response
                .headers()
                .get(farhelm_proto::http::ENVIRONMENT_UNASKED_HEADER)
                .is_some();
            let body = axum::body::to_bytes(response.into_body(), 1 << 20)
                .await
                .unwrap();
            (status, unasked, String::from_utf8(body.to_vec()).unwrap())
        }

        /// `POST /api/hosts/{id}/retry-delete` through the protected router.
        async fn retry_delete(h: &Harness, host: HostId) -> (axum::http::StatusCode, String) {
            host_post(h, host, "retry-delete").await
        }

        /// `DELETE /api/hosts/{id}` (Hosts' Delete sandbox/container) through
        /// the protected router.
        async fn host_delete(h: &Harness, host: HostId) -> (axum::http::StatusCode, String) {
            use tower::ServiceExt as _;
            let request = axum::http::Request::builder()
                .method("DELETE")
                .uri(format!("/api/hosts/{host}"))
                .header("host", "127.0.0.1:7433")
                .body(axum::body::Body::empty())
                .unwrap();
            let response = h.router().oneshot(request).await.unwrap();
            let status = response.status();
            let body = axum::body::to_bytes(response.into_body(), 1 << 20)
                .await
                .unwrap();
            (status, String::from_utf8(body.to_vec()).unwrap())
        }

        /// Wait until what `host` SHOWS (`ConnectionManager::state`, which
        /// a sealed host's record overrides) satisfies `predicate`. Polled,
        /// because the override does not pass through the connection's own
        /// state channel that `Harness::await_state` watches.
        async fn shown_state(
            h: &Harness,
            host: HostId,
            mut predicate: impl FnMut(&HostState) -> bool,
        ) -> HostState {
            poll_until(
                || {
                    let shown = h.manager.state(host).filter(|state| predicate(state));
                    async move { shown }
                },
                || {
                    format!(
                        "host {host} never showed the expected state; last {:?}",
                        h.manager.state(host)
                    )
                },
            )
            .await
        }

        /// `POST /api/hosts/{id}/{verb}` through the protected router.
        async fn host_post(
            h: &Harness,
            host: HostId,
            verb: &str,
        ) -> (axum::http::StatusCode, String) {
            use tower::ServiceExt as _;
            let request = axum::http::Request::builder()
                .method("POST")
                .uri(format!("/api/hosts/{host}/{verb}"))
                .header("host", "127.0.0.1:7433")
                .body(axum::body::Body::empty())
                .unwrap();
            let response = h.router().oneshot(request).await.unwrap();
            let status = response.status();
            let body = axum::body::to_bytes(response.into_body(), 1 << 20)
                .await
                .unwrap();
            (status, String::from_utf8(body.to_vec()).unwrap())
        }

        const ENVIRONMENT_DELETE: &str = "?delete_environment_session=true";

        async fn registered(h: &Harness, host: HostId) -> bool {
            h.store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host)
        }

        /// Why: deleting a finished helper session must keep the environment
        /// the session that started it still works in, and say how many
        /// sessions the environment's own Farhelm counted. Spec: for both
        /// providers, a supervisor answering `Deleted { remaining: 1 }` makes
        /// the Delete succeed with that count, forget only that session, and
        /// keep the host; a plain DELETE of the same session is still refused
        /// before the supervisor is asked.
        #[farhelm_testtrace::test]
        async fn a_delete_with_other_sessions_left_keeps_the_environment() {
            for provider in [
                farhelm_proto::ProviderKind::Tensorlake,
                farhelm_proto::ProviderKind::Podman,
            ] {
                let (h, _, _) = environment_fleet().await;
                let (client_side, peer) = tokio::io::duplex(64 * 1024);
                let seen = spawn_seal_responder(peer, Answer::Deleted(1));
                let owned = owned_environment(
                    &h,
                    provider,
                    client_side,
                    vec![session("helper", 50), session("starter", 51)],
                )
                .await;

                let (status, _, text) = delete(&h, owned, "helper", "").await;
                assert_eq!(
                    status,
                    axum::http::StatusCode::CONFLICT,
                    "{provider:?}: {text}"
                );
                assert!(
                    seen.lock().unwrap().is_empty(),
                    "a plain DELETE asks no supervisor"
                );

                let (status, unasked, text) = delete(&h, owned, "helper", ENVIRONMENT_DELETE).await;
                assert_eq!(status, axum::http::StatusCode::OK, "{provider:?}: {text}");
                assert!(!unasked);
                let outcome: farhelm_proto::SessionDeleteOutcome =
                    serde_json::from_str(&text).unwrap();
                assert_eq!(outcome.environment_remaining, Some(1), "{provider:?}");
                assert_eq!(
                    *seen.lock().unwrap(),
                    ["seal-delete:helper"],
                    "{provider:?}"
                );
                assert!(
                    registered(&h, owned).await,
                    "{provider:?}: the environment stays"
                );
                let cached: Vec<String> = h
                    .store
                    .cached_sessions(owned)
                    .await
                    .unwrap()
                    .into_iter()
                    .map(|row| row.id)
                    .collect();
                assert_eq!(
                    cached,
                    ["starter"],
                    "{provider:?}: preserve the other session"
                );
            }
        }

        /// Why: the last session's Delete is what removes the environment,
        /// and only after its own Farhelm sealed it. Spec: a supervisor
        /// answering `Sealed` makes the Delete destroy the container through
        /// its provider and forget the host.
        #[farhelm_testtrace::test]
        async fn the_last_sessions_delete_destroys_the_environment() {
            let (h, _, _, containers) = container_fleet().await;
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let seen = spawn_seal_responder(peer, Answer::Sealed);
            let owned = owned_environment(
                &h,
                farhelm_proto::ProviderKind::Podman,
                client_side,
                vec![session("last", 50)],
            )
            .await;

            let (status, _, text) = delete(&h, owned, "last", ENVIRONMENT_DELETE).await;
            assert_eq!(status, axum::http::StatusCode::OK, "{text}");
            assert_eq!(*seen.lock().unwrap(), ["seal-delete:last"]);
            assert_eq!(
                containers
                    .destroys
                    .load(std::sync::atomic::Ordering::SeqCst),
                1
            );
            assert!(
                !registered(&h, owned).await,
                "the environment's host is forgotten"
            );
        }

        /// Why: when the environment's own Farhelm cannot be asked, or does
        /// not answer, nothing may be destroyed that the user did not confirm
        /// in the warned whole-environment Delete. Spec: with the connection
        /// to the supervisor ending after the request arrived and before any
        /// answer, and with the host held as suspended so nothing is
        /// connected, the Delete answers 409 with the "nothing decided"
        /// marker, each well inside the host reply bound, and the environment
        /// stays.
        ///
        /// The connection is ended by the harness rather than by the peer
        /// returning: the splice keeps the helm's side open after its peer
        /// returns (`rest_harness`'s module docs) until the helm next writes,
        /// which can be after the bound, where the route answers its 504
        /// instead of a decision.
        #[farhelm_testtrace::test]
        async fn a_delete_that_cannot_be_decided_offers_nothing_but_the_warning() {
            let (h, _, _, containers) = container_fleet().await;
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            // Never released: the connection ends before any answer, so the
            // held answer's value never matters.
            let never = Arc::new(tokio::sync::Notify::new());
            let (seen, arrived) =
                spawn_seal_responder_holding(peer, Answer::Deleted(1), Some(never));
            let owned = owned_environment(
                &h,
                farhelm_proto::ProviderKind::Podman,
                client_side,
                vec![session("one", 50), session("two", 51)],
            )
            .await;

            let call = spawn_environment_delete(&h, owned, "one", ENVIRONMENT_DELETE);
            premise(&arrived, "the Delete reached the environment's supervisor").await;
            h.fleet.kill_connection(owned);
            let (status, unasked, text, waited) = call.await.unwrap();
            assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
            assert!(unasked, "a lost answer is marked nothing-decided: {text}");
            assert!(waited < crate::sessions::HOST_REPLY_BOUND, "{waited:?}");
            assert_eq!(*seen.lock().unwrap(), ["seal-delete:one"]);

            assert!(
                h.manager
                    .hold_connection(owned, HostState::Stopped { start_failed: None })
                    .await
            );
            let (status, unasked, text, waited) =
                spawn_environment_delete(&h, owned, "two", ENVIRONMENT_DELETE)
                    .await
                    .unwrap();
            assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
            assert!(
                unasked,
                "an environment the helm cannot ask is marked too: {text}"
            );
            assert!(waited < crate::sessions::HOST_REPLY_BOUND, "{waited:?}");
            assert_eq!(
                *seen.lock().unwrap(),
                ["seal-delete:one"],
                "nothing more was sent"
            );
            assert_eq!(
                containers
                    .destroys
                    .load(std::sync::atomic::Ordering::SeqCst),
                0
            );
            assert!(registered(&h, owned).await);
        }

        /// Why: a retry of a Delete whose reply was lost finds its session
        /// gone; the earlier attempt deleted only that session, and a refresh
        /// may already have dropped it from the helm's list. Spec: with the
        /// helm's list no longer holding the session, the helm still asks the
        /// environment's supervisor, and its `NotFound` is a successful Delete
        /// that keeps the environment.
        #[farhelm_testtrace::test]
        async fn a_session_already_gone_counts_as_deleted() {
            let (h, _, _) = environment_fleet().await;
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let seen = spawn_seal_responder(peer, Answer::NotFound);
            let owned = owned_environment(
                &h,
                farhelm_proto::ProviderKind::Podman,
                client_side,
                vec![session("kept", 51)],
            )
            .await;
            let (status, unasked, text) = delete(&h, owned, "gone", ENVIRONMENT_DELETE).await;
            assert_eq!(status, axum::http::StatusCode::OK, "{text}");
            assert!(!unasked);
            assert_eq!(
                *seen.lock().unwrap(),
                ["seal-delete:gone"],
                "the supervisor was asked"
            );
            assert!(registered(&h, owned).await);
        }

        /// Only the connected session Delete can ask the supervisor to
        /// verify a displayed failed run. It must send the exact identity
        /// through the seal request. The whole-resource route must refuse
        /// it before any provider call, as that route cannot check it.
        #[farhelm_testtrace::test]
        async fn only_the_connected_environment_delete_can_check_a_failed_run() {
            let (h, _, _, containers) = container_fleet().await;
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let seen = spawn_seal_responder(peer, Answer::Deleted(1));
            let owned = owned_environment(
                &h,
                farhelm_proto::ProviderKind::Podman,
                client_side,
                vec![session("one", 50), session("two", 51)],
            )
            .await;
            let run = farhelm_proto::FailedRun::Id([0xab; 16]);
            let whole = format!("?delete_sandbox=true&failed_run={run}");
            let (status, unasked, text) = delete(&h, owned, "one", &whole).await;
            assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
            assert!(!unasked);
            assert!(seen.lock().unwrap().is_empty());
            assert_eq!(
                containers
                    .destroys
                    .load(std::sync::atomic::Ordering::SeqCst),
                0
            );

            let connected = format!("{ENVIRONMENT_DELETE}&failed_run={run}");
            let (status, unasked, text) = delete(&h, owned, "one", &connected).await;
            assert_eq!(status, axum::http::StatusCode::OK, "{text}");
            assert!(!unasked);
            assert_eq!(*seen.lock().unwrap(), [format!("seal-delete:one:{run}")]);
            assert!(registered(&h, owned).await);
        }

        /// Neither environment Delete can honor a liveness condition on the agent
        /// or tabs. One can seal the environment and the other destroys
        /// it outright. Any liveness flag alongside either confirmation must give
        /// a definite 409 before asking a supervisor, leaving the
        /// environment intact and registered.
        #[farhelm_testtrace::test]
        async fn a_guarded_environment_delete_is_refused_before_anything_is_asked() {
            let (h, _, _, containers) = container_fleet().await;
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            // Answers sealed, so a guard that was ignored would show as a
            // request seen here and a container destroyed.
            let seen = spawn_seal_responder(peer, Answer::Sealed);
            let owned = owned_environment(
                &h,
                farhelm_proto::ProviderKind::Podman,
                client_side,
                vec![session("last", 50)],
            )
            .await;

            for intent in [ENVIRONMENT_DELETE, "?delete_sandbox=true"] {
                for flag in [
                    "only_if_nothing_alive",
                    "only_if_agent_ended",
                    "refuse_if_tabs_open",
                ] {
                    let query = format!("{intent}&{flag}=true");
                    let (status, unasked, text) = delete(&h, owned, "last", &query).await;
                    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{query}: {text}");
                    assert!(!unasked, "{query}: a refusal is not a lost answer");
                    assert!(
                        text.contains(
                            "Only the user can delete a session in a disposable environment"
                        ),
                        "{query}: {text}"
                    );
                }
            }
            assert!(seen.lock().unwrap().is_empty(), "no supervisor was asked");
            assert_eq!(
                containers
                    .destroys
                    .load(std::sync::atomic::Ordering::SeqCst),
                0
            );
            assert!(registered(&h, owned).await, "the environment stays");
        }

        /// Why: a seal can only legitimately come from a disposable
        /// environment's Farhelm; from any other host it means that host
        /// refuses every new session for good, which must be visible, and it
        /// must never make the helm destroy or forget anything. Spec: an
        /// ordinary host whose listing says sealed stays registered and
        /// connected, with its refresh shown as failed and naming the seal.
        #[farhelm_testtrace::test]
        async fn a_seal_from_an_ordinary_host_is_shown_and_never_acted_on() {
            let (h, _, remote, containers) = container_fleet().await;
            let _finisher = crate::sessions::spawn_seal_finisher(Arc::clone(&h.state));
            h.fleet.edit(remote, |script| script.sealed = true);
            h.manager.refresh_now(remote);
            let state = h
                .await_state(remote, |state| {
                    matches!(
                        state,
                        HostState::Connected {
                            last_refresh: crate::manager::RefreshHealth::Failed { .. },
                            ..
                        }
                    )
                })
                .await;
            assert!(
                matches!(
                    &state,
                    HostState::Connected {
                        last_refresh: crate::manager::RefreshHealth::Failed { error },
                        ..
                    } if error.contains("sealed")
                ),
                "{state:?}"
            );
            assert!(registered(&h, remote).await);
            assert!(!h.manager.is_sealed(remote), "never queued for destruction");
            assert!(
                h.store
                    .remembered_environment_seals()
                    .await
                    .unwrap()
                    .is_empty()
            );
            assert_eq!(
                containers
                    .destroys
                    .load(std::sync::atomic::Ordering::SeqCst),
                0
            );
        }

        /// Why: a seal reported in a listing (after a lost reply, a failed
        /// destruction or a helm restart) must still end with the
        /// environment destroyed, and a failure must wait for the user
        /// instead of looping. Spec: with the finisher running, a listing
        /// that says sealed makes the helm destroy the container; when that
        /// fails, the host shows `Deleting` with the reason; Retry is refused
        /// for a host not in that state, and succeeds once destruction does.
        #[farhelm_testtrace::test]
        async fn a_listed_seal_is_finished_by_the_helm_and_a_failure_waits_for_retry() {
            let (h, _, _, containers) = container_fleet().await;
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            spawn_seal_responder(peer, Answer::Sealed);
            let owned = owned_environment(
                &h,
                farhelm_proto::ProviderKind::Podman,
                client_side,
                vec![session("left-behind", 50)],
            )
            .await;
            let (status, text) = retry_delete(&h, owned).await;
            assert_eq!(
                status,
                axum::http::StatusCode::CONFLICT,
                "Retry needs a failed deletion: {text}"
            );

            containers
                .fail_destroy
                .store(true, std::sync::atomic::Ordering::SeqCst);
            let _finisher = crate::sessions::spawn_seal_finisher(Arc::clone(&h.state));
            h.fleet.edit(owned, |script| script.sealed = true);
            h.manager.refresh_now(owned);
            let failed = shown_state(&h, owned, |state| {
                matches!(state, HostState::Deleting { failure: Some(_) })
            })
            .await;
            assert!(
                matches!(&failed, HostState::Deleting { failure: Some(reason) } if reason.contains("refused the removal")),
                "{failed:?}"
            );
            assert!(
                registered(&h, owned).await,
                "a failed destruction keeps the host"
            );
            assert_eq!(
                h.store.remembered_environment_seals().await.unwrap(),
                [owned]
            );
            // Whatever the connection does next (here: reconnecting to the
            // sealed supervisor and listing again), the host keeps showing
            // its deletion and the failure, and routes nothing.
            h.manager.retry_now(owned).await.unwrap();
            h.await_refreshed(owned).await;
            let status = h.manager.status(owned).unwrap();
            assert!(
                matches!(&status.state, HostState::Deleting { failure: Some(_) }),
                "the failure and its Retry stay shown: {:?}",
                status.state
            );
            assert!(
                status.client.is_none(),
                "nothing is routed to a sealed supervisor"
            );
            // The host-level Delete stays available. If destruction fails,
            // the connection hold is released. The seal record keeps the
            // failure and its Retry visible and blocks routing even if the
            // actor reconnects to the sealed supervisor.
            let (status, text) = host_delete(&h, owned).await;
            assert!(
                !status.is_success(),
                "premise: the destruction still fails: {text}"
            );
            assert!(
                matches!(
                    h.manager.state(owned),
                    Some(HostState::Deleting { failure: Some(_) })
                ),
                "a failed whole-environment Delete keeps the deletion failure: {:?}",
                h.manager.state(owned)
            );

            containers
                .fail_destroy
                .store(false, std::sync::atomic::Ordering::SeqCst);
            let (status, text) = retry_delete(&h, owned).await;
            assert_eq!(status, axum::http::StatusCode::OK, "{text}");
            assert!(
                !registered(&h, owned).await,
                "Retry finishes the destruction"
            );
            assert!(
                h.store
                    .remembered_environment_seals()
                    .await
                    .unwrap()
                    .is_empty()
            );
        }

        // -------------------------------------------------------------
        // Answering within the host reply bound
        // -------------------------------------------------------------
        //
        // The GUI sends these routes over its ordered UI channel, which
        // treats a command unanswered for 30 seconds as a broken connection,
        // so each answers by `HOST_REPLY_BOUND` and carries on. Each test
        // below holds the work past the bound on a paused clock, checks the
        // exact 504, and then lets the work end, checking that its outcome
        // lands in the state the helm pushes. The words are written out here
        // so that changing them is a deliberate change to these tests too.

        /// The 504 of an environment Delete of one session still running at
        /// the bound.
        const SESSION_DELETE_CARRIES_ON: &str = "Deleting this session didn't finish within 20 \
             seconds. It may still delete the session, along with its sandbox or container if this \
             was its last session. The session list will show the result, and if Delete fails or \
             can't be confirmed, Notifications will say why.";

        /// The 504 of a warned whole-environment Delete still running at the
        /// bound.
        const WHOLE_DELETE_CARRIES_ON: &str = "deleting the environment did not finish within 20 \
             seconds; the deletion carries on, and the hosts list will show the result";

        /// The 504 of a Retry of a failed destruction still running at the
        /// bound.
        const RETRY_DELETE_CARRIES_ON: &str = "retrying the deletion did not finish within 20 \
             seconds; it carries on, and the host's state in the hosts list will show the result";

        /// How long past the bound a timed request may stay unanswered before
        /// the test fails, so that a route without its bound fails here with a
        /// message rather than after its own minutes-long deadlines.
        const PAST_THE_BOUND: std::time::Duration = std::time::Duration::from_secs(10);

        /// How long a test waits for a premise it observes (a request reaching
        /// the supervisor, a destruction reaching the provider).
        const PREMISE_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

        /// What [`spawn_timed`] yields: the status, whether the "nothing
        /// decided" marker came with it, the body, and how long the reply
        /// took on the tokio clock.
        type TimedReply = (axum::http::StatusCode, bool, String, std::time::Duration);

        /// Send `method uri` through the protected router on a task of its
        /// own, timed on the tokio clock from just before the send, so the
        /// test can steer the environment while the route waits.
        fn spawn_timed(
            h: &Harness,
            method: &str,
            uri: String,
        ) -> tokio::task::JoinHandle<TimedReply> {
            use tower::ServiceExt as _;
            let request = axum::http::Request::builder()
                .method(method)
                .uri(uri)
                .header("host", "127.0.0.1:7433")
                .body(axum::body::Body::empty())
                .unwrap();
            let router = h.router();
            tokio::spawn(async move {
                let started = tokio::time::Instant::now();
                let response = router.oneshot(request).await.unwrap();
                let waited = started.elapsed();
                let status = response.status();
                let unasked = response
                    .headers()
                    .get(farhelm_proto::http::ENVIRONMENT_UNASKED_HEADER)
                    .is_some();
                let body = axum::body::to_bytes(response.into_body(), 1 << 20)
                    .await
                    .unwrap();
                let body = String::from_utf8(body.to_vec()).unwrap();
                (status, unasked, body, waited)
            })
        }

        /// The environment Delete of session `id` on `host`, timed.
        fn spawn_environment_delete(
            h: &Harness,
            host: HostId,
            id: &str,
            query: &str,
        ) -> tokio::task::JoinHandle<TimedReply> {
            spawn_timed(
                h,
                "DELETE",
                format!("/api/sessions/{}{query}", h.session_ref(host, id)),
            )
        }

        /// Fail unless `call` answers no sooner than the host reply bound and
        /// within a second of it on the tokio clock, with a 504 whose whole
        /// text is `text` and without the "nothing decided" marker, which only
        /// a decision may carry.
        async fn carries_on_at_the_bound(call: tokio::task::JoinHandle<TimedReply>, text: &str) {
            let bound = crate::sessions::HOST_REPLY_BOUND;
            let (status, unasked, body, waited) =
                tokio::time::timeout(bound + PAST_THE_BOUND, call)
                    .await
                    .unwrap_or_else(|_| {
                        panic!("no reply {PAST_THE_BOUND:?} past the host reply bound")
                    })
                    .unwrap();
            assert!(
                waited >= bound && waited < bound + std::time::Duration::from_secs(1),
                "the route answered after {waited:?}: {status} {body}"
            );
            assert_eq!(
                (status, body.as_str()),
                (axum::http::StatusCode::GATEWAY_TIMEOUT, text)
            );
            assert!(!unasked, "the bound's answer is not a decision");
        }

        /// Wait for a permit on `notify`, failing after [`PREMISE_WAIT`] with
        /// `what` named as the premise that did not hold.
        async fn premise(notify: &tokio::sync::Notify, what: &str) {
            tokio::time::timeout(PREMISE_WAIT, notify.notified())
                .await
                .unwrap_or_else(|_| panic!("premise: {what}"));
        }

        /// The ids of the sessions the helm lists for `host`.
        async fn listed(h: &Harness, host: HostId) -> Vec<String> {
            h.store
                .cached_sessions(host)
                .await
                .unwrap()
                .into_iter()
                .map(|row| row.id)
                .collect()
        }

        /// Wait until the helm no longer lists `id` on `host`. Polled rather
        /// than woken by the fleet's change bump (`FleetEvents`, which the
        /// forgetting fires), because that bump fires for any change in the
        /// fleet, so a test would still have to read the listing after each.
        async fn await_unlisted(h: &Harness, host: HostId, id: &str) {
            poll_until(
                || async move {
                    (!listed(h, host).await.iter().any(|session| session == id)).then_some(())
                },
                || format!("session {id} stayed listed on host {host}"),
            )
            .await
        }

        /// Wait until `host` is no longer registered, polled for the same
        /// reason as [`await_unlisted`].
        async fn await_unregistered(h: &Harness, host: HostId) {
            poll_until(
                || async move { (!registered(h, host).await).then_some(()) },
                || {
                    format!(
                        "host {host} stayed registered; it shows {:?}",
                        h.manager.state(host)
                    )
                },
            )
            .await
        }

        /// Hold [`RunningContainers::destroy`] at a fresh gate from now on.
        fn hold_destruction(containers: &RunningContainers) -> Arc<ProviderGate> {
            let gate = Arc::new(ProviderGate::default());
            *containers.destroy_gate.lock().unwrap() = Some(Arc::clone(&gate));
            gate
        }

        /// How many times the stand-in provider was asked to destroy.
        fn destroys(containers: &RunningContainers) -> usize {
            containers
                .destroys
                .load(std::sync::atomic::Ordering::SeqCst)
        }

        /// Why: the environment's own Farhelm may take minutes to answer a
        /// Delete, longer than the GUI's channel tolerates, so the route must
        /// answer at the bound, and the Delete must still end the way the
        /// late answer says, with nobody waiting.
        ///
        /// Spec: for a late `Deleted` and a late `Sealed`, with the
        /// environment's supervisor holding its answer (the request observed
        /// arriving), on a paused clock, the route answers
        /// [`SESSION_DELETE_CARRIES_ON`] at `HOST_REPLY_BOUND`, while the
        /// Delete still holds the host's provisioning lock and nothing has
        /// changed: the session listed, nothing destroyed. Once the answer is
        /// released, a `Deleted` stops listing the session and keeps the
        /// environment, with the reported checkout path in the notice feed.
        /// A `Deleted` that arrives after the inner reply deadline ends the
        /// same way, with or without a checkout notice, even though the helm
        /// released the host's Delete turn and provisioning lock: the session
        /// is no longer listed, its tunnel's port is closed, and a notice
        /// reaches the bell (R-05VEM). A timely inner
        /// `Sealed` shows the host as being deleted during destruction.
        #[farhelm_testtrace::test]
        async fn an_environment_delete_answers_at_the_bound_and_its_late_answer_lands() {
            const CHECKOUT_NOTICE: &str = "The managed checkout at /work/one was not archived";
            for (label, late, expired) in [
                ("Deleted", Answer::DeletedWithNotice(CHECKOUT_NOTICE), false),
                ("Sealed", Answer::Sealed, false),
                (
                    "Deleted after inner deadline",
                    Answer::DeletedWithNotice(CHECKOUT_NOTICE),
                    true,
                ),
                (
                    "Deleted without a notice after inner deadline",
                    Answer::Deleted(1),
                    true,
                ),
            ] {
                let opener: crate::LinkOpener = Arc::new(|_| Ok(()));
                let (h, _, _, containers) =
                    container_fleet_from(FleetBuilder::new().await.link_opener(opener)).await;
                let destruction = hold_destruction(&containers);
                let release = Arc::new(tokio::sync::Notify::new());
                let (client_side, peer) = tokio::io::duplex(64 * 1024);
                let (seen, arrived) =
                    spawn_seal_responder_holding(peer, late, Some(Arc::clone(&release)));
                let owned = owned_environment(
                    &h,
                    farhelm_proto::ProviderKind::Podman,
                    client_side,
                    vec![session("one", 50), session("two", 51)],
                )
                .await;
                h.store
                    .update_preferences(crate::store::PreferencePatch {
                        tunnel_consent: Some(Some(true)),
                        ..Default::default()
                    })
                    .await
                    .unwrap();
                let key = SessionKey::new(owned, "one");
                let tunnel = crate::tunnels::open_url(&h.state, &key, "http://localhost:3000/")
                    .await
                    .unwrap()
                    .tunnel;

                tokio::time::pause();
                let started = tokio::time::Instant::now();
                let call = spawn_environment_delete(&h, owned, "one", ENVIRONMENT_DELETE);
                premise(&arrived, "the Delete reached the environment's supervisor").await;
                assert_eq!(*seen.lock().unwrap(), ["seal-delete:one"], "{label}");
                carries_on_at_the_bound(call, SESSION_DELETE_CARRIES_ON).await;
                assert!(
                    h.manager.try_host_provision_lock(owned).is_none(),
                    "{label}: the Delete still runs after its reply"
                );
                assert!(
                    listed(&h, owned).await.contains(&"one".to_string()),
                    "{label}: nothing changed before the answer"
                );
                assert_eq!(destroys(&containers), 0, "{label}");

                if expired {
                    let tick = std::time::Duration::from_millis(1);
                    let deadline = crate::sessions::ENVIRONMENT_DELETE_REPLY_DEADLINE;
                    tokio::time::advance(deadline - started.elapsed() - tick).await;
                    assert!(h.manager.try_host_provision_lock(owned).is_none());
                    tokio::time::advance(tick * 2).await;
                    let _turn =
                        tokio::time::timeout(tick, h.manager.environment_delete_turn(owned))
                            .await
                            .expect("inner deadline releases the environment Delete turn");
                    assert!(h.manager.try_host_provision_lock(owned).is_some());
                }
                release.notify_one();
                tokio::time::resume();
                if let Answer::Sealed = late {
                    premise(&destruction.entered, "the seal's destruction began").await;
                    assert!(
                        matches!(
                            h.manager.state(owned),
                            Some(HostState::Deleting { failure: None })
                        ),
                        "a sealed environment shows as being deleted: {:?}",
                        h.manager.state(owned)
                    );
                    destruction.release.notify_one();
                    await_unregistered(&h, owned).await;
                    assert_eq!(destroys(&containers), 1, "{label}: destroyed exactly once");
                } else {
                    // The scripted list still holds the session and is not
                    // asked again, so only the answer itself can end it here.
                    await_unlisted(&h, owned, "one").await;
                    assert!(h.state.tunnels.list(&key).is_empty(), "{label}");
                    let port = (std::net::Ipv4Addr::LOCALHOST, tunnel.local_port);
                    assert!(
                        tokio::net::TcpStream::connect(port).await.is_err(),
                        "{label}: the tunnel's port is closed"
                    );
                    assert!(registered(&h, owned).await, "the environment stays");
                    assert_eq!(destroys(&containers), 0);
                    if let Answer::Deleted(_) = late {
                        continue;
                    }
                    poll_until(
                        || async {
                            let notices = h.store.notices().await.unwrap().notices;
                            notices.into_iter().find(|notice| {
                                notice.host == Some(owned)
                                    && matches!(&notice.content,
                                        farhelm_proto::notices::NoticeContent::LateDelete {
                                            detail,
                                            problem: None,
                                        } if detail == CHECKOUT_NOTICE)
                            })
                        },
                        || "the environment's checkout notice did not reach the feed".into(),
                    )
                    .await;
                }
            }
        }

        /// Why: an environment Delete first waits up to a minute for its
        /// host's turn behind another one (a bulk Delete's queue, say), and
        /// that wait alone outlasts the GUI's channel watchdog; the 504's
        /// words must hold then too, when the environment's Farhelm has not
        /// even been asked.
        ///
        /// Spec: with the host's turn among environment Deletes held by the
        /// test, on a paused clock, the route answers
        /// [`SESSION_DELETE_CARRIES_ON`] at `HOST_REPLY_BOUND` with the
        /// environment's supervisor not asked; once the turn is given back,
        /// the Delete asks it, and its `Deleted` stops listing the session.
        #[farhelm_testtrace::test]
        async fn an_environment_delete_waiting_for_its_turn_answers_at_the_bound_then_proceeds() {
            let (h, _, _, _) = container_fleet().await;
            let (client_side, peer) = tokio::io::duplex(64 * 1024);
            let (seen, arrived) = spawn_seal_responder_holding(peer, Answer::Deleted(1), None);
            let owned = owned_environment(
                &h,
                farhelm_proto::ProviderKind::Podman,
                client_side,
                vec![session("one", 50), session("two", 51)],
            )
            .await;
            let turn = h.manager.environment_delete_turn(owned).await;

            tokio::time::pause();
            let call = spawn_environment_delete(&h, owned, "one", ENVIRONMENT_DELETE);
            carries_on_at_the_bound(call, SESSION_DELETE_CARRIES_ON).await;
            assert!(
                seen.lock().unwrap().is_empty(),
                "the Delete was still waiting for its turn"
            );

            drop(turn);
            tokio::time::resume();
            premise(&arrived, "the Delete went on to ask once it had its turn").await;
            assert_eq!(*seen.lock().unwrap(), ["seal-delete:one"]);
            await_unlisted(&h, owned, "one").await;
            assert!(registered(&h, owned).await, "the environment stays");
        }

        /// Why: the 504 told the user that this Delete may still finish, so
        /// one that does not must say so in the notices bell, and must say
        /// honestly whether the session may be gone. Most of these endings
        /// come from the helm itself, and a user who reads "failed" where the
        /// request was sent, or "could not be confirmed" where nothing ever
        /// left, would act on something untrue (R-068V0, R-T9JPD).
        ///
        /// Spec: for each way the Delete of one session can end without
        /// success after its 504 at `HOST_REPLY_BOUND`, the bell gains a
        /// notice under the environment's host with the session's title.
        /// While it waited for its host's turn, the environment stopped being
        /// connected, or the turn never came: failed, saying that nothing was
        /// deleted, with the environment's supervisor never asked. The
        /// environment sealed but its destruction failed: failed, with the
        /// provider's reason. The connection ended, or the reply deadline
        /// passed, with the request at the supervisor: unconfirmed, saying
        /// that Farhelm cannot tell. Each says which of these it was.
        #[farhelm_testtrace::test]
        async fn a_late_environment_delete_that_does_not_succeed_says_why_in_the_bell() {
            use farhelm_proto::notices::{LateAction, LateOutcome, LateProblem, NoticeContent};

            #[derive(Clone, Copy, Debug, PartialEq)]
            enum End {
                NotConnected,
                NoTurn,
                DestructionFailed,
                ConnectionLost,
                NoAnswer,
            }
            for (end, outcome, words) in [
                (
                    End::NotConnected,
                    LateOutcome::Failed,
                    "cannot reach this environment's own Farhelm right now, so nothing was deleted",
                ),
                (
                    End::NoTurn,
                    LateOutcome::Failed,
                    "nothing was deleted: This host is busy",
                ),
                (
                    End::DestructionFailed,
                    LateOutcome::Failed,
                    "refused the removal",
                ),
                (
                    End::ConnectionLost,
                    LateOutcome::Unconfirmed,
                    "ended before it answered, so Farhelm cannot tell whether the session was deleted",
                ),
                (
                    End::NoAnswer,
                    LateOutcome::Unconfirmed,
                    "did not answer in time; Farhelm cannot tell whether the session was deleted",
                ),
            ] {
                let (h, _, _, containers) = container_fleet().await;
                let destruction = hold_destruction(&containers);
                containers
                    .fail_destroy
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                let (client_side, peer) = tokio::io::duplex(64 * 1024);
                // Only the sealing answer is ever sent; the other requests
                // that arrive stay unanswered.
                let (answer, release) = if end == End::DestructionFailed {
                    (Answer::Sealed, None)
                } else {
                    (
                        Answer::Deleted(1),
                        Some(Arc::new(tokio::sync::Notify::new())),
                    )
                };
                let (seen, arrived) = spawn_seal_responder_holding(peer, answer, release);
                let mut one = session("one", 50);
                one.title = "Fix the build".into();
                let owned = owned_environment(
                    &h,
                    farhelm_proto::ProviderKind::Podman,
                    client_side,
                    vec![one, session("two", 51)],
                )
                .await;
                let never_asked = matches!(end, End::NotConnected | End::NoTurn);
                let mut turn = None;
                if never_asked {
                    turn = Some(h.manager.environment_delete_turn(owned).await);
                }

                tokio::time::pause();
                let call = spawn_environment_delete(&h, owned, "one", ENVIRONMENT_DELETE);
                if end == End::DestructionFailed {
                    premise(&destruction.entered, "the seal's destruction began").await;
                } else if !never_asked {
                    premise(&arrived, "the Delete reached the environment's supervisor").await;
                }
                carries_on_at_the_bound(call, SESSION_DELETE_CARRIES_ON).await;
                assert!(
                    h.store.notices().await.unwrap().notices.is_empty(),
                    "{end:?}: nothing to report before the Delete ends"
                );

                // The two deadlines count from the start of the request, so a
                // whole one more is enough to pass it.
                match end {
                    End::NoTurn => {
                        tokio::time::advance(crate::sessions::ENVIRONMENT_DELETE_TURN_WAIT).await;
                    }
                    End::NoAnswer => {
                        tokio::time::advance(crate::sessions::ENVIRONMENT_DELETE_REPLY_DEADLINE)
                            .await;
                    }
                    End::NotConnected | End::DestructionFailed | End::ConnectionLost => {}
                }
                tokio::time::resume();
                match end {
                    End::NotConnected => {
                        assert!(
                            h.manager
                                .hold_connection(owned, HostState::Stopped { start_failed: None },)
                                .await
                        );
                        drop(turn.take());
                    }
                    End::DestructionFailed => destruction.release.notify_one(),
                    End::ConnectionLost => h.fleet.kill_connection(owned),
                    End::NoTurn | End::NoAnswer => {}
                }

                let (detail, problem) = poll_until(
                    || async {
                        let notices = h.store.notices().await.unwrap().notices;
                        notices.into_iter().find_map(|notice| match notice.content {
                            NoticeContent::LateDelete { detail, problem }
                                if notice.host == Some(owned) =>
                            {
                                Some((detail, problem))
                            }
                            _ => None,
                        })
                    },
                    || format!("{end:?}: the reason did not reach the feed"),
                )
                .await;
                assert_eq!(
                    problem,
                    Some(LateProblem {
                        action: LateAction::Delete,
                        outcome,
                        session_title: "Fix the build".into(),
                    }),
                    "{end:?}: {detail}"
                );
                assert!(detail.contains(words), "{end:?}: {detail}");
                if outcome == LateOutcome::Unconfirmed {
                    assert!(!detail.contains("nothing was deleted"), "{detail}");
                }
                assert_eq!(
                    seen.lock().unwrap().is_empty(),
                    never_asked,
                    "{end:?}: whether the environment's supervisor was asked"
                );
                assert!(registered(&h, owned).await, "{end:?}: the host stays");
            }
        }

        /// Why: the warned whole-environment Delete destroys the machine
        /// through host removal's provider calls, which can outlast the GUI's
        /// channel watchdog; it must answer at the bound, show the host as
        /// being deleted meanwhile, and still end.
        ///
        /// Spec: with the provider's destruction held (observed entered), on
        /// a paused clock, `?delete_sandbox=true` answers
        /// [`WHOLE_DELETE_CARRIES_ON`] at `HOST_REPLY_BOUND` while the host
        /// shows `Deleting` with no failure, still registered and its
        /// provisioning lock held, and its supervisor is never asked. Once
        /// released: a destruction that succeeds forgets the host; one that
        /// fails leaves the host registered and no longer `Deleting`. Neither
        /// adds a notice to the bell (R-3575J).
        #[farhelm_testtrace::test]
        async fn a_whole_environment_delete_answers_at_the_bound_and_carries_on() {
            for fails in [false, true] {
                let (h, _, _, containers) = container_fleet().await;
                let destruction = hold_destruction(&containers);
                containers
                    .fail_destroy
                    .store(fails, std::sync::atomic::Ordering::SeqCst);
                let (client_side, peer) = tokio::io::duplex(64 * 1024);
                let seen = spawn_seal_responder(peer, Answer::Sealed);
                let owned = owned_environment(
                    &h,
                    farhelm_proto::ProviderKind::Podman,
                    client_side,
                    vec![session("one", 50)],
                )
                .await;

                tokio::time::pause();
                let call = spawn_environment_delete(&h, owned, "one", "?delete_sandbox=true");
                premise(&destruction.entered, "the destruction reached the provider").await;
                carries_on_at_the_bound(call, WHOLE_DELETE_CARRIES_ON).await;
                assert!(
                    matches!(
                        h.manager.state(owned),
                        Some(HostState::Deleting { failure: None })
                    ),
                    "fails {fails}: the host shows as being deleted: {:?}",
                    h.manager.state(owned)
                );
                assert!(
                    h.manager.try_host_provision_lock(owned).is_none(),
                    "fails {fails}: the deletion still runs after its reply"
                );
                assert!(registered(&h, owned).await, "fails {fails}");

                destruction.release.notify_one();
                tokio::time::resume();
                if fails {
                    shown_state(&h, owned, |state| {
                        !matches!(state, HostState::Deleting { .. })
                    })
                    .await;
                    assert!(registered(&h, owned).await, "a late failure keeps the host");
                } else {
                    await_unregistered(&h, owned).await;
                }
                assert!(
                    h.store.notices().await.unwrap().notices.is_empty(),
                    "fails {fails}: the bell reports only the Delete of one session"
                );
                assert_eq!(destroys(&containers), 1, "fails {fails}");
                assert!(
                    seen.lock().unwrap().is_empty(),
                    "fails {fails}: the whole-environment Delete asks no supervisor"
                );
            }
        }

        /// Why: Retry runs the same destruction again and can outlast the
        /// GUI's channel watchdog the same way; unlike the whole-environment
        /// Delete, its late outcome must stay visible through the seal record,
        /// a new failure included, since that is what the 504 points to.
        ///
        /// Spec: with a sealed environment whose destruction failed (shown as
        /// `Deleting` with the reason) and the provider's next destruction
        /// held (observed entered), on a paused clock, Retry answers
        /// [`RETRY_DELETE_CARRIES_ON`] at `HOST_REPLY_BOUND` while the host
        /// shows `Deleting` with no failure and its provisioning lock is
        /// held. Once released: success forgets the host; a new failure shows
        /// the host `Deleting` with that reason again, still registered.
        #[farhelm_testtrace::test]
        async fn a_retry_answers_at_the_bound_and_its_outcome_shows_on_the_host() {
            for fails in [false, true] {
                let (h, _, _, containers) = container_fleet().await;
                containers
                    .fail_destroy
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                let (client_side, peer) = tokio::io::duplex(64 * 1024);
                spawn_seal_responder(peer, Answer::Sealed);
                let owned = owned_environment(
                    &h,
                    farhelm_proto::ProviderKind::Podman,
                    client_side,
                    vec![session("last", 50)],
                )
                .await;
                let (status, _, text) = delete(&h, owned, "last", ENVIRONMENT_DELETE).await;
                assert!(
                    !status.is_success(),
                    "premise: the sealing Delete's destruction failed: {text}"
                );
                assert!(
                    matches!(
                        h.manager.state(owned),
                        Some(HostState::Deleting { failure: Some(_) })
                    ),
                    "premise: the failure shows, with Retry: {:?}",
                    h.manager.state(owned)
                );

                let destruction = hold_destruction(&containers);
                containers
                    .fail_destroy
                    .store(fails, std::sync::atomic::Ordering::SeqCst);
                tokio::time::pause();
                let call = spawn_timed(&h, "POST", format!("/api/hosts/{owned}/retry-delete"));
                premise(&destruction.entered, "the Retry reached the provider").await;
                carries_on_at_the_bound(call, RETRY_DELETE_CARRIES_ON).await;
                assert!(
                    matches!(
                        h.manager.state(owned),
                        Some(HostState::Deleting { failure: None })
                    ),
                    "fails {fails}: the retried host shows as being deleted: {:?}",
                    h.manager.state(owned)
                );
                assert!(
                    h.manager.try_host_provision_lock(owned).is_none(),
                    "fails {fails}: the Retry still runs after its reply"
                );

                destruction.release.notify_one();
                tokio::time::resume();
                if fails {
                    let failed = shown_state(&h, owned, |state| {
                        matches!(state, HostState::Deleting { failure: Some(_) })
                    })
                    .await;
                    assert!(
                        matches!(&failed, HostState::Deleting { failure: Some(reason) } if reason.contains("refused the removal")),
                        "{failed:?}"
                    );
                    assert!(registered(&h, owned).await, "a failed Retry keeps the host");
                } else {
                    await_unregistered(&h, owned).await;
                }
                assert_eq!(destroys(&containers), 2, "fails {fails}");
            }
        }
    }
}
