//! The connection to the helm and the resettable UI-session owner.
//!
//! R-XC6EG, and `CONTRACT/helm-connection.md` for the reset the user sees. The GUI holds one
//! [`Connection`] for the life of the app. It drains the UI channel's event feed in order and turns it into three
//! things a view can read: the channel's state (which decides whether the window is live or inert), the current
//! [`UiSession`] (everything that came from the helm, and the work started on its behalf), and the notices a reset
//! leaves behind.
//!
//! Here's the TLDR of a reset. However the channel broke, the same code runs: the channel announces its new state
//! (`Reconnecting`, `Displaced`, `CannotConnect` or `HelmEnded`), and the connection retires the current UI session
//! before anything else happens. Retiring drops the session's store and cancels the tasks it owns, including those
//! in the operation store ([`crate::operations`]), the download store and attachment queues. Even a completion already
//! on its way loses its waiter and is never delivered. Then every window's dialogs and menus close, through the layer
//! manager, and a capture of every key ends (`actions::reset_key_capture`). Only then does the channel fail the
//! commands it lost, so those failures land on nobody. When the channel is back, its snapshot builds a brand-new
//! session, and the connection posts the generic connection-lost notice. Nothing in between tracks what became of an
//! individual action.
//!
//! Terminal streams are not on the UI channel (R-GTBE3), but they are opened through
//! the UI session all the same ([`UiSession::terminal_opener`]), so that a terminal view made for a session that a
//! reset retired cannot attach anything afterwards. A directly integrated agent's stream, the other codec on the same
//! route, is opened the same way and under the same rule ([`UiSession::direct_agent_opener`]). The streams themselves
//! stay with their owners, which close them when they see the session retire.
//!
//! The selected session's id lives outside the UI session ([`crate::local_state`]). The connection drops it only
//! when a complete snapshot no longer has that session. The app also keeps the last chosen tab per session in
//! `terminal::set` and the failures, untyped paths and interruptions in `terminal::attachments`. Fresh terminal sets
//! use those values when they are built after a reset.
//!
//! A view that must act on pushed state as it changes, not only draw it (apply a stored preference, settle a rule),
//! follows the current session with [`observe_current`]. That is the one place that knows a reset replaces the store
//! under the view, so the view never keeps a subscription to a store the reset retired, and never misses the first
//! change of the store that replaced it. The session list and pane both follow the current store through it.
//!
//! The connection's pump is the one task that reads the feed. It never awaits a command (that would deadlock, see the
//! helm client's `ChannelEvents`); commands are awaited by tasks the UI session owns.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use farhelm_helm_client::terminal::{
    DirectAgentAttach, DirectAgentEvents, DirectAgentHandle, TerminalAttach, TerminalEvents,
    TerminalHandle, closed_direct_agent, closed_terminal,
};
use farhelm_helm_client::{
    ApiPath, ChannelConfig, ChannelEvent, ChannelEvents, ChannelHandle, ChannelState, Collections,
    CommandError, HelmConnection, HelmEndpoint, Lane, Method, Transfers,
};
use farhelm_proto::ui_channel::{
    Availability, Collection, HostStateView, HostView, Reply, SessionRow,
};
use gpui::{
    App, AppContext as _, Context, Entity, EntityId, Global, Subscription, Task, WeakEntity,
};
use serde_json::Value;

use crate::actions;
use crate::direct_agent::OpenDirectAgent;
use crate::host_text::HostText;
use crate::layers::{self, Subject};
use crate::local_state;
use crate::notices::{self, Notice};
use crate::operations::Operations;
use crate::store::HelmStore;
use crate::store::downloads::Downloads;
use crate::terminal::attached::OpenStream;
use crate::terminal::attachments::SessionUploads;

/// The app's connection to its helm: the channel's state and the current UI session.
pub struct Connection {
    handle: ChannelHandle,
    state: ChannelState,
    session: Option<Entity<UiSession>>,
    /// Whether a channel opened before: the first connect is not a reset and posts no notice.
    was_connected: bool,
    /// Whether the channel broke since it was last connected, so the next connect is a recovery.
    lost: bool,
    /// Where each new UI session's terminal streams come from.
    terminals: TerminalSource,
    /// Where each new UI session's direct-agent streams come from.
    direct_agents: DirectAgentSource,
    /// Where each UI session's transfers go (file checks, downloads and uploads): the helm client's, or
    /// `None` without one, in tests that serve no transfers.
    transfers: Option<Transfers>,
    /// The reader of the channel's event feed.
    _pump: Task<()>,
    /// The helm client's connection, whose runtime must outlive the channel; `None` in tests, which serve a fake. The
    /// one strong reference: terminal openers hold it weakly.
    _owner: Option<Rc<HelmConnection>>,
}

/// Everything the window got from the helm in one connection, and the work started on its behalf.
///
/// A reset retires it: its tasks are cancelled and any completion still on its way is dropped, so nothing done for an
/// old connection can reach the window after the reset. One rule for views: reach the store through [`current_store`]
/// when drawing, and never keep a session or store handle across draws, so a view cannot go on drawing a retired
/// session's data.
pub struct UiSession {
    /// One microphone per seat. Retirement drops the recording even if an old view keeps this session alive.
    pub(crate) voice: Entity<crate::voice::controller::Controller>,
    /// Only active file queues. Leaving a session can drop its terminal stream without dropping these (R-6YTCT).
    pub(crate) uploads: SessionUploads,
    store: Entity<HelmStore>,
    /// Work that finishes later (on sessions, hosts, templates, the preferences, launches), retired with the UI session.
    operations: Entity<Operations>,
    /// Saves keep running after their tab closes. The rail only needs the count (see [`Downloads`]).
    downloads: Entity<Downloads>,
    download_count: Entity<usize>,
    handle: ChannelHandle,
    /// Where this session's terminal streams come from: the connection's source when the snapshot made the session.
    terminals: TerminalSource,
    /// Where this session's direct-agent streams come from, taken from the connection as `terminals` is.
    direct_agents: DirectAgentSource,
    /// Where this session's file transfers go: the connection's when the snapshot made the session.
    transfers: Option<Transfers>,
    /// Set once, when a reset retires the session. Shared so that a terminal opener handed out earlier, which runs
    /// with no GPUI context to read the session through, can still see the retirement (it holds this weakly, so a
    /// dropped session counts as retired too).
    retired: Rc<Cell<bool>>,
    /// Command replies and clipboard reads handed over by replaced chats. A reset cancels all of them.
    pending: HashMap<u64, Task<()>>,
    next_pending: u64,
}

/// Opens terminal streams for a connection's UI sessions; each session's [`UiSession::terminal_opener`] calls it.
/// Never fails: where no stream may be opened, the one it hands back is already over.
type TerminalSource = Rc<dyn Fn(TerminalAttach) -> (TerminalHandle, TerminalEvents)>;

/// Opens direct-agent streams for a connection's UI sessions, as [`TerminalSource`] opens terminal streams; each
/// session's [`UiSession::direct_agent_opener`] calls it. Never fails: where no stream may be opened, the one it hands
/// back is already over.
type DirectAgentSource = Rc<dyn Fn(DirectAgentAttach) -> (DirectAgentHandle, DirectAgentEvents)>;

/// The source of a connection that owns the helm client's connection `helm`. It holds `helm` weakly, so an opener a
/// view keeps never keeps the helm client's runtime alive after the app's connection is gone; a stream asked for then
/// is already closed.
fn helm_terminals(helm: &Rc<HelmConnection>) -> TerminalSource {
    let helm = Rc::downgrade(helm);
    Rc::new(move |attach| match helm.upgrade() {
        Some(helm) => helm.terminal(attach, ChannelConfig::default()),
        None => closed_terminal(),
    })
}

/// The direct-agent source of a connection that owns `helm`, holding it weakly for the reason [`helm_terminals`] does.
fn helm_direct_agents(helm: &Rc<HelmConnection>) -> DirectAgentSource {
    let helm = Rc::downgrade(helm);
    Rc::new(move |attach| match helm.upgrade() {
        Some(helm) => helm.direct_agent(attach, ChannelConfig::default()),
        None => closed_direct_agent(),
    })
}

struct ConnectionGlobal(Entity<Connection>);

impl Global for ConnectionGlobal {}

/// Open the UI channel to the helm at `endpoint` and start serving it. The real app's entry; tests use [`start`] with
/// the fake helm's handle and feed.
pub fn connect(endpoint: HelmEndpoint, cx: &mut App) -> anyhow::Result<Entity<Connection>> {
    let (connection, events) = HelmConnection::open(endpoint, ChannelConfig::default())?;
    let handle = connection.channel().clone();
    Ok(start(handle, events, Some(connection), cx))
}

/// Serve a UI channel: drain `events` in order, keeping the connection's state and UI session current. `owner` is kept
/// alive as long as the connection (the helm client's runtime, in the real app).
pub fn start(
    handle: ChannelHandle,
    mut events: ChannelEvents,
    owner: Option<HelmConnection>,
    cx: &mut App,
) -> Entity<Connection> {
    let owner = owner.map(Rc::new);
    // Without a helm client (a test serving the fake channel that set no source), every stream is already closed.
    let terminals: TerminalSource = match &owner {
        Some(helm) => helm_terminals(helm),
        None => Rc::new(|_| closed_terminal()),
    };
    let direct_agents: DirectAgentSource = match &owner {
        Some(helm) => helm_direct_agents(helm),
        None => Rc::new(|_| closed_direct_agent()),
    };
    let transfers = owner.as_ref().map(|helm| helm.transfers().clone());
    let connection = cx.new(|cx| {
        let weak = cx.entity().downgrade();
        let pump = cx.spawn(async move |_, cx| {
            while let Some(event) = events.recv().await {
                if !cx.update(|cx| receive(&weak, event, cx)) {
                    break;
                }
            }
        });
        Connection {
            handle,
            state: ChannelState::Connecting,
            session: None,
            was_connected: false,
            lost: false,
            terminals,
            direct_agents,
            transfers,
            _pump: pump,
            _owner: owner,
        }
    });
    cx.set_global(ConnectionGlobal(connection.clone()));
    connection
}

/// The app's connection, once the bootstrap started it.
pub fn connection(cx: &App) -> Option<Entity<Connection>> {
    cx.try_global::<ConnectionGlobal>()
        .map(|global| global.0.clone())
}

/// The current UI session's store, for a view to read while it draws; `None` while the window is inert. The one way a
/// view reaches pushed state: looked up at render, so it is always the live session's.
pub fn current_store(cx: &App) -> Option<Entity<HelmStore>> {
    let connection = connection(cx)?;
    let session = connection.read(cx).session.clone()?;
    Some(session.read(cx).store.clone())
}

/// The first agent has no instance id. An omitted row supplies no evidence either way, so callers
/// comparing a live view with a push need to distinguish the two.
pub(crate) fn listed_agent(key: &str, cx: &App) -> Option<Option<String>> {
    let store = current_store(cx)?;
    let row = store.read(cx).collections().get::<SessionRow>(key)?;
    Some(row.info.agent_instance.clone())
}

/// The title of the session filed under `key` as the helm last pushed it, or `None` while its row isn't listed. For a
/// report that can outlive the row and so has to carry the title from the moment the user acted.
pub(crate) fn title(key: &str, cx: &App) -> Option<HostText> {
    let store = current_store(cx)?;
    let row = store.read(cx).collections().get::<SessionRow>(key)?;
    Some(HostText::from_host(row.info.title.as_str()))
}

/// The current UI session's operation store, looked up the same way as [`current_store`] and for the same reason: a
/// view that reads it while drawing, or starts work from a handler, always reaches the live session's. `None` while the
/// window is inert.
pub fn current_operations(cx: &App) -> Option<Entity<Operations>> {
    let connection = connection(cx)?;
    let session = connection.read(cx).session.clone()?;
    Some(session.read(cx).operations.clone())
}

/// The live saves for the panel and the file links. A reset leaves none while the window is inert.
pub(crate) fn current_downloads(cx: &App) -> Option<Entity<Downloads>> {
    let session = connection(cx)?.read(cx).session.clone()?;
    Some(session.read(cx).downloads.clone())
}

/// Reading the count alone keeps the rail from redrawing on every progress update.
pub(crate) fn download_count(cx: &App) -> usize {
    let Some(session) = connection(cx).and_then(|c| c.read(cx).session.clone()) else {
        return 0;
    };
    *session.read(cx).download_count.read(cx)
}

/// Apply one event from the feed. Returns whether the connection still exists.
fn receive(connection: &WeakEntity<Connection>, event: ChannelEvent, cx: &mut App) -> bool {
    let Some(connection) = connection.upgrade() else {
        return false;
    };
    match event {
        ChannelEvent::State(state) => {
            let (recovered, retiring) = connection.update(cx, |connection, cx| {
                let outcome = connection.set_state(state);
                cx.notify();
                outcome
            });
            if let Some(session) = retiring {
                retire(&session, cx);
                // R-KD04V: open dialogs and menus start over on a reset. Popovers would close anyway, with the live
                // ground they are anchored to, but a dialog closes only when its opener or its subject says so, and
                // its veil would cover Take back or Retry on the inert window.
                layers::close_all(cx);
                // R-KD04V: "Everything else starts over", half-typed launcher drafts included, and so does a mode
                // that takes every key (the quick-launch sequence), which would otherwise go on eating keys.
                actions::reset_key_capture(cx);
            }
            if recovered {
                notices::post(Notice::ConnectionLost, cx);
            }
        }
        ChannelEvent::Snapshot(snapshot) => {
            let session = cx.new(|cx| {
                let connection = connection.read(cx);
                let handle = connection.handle.clone();
                let terminals = connection.terminals.clone();
                let direct_agents = connection.direct_agents.clone();
                let transfers = connection.transfers.clone();
                let download_count = cx.new(|_| 0);
                UiSession {
                    voice: cx.new(|_| crate::voice::controller::Controller::default()),
                    uploads: SessionUploads::default(),
                    store: cx.new(|cx| HelmStore::from_snapshot(&snapshot, cx)),
                    operations: cx.new(|_| Operations::new(handle.clone())),
                    downloads: cx.new(|_| Downloads::new(download_count.clone())),
                    download_count,
                    handle,
                    terminals,
                    direct_agents,
                    transfers,
                    retired: Rc::new(Cell::new(false)),
                    pending: HashMap::new(),
                    next_pending: 0,
                }
            });
            keep_survivors(&session, cx);
            connection.update(cx, |connection, cx| {
                if let Some(old) = connection.session.replace(session) {
                    retire(&old, cx);
                }
                cx.notify();
            });
        }
        ChannelEvent::Changes(changes) => {
            if let Some(session) = connection.read(cx).session.clone() {
                let store = session.read(cx).store.clone();
                store.update(cx, |store, cx| {
                    // The old entries are the last source for names a filter may hide from Quit.
                    // Launch observations below need the new listing instead.
                    if changes.collection == Collection::Sessions {
                        crate::drafts::remember_hidden(
                            &changes.remove,
                            store.collections(),
                            complete_listing(&changes.meta),
                            cx,
                        );
                    } else if changes.collection == Collection::Hosts && !changes.remove.is_empty()
                    {
                        crate::drafts::remember_removed_hosts(store.collections(), cx);
                    }
                    store.apply(&changes, cx);
                    if changes.collection == Collection::Sessions {
                        crate::drafts::observe_launch(&changes, store.collections(), cx);
                    } else if changes.collection == Collection::Hosts {
                        for (key, _) in &changes.upsert {
                            if let Some(host) = store.collections().get::<HostView>(key)
                                && matches!(host.state, HostStateView::OwnedElsewhere { .. })
                            {
                                crate::drafts::return_held_for_host(
                                    host.id,
                                    store.collections(),
                                    cx,
                                );
                            }
                        }
                    }
                });
            }
        }
    }
    true
}

/// Whether `collections` prove that the session filed under `key` is gone: the one evidence rule for "this session no
/// longer exists", shared by the selected session's survivor ([`keep_survivors`]), the session subject of a layer
/// ([`Subject::session`]) and a quick switcher pick, which it refuses (R-WEFH2). The session list also drops a selected
/// session that an available, uncut listing under a query naming it no longer has
/// (`session_list::selection::absent_while_named`), which this rule does not count; so a hidden open session deleted
/// elsewhere can move the selection on while a question or editor about it stays open until its answer or save is
/// refused.
///
/// Only a complete, successful read can show that: the sessions collection is the channel's session query, cut at the
/// helm's listing cap, and a failed read arrives as `Unavailable` with no entries. A missing row in a truncated,
/// filtered or unavailable list is not evidence that the session was deleted (R-269TH: removal detection needs a
/// complete, unfiltered reply; R-CTQCG for the open session on a cut host), so this says `false` then, as it does
/// before the collection has arrived at all.
pub(crate) fn listing_proves_gone(collections: &Collections, key: &str) -> bool {
    collections
        .meta(Collection::Sessions)
        .is_some_and(complete_listing)
        && collections.get::<SessionRow>(key).is_none()
}

/// Only a listing that accounts for every session can retire evidence for a missing row.
fn complete_listing(meta: &farhelm_proto::ui_channel::CollectionMeta) -> bool {
    meta.availability == Availability::Available
        && meta
            .counts
            .is_none_or(|counts| !counts.truncated && counts.matching.is_none())
}

/// [`listing_proves_gone`] by the current UI session's store. `false` while there is none.
pub(crate) fn proven_gone(key: &str, cx: &App) -> bool {
    current_store(cx).is_some_and(|store| listing_proves_gone(store.read(cx).collections(), key))
}

/// True only when a listing shows a different agent. A filter can hide the row, so callers keep the
/// original instance for dispatch in that case, including None for a first agent.
pub(crate) fn agent_changed(key: &str, agent: Option<&str>, cx: &App) -> bool {
    current_store(cx)
        .and_then(|store| store.read(cx).collections().get::<SessionRow>(key))
        .is_some_and(|row| row.info.agent_instance.as_deref() != agent)
}

impl Subject {
    /// Watch for removal and, if the session is listed now, for a change of agent.
    /// Use [`Self::session_with_agent`] when the question already has a target from an earlier press.
    /// Absence alone counts only under [`listing_proves_gone`].
    /// A truncated, filtered or unavailable listing can omit a session, so a confirmation stays open through a passing read
    /// error rather than vanishing under the user's pointer. A layer asked about a session already proven gone closes as
    /// soon as it opens.
    ///
    /// `None` while the window is inert: with no UI session there is no store to watch and no evidence, and the layer is
    /// left to its opener. It watches the store current when it is made. A reset replaces that store, but a reset also
    /// closes every layer (`layers::close_all`, called when the session retires), so no layer outlives the store it
    /// watches.
    ///
    /// It lives here rather than in the layer manager so that the layer manager knows nothing of the store: it takes the
    /// store and the evidence rule through [`Subject::when`].
    pub fn session(key: impl Into<String>, cx: &App) -> Option<Subject> {
        let key: String = key.into();
        let agent = listed_agent(&key, cx);
        Self::session_with_agent(key, agent, cx)
    }

    /// A question that opens after a round trip needs the agent from the original press.
    /// The listing can omit the session by the time the answer comes back. As in
    /// [`listed_agent`], `Some(None)` pins the first agent and `None` watches only for removal.
    pub(crate) fn session_with_agent(
        key: String,
        agent: Option<Option<String>>,
        cx: &App,
    ) -> Option<Subject> {
        let store = current_store(cx)?;
        Some(Subject::when(store, move |store: &HelmStore, _| {
            listing_proves_gone(store.collections(), &key)
                || agent.as_ref().is_some_and(|id| {
                    store
                        .collections()
                        .get::<SessionRow>(&key)
                        .is_some_and(|row| row.info.agent_instance != *id)
                })
        }))
    }
}

/// Drop the selected session if the new snapshot proves it gone ([`listing_proves_gone`]); a list that proves nothing
/// keeps the selection.
fn keep_survivors(session: &Entity<UiSession>, cx: &mut App) {
    let Some(key) = local_state::selected(cx) else {
        return;
    };
    let collections = session.read(cx).store.read(cx).collections();
    if listing_proves_gone(collections, &key) {
        local_state::clear(cx);
    }
}

/// The current UI session's entity id, `None` while the window is inert (and before the bootstrap starts the
/// connection).
///
/// It is what tells one UI session from the next: a reset always makes a new session entity, so two reads that give
/// the same id were made under the same connection's state. [`PerSession`] keys its state on it.
pub fn current_ui_session(cx: &App) -> Option<EntityId> {
    let connection = connection(cx)?;
    connection
        .read(cx)
        .session
        .as_ref()
        .map(|session| session.entity_id())
}

/// State a view keeps for one UI session, started over when the session changes.
///
/// Views must not keep a session's handles across draws or events (see [`UiSession`]), but some keep state that only
/// means something for the session it was made under: what the session list last stamped as seen, or the terminal the
/// session pane mounted. A reset makes a new UI session, and state from the old one would act for a connection that
/// is gone. So the view keeps that state here and reaches it only through [`PerSession::current`], which compares the
/// current UI session's entity id with the one the state was made under and starts the state over from its default when
/// they differ, or through [`PerSession::read`], which makes the same comparison but only reads. While the window is
/// inert there is no session, and the state is the default too.
///
/// The comparison happens when the view asks, not when the reset happens, so a view must reach the state only through
/// `current` or `read`. State an earlier UI session left behind stays in place, unreadable, until the next `current`
/// starts it over.
#[derive(Default)]
pub struct PerSession<T: Default> {
    /// The UI session `state` was made under; `None` before the first `current`, or when that call found the window
    /// inert.
    session: Option<EntityId>,
    state: T,
}

impl<T: Default> PerSession<T> {
    /// The state for the current UI session, started over if the session changed since the last call. While the window
    /// is inert it starts over on every call, so nothing written then outlives the call.
    pub fn current(&mut self, cx: &App) -> &mut T {
        let current = current_ui_session(cx);
        if current != self.session || current.is_none() {
            self.session = current;
            self.state = T::default();
        }
        &mut self.state
    }

    /// The state, only if it was made under the current UI session; `None` otherwise, which the caller reads as the
    /// default state, since that is what [`PerSession::current`] would start over from.
    ///
    /// It exists for code that reads per-session state while drawing, with only `&App` (and so no `&mut` to the state's
    /// owner): `current` needs `&mut self` because it may start the state over. Reading never starts anything over. So
    /// `read` gives `None` before the first `current`, while the window is inert, and after a reset until `current` is
    /// next called, and the state left behind by the earlier session is still there for that call to replace. A writer
    /// still goes through `current`, which is also what moves the state to a new session.
    ///
    /// `None` rather than a default value, because the default is not stored anywhere to lend out; callers pick theirs
    /// (`is_some_and`, `and_then`).
    pub fn read(&self, cx: &App) -> Option<&T> {
        let current = current_ui_session(cx)?;
        (self.session == Some(current)).then_some(&self.state)
    }
}

/// Call `on_change` on the view once just after this is made, on every change of the connection (its state, and so
/// its UI session), and on every change the current UI session's store applies, until the view drops the handle this
/// returns.
///
/// It is for a view that must act on pushed state rather than only draw it, such as applying the stored appearance to
/// the theme when the first snapshot arrives and whenever it changes. Drawing needs none of this (a view that reads the
/// store while it draws is redrawn by GPUI), but acting does, and following the current store by hand means watching
/// the connection, subscribing to each new session's store, and dropping the old subscription on a reset. This does
/// all three, so a view built on it can neither miss the first change of a store a reset brought in nor go on
/// observing a retired one. `on_change` reads whatever it needs through [`current_store`] each time; with the window
/// inert there is no store, and it is called then too, so it can tell the window went inert.
///
/// `on_change` runs inside an update of the view `V` (it is handed `&mut V`), never nested in the store's or the
/// connection's update: from GPUI's own observer callbacks or, for the first call, deferred to after the update that
/// made the handle (usually the view's own construction, when the view does not exist yet). So it may read the store
/// and the connection, and change the view through the `&mut V` it is given, but must not update the view again
/// through an entity handle, which would be a re-entrant update. Several
/// changes made in one update may reach it as one call, so it works from the state as it is then and never counts
/// calls.
///
/// It gets no `Window`, as GPUI's `Context::observe` gives none; applying a preference to the theme
/// (`theme::set_preference`) is app-wide and needs none.
///
/// It must be made after the connection ([`start`]): it watches the connection it finds when it is made, and without
/// one it makes only the first call. The bootstrap starts the connection before it opens a window.
pub fn observe_current<V: 'static>(
    cx: &mut Context<V>,
    on_change: impl Fn(&mut V, &mut Context<V>) + 'static,
) -> ObservingCurrent {
    let on_change: OnChange<V> = Rc::new(on_change);
    let watched = Rc::new(RefCell::new(None));
    follow_store(&watched, &on_change, cx);
    let connection = connection(cx).map(|connection| {
        // Weak, so dropping the handle drops the store subscription at once; a strong reference would not leak (GPUI
        // drops the observer with the view), but it would keep the old store observed until the view went.
        let follows = Rc::downgrade(&watched);
        let on_change = on_change.clone();
        cx.observe(&connection, move |view, _, cx| {
            let Some(watched) = follows.upgrade() else {
                return;
            };
            // Resubscribe before calling. A view must not notify the store from `on_change`, so the order only keeps
            // the subscription current for whatever `on_change` reads next.
            follow_store(&watched, &on_change, cx);
            on_change(view, cx);
        })
    });
    let view = cx.weak_entity();
    let alive = Rc::downgrade(&watched);
    cx.defer(move |cx| {
        if alive.upgrade().is_some() {
            let _ = view.update(cx, |view, cx| on_change(view, cx));
        }
    });
    ObservingCurrent {
        _connection: connection,
        _watched: watched,
    }
}

/// What [`observe_current`] hands back: the view keeps it as a field, and dropping it, or the view that holds it, ends
/// the calls at once, the first one included if it has not run yet.
///
/// It is the only strong owner of the subscription to the current store: the connection's observer reaches it
/// weakly, so the store subscription ends with the handle rather than with the view.
#[must_use = "dropping it ends the calls at once"]
pub struct ObservingCurrent {
    _connection: Option<Subscription>,
    _watched: Rc<RefCell<Option<WatchedStore>>>,
}

/// The store an [`ObservingCurrent`] is subscribed to. Its entity id is how a change of the connection tells whether
/// a reset replaced the store: a new UI session always brings a new store entity.
struct WatchedStore {
    store: EntityId,
    _changes: Subscription,
}

/// The callback an [`ObservingCurrent`] calls, shared by its connection and store subscriptions.
type OnChange<V> = Rc<dyn Fn(&mut V, &mut Context<V>)>;

/// Point `watched` at the current UI session's store: keep it if the store is the one already watched, otherwise drop
/// the old subscription (so a retired store is no longer observed) and subscribe to the new store, or to nothing while
/// the window is inert.
fn follow_store<V: 'static>(
    watched: &RefCell<Option<WatchedStore>>,
    on_change: &OnChange<V>,
    cx: &mut Context<V>,
) {
    let store = current_store(cx);
    let current = store.as_ref().map(|store| store.entity_id());
    if watched.borrow().as_ref().map(|watched| watched.store) == current {
        return;
    }
    let next = store.map(|store| {
        let on_change = on_change.clone();
        WatchedStore {
            store: store.entity_id(),
            _changes: cx.observe(&store, move |view, _, cx| on_change(view, cx)),
        }
    });
    // The old subscription drops here, once the borrow has ended.
    drop(watched.replace(next));
}

/// Retire `session`: cancel its work and mark it, so a completion still on its way is dropped.
fn retire(session: &Entity<UiSession>, cx: &mut App) {
    let uploads = session.update(cx, |session, cx| {
        session.retired.set(true);
        session
            .downloads
            .update(cx, |downloads, cx| downloads.retire(cx));
        // Voice has to take queued recordings back first. Otherwise handing the queues over would start
        // unattended uploads for recordings that the reset should have kept locally (R-MC1DX).
        session.voice.update(cx, |voice, cx| voice.retire(cx));
        session.pending.clear();
        session
            .operations
            .update(cx, |operations, cx| operations.retire(cx));
        cx.notify();
        std::mem::take(&mut session.uploads)
    });
    // Each queue unregisters from its session on handover. Release the session borrow first.
    uploads.retire(cx);
}

impl Connection {
    /// Where the channel stands. Anything but `Connected` means the window is inert.
    pub fn state(&self) -> &ChannelState {
        &self.state
    }

    /// The current UI session; `None` while the window is inert.
    pub fn session(&self) -> Option<&Entity<UiSession>> {
        self.session.as_ref()
    }

    /// The user takes this helm back from the window that displaced this one.
    pub fn take_back(&self) {
        self.handle.take_back();
    }

    /// The user tries again after the helm refused the app's credential.
    pub fn retry(&self) {
        self.handle.retry();
    }

    /// Hand terminal streams out from `open` instead of the helm client, for UI sessions made from here on (a session
    /// takes its source when a snapshot makes it). Tests serve fake terminals through this.
    #[cfg(test)]
    pub(crate) fn serve_terminals(
        &mut self,
        open: impl Fn(TerminalAttach) -> (TerminalHandle, TerminalEvents) + 'static,
    ) {
        self.terminals = Rc::new(open);
    }

    /// Hand direct-agent streams out from `open` instead of the helm client, for UI sessions made from here on, as
    /// [`Connection::serve_terminals`] does for terminals. Tests serve fake direct-agent streams through this.
    #[cfg(test)]
    pub(crate) fn serve_direct_agents(
        &mut self,
        open: impl Fn(DirectAgentAttach) -> (DirectAgentHandle, DirectAgentEvents) + 'static,
    ) {
        self.direct_agents = Rc::new(open);
    }

    /// Send file transfers to `transfers` instead of the helm client, for UI sessions made from here on (a session
    /// takes them when a snapshot makes it). Tests serve fake transfers through this.
    #[cfg(test)]
    pub(crate) fn serve_transfers(&mut self, transfers: Transfers) {
        self.transfers = Some(transfers);
    }

    /// Record the channel's new state. Returns whether this connect recovers from a break (when the connection-lost
    /// notice is due) and, when the window goes inert, the session to retire.
    fn set_state(&mut self, state: ChannelState) -> (bool, Option<Entity<UiSession>>) {
        let connected = state == ChannelState::Connected;
        let retiring = if connected { None } else { self.session.take() };
        // `lost` is only ever set after a first connect, so it alone marks a recovery.
        let recovered = connected && self.lost;
        if connected {
            self.was_connected = true;
            self.lost = false;
        } else if self.was_connected {
            self.lost = true;
        }
        self.state = state;
        (recovered, retiring)
    }
}

/// The controller holds this for the whole recording, including gaps between
/// microphone streams. A reset drops the capture even if a view still holds
/// the old UI session. See R-RVNEP for disconnects.
pub(crate) struct RecordingActivity(ChannelHandle);

impl Drop for RecordingActivity {
    fn drop(&mut self) {
        self.0.voice_recording(None);
    }
}

impl UiSession {
    /// Only the seat's single capture may hold the idle timer. A new
    /// recording must wait for the previous one to release its hold.
    pub(crate) fn recording_activity(&self, host: i64) -> RecordingActivity {
        self.handle.voice_recording(Some(host));
        RecordingActivity(self.handle.clone())
    }

    /// This session's store.
    pub fn store(&self) -> &Entity<HelmStore> {
        &self.store
    }

    /// A chat belongs to one UI session for its whole lifetime. Observe that
    /// session's operations so even a Replace started elsewhere locks the draft.
    pub(crate) fn operations(&self) -> &Entity<Operations> {
        &self.operations
    }

    /// Whether a reset retired this session. A retired session runs nothing and delivers nothing.
    pub fn is_retired(&self) -> bool {
        self.retired.get()
    }

    /// File transfers through this session's connection to the helm: the plain-HTTP side beside the channel, for a
    /// terminal's file links and its uploads (pasted or dropped files). `None` only when the connection has no helm
    /// client (tests that serve none).
    ///
    /// Unlike [`UiSession::terminal_opener`], this does not stop at retirement: a transfer is an HTTP request of its
    /// own. Its owner has to end it on reset, including for uploads that have outlived their views (R-6YTCT).
    pub fn transfers(&self) -> Option<&Transfers> {
        self.transfers.as_ref()
    }

    /// An opener for a terminal view's streams through this session's connection to the helm: its owner calls it once
    /// it knows the terminal's size, and again for each restart after a protocol fault, having closed the last stream.
    ///
    /// The opener checks the session each time it is called, not when it is handed out. If a reset or a displacement
    /// has retired the session by then, or the session is gone, it opens nothing and hands back a stream that is already
    /// closed, whose feed holds only `Closed`. So an opener kept across a reset never attaches a terminal for a window
    /// that went inert. For a displaced window that matters beyond tidiness: every attach displaces, reconnects
    /// included, so it could take the terminal from the window that now holds the helm (R-JF0J0).
    /// Retiring does not close streams opened before it; their owners do that when they see the session
    /// retire.
    pub fn terminal_opener(&self) -> OpenStream {
        let retired = Rc::downgrade(&self.retired);
        let terminals = self.terminals.clone();
        Box::new(move |attach| {
            if retired.upgrade().is_none_or(|retired| retired.get()) {
                closed_terminal()
            } else {
                terminals(attach)
            }
        })
    }

    /// An opener for a direct-agent view's streams, under the same rule as [`UiSession::terminal_opener`]: it checks
    /// the session each time it is called, and once a reset retired the session it hands back a stream that is
    /// already closed. The reason is the same too: every attach displaces, so an opener kept across a reset must never
    /// attach for a window that went inert.
    pub fn direct_agent_opener(&self) -> OpenDirectAgent {
        let retired = Rc::downgrade(&self.retired);
        let direct_agents = self.direct_agents.clone();
        Box::new(move |attach| {
            if retired.upgrade().is_none_or(|retired| retired.get()) {
                closed_direct_agent()
            } else {
                direct_agents(attach)
            }
        })
    }

    /// Send one command on the caller's lane and call `on_done` with the helm's reply unless a reset retired this session
    /// first. The reply arrives after the store already shows the command's effects (the channel orders replies after
    /// the changes before them), so `on_done` needs no optimistic update. A command sent from a retired session is
    /// dropped.
    pub fn command(
        &mut self,
        lane: Lane,
        method: Method,
        path: ApiPath,
        body: Option<Value>,
        cx: &mut Context<UiSession>,
        on_done: impl FnOnce(&mut UiSession, Result<Reply, CommandError>, &mut Context<UiSession>)
        + 'static,
    ) {
        if self.retired.get() {
            return;
        }
        let reply = self.handle.command_in_lane(lane, method, path, body);
        self.await_pending(reply, cx, on_done);
    }

    /// Keep each wait independent until it finishes or the UI session retires. The view that started it
    /// can disappear in the meantime, so the waiter only holds a weak handle to the session.
    fn await_pending<T: 'static>(
        &mut self,
        reply: impl Future<Output = T> + 'static,
        cx: &mut Context<UiSession>,
        on_done: impl FnOnce(&mut UiSession, T, &mut Context<UiSession>) + 'static,
    ) {
        let id = self.next_pending;
        self.next_pending += 1;
        let task = cx.spawn(async move |session, cx| {
            let result = reply.await;
            // Retiring the session drops this task with the rest of `pending`, so a task that runs at all belongs to a
            // live session.
            let _ = session.update(cx, |session, cx| {
                session.pending.remove(&id);
                on_done(session, result, cx);
            });
        });
        self.pending.insert(id, task);
    }
}

/// A replaced chat still owes the user a note if the clipboard returns text. Keep the read alive
/// until it can tell, but cancel it along with the other waits on reset (R-PFA82).
pub(crate) fn finish_replaced_paste(read: Task<()>, cx: &mut App) {
    if let Some(owner) = connection(cx).and_then(|connection| connection.read(cx).session.clone()) {
        owner.update(cx, |session, cx| {
            session.await_pending(read, cx, |_, (), _| {});
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_helm_client::terminal::{AttachmentLease, StreamState, TerminalEvent};

    /// The app's own terminal source is the one path the GUI tests' fake terminals never reach, and two things about it
    /// matter: it opens real streams through the helm client's connection, and it holds that connection weakly, so a
    /// view that keeps an opener does not keep the helm client's runtime (its threads and sockets) alive once the app
    /// has let go of it. Specified: while the connection lives, a stream from the source is not the already-closed
    /// one; once the connection is dropped, it is.
    ///
    /// No helm runs here. The listener, on a port the system picks, only gives the stream an address that is not
    /// someone else's and never accepts. The live case reads the feed without waiting: a real stream may not have
    /// shown `Attaching` yet, but only an already-closed one shows `Closed` at once.
    #[test]
    fn the_helm_source_opens_real_streams_only_while_the_helm_connection_lives() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = HelmEndpoint::new(listener.local_addr().unwrap(), "test-secret");
        let (helm, _channel) = HelmConnection::open(endpoint, ChannelConfig::default()).unwrap();
        let helm = Rc::new(helm);
        let terminals = helm_terminals(&helm);
        let attach = || TerminalAttach {
            agent_instance: None,
            session: "s1".into(),
            tab: None,
            lease: AttachmentLease::new(),
            cols: 80,
            rows: 24,
        };
        let closed = Some(TerminalEvent::State(StreamState::Closed));

        let (_live, mut events) = terminals(attach());
        assert_ne!(
            events.try_recv(),
            closed,
            "a live connection opens a real stream"
        );

        drop(helm);
        let (_gone, mut events) = terminals(attach());
        assert_eq!(
            events.try_recv(),
            closed,
            "a dropped connection opens nothing"
        );
        assert_eq!(events.try_recv(), None, "and that stream is over");
    }
}
