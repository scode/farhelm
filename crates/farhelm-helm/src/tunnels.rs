//! Desktop-only loopback listeners have session lifetime, not request lifetime.
//!
//! Consent remains authoritative in helm.db. The mutation gate orders publication,
//! revocation and the end of a session, whether a Delete reports it or the host's
//! session list shows it ([`watch`]). It never covers relay bytes or the OS opener.
//! Nothing may wait for the gate while it holds a host's cache-write lock: a
//! configuration import holds the gate while it waits for those locks (R-DRTZS).
//! Accepted sockets resolve the current client again so reconnects recover without
//! redirecting an existing listener onto a different host or known installation.

use std::collections::{BTreeMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use farhelm_proto::ErrorKind;
use serde::{Deserialize, Serialize};
use tokio::net::{TcpListener, TcpSocket, TcpStream};
use tokio::sync::oneshot;
use tokio::task::{JoinHandle, JoinSet};

use crate::manager::SessionClaim;
use crate::store::{HostId, SessionKey};
use crate::{AppState, SupervisorError, http_error};

/// A canonical supervisor target. None asks it to try IPv4 then IPv6 loopback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TunnelTarget {
    pub(crate) address: Option<IpAddr>,
    pub(crate) port: u16,
}

/// Admit only the plan's narrow loopback set after the ordinary raw HTTP(S) checks.
/// No DNS is consulted, and mapped IPv6 and LAN names are deliberately excluded.
pub(crate) fn classify_url(raw: &str) -> anyhow::Result<TunnelTarget> {
    crate::browser::permission_for_url(raw).map_err(invalid)?;
    let url = url::Url::parse(raw)?;
    let address = match url.host() {
        Some(url::Host::Domain(name)) => {
            let name = name.trim_end_matches('.');
            if name != "localhost" && !name.ends_with(".localhost") {
                return Err(invalid("only loopback links can be tunneled"));
            }
            None
        }
        Some(url::Host::Ipv4(ip)) if ip.is_unspecified() => None,
        Some(url::Host::Ipv4(ip)) if ip.is_loopback() => Some(IpAddr::V4(ip)),
        Some(url::Host::Ipv6(ip)) if ip.is_unspecified() => None,
        Some(url::Host::Ipv6(ip)) if ip.is_loopback() => Some(IpAddr::V6(ip)),
        _ => return Err(invalid("only loopback links can be tunneled")),
    };
    let port = url
        .port_or_known_default()
        .filter(|port| *port != 0)
        .ok_or_else(|| invalid("the tunnel needs a nonzero HTTP(S) port"))?;
    Ok(TunnelTarget { address, port })
}

/// Keep all URL components except the endpoint; localhost itself is never opened.
fn rewrite_url(raw: &str, port: u16) -> anyhow::Result<String> {
    let mut url = url::Url::parse(raw)?;
    url.set_host(Some("127.0.0.1"))?;
    url.set_port(Some(port))
        .map_err(|()| invalid("the URL cannot name a tunnel port"))?;
    Ok(url.into())
}

/// Public listener metadata contains no connection authority or remote URL secrets.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TunnelInfo {
    pub(crate) id: String,
    pub(crate) local_port: u16,
    pub(crate) remote_port: u16,
}

/// The native opener accepted this rewritten URL; destination loading is separate.
///
/// Only a success carries this. An opener that failed, or did not accept the
/// URL within [`OPENER_LIMIT`], is an error although the tunnel stays open.
#[derive(Serialize)]
pub(crate) struct OpenedTunnel {
    pub(crate) tunnel: TunnelInfo,
    pub(crate) url: String,
}

/// The entry/session pair is retained for reuse, close and accepted-socket routing.
/// A published listener owns its accept task even during a cancelled close request.
struct Entry {
    session: SessionKey,
    owner: SessionClaim,
    target: TunnelTarget,
    info: TunnelInfo,
    cancel: Option<oneshot::Sender<()>>,
    task: JoinHandle<()>,
}

impl Entry {
    /// Close returns only after the accept loop and every accepted relay have ended.
    async fn stop(mut self) {
        if let Some(cancel) = self.cancel.take() {
            let _ = cancel.send(());
        }
        let _ = (&mut self.task).await;
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// State behind a synchronous lock so destruction can abort tasks without a runtime.
#[derive(Default)]
struct Listeners {
    stopped: bool,
    entries: BTreeMap<String, Entry>,
}

/// The helm owns listeners; tasks retain only Weak application state, avoiding a cycle.
#[derive(Default)]
pub(crate) struct TunnelManager {
    /// External consent and deletion tails hold this through persistence and cleanup.
    pub(crate) mutation: tokio::sync::Mutex<()>,
    listeners: Mutex<Listeners>,
}

impl TunnelManager {
    /// Forget terminated accept loops before exposing or reusing their metadata.
    fn prune(&self) {
        self.listeners
            .lock()
            .expect("tunnel listeners poisoned")
            .entries
            .retain(|_, entry| !entry.task.is_finished());
    }

    /// List local resources without consulting a supervisor or requiring a live host.
    pub(crate) fn list(&self, session: &SessionKey) -> Vec<TunnelInfo> {
        self.prune();
        let mut result: Vec<_> = self
            .listeners
            .lock()
            .expect("tunnel listeners poisoned")
            .entries
            .values()
            .filter(|entry| &entry.session == session)
            .map(|entry| entry.info.clone())
            .collect();
        result.sort_by(|a, b| {
            (a.local_port, a.remote_port, &a.id).cmp(&(b.local_port, b.remote_port, &b.id))
        });
        result
    }

    /// Retain the exact pair's owner for disconnected identity-less sessions with no cache.
    /// Another entry reporting the same suffix cannot lend its retained listener to this list.
    fn retained_host(&self, session: &SessionKey) -> Option<HostId> {
        self.listeners
            .lock()
            .expect("tunnel listeners poisoned")
            .entries
            .values()
            .find(|entry| &entry.session == session)
            .map(|entry| entry.owner.host)
    }

    /// Every session with a tunnel, each once.
    fn sessions(&self) -> HashSet<SessionKey> {
        self.prune();
        self.listeners
            .lock()
            .expect("tunnel listeners poisoned")
            .entries
            .values()
            .map(|entry| entry.session.clone())
            .collect()
    }

    /// Close the session's listeners and relays, and say whether there were any,
    /// so that the caller can wake the feed, as opening a tunnel does. The wake
    /// does not refresh a tunnel list that the window already shows: that list is
    /// not pushed (R-SHJD9).
    ///
    /// Caller holds mutation through this close and, for a delete, the cache tail.
    pub(crate) async fn close_session_locked(&self, session: &SessionKey) -> bool {
        let entries = {
            let mut listeners = self.listeners.lock().expect("tunnel listeners poisoned");
            let ids: Vec<_> = listeners
                .entries
                .iter()
                .filter(|(_, e)| &e.session == session)
                .map(|(id, _)| id.clone())
                .collect();
            ids.into_iter()
                .filter_map(|id| listeners.entries.remove(&id))
                .collect::<Vec<_>>()
        };
        let any = !entries.is_empty();
        for entry in entries {
            entry.stop().await;
        }
        any
    }

    /// Whole-host removal ends every local listener, including those for
    /// sessions missing from the current cache. The caller holds mutation
    /// after removing the host, so no new listener can be published for it.
    pub(crate) async fn close_host_locked(&self, host: HostId) {
        let entries = {
            let mut listeners = self.listeners.lock().expect("tunnel listeners poisoned");
            let ids: Vec<_> = listeners
                .entries
                .iter()
                .filter(|(_, entry)| entry.session.host == host)
                .map(|(id, _)| id.clone())
                .collect();
            ids.into_iter()
                .filter_map(|id| listeners.entries.remove(&id))
                .collect::<Vec<_>>()
        };
        for entry in entries {
            entry.stop().await;
        }
    }

    /// Caller holds mutation after durably disabling consent; no creation can slip in.
    pub(crate) async fn close_all_locked(&self) {
        let entries = std::mem::take(
            &mut self
                .listeners
                .lock()
                .expect("tunnel listeners poisoned")
                .entries,
        );
        for entry in entries.into_values() {
            entry.stop().await;
        }
    }

    /// Permanently stop publication, then await all listeners and active relay sockets.
    pub(crate) async fn shutdown(&self) {
        let _mutation = self.mutation.lock().await;
        self.listeners
            .lock()
            .expect("tunnel listeners poisoned")
            .stopped = true;
        self.close_all_locked().await;
    }
}

impl Drop for TunnelManager {
    fn drop(&mut self) {
        // Dropping entries aborts their tasks. Async shutdown is the ordinary path.
        self.listeners
            .get_mut()
            .expect("tunnel listeners poisoned")
            .entries
            .clear();
    }
}

/// Close the tunnels of sessions that no longer exist, for as long as the helm
/// serves. Never returns; the serving loop drops it before [`TunnelManager::shutdown`].
///
/// A Delete closes its session's tunnels when its answer arrives, but the answer
/// can be lost with the connection, and another client can delete the session
/// without this helm. The port would then stay open, and shown, until Farhelm
/// quits. The host's next complete session list settles it (R-05VEM).
///
/// This is a task of its own rather than a step of each host's refresh, because a
/// refresh commits its list under the host's cache-write lock and closing needs
/// the mutation gate (see the module docs). The feed coalesces changes, so a burst
/// of them costs one pass, and a pass without tunnels does nothing.
pub(crate) async fn watch(state: &AppState) {
    // Subscribed before the first pass, so that a change during it is not missed.
    let mut revisions = state.manager.events().subscribe();
    loop {
        revisions.borrow_and_update();
        close_tunnels_of_gone_sessions(state).await;
        if revisions.changed().await.is_err() {
            // The state that the caller holds owns the feed, so this can't happen.
            // If it did, there would be nothing left to watch.
            std::future::pending::<()>().await;
        }
    }
}

/// One pass of [`watch`]. The gate is held throughout, because a tunnel is opened
/// and a deleted session is forgotten under it: a session found gone here can't
/// gain a tunnel before its old ones are closed.
async fn close_tunnels_of_gone_sessions(state: &AppState) {
    if state.tunnels.sessions().is_empty() {
        return;
    }
    let _mutation = state.tunnels.mutation.lock().await;
    let mut closed = false;
    for session in state.tunnels.sessions() {
        match session_is_gone(state, &session).await {
            Ok(true) => closed |= state.tunnels.close_session_locked(&session).await,
            Ok(false) => {}
            // Keeping the tunnel is the harmless mistake. The next change tries again.
            Err(error) => tracing::warn!(
                host = session.host,
                error = %format!("{error:#}"),
                "could not check whether a tunnel's session still exists; keeping the tunnel"
            ),
        }
    }
    if closed {
        state.manager.events().bump();
    }
}

/// Whether the host has shown that it no longer has the session: its current
/// connection delivered a complete list, and what the helm holds of the host's
/// sessions is still whole and without this one.
///
/// Anything less keeps the session. A cut list, a failed or discarded refresh, a
/// host that is down and one that has just come back all leave it possible that the
/// session still runs, with its tunnel in use.
async fn session_is_gone(state: &AppState, session: &SessionKey) -> anyhow::Result<bool> {
    let Some(status) = state.manager.status(session.host) else {
        // Removing a host closes its tunnels itself.
        return Ok(false);
    };
    if !status.list_complete {
        return Ok(false);
    }
    if let Some(live) = &status.live_sessions {
        // A host without an identity, whose list lives only in this status. A
        // create past the cap can have cut it since the complete list arrived.
        return Ok(!status.list_truncated && live.iter().all(|row| row.id != session.session_id));
    }
    let gone = state.store.complete_cache_lacks(session).await?;
    // The cache is read after the status. If the connection was replaced in
    // between, the cache may be that of an installation the user has just adopted,
    // emptied and not yet filled again.
    let same_connection = state
        .manager
        .status(session.host)
        .is_some_and(|now| now.incarnation == status.incarnation);
    Ok(gone && same_connection)
}

/// Hold the original host and every known installation identity across reconnects.
fn same_owner(expected: &SessionClaim, current: &SessionClaim) -> bool {
    expected.host == current.host
        && expected.entry_uuid == current.entry_uuid
        && expected
            .identity
            .as_ref()
            .is_none_or(|identity| current.identity.as_ref() == Some(identity))
}

/// Listen on a port the kernel picks on IPv4 loopback, never the remote
/// service's port number, and without address reuse.
///
/// Reusing the remote number let a remote service on 7433 sit at
/// `127.0.0.1:7433`, the standalone helm's default address, which the rule
/// first guarded because a browser that signed in there kept its helm
/// credential at that origin (the browser interface is gone now). And
/// tokio's plain bind
/// sets `SO_REUSEADDR` outside Windows, which macOS may honor for a
/// `127.0.0.1` bind beside another program's wildcard listener on the same
/// port, shadowing it. Reuse stays off for the kernel-chosen bind too: on
/// BSD-derived kernels the search for a free port checks only for an exact
/// address clash when reuse is on, so it could hand out a port another
/// program serves on all addresses.
///
/// The kernel can hand back the remote number by chance. Binding again while
/// still holding that socket gets a different port, so the promise holds.
fn bind_listener(remote_port: u16) -> std::io::Result<TcpListener> {
    let bind = || -> std::io::Result<TcpListener> {
        let socket = TcpSocket::new_v4()?;
        socket.set_reuseaddr(false)?;
        socket.bind((Ipv4Addr::LOCALHOST, 0).into())?;
        socket.listen(1024)
    };
    let listener = bind()?;
    if listener.local_addr()?.port() != remote_port {
        return Ok(listener);
    }
    // `listener` stays bound until this returns, so the kernel cannot pick it again.
    bind()
}

/// Re-resolve each socket, retaining no application Arc while relay bytes are idle.
///
/// A transient accept error (such as descriptor pressure) does not retire the
/// advertised listener. Retry after a short pause, preserving prompt cancellation
/// when the tunnel closes or consent is withdrawn. The accept operation owns
/// the bound listener, so dropping it releases the port before draining relays.
async fn accept_loop(
    state: Weak<AppState>,
    mut accept: impl AsyncFnMut() -> std::io::Result<(TcpStream, SocketAddr)>,
    session: SessionKey,
    owner: SessionClaim,
    target: TunnelTarget,
    mut cancel: oneshot::Receiver<()>,
) {
    let mut relays = JoinSet::new();
    loop {
        tokio::select! {
            biased;
            _ = &mut cancel => break,
            _ = relays.join_next(), if !relays.is_empty() => {},
            accepted = accept() => {
                let (socket, _) = match accepted {
                    Ok(accepted) => accepted,
                    Err(error) => {
                        tracing::debug!(%error, "tunnel listener could not accept a connection");
                        tokio::select! {
                            biased;
                            _ = &mut cancel => break,
                            _ = tokio::time::sleep(Duration::from_millis(100)) => {}
                        }
                        continue;
                    }
                };
                let state = state.clone();
                let session = session.clone();
                let owner = owner.clone();
                relays.spawn(async move {
                    let Some(state) = state.upgrade() else { return; };
                    let route = crate::sessions::route_active_session(&state, &session).await;
                    drop(state);
                    if let Ok((claim, client)) = route && same_owner(&owner, &claim) {
                        let _ = client.relay_tcp(&session.session_id, target.address, target.port, socket).await;
                    }
                });
            }
        }
    }
    drop(accept);
    relays.shutdown().await;
}

/// Validate and publish under current consent, then dispatch outside the mutation gate.
/// An opener that fails, or has not accepted the URL within [`OPENER_LIMIT`], leaves a still-live
/// listener for retry; revocation may close it meanwhile.
pub(crate) async fn open_url(
    state: &Arc<AppState>,
    session: &SessionKey,
    raw: &str,
) -> anyhow::Result<OpenedTunnel> {
    open_from(state, session, raw, None).await
}

/// Bind an approved agent link to its requesting host's exact routed connection.
/// A browser-side route check can precede adoption or reconnect while this call
/// waits for consent serialization; authorization must use our publication route.
/// The asking ID is supervisor-local, so its authenticated origin supplies the entry.
pub(crate) async fn open_agent_url(
    state: &Arc<AppState>,
    origin: crate::agent_requests::AgentOrigin<'_>,
    session: &str,
    raw: &str,
) -> anyhow::Result<OpenedTunnel> {
    let key = SessionKey::new(origin.host, session);
    open_from(state, &key, raw, Some(origin)).await
}

/// How long opening a tunneled page waits for the native opener to accept it.
///
/// The opener is the operating system's, and it can block while a browser
/// starts or hangs. Opens from the window are ordered commands, whose replies
/// must be bounded (R-FECK4): an unbounded wait would hold up every later one
/// and end as a lost connection to the helm (R-E830M). A normal start takes
/// much less than this. The refusal in [`open_from`] names the number.
const OPENER_LIMIT: Duration = Duration::from_secs(10);

/// A terminal gesture authorizes its selected session; an agent grant is host-scoped.
/// Both paths otherwise share the same consent, publication and opener lifecycle.
async fn open_from(
    state: &Arc<AppState>,
    session: &SessionKey,
    raw: &str,
    expected: Option<crate::agent_requests::AgentOrigin<'_>>,
) -> anyhow::Result<OpenedTunnel> {
    let opener = state
        .link_opener
        .clone()
        .ok_or_else(|| refusal(ErrorKind::NotFound, "tunnels require the Mac app"))?;
    let target = classify_url(raw)?;
    let info = {
        let _mutation = state.tunnels.mutation.lock().await;
        if state.store.preferences().await?.tunnel_consent != Some(true) {
            return Err(refusal(
                ErrorKind::Conflict,
                "accept the tunnel security warning before opening a tunnel",
            ));
        }
        let (owner, client) = crate::sessions::route_active_session(state, session).await?;
        if expected.is_some_and(|origin| {
            origin.host != owner.host || origin.connection != client.connection_id()
        }) {
            return Err(refusal(
                ErrorKind::Conflict,
                "the requesting session no longer belongs to this host connection; retry",
            ));
        }
        let host = state
            .store
            .list_hosts()
            .await?
            .into_iter()
            .find(|host| host.id == owner.host)
            .ok_or_else(|| {
                refusal(
                    ErrorKind::NotFound,
                    "the tunnel's host is no longer registered",
                )
            })?;
        if !host.kind.is_remote() {
            return Err(invalid("sessions on this machine do not need a tunnel"));
        }
        state.tunnels.prune();
        let reused = {
            let listeners = state
                .tunnels
                .listeners
                .lock()
                .expect("tunnel listeners poisoned");
            if listeners.stopped {
                return Err(refusal(ErrorKind::Conflict, "Farhelm is shutting down"));
            }
            if let Some(entry) = listeners
                .entries
                .values()
                .find(|entry| &entry.session == session && entry.target == target)
            {
                if !same_owner(&entry.owner, &owner) {
                    return Err(refusal(
                        ErrorKind::Conflict,
                        "the tunnel's host installation changed; close the tunnel and retry",
                    ));
                }
                Some(entry.info.clone())
            } else {
                None
            }
        };
        match reused {
            Some(info) => info,
            None => {
                let listener = bind_listener(target.port)?;
                let info = TunnelInfo {
                    id: uuid::Uuid::new_v4().to_string(),
                    local_port: listener.local_addr()?.port(),
                    remote_port: target.port,
                };
                let (cancel, cancelled) = oneshot::channel();
                let task = tokio::spawn(accept_loop(
                    Arc::downgrade(state),
                    async move || listener.accept().await,
                    session.clone(),
                    owner.clone(),
                    target,
                    cancelled,
                ));
                state
                    .tunnels
                    .listeners
                    .lock()
                    .expect("tunnel listeners poisoned")
                    .entries
                    .insert(
                        info.id.clone(),
                        Entry {
                            session: session.clone(),
                            owner,
                            target,
                            info: info.clone(),
                            cancel: Some(cancel),
                            task,
                        },
                    );
                state.manager.events().bump();
                info
            }
        }
    };
    let url = rewrite_url(raw, info.local_port)?;
    let opening_url = url.clone();
    let opening = tokio::task::spawn_blocking(move || opener(&opening_url));
    // A blocking task cannot be cancelled: past the limit the opener runs on
    // detached, so the page may still appear. The refusal says so. It doesn't
    // say that the tunnel is open, because it may have been closed during the
    // wait.
    tokio::time::timeout(OPENER_LIMIT, opening)
        .await
        .map_err(|_| {
            refusal(
                ErrorKind::Timeout,
                "The default browser didn't open the link within 10 seconds. Timing out doesn't \
                 close the tunnel, and the page may still appear.",
            )
        })??
        .map_err(|_| anyhow::anyhow!("the default browser could not open the tunneled link"))?;
    Ok(OpenedTunnel { tunnel: info, url })
}

/// A list is a local resource view; availability is independent of consent and connection.
#[derive(Serialize)]
struct TunnelList {
    available: bool,
    host_name: String,
    consent: bool,
    tunnels: Vec<TunnelInfo>,
}

/// List and close stay useful while a host is down; native capability still gates all routes.
pub(crate) async fn list_tunnels(
    State(state): State<Arc<AppState>>,
    Path(session): Path<String>,
) -> Response {
    if state.link_opener.is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let result: anyhow::Result<_> = async {
        let session = crate::sessions::resolve_session_ref(&state, &session).await?;
        let host_id = match crate::sessions::resolve_owner(&state, &session).await {
            Ok((host, _)) => host,
            Err(error) if crate::error_kind(&error) == ErrorKind::NotFound => {
                state.tunnels.retained_host(&session).ok_or(error)?
            }
            Err(error) => return Err(error),
        };
        let host = state
            .store
            .list_hosts()
            .await?
            .into_iter()
            .find(|host| host.id == host_id)
            .ok_or_else(|| {
                refusal(
                    ErrorKind::NotFound,
                    "the tunnel's host is no longer registered",
                )
            })?;
        let available = host.kind.is_remote();
        Ok(TunnelList {
            available,
            host_name: host.display_name(),
            consent: state.store.preferences().await?.tunnel_consent == Some(true),
            tunnels: if available {
                state.tunnels.list(&session)
            } else {
                Vec::new()
            },
        })
    }
    .await;
    match result {
        Ok(list) => axum::Json(list).into_response(),
        Err(error) => http_error(error),
    }
}

/// The URL is data from the authenticated UI; every security gate is checked again here.
#[derive(Deserialize)]
pub(crate) struct OpenReq {
    url: String,
}

/// Open succeeds only after native dispatch accepted the rewritten URL. An opener that has not
/// accepted it within [`OPENER_LIMIT`] is answered as a timeout, with the tunnel left open.
pub(crate) async fn open_tunnel(
    State(state): State<Arc<AppState>>,
    Path(session): Path<String>,
    axum::Json(request): axum::Json<OpenReq>,
) -> Response {
    if state.link_opener.is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let session = match crate::sessions::resolve_session_ref(&state, &session).await {
        Ok(session) => session,
        Err(error) => return http_error(error),
    };
    match open_url(&state, &session, &request.url).await {
        Ok(opened) => axum::Json(opened).into_response(),
        Err(error) => http_error(error),
    }
}

/// An idempotent local close never borrows another session's listener or needs a live host.
/// The router owns removal through shutdown and invalidation: dropping a caller
/// while the accept task is ending must not leave the window's list stale.
pub(crate) async fn close_tunnel(
    State(state): State<Arc<AppState>>,
    Path((session, id)): Path<(String, String)>,
) -> Response {
    if state.link_opener.is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let session = match crate::sessions::resolve_session_ref(&state, &session).await {
        Ok(session) => session,
        Err(error) => return http_error(error),
    };
    let _mutation = state.tunnels.mutation.lock().await;
    let entry = {
        let mut listeners = state
            .tunnels
            .listeners
            .lock()
            .expect("tunnel listeners poisoned");
        if listeners
            .entries
            .get(&id)
            .is_some_and(|entry| entry.session == session)
        {
            listeners.entries.remove(&id)
        } else {
            None
        }
    };
    if let Some(entry) = entry {
        entry.stop().await;
        state.manager.events().bump();
    }
    StatusCode::NO_CONTENT.into_response()
}

/// Keep refusal classification shared with ordinary session REST and agent responses.
fn refusal(kind: ErrorKind, message: &str) -> anyhow::Error {
    anyhow::Error::new(SupervisorError::helm(kind, message.to_string()))
}

/// Malformed or ineligible targets are caller-correctable request errors.
fn invalid(message: &str) -> anyhow::Error {
    refusal(ErrorKind::InvalidRequest, message)
}

#[cfg(test)]
mod tests {
    /// Select the fixture's registered SSH entry without inferring ownership from a session suffix.
    fn remote_key(harness: &Harness) -> SessionKey {
        let host = harness
            .manager
            .snapshots()
            .into_iter()
            .find(|host| host.destination.as_deref() == Some("tunnel-fixture"))
            .expect("the fixture has its SSH entry");
        SessionKey::new(host.id, "remote-session")
    }

    /// Capture the known entry's public spelling; a supervisor's bare ID is never parsed here.
    fn reference(harness: &Harness, key: &SessionKey) -> String {
        let host = harness
            .manager
            .snapshots()
            .into_iter()
            .find(|host| host.id == key.host)
            .expect("the fixture entry remains registered");
        format!("{}:{}", host.entry_uuid, key.session_id)
    }

    use super::*;
    use crate::rest_harness::{self, FleetBuilder, Harness, HostScript};
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request};
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame};
    use serde_json::json;
    use tokio::io::{AsyncReadExt, DuplexStream, ReadHalf, WriteHalf};
    use tower::ServiceExt;

    type PeerRead = FrameReader<ReadHalf<DuplexStream>>;
    type PeerWrite = FrameWriter<WriteHalf<DuplexStream>>;

    /// Keep normalized URL classification aligned with the terminal's WHATWG parser.
    /// Wildcards choose fallback; a literal IPv6 target must remain IPv6 at the supervisor.
    #[farhelm_testtrace::test]
    fn classifier_is_narrow_and_canonical() {
        for raw in [
            "http://localhost/",
            "http://localhost./",
            "http://a.localhost./",
            "http://0.0.0.0/",
            "http://[::]/",
        ] {
            assert_eq!(
                classify_url(raw).unwrap(),
                TunnelTarget {
                    address: None,
                    port: 80
                },
                "{raw}"
            );
        }
        for raw in [
            "http://127.0.0.1/",
            "http://127.1/",
            "http://0x7f000001/",
            "http://2130706433/",
        ] {
            assert_eq!(
                classify_url(raw).unwrap().address,
                Some(IpAddr::V4(Ipv4Addr::LOCALHOST)),
                "{raw}"
            );
        }
        assert_eq!(classify_url("https://127.33.4.5/").unwrap().port, 443);
        assert_eq!(
            classify_url("http://[::1]:1234/").unwrap().address,
            Some(IpAddr::V6(std::net::Ipv6Addr::LOCALHOST))
        );
        for raw in [
            "http://example.test/",
            "http://localhost.example/",
            "http://machine/",
            "http://192.168.1.2/",
            "http://0.1.2.3/",
            "http://[::ffff:127.0.0.1]/",
            "http://[fe80::1]/",
            "http://localhost:0/",
            "http://localhost:bad/",
            "http:/localhost/",
            "file:///localhost/",
            "http://localhost/a b",
            "http://localhost/\u{feff}",
        ] {
            assert!(classify_url(raw).is_err(), "{raw:?}");
        }
    }

    /// Moving to the tunnel's own port must not discard credentials, paths, queries, fragments or HTTPS.
    #[farhelm_testtrace::test]
    fn rewrite_changes_only_the_endpoint() {
        assert_eq!(
            rewrite_url("https://user:p%40ss@[::1]:5173/a%20b?q=one#part", 43210).unwrap(),
            "https://user:p%40ss@127.0.0.1:43210/a%20b?q=one#part"
        );
    }

    /// A real fleet supplies current owner routing; the opener is observed without a browser.
    async fn remote(opener: crate::LinkOpener, identity: Option<String>) -> (Harness, HostId) {
        let (builder, host) = FleetBuilder::new()
            .await
            .link_opener(opener)
            .ssh(
                "tunnel-fixture",
                HostScript {
                    identity,
                    sessions: vec![rest_harness::session("remote-session", 1)],
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed(host).await;
        (harness, host)
    }

    /// Equal supervisor suffixes on separate entries must neither reuse nor close each other's
    /// listeners. Identity-less hosts exercise both pairs before the cache uniqueness retirement.
    #[farhelm_testtrace::test]
    async fn identical_suffixes_keep_tunnel_reuse_lists_and_cleanup_entry_scoped() {
        let script = || HostScript {
            identity: None,
            sessions: vec![rest_harness::session("same-session", 1)],
            ..HostScript::default()
        };
        let (builder, first) = FleetBuilder::new()
            .await
            .link_opener(Arc::new(|_| Ok(())))
            .ssh("first.example", script())
            .await;
        let (builder, second) = builder.ssh("second.example", script()).await;
        let harness = builder.start().await;
        harness.await_refreshed(first).await;
        harness.await_refreshed(second).await;
        let first = SessionKey::new(first, "same-session");
        let second = SessionKey::new(second, "same-session");
        assert_eq!(
            crate::sessions::route_session(&harness.state, &first)
                .await
                .unwrap()
                .0
                .host,
            first.host
        );
        assert_eq!(
            crate::sessions::route_session(&harness.state, &second)
                .await
                .unwrap()
                .0
                .host,
            second.host
        );
        let first_ref = reference(&harness, &first);
        let second_ref = reference(&harness, &second);
        assert_ne!(first_ref, second_ref);
        consent(&harness, json!(true)).await;
        let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let raw = format!(
            "http://localhost:{}/",
            occupied.local_addr().unwrap().port()
        );
        let one = open_url(&harness.state, &first, &raw).await.unwrap();
        let two = open_url(&harness.state, &second, &raw).await.unwrap();
        assert_ne!(one.tunnel.id, two.tunnel.id);
        assert_ne!(one.tunnel.local_port, two.tunnel.local_port);
        assert_eq!(
            open_url(&harness.state, &first, &raw)
                .await
                .unwrap()
                .tunnel
                .id,
            one.tunnel.id
        );
        for (full, expected) in [(&first_ref, &one.tunnel.id), (&second_ref, &two.tunnel.id)] {
            let response = harness
                .router()
                .oneshot(request(
                    Method::GET,
                    &format!("/api/sessions/{full}/tunnels"),
                    json!(null),
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body: serde_json::Value =
                serde_json::from_slice(&to_bytes(response.into_body(), 16 * 1024).await.unwrap())
                    .unwrap();
            assert_eq!(body["tunnels"].as_array().unwrap().len(), 1);
            assert_eq!(
                body["tunnels"][0]["id"].as_str().unwrap(),
                expected.as_str()
            );
        }
        let response = close_tunnel(
            State(Arc::clone(&harness.state)),
            Path((second_ref, one.tunnel.id.clone())),
        )
        .await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(harness.state.tunnels.list(&first).len(), 1);
        assert_eq!(harness.state.tunnels.list(&second).len(), 1);
        {
            let _mutation = harness.state.tunnels.mutation.lock().await;
            harness.state.tunnels.close_session_locked(&first).await;
        }
        assert!(harness.state.tunnels.list(&first).is_empty());
        assert_eq!(harness.state.tunnels.list(&second)[0].id, two.tunnel.id);
        let _released = TcpListener::bind((Ipv4Addr::LOCALHOST, one.tunnel.local_port))
            .await
            .unwrap();
        assert!(
            TcpListener::bind((Ipv4Addr::LOCALHOST, two.tunnel.local_port))
                .await
                .is_err()
        );
        // Host removal has no complete session inventory to walk. Its actual
        // HTTP path must still close the listener and spare the other entry.
        let reopened = open_url(&harness.state, &first, &raw).await.unwrap();
        let removed = harness
            .router()
            .oneshot(request(
                Method::DELETE,
                &format!("/api/hosts/{}", first.host),
                json!(null),
            ))
            .await
            .unwrap();
        assert_eq!(removed.status(), StatusCode::OK);
        assert!(harness.state.tunnels.list(&first).is_empty());
        assert_eq!(harness.state.tunnels.list(&second)[0].id, two.tunnel.id);
        let _host_released = TcpListener::bind((Ipv4Addr::LOCALHOST, reopened.tunnel.local_port))
            .await
            .unwrap();
        harness.state.tunnels.shutdown().await;
    }

    /// Script admission on the real client connection while the fixture owns refresh traffic.
    async fn remote_peer() -> (Harness, HostId, PeerRead, PeerWrite) {
        remote_peer_with_identity(Some("installation".into())).await
    }

    /// Identity-less peers use live owner routing and must recover on reconnect too.
    async fn remote_peer_with_identity(
        identity: Option<String>,
    ) -> (Harness, HostId, PeerRead, PeerWrite) {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (read, write) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(read);
            let mut writer = FrameWriter::new(write);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (builder, host) = FleetBuilder::new()
            .await
            .link_opener(Arc::new(|_| Ok(())))
            .ssh(
                "tunnel-fixture",
                HostScript {
                    identity,
                    sessions: vec![rest_harness::session("remote-session", 1)],
                    peer: Some(client_side),
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed(host).await;
        let (reader, writer) = peer.await.unwrap();
        (harness, host, reader, writer)
    }

    /// Bound peer observations and ignore credit frames whose ordering is incidental here.
    async fn control(reader: &mut FrameReader<ReadHalf<DuplexStream>>) -> ControlMsg {
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            loop {
                let frame = reader
                    .read_frame()
                    .await
                    .unwrap()
                    .expect("peer remains alive");
                let message = parse_control(&frame).unwrap();
                if !matches!(message, ControlMsg::TcpRelayAck { .. }) {
                    return message;
                }
            }
        })
        .await
        .expect("expected a tunnel control message")
    }

    /// A byte from the scripted supervisor proves the accepted relay passed admission.
    /// Keeping that socket and peer alive distinguishes cleanup from connection failure.
    async fn live_socket(
        harness: &Harness,
        reader: &mut FrameReader<ReadHalf<DuplexStream>>,
        writer: &mut FrameWriter<WriteHalf<DuplexStream>>,
    ) -> (OpenedTunnel, TcpStream, u32) {
        let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let port = occupied.local_addr().unwrap().port();
        let opened = open_url(
            &harness.state,
            &remote_key(harness),
            &format!("http://[::1]:{port}/"),
        )
        .await
        .unwrap();
        let mut socket = TcpStream::connect((Ipv4Addr::LOCALHOST, opened.tunnel.local_port))
            .await
            .unwrap();
        let ControlMsg::BeginTcpRelay {
            req_id,
            session_id,
            channel,
            address,
            port: target_port,
        } = control(reader).await
        else {
            panic!("expected admission");
        };
        assert_eq!(session_id, "remote-session");
        assert_eq!(address, Some(IpAddr::V6(std::net::Ipv6Addr::LOCALHOST)));
        assert_eq!(target_port, port);
        writer
            .write_control(&ControlMsg::TcpRelayStarted { req_id, channel })
            .await
            .unwrap();
        writer
            .write_frame(&Frame::data(channel, b"ready".to_vec()))
            .await
            .unwrap();
        let mut ready = [0; 5];
        tokio::time::timeout(
            std::time::Duration::from_secs(10),
            socket.read_exact(&mut ready),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(&ready, b"ready");
        (opened, socket, channel)
    }

    /// EOF is observed while the supervisor connection stays connected, not inferred from a map.
    async fn assert_socket_closed(socket: &mut TcpStream) {
        let mut byte = [0];
        assert_eq!(
            tokio::time::timeout(std::time::Duration::from_secs(10), socket.read(&mut byte))
                .await
                .unwrap()
                .unwrap(),
            0
        );
    }

    /// Every request goes through the actual auth and origin middleware, including mutations.
    fn request(method: Method, path: &str, value: serde_json::Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(path)
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(value.to_string()))
            .unwrap()
    }

    /// Persist the same acknowledged consent patch that the native UI sends.
    async fn consent(harness: &Harness, value: serde_json::Value) {
        let response = harness
            .router()
            .oneshot(request(
                Method::PUT,
                "/api/preferences",
                json!({"tunnel_consent":value}),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            harness.store.preferences().await.unwrap().tunnel_consent,
            value.as_bool()
        );
    }

    /// Decode a bounded response so assertions observe the shipped list contract.
    async fn list(harness: &Harness) -> serde_json::Value {
        let response = harness
            .router()
            .oneshot(request(
                Method::GET,
                &format!(
                    "/api/sessions/{}/tunnels",
                    reference(harness, &remote_key(harness))
                ),
                json!(null),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        serde_json::from_slice(&to_bytes(response.into_body(), 16 * 1024).await.unwrap()).unwrap()
    }

    /// One Cmd-click must reach the native opener exactly once, at the listener's address.
    /// A second open can consume a single-use link. The approval card exercises a different
    /// entry point, so send the same request as the transcript and observe the callback.
    #[farhelm_testtrace::test]
    async fn a_tunnel_click_opens_only_the_rewritten_url_once() {
        let openings = Arc::new(Mutex::new(Vec::new()));
        let observed = Arc::clone(&openings);
        let opener: crate::LinkOpener = Arc::new(move |url| {
            observed.lock().unwrap().push(url.to_string());
            Ok(())
        });
        let (harness, _) = remote(opener, Some("installation".into())).await;
        consent(&harness, json!(true)).await;
        let session = reference(&harness, &remote_key(&harness));
        let response = harness
            .router()
            .oneshot(request(
                Method::POST,
                &format!("/api/sessions/{session}/tunnels/open"),
                json!({"url": "http://127.0.0.1:5173/example/"}),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let listing = list(&harness).await;
        let tunnels = listing["tunnels"].as_array().unwrap();
        assert_eq!(tunnels.len(), 1);
        assert_eq!(tunnels[0]["remote_port"], 5173);
        let port = tunnels[0]["local_port"].as_u64().unwrap();
        assert_ne!(port, 5173);
        assert_eq!(
            *openings.lock().unwrap(),
            [format!("http://127.0.0.1:{port}/example/")]
        );
    }

    /// Disabled consent and invalid/local/native-ineligible requests must not publish or open.
    #[farhelm_testtrace::test]
    async fn create_refusals_precede_listener_and_opener() {
        let openings = Arc::new(Mutex::new(Vec::new()));
        let observed = Arc::clone(&openings);
        let opener: crate::LinkOpener = Arc::new(move |url| {
            observed.lock().unwrap().push(url.to_string());
            Ok(())
        });
        let (harness, _) = remote(Arc::clone(&opener), Some("installation".into())).await;
        assert!(!list(&harness).await["consent"].as_bool().unwrap());
        let error = open_url(
            &harness.state,
            &remote_key(&harness),
            "http://localhost:1234/",
        )
        .await
        .err()
        .unwrap();
        assert_eq!(crate::error_kind(&error), ErrorKind::Conflict);
        consent(&harness, json!(true)).await;
        for raw in [
            "http://192.168.1.2/",
            "http://localhost:0/",
            "file:///localhost/",
        ] {
            assert!(
                open_url(&harness.state, &remote_key(&harness), raw)
                    .await
                    .is_err()
            );
        }
        let local = rest_harness::idle_helm_with_link_opener(opener).await;
        let local_key = SessionKey::new(
            local
                .manager
                .snapshots()
                .into_iter()
                .find(|host| host.kind == crate::store::HostKind::Local)
                .unwrap()
                .id,
            "sess-1",
        );
        consent(&local, json!(true)).await;
        assert_eq!(
            crate::error_kind(
                &open_url(&local.state, &local_key, "http://localhost/")
                    .await
                    .err()
                    .unwrap()
            ),
            ErrorKind::InvalidRequest
        );
        let standalone = rest_harness::idle_helm().await;
        for (method, path, body) in [
            (Method::GET, "/api/sessions/sess-1/tunnels", json!(null)),
            (
                Method::POST,
                "/api/sessions/sess-1/tunnels/open",
                json!({"url":"http://localhost/"}),
            ),
            (
                Method::DELETE,
                "/api/sessions/sess-1/tunnels/missing",
                json!(null),
            ),
        ] {
            assert_eq!(
                standalone
                    .router()
                    .oneshot(request(method, path, body))
                    .await
                    .unwrap()
                    .status(),
                StatusCode::NOT_FOUND
            );
        }
        assert!(harness.state.tunnels.list(&remote_key(&harness)).is_empty());
        assert!(local.state.tunnels.list(&local_key).is_empty());
        assert!(openings.lock().unwrap().is_empty());
    }

    /// Reuse is target based, and a tunnel to a port the Mac already serves still gets a
    /// live IPv4 listener of its own. Closing another session's id must leave that listener alone.
    #[farhelm_testtrace::test]
    async fn busy_port_reuse_scoped_close_and_shutdown_release_ports() {
        let (harness, _) = remote(Arc::new(|_| Ok(())), Some("installation".into())).await;
        consent(&harness, json!(true)).await;
        let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let remote_port = occupied.local_addr().unwrap().port();
        let first = open_url(
            &harness.state,
            &remote_key(&harness),
            &format!("http://localhost:{remote_port}/one"),
        )
        .await
        .unwrap();
        assert_ne!(
            first.tunnel.local_port, remote_port,
            "the tunnel listens on its own port, not the occupied remote one"
        );
        let second = open_url(
            &harness.state,
            &remote_key(&harness),
            &format!("http://a.localhost:{remote_port}/two?q=1#part"),
        )
        .await
        .unwrap();
        assert_eq!(first.tunnel.id, second.tunnel.id);
        assert!(second.url.ends_with("/two?q=1#part"));
        let local = (Ipv4Addr::LOCALHOST, first.tunnel.local_port);
        assert!(
            TcpListener::bind(local).await.is_err(),
            "published listener must own its port"
        );
        let response = close_tunnel(
            State(Arc::clone(&harness.state)),
            Path((
                reference(
                    &harness,
                    &SessionKey::new(remote_key(&harness).host, "other-session"),
                ),
                first.tunnel.id.clone(),
            )),
        )
        .await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert!(TcpListener::bind(local).await.is_err());
        close_tunnel(
            State(Arc::clone(&harness.state)),
            Path((reference(&harness, &remote_key(&harness)), first.tunnel.id)),
        )
        .await;
        let reclaimed = TcpListener::bind(local).await.unwrap();
        drop(reclaimed);
        assert!(harness.state.tunnels.list(&remote_key(&harness)).is_empty());
        let again = open_url(
            &harness.state,
            &remote_key(&harness),
            &format!("http://localhost:{remote_port}/"),
        )
        .await
        .unwrap();
        harness.state.tunnels.shutdown().await;
        let _reclaimed = TcpListener::bind((Ipv4Addr::LOCALHOST, again.tunnel.local_port))
            .await
            .unwrap();
        assert!(
            open_url(
                &harness.state,
                &remote_key(&harness),
                &format!("http://localhost:{remote_port}/")
            )
            .await
            .is_err()
        );
    }

    /// Closing a tunnel must finish shutdown and announce removal even when its
    /// HTTP caller leaves. A gated task holds a real listener after accepting the
    /// close signal, making the remove/await/publish boundary deterministic rather
    /// than depending on the real accept loop happening to shut down slowly.
    #[farhelm_testtrace::test]
    async fn cancelled_close_still_finishes_shutdown_and_announces_removal() {
        let (harness, _) = remote(Arc::new(|_| Ok(())), Some("installation".into())).await;
        // The fixture's unscripted local host retries independently of SSH.
        // Settle it before attributing fleet revisions to this tunnel alone.
        let local = rest_harness::local_id(&harness.store).await;
        harness
            .await_state(local, |state| {
                matches!(state, crate::manager::HostState::Unreachable { .. })
            })
            .await;
        let session = remote_key(&harness);
        let (owner, _) = crate::sessions::route_session(&harness.state, &session)
            .await
            .unwrap();
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let address = listener.local_addr().unwrap();
        let info = TunnelInfo {
            id: uuid::Uuid::new_v4().to_string(),
            local_port: address.port(),
            remote_port: address.port(),
        };
        let (cancel, cancelled) = oneshot::channel();
        let (stopping, stop_seen) = oneshot::channel();
        let (release, released) = oneshot::channel();
        let task = tokio::spawn(async move {
            let _ = cancelled.await;
            let _ = stopping.send(());
            // Keep the socket alive through the test-controlled shutdown tail.
            // Dropping release on an assertion failure also lets this task end.
            let _ = released.await;
            drop(listener);
        });
        harness
            .state
            .tunnels
            .listeners
            .lock()
            .unwrap()
            .entries
            .insert(
                info.id.clone(),
                Entry {
                    session: session.clone(),
                    owner,
                    target: TunnelTarget {
                        address: None,
                        port: address.port(),
                    },
                    info: info.clone(),
                    cancel: Some(cancel),
                    task,
                },
            );
        assert_eq!(harness.state.tunnels.list(&session)[0].id, info.id);
        assert!(
            TcpListener::bind(address).await.is_err(),
            "fixture owns its live port"
        );
        let mut events = harness.manager.events().subscribe();
        let revision = *events.borrow_and_update();
        let caller = tokio::spawn(harness.router().oneshot(request(
            Method::DELETE,
            &format!(
                "/api/sessions/{}/tunnels/{}",
                reference(&harness, &session),
                info.id
            ),
            json!(null),
        )));
        tokio::time::timeout(std::time::Duration::from_secs(5), stop_seen)
            .await
            .expect("close must reach the listener's shutdown boundary")
            .expect("the published listener must receive cancellation");
        caller.abort();
        assert!(caller.await.unwrap_err().is_cancelled());
        assert!(harness.state.tunnels.list(&session).is_empty());
        assert!(
            TcpListener::bind(address).await.is_err(),
            "shutdown is still gated"
        );
        assert_eq!(
            *events.borrow(),
            revision,
            "removal is announced only after shutdown"
        );
        release
            .send(())
            .expect("the owned shutdown task must still be waiting");
        tokio::time::timeout(std::time::Duration::from_secs(5), events.changed())
            .await
            .expect("close must announce after its HTTP caller disappears")
            .expect("the helm still owns its feed");
        let _reclaimed = TcpListener::bind(address).await.unwrap();
        assert_eq!(*events.borrow(), revision + 1);
    }

    /// A failed OS dispatch leaves the already-authorized listener available for retry.
    #[farhelm_testtrace::test]
    async fn opener_failure_retains_listener_and_revocation_closes_it() {
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observed = Arc::clone(&calls);
        let (harness, _) = remote(
            Arc::new(move |_| {
                observed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Err("fixture refusal".into())
            }),
            Some("installation".into()),
        )
        .await;
        consent(&harness, json!(true)).await;
        let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let url = format!(
            "http://localhost:{}/",
            occupied.local_addr().unwrap().port()
        );
        assert!(
            open_url(&harness.state, &remote_key(&harness), &url)
                .await
                .is_err()
        );
        let first = harness.state.tunnels.list(&remote_key(&harness));
        assert_eq!(first.len(), 1);
        assert!(
            open_url(&harness.state, &remote_key(&harness), &url)
                .await
                .is_err()
        );
        assert_eq!(
            harness.state.tunnels.list(&remote_key(&harness))[0].id,
            first[0].id
        );
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 2);
        consent(&harness, json!(null)).await;
        assert!(harness.state.tunnels.list(&remote_key(&harness)).is_empty());
        let _reclaimed = TcpListener::bind((Ipv4Addr::LOCALHOST, first[0].local_port))
            .await
            .unwrap();
        assert!(
            open_url(&harness.state, &remote_key(&harness), &url)
                .await
                .is_err()
        );
    }

    /// Revocation cannot wait for the OS opener, which may be blocked outside our control.
    #[farhelm_testtrace::test]
    async fn revocation_closes_while_native_opener_is_blocked() {
        let (entered_tx, entered_rx) = oneshot::channel();
        let entered = Mutex::new(Some(entered_tx));
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let release = Mutex::new(release_rx);
        let (harness, _) = remote(
            Arc::new(move |_| {
                let _ = entered.lock().unwrap().take().unwrap().send(());
                release.lock().unwrap().recv().unwrap();
                Ok(())
            }),
            Some("installation".into()),
        )
        .await;
        consent(&harness, json!(true)).await;
        let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let raw = format!(
            "http://localhost:{}/",
            occupied.local_addr().unwrap().port()
        );
        let state = Arc::clone(&harness.state);
        let key = remote_key(&harness);
        let opening = tokio::spawn(async move { open_url(&state, &key, &raw).await });
        tokio::time::timeout(std::time::Duration::from_secs(10), entered_rx)
            .await
            .expect("native opener must be reached")
            .unwrap();
        let tunnel = harness
            .state
            .tunnels
            .list(&remote_key(&harness))
            .pop()
            .unwrap();
        // Always release the blocking fixture even if the revocation assertion fails.
        let revoked = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            consent(&harness, json!(false)),
        )
        .await;
        release_tx.send(()).unwrap();
        opening.await.unwrap().unwrap();
        revoked.expect("revocation must not wait for the OS opener");
        assert!(harness.state.tunnels.list(&remote_key(&harness)).is_empty());
        let _reclaimed = TcpListener::bind((Ipv4Addr::LOCALHOST, tunnel.local_port))
            .await
            .unwrap();
    }

    /// Spec: an opener that has not accepted the page within its limit makes
    /// the open fail as a timeout, whose words say that this doesn't close the
    /// tunnel and that the page may still appear. The tunnel stays listed.
    ///
    /// Why: a browser that hangs while it starts must not hold up the window's
    /// later commands (R-FECK4) or cost it its connection to the helm
    /// (R-E830M).
    #[farhelm_testtrace::test]
    async fn an_opener_that_blocks_is_given_up_and_the_tunnel_stays_open() {
        let (entered_tx, entered_rx) = oneshot::channel();
        let entered = Mutex::new(Some(entered_tx));
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let release = Mutex::new(release_rx);
        let (harness, _) = remote(
            Arc::new(move |_| {
                let _ = entered.lock().unwrap().take().unwrap().send(());
                release.lock().unwrap().recv().unwrap();
                Ok(())
            }),
            Some("installation".into()),
        )
        .await;
        consent(&harness, json!(true)).await;
        let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let raw = format!(
            "http://localhost:{}/",
            occupied.local_addr().unwrap().port()
        );
        let state = Arc::clone(&harness.state);
        let key = remote_key(&harness);
        let mut opening = tokio::spawn(async move { open_url(&state, &key, &raw).await });
        tokio::time::timeout(Duration::from_secs(10), entered_rx)
            .await
            .expect("native opener must be reached")
            .unwrap();
        // The paused clock moves only by the advances below: the runtime does
        // not skip ahead while a blocking task, here the opener, still runs.
        tokio::time::pause();
        // The open's timer already runs: on this single-threaded runtime it was
        // armed in the same poll that handed the opener to its thread.
        tokio::time::advance(OPENER_LIMIT - Duration::from_secs(1)).await;
        // Let the open run after the advance; a finished one shows as such.
        tokio::task::yield_now().await;
        let early = opening.is_finished();
        tokio::time::advance(Duration::from_secs(2)).await;
        tokio::time::resume();
        let answered = tokio::time::timeout(Duration::from_secs(10), &mut opening).await;
        // Always release the blocking fixture, even if an assertion below fails.
        release_tx.send(()).unwrap();
        assert!(!early, "the open must wait out the opener's limit");
        let error = answered
            .expect("the open must answer while the opener still blocks")
            .unwrap()
            .err()
            .expect("an opener past its limit is a failed open");
        let refusal = error
            .downcast_ref::<SupervisorError>()
            .expect("a typed refusal");
        assert_eq!(refusal.kind(), ErrorKind::Timeout);
        assert_eq!(
            refusal.to_string(),
            "The default browser didn't open the link within 10 seconds. Timing out doesn't close \
             the tunnel, and the page may still appear."
        );
        assert_eq!(harness.state.tunnels.list(&remote_key(&harness)).len(), 1);
    }

    /// Listener lifetime outlasts host connectivity, even without a durable session cache.
    #[farhelm_testtrace::test]
    async fn offline_identityless_list_and_close_remain_local() {
        let (harness, host) = remote(Arc::new(|_| Ok(())), None).await;
        consent(&harness, json!(true)).await;
        let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let opened = open_url(
            &harness.state,
            &remote_key(&harness),
            &format!(
                "http://localhost:{}/",
                occupied.local_addr().unwrap().port()
            ),
        )
        .await
        .unwrap();
        assert!(
            !harness
                .store
                .has_cached_session(&remote_key(&harness))
                .await
                .unwrap(),
            "premise: identity-less sessions have no durable cache"
        );
        harness.fleet.take_down(host);
        harness
            .await_state(host, |state| {
                matches!(state, crate::manager::HostState::Unreachable { .. })
            })
            .await;
        let listing = list(&harness).await;
        assert_eq!(listing["available"], true);
        assert_eq!(listing["tunnels"][0]["id"], opened.tunnel.id);
        close_tunnel(
            State(Arc::clone(&harness.state)),
            Path((reference(&harness, &remote_key(&harness)), opened.tunnel.id)),
        )
        .await;
        assert!(
            TcpStream::connect((Ipv4Addr::LOCALHOST, opened.tunnel.local_port))
                .await
                .is_err()
        );
    }

    /// Close, both revocation spellings and app shutdown must cancel already-admitted streams.
    /// The peer remains connected after cleanup, so EOF cannot be credited to host teardown.
    #[farhelm_testtrace::test]
    async fn close_revoke_and_shutdown_cancel_active_relays() {
        for boundary in ["close", "false", "null", "shutdown"] {
            let (harness, host, mut reader, mut writer) = remote_peer().await;
            consent(&harness, json!(true)).await;
            let (opened, mut socket, channel) =
                live_socket(&harness, &mut reader, &mut writer).await;
            match boundary {
                "close" => {
                    close_tunnel(
                        State(Arc::clone(&harness.state)),
                        Path((reference(&harness, &remote_key(&harness)), opened.tunnel.id)),
                    )
                    .await;
                }
                "false" => consent(&harness, json!(false)).await,
                "null" => consent(&harness, json!(null)).await,
                "shutdown" => harness.state.tunnels.shutdown().await,
                _ => unreachable!(),
            }
            assert_socket_closed(&mut socket).await;
            assert_eq!(
                control(&mut reader).await,
                ControlMsg::CloseTcpRelay { channel }
            );
            assert!(matches!(
                harness.manager.status(host).unwrap().state,
                crate::manager::HostState::Connected { .. }
            ));
            assert!(
                TcpStream::connect((Ipv4Addr::LOCALHOST, opened.tunnel.local_port))
                    .await
                    .is_err()
            );
            drop(writer);
        }
    }

    /// An explicit failed delete preserves the tunnel; successful teardown closes it and its stream.
    #[farhelm_testtrace::test]
    async fn failed_delete_preserves_and_successful_delete_closes_active_relay() {
        let (harness, _, mut reader, mut writer) = remote_peer().await;
        consent(&harness, json!(true)).await;
        let (opened, mut socket, channel) = live_socket(&harness, &mut reader, &mut writer).await;
        for successful in [false, true] {
            let state = Arc::clone(&harness.state);
            let key = remote_key(&harness);
            let deleting = tokio::spawn(async move {
                crate::sessions::do_delete_session(
                    &state,
                    &key,
                    farhelm_proto::DeleteGuard::Unconditional,
                    crate::sessions::DeleteCaller::User {
                        force_damaged_records: false,
                    },
                    None,
                )
                .await
            });
            let ControlMsg::DeleteSession { req_id, .. } = control(&mut reader).await else {
                panic!("expected delete");
            };
            let reply = if successful {
                ControlMsg::SessionDeleted {
                    notice_paths: Vec::new(),
                    req_id,
                    notice: None,
                    archived: false,
                }
            } else {
                ControlMsg::Error {
                    req_id,
                    kind: ErrorKind::Conflict,
                    message: "fixture refusal".into(),
                    create_unaccepted: false,
                    lasting_refusal: false,
                }
            };
            writer.write_control(&reply).await.unwrap();
            assert_eq!(deleting.await.unwrap().is_ok(), successful);
            if !successful {
                assert_eq!(
                    harness.state.tunnels.list(&remote_key(&harness))[0].id,
                    opened.tunnel.id
                );
                writer
                    .write_frame(&Frame::data(channel, vec![7]))
                    .await
                    .unwrap();
                let mut byte = [0];
                tokio::time::timeout(
                    std::time::Duration::from_secs(10),
                    socket.read_exact(&mut byte),
                )
                .await
                .unwrap()
                .unwrap();
                assert_eq!(
                    byte,
                    [7],
                    "failed deletion must keep the actual stream alive"
                );
            }
        }
        assert_socket_closed(&mut socket).await;
        assert_eq!(
            control(&mut reader).await,
            ControlMsg::CloseTcpRelay { channel }
        );
        assert!(harness.state.tunnels.list(&remote_key(&harness)).is_empty());
        assert!(
            !harness
                .store
                .has_cached_session(&remote_key(&harness))
                .await
                .unwrap()
        );
    }

    /// Replace's successful delete tail must close only the old session's active tunnel.
    /// The new session remains routable and inherits the old session's pin.
    #[farhelm_testtrace::test]
    async fn replacement_closes_old_tunnel_after_the_new_session_exists() {
        let (harness, host, mut reader, mut writer) = remote_peer().await;
        consent(&harness, json!(true)).await;
        harness
            .store
            .set_pinned(&crate::store::SessionKey::new(host, "remote-session"), true)
            .await
            .unwrap();
        let (opened, mut socket, channel) = live_socket(&harness, &mut reader, &mut writer).await;
        let state = Arc::clone(&harness.state);
        let key = remote_key(&harness);
        let replacing = tokio::spawn(async move {
            crate::sessions::do_replace_session(
                &state,
                &key,
                None,
                None,
                farhelm_proto::DeleteGuard::Unconditional,
                Default::default(),
                false,
            )
            .await
        });
        let ControlMsg::CreateSession { req_id, .. } = control(&mut reader).await else {
            panic!("expected replacement create");
        };
        let created = rest_harness::session("replacement-session", 2);
        harness
            .fleet
            .edit(host, |script| script.sessions.push(created.clone()));
        writer
            .write_control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            })
            .await
            .unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = control(&mut reader).await
        else {
            panic!("expected replacement delete");
        };
        assert_eq!(session_id, "remote-session");
        assert_eq!(
            harness.state.tunnels.list(&remote_key(&harness))[0].id,
            opened.tunnel.id,
            "creation alone is not deletion"
        );
        harness.fleet.edit(host, |script| {
            script
                .sessions
                .retain(|session| session.id != "remote-session")
        });
        writer
            .write_control(&ControlMsg::SessionDeleted {
                notice_paths: Vec::new(),
                req_id,
                notice: None,
                archived: false,
            })
            .await
            .unwrap();
        assert_eq!(
            replacing.await.unwrap().unwrap().session.id,
            "replacement-session"
        );
        assert_socket_closed(&mut socket).await;
        assert_eq!(
            control(&mut reader).await,
            ControlMsg::CloseTcpRelay { channel }
        );
        assert!(harness.state.tunnels.list(&remote_key(&harness)).is_empty());
        assert!(
            harness
                .store
                .has_cached_session(&crate::store::SessionKey::new(host, "replacement-session"))
                .await
                .unwrap()
        );
        assert!(
            harness
                .store
                .pinned_sessions(&[crate::store::SessionKey::new(host, "replacement-session")])
                .await
                .unwrap()
                .contains(&crate::store::SessionKey::new(host, "replacement-session"))
        );
    }

    /// Runs [`watch`] beside a test as the serving loop does, until dropped.
    struct Watching(JoinHandle<()>);

    impl Drop for Watching {
        fn drop(&mut self) {
            self.0.abort();
        }
    }

    fn watching(harness: &Harness) -> Watching {
        let state = Arc::clone(&harness.state);
        Watching(tokio::spawn(async move { watch(&state).await }))
    }

    /// Consent and open a tunnel for `session` to a port that nothing needs to serve.
    async fn tunnel_to(harness: &Harness, session: &SessionKey) -> TunnelInfo {
        consent(harness, json!(true)).await;
        open_url(&harness.state, session, "http://localhost:5173/")
            .await
            .unwrap()
            .tunnel
    }

    /// Make one pass of [`watch`] and require it to leave the session's tunnel open.
    /// Called directly, because a watcher that has not run yet would keep it too.
    async fn assert_pass_keeps(harness: &Harness, session: &SessionKey, evidence: &str) {
        close_tunnels_of_gone_sessions(&harness.state).await;
        let kept = harness.state.tunnels.list(session);
        let [tunnel] = kept.as_slice() else {
            panic!("{evidence}: the tunnel must stay open: {kept:?}");
        };
        TcpStream::connect((Ipv4Addr::LOCALHOST, tunnel.local_port))
            .await
            .unwrap_or_else(|error| panic!("{evidence}: the port must stay open: {error}"));
    }

    /// Make one pass of [`watch`] and require it to close the session's tunnel and
    /// to wake the feed, as opening a tunnel and closing one by hand do.
    ///
    /// The host's last refresh must be over ([`Harness::refresh_to_completion`]), or
    /// its own wake could pass for the one that this looks for.
    async fn assert_pass_closes(harness: &Harness, session: &SessionKey, evidence: &str) {
        // The fixture's unscripted local host retries by itself and wakes the feed too.
        let local = rest_harness::local_id(&harness.store).await;
        harness
            .await_state(local, |state| {
                matches!(state, crate::manager::HostState::Unreachable { .. })
            })
            .await;
        let tunnel = harness.state.tunnels.list(session).pop().unwrap();
        let mut events = harness.manager.events().subscribe();
        events.borrow_and_update();
        close_tunnels_of_gone_sessions(&harness.state).await;
        assert!(
            harness.state.tunnels.list(session).is_empty(),
            "{evidence}: the tunnel must close"
        );
        assert!(events.has_changed().unwrap(), "{evidence}: the feed wakes");
        assert!(
            TcpStream::connect((Ipv4Addr::LOCALHOST, tunnel.local_port))
                .await
                .is_err(),
            "{evidence}: the port must close"
        );
    }

    /// Wait for a [`Watching`] to close every tunnel of the session. The list is read
    /// only after a wake of the feed.
    async fn await_closed(harness: &Harness, session: &SessionKey) {
        let mut events = harness.manager.events().subscribe();
        tokio::time::timeout(Duration::from_secs(10), async {
            while !harness.state.tunnels.list(session).is_empty() {
                events.changed().await.unwrap();
            }
        })
        .await
        .expect("the watcher closes the tunnel of a session that is gone");
    }

    /// A Delete can succeed on the host while its answer is lost with the
    /// connection. The session then disappears from the window, so nothing there
    /// could close the port that still listens on the Mac (R-05VEM).
    ///
    /// Specified: with the watcher running, a Delete that was sent and lost its
    /// connection reports a failure and closes no tunnel by itself, though it ends
    /// the relay that ran over that connection. The tunnel stays while the
    /// returned host still owes its list, and closes once a complete list without
    /// the session arrives.
    #[farhelm_testtrace::test]
    async fn a_lost_delete_answer_closes_the_tunnel_at_the_next_complete_list() {
        let (harness, host, mut reader, mut writer) = remote_peer().await;
        let _watching = watching(&harness);
        consent(&harness, json!(true)).await;
        let (opened, mut socket, _) = live_socket(&harness, &mut reader, &mut writer).await;
        let session = remote_key(&harness);
        let state = Arc::clone(&harness.state);
        let key = session.clone();
        let deleting = tokio::spawn(async move {
            crate::sessions::do_delete_session(
                &state,
                &key,
                farhelm_proto::DeleteGuard::Unconditional,
                crate::sessions::DeleteCaller::User {
                    force_damaged_records: false,
                },
                None,
            )
            .await
        });
        assert!(matches!(
            control(&mut reader).await,
            ControlMsg::DeleteSession { .. }
        ));
        harness.fleet.edit(host, |script| script.sessions.clear());
        let asked = harness.fleet.host_requests(host);
        let held = harness.fleet.hold_next_list(host);
        harness.fleet.kill_connection(host);
        assert!(deleting.await.unwrap().is_err(), "the answer was lost");
        let mut byte = [0];
        let ended = tokio::time::timeout(Duration::from_secs(10), socket.read(&mut byte))
            .await
            .expect("the relay ends with its connection");
        assert!(matches!(ended, Ok(0) | Err(_)), "{ended:?}");
        tokio::time::timeout(
            Duration::from_secs(10),
            harness.fleet.await_host_requests(host, asked + 1),
        )
        .await
        .expect("the returned host is asked for its list");
        assert_pass_keeps(&harness, &session, "a lost answer").await;

        held.send(()).unwrap();
        await_closed(&harness, &session).await;
        assert!(
            TcpStream::connect((Ipv4Addr::LOCALHOST, opened.tunnel.local_port))
                .await
                .is_err()
        );
    }

    /// Another client, or an agent on the host, can delete a session without this
    /// helm. Its tunnels must go as if the helm had deleted it, active streams
    /// included, or a page would go on talking to a program nobody lists.
    ///
    /// Specified: on a host with an identity and on one without, with the watcher
    /// running and the connection up throughout, a refresh whose complete list
    /// lacks the session ends the active relay on both sides and closes the port.
    #[farhelm_testtrace::test]
    async fn a_session_deleted_elsewhere_ends_its_tunnel_and_active_relay() {
        for identity in [Some("installation".to_string()), None] {
            let (harness, host, mut reader, mut writer) = remote_peer_with_identity(identity).await;
            let _watching = watching(&harness);
            consent(&harness, json!(true)).await;
            let (opened, mut socket, channel) =
                live_socket(&harness, &mut reader, &mut writer).await;
            harness.fleet.edit(host, |script| script.sessions.clear());
            harness.manager.refresh_now(host);
            assert_socket_closed(&mut socket).await;
            assert_eq!(
                control(&mut reader).await,
                ControlMsg::CloseTcpRelay { channel }
            );
            await_closed(&harness, &remote_key(&harness)).await;
            assert!(
                TcpStream::connect((Ipv4Addr::LOCALHOST, opened.tunnel.local_port))
                    .await
                    .is_err()
            );
        }
    }

    /// A missing row proves a deletion only in a complete list. Closing on anything
    /// less would cut off a page whose session still runs, for example each time a
    /// laptop loses its network.
    ///
    /// Specified: on a host with an identity and on one without, a session that is
    /// missing from a list cut at its cap keeps its tunnel, and so does one that was
    /// deleted while the host refuses its list or is down. The host's next complete
    /// list then closes the tunnel.
    #[farhelm_testtrace::test]
    async fn a_cut_or_failed_list_or_a_disconnect_keeps_the_tunnel() {
        use crate::manager::{HostState, RefreshHealth};

        #[derive(Clone, Copy, Debug)]
        enum Evidence {
            CutList,
            FailedRefresh,
            Disconnect,
        }
        for identity in [Some("installation".to_string()), None] {
            for evidence in [
                Evidence::CutList,
                Evidence::FailedRefresh,
                Evidence::Disconnect,
            ] {
                let case = format!("{evidence:?}, identity {identity:?}");
                let (harness, host) = remote(Arc::new(|_| Ok(())), identity.clone()).await;
                let session = remote_key(&harness);
                tunnel_to(&harness, &session).await;
                assert_pass_keeps(&harness, &session, "a listed session").await;

                harness.fleet.edit(host, |script| {
                    script.sessions.clear();
                    script.truncated = matches!(evidence, Evidence::CutList);
                    script.list_failure = matches!(evidence, Evidence::FailedRefresh);
                });
                match evidence {
                    Evidence::CutList => {
                        harness.refresh_to_completion(host).await;
                        assert!(harness.manager.status(host).unwrap().list_truncated);
                    }
                    Evidence::FailedRefresh => {
                        harness.refresh_to_completion(host).await;
                        assert!(matches!(
                            harness.manager.state(host),
                            Some(HostState::Connected {
                                last_refresh: RefreshHealth::Failed { .. },
                                ..
                            })
                        ));
                    }
                    Evidence::Disconnect => {
                        harness.fleet.take_down(host);
                        harness
                            .await_state(host, |state| {
                                matches!(state, HostState::Unreachable { .. })
                            })
                            .await;
                    }
                }
                assert_pass_keeps(&harness, &session, &case).await;

                harness.fleet.edit(host, |script| {
                    script.reachable = true;
                    script.truncated = false;
                    script.list_failure = false;
                });
                if let Evidence::Disconnect = evidence {
                    harness.manager.retry_now(host).await.unwrap();
                    harness.await_refreshed(host).await;
                }
                harness.refresh_to_completion(host).await;
                assert_pass_closes(&harness, &session, &case).await;
            }
        }
    }

    /// The helm keeps only so many of a host's sessions. Creating one more pushes
    /// the oldest out of what it holds, although the host's list was complete, so
    /// that session is missing here and still runs there.
    ///
    /// Specified: on a host with an identity and on one without, whose complete list
    /// fills the cap, the oldest session's tunnel survives a create that pushes the
    /// session out of the recorded list.
    #[farhelm_testtrace::test]
    async fn a_create_past_the_cap_keeps_the_tunnel_of_the_session_it_pushes_out() {
        for identity in [Some("installation".to_string()), None] {
            let (harness, host) = remote(Arc::new(|_| Ok(())), identity.clone()).await;
            let session = remote_key(&harness);
            harness.fleet.edit(host, |script| {
                script.sessions.extend(
                    (1..farhelm_proto::LIST_SESSIONS_CAP)
                        .map(|n| rest_harness::session(&format!("newer-{n:03}"), 2)),
                );
            });
            harness.refresh_to_completion(host).await;
            tunnel_to(&harness, &session).await;
            record(&harness, host, "created-now").await;

            let status = harness.manager.status(host).unwrap();
            assert!(
                status.list_complete,
                "premise: {identity:?}: a complete list"
            );
            let still_held = match &status.live_sessions {
                Some(live) => live.iter().any(|row| row.id == session.session_id),
                None => harness.store.has_cached_session(&session).await.unwrap(),
            };
            assert!(
                !still_held,
                "premise: {identity:?}: the oldest was pushed out"
            );
            assert_pass_keeps(&harness, &session, "a create past the cap").await;
        }
    }

    /// The helm publishes an empty list for a host without an identity as soon as
    /// it connects, before the host said anything, and a refresh that succeeded can
    /// still have been thrown away. Either could be misread as "the session is
    /// gone" on every reconnect.
    ///
    /// Specified: after such a host reconnects, its tunnel stays while the first
    /// list is held back, after that list failed, and after it was discarded because
    /// a session was recorded meanwhile. After the next complete list a pass closes it.
    #[farhelm_testtrace::test]
    async fn a_returned_host_without_an_identity_proves_nothing_before_a_complete_list() {
        use crate::manager::{HostState, RefreshHealth};

        #[derive(Clone, Copy, Debug)]
        enum FirstList {
            Held,
            Failed,
            Discarded,
        }
        for first in [FirstList::Held, FirstList::Failed, FirstList::Discarded] {
            let case = format!("first list {first:?}");
            let (harness, host) = remote(Arc::new(|_| Ok(())), None).await;
            let session = remote_key(&harness);
            tunnel_to(&harness, &session).await;
            harness.fleet.edit(host, |script| {
                script.sessions.clear();
                script.list_failure = matches!(first, FirstList::Failed);
            });
            let asked = harness.fleet.host_requests(host);
            let held = harness.fleet.hold_next_list(host);
            harness.fleet.kill_connection(host);
            tokio::time::timeout(
                Duration::from_secs(10),
                harness.fleet.await_host_requests(host, asked + 1),
            )
            .await
            .expect("the returned host is asked for its list");
            let returned = harness.manager.status(host).unwrap();
            assert!(
                returned.client.is_some()
                    && returned.live_sessions.is_some_and(|live| live.is_empty()),
                "premise: connected, with an empty list that the host never sent"
            );
            assert_pass_keeps(&harness, &session, &case).await;

            match first {
                FirstList::Held => held.send(()).unwrap(),
                FirstList::Failed => {
                    held.send(()).unwrap();
                    harness
                        .await_state(host, |state| {
                            matches!(
                                state,
                                HostState::Connected {
                                    last_refresh: RefreshHealth::Failed { .. },
                                    ..
                                }
                            )
                        })
                        .await;
                    assert_pass_keeps(&harness, &session, &case).await;
                    harness
                        .fleet
                        .edit(host, |script| script.list_failure = false);
                }
                FirstList::Discarded => {
                    record(&harness, host, "recorded-meanwhile").await;
                    // The next request's arrival proves that the first refresh is over.
                    let next = harness.fleet.hold_next_list(host);
                    harness.manager.refresh_now(host);
                    held.send(()).unwrap();
                    harness.fleet.await_host_requests(host, asked + 2).await;
                    let live = harness.manager.status(host).unwrap().live_sessions.unwrap();
                    assert_eq!(live.len(), 1, "premise: the first list was discarded");
                    assert_pass_keeps(&harness, &session, &case).await;
                    next.send(()).unwrap();
                }
            }
            harness.refresh_to_completion(host).await;
            assert_pass_closes(&harness, &session, &case).await;
        }
    }

    /// Record a session as a create's reply does, under the host's current connection.
    async fn record(harness: &Harness, host: HostId, id: &str) {
        let (claim, _) = crate::sessions::host_client(&harness.state, host)
            .await
            .unwrap();
        harness
            .manager
            .remember_session(
                &claim,
                &crate::store::CachedRow::new(host, rest_harness::session(id, 2)).unwrap(),
            )
            .await
            .unwrap();
    }

    /// A supervisor that starts to report an identity moves its sessions from the
    /// connection's memory to the durable cache. The tunnel of a session that is
    /// still there must not fall into the gap between the two.
    ///
    /// Specified: a host that reconnects and reports an identity for the first time
    /// keeps the tunnel of a session that its first list holds, and closes it when a
    /// later complete list does not.
    #[farhelm_testtrace::test]
    async fn a_first_identity_keeps_the_tunnel_of_a_listed_session() {
        let (harness, host) = remote(Arc::new(|_| Ok(())), None).await;
        let session = remote_key(&harness);
        tunnel_to(&harness, &session).await;
        let asked = harness.fleet.host_requests(host);
        harness
            .fleet
            .edit(host, |script| script.identity = Some("installation".into()));
        let held = harness.fleet.hold_next_list(host);
        harness.fleet.kill_connection(host);
        tokio::time::timeout(
            Duration::from_secs(10),
            harness.fleet.await_host_requests(host, asked + 1),
        )
        .await
        .expect("the returned host is asked for its list");
        assert_pass_keeps(&harness, &session, "before the first list").await;
        held.send(()).unwrap();
        harness.await_refreshed_as(host, "installation", 1).await;
        assert_pass_keeps(&harness, &session, "a first list with the session").await;

        harness.fleet.edit(host, |script| script.sessions.clear());
        harness.refresh_to_completion(host).await;
        assert_pass_closes(&harness, &session, "a later list without it").await;
    }

    /// Adopting a new installation empties the old one's cache at once. Until the
    /// new one has answered, that empty cache says nothing about any session.
    ///
    /// Specified: a tunnel survives the question about the changed identity and the
    /// adoption itself, and closes with the new installation's first complete list,
    /// which does not hold the old installation's session.
    #[farhelm_testtrace::test]
    async fn an_adopted_installations_first_list_closes_the_old_ones_tunnel() {
        let (harness, host) = remote(Arc::new(|_| Ok(())), Some("installation".into())).await;
        let session = remote_key(&harness);
        tunnel_to(&harness, &session).await;
        harness.fleet.edit(host, |script| {
            script.identity = Some("reinstalled".into());
            script.sessions = vec![rest_harness::session("other-session", 1)];
        });
        harness.fleet.kill_connection(host);
        harness
            .await_state(host, |state| {
                matches!(state, crate::manager::HostState::IdentityMismatch { .. })
            })
            .await;
        assert_pass_keeps(&harness, &session, "before the adoption").await;

        let asked = harness.fleet.host_requests(host);
        let held = harness.fleet.hold_next_list(host);
        harness.manager.adopt(host, "reinstalled").await.unwrap();
        tokio::time::timeout(
            Duration::from_secs(10),
            harness.fleet.await_host_requests(host, asked + 1),
        )
        .await
        .expect("the adopted installation is asked for its list");
        assert!(
            harness.store.complete_cache_lacks(&session).await.unwrap(),
            "premise: the emptied cache reads as a whole list without the session"
        );
        assert_pass_keeps(&harness, &session, "before the new list").await;
        held.send(()).unwrap();
        harness.await_refreshed_as(host, "reinstalled", 1).await;
        harness.refresh_to_completion(host).await;
        assert_pass_closes(&harness, &session, "the new list").await;
    }

    /// The user can open a tunnel right after creating a session, while the helm
    /// still waits for a list it asked for earlier. That list can't know the session.
    ///
    /// Specified: on a host with an identity and on one without, the tunnel of a
    /// session recorded while an older list was under way survives that list's arrival.
    #[farhelm_testtrace::test]
    async fn an_older_list_keeps_the_tunnel_of_a_session_created_meanwhile() {
        for identity in [Some("installation".to_string()), None] {
            let (harness, host) = remote(Arc::new(|_| Ok(())), identity).await;
            let asked = harness.fleet.host_requests(host);
            let held = harness.fleet.hold_next_list(host);
            harness.manager.refresh_now(host);
            harness.fleet.await_host_requests(host, asked + 1).await;
            record(&harness, host, "new-session").await;
            let session = SessionKey::new(host, "new-session");
            tunnel_to(&harness, &session).await;

            // The next request's arrival proves that the older list was handled.
            let _next = harness.fleet.hold_next_list(host);
            harness.manager.refresh_now(host);
            held.send(()).unwrap();
            harness.fleet.await_host_requests(host, asked + 2).await;
            assert_pass_keeps(&harness, &session, "an older list").await;
        }
    }

    /// Stop and Restart end and start the agent, not the session. The user's page,
    /// and the port it was opened on, must outlast both (R-C5RDQ).
    ///
    /// Specified: a complete list that shows the session ended, and a later one that
    /// shows it running again, both keep its tunnel.
    #[farhelm_testtrace::test]
    async fn stopping_and_restarting_the_agent_keeps_the_tunnel() {
        use farhelm_proto::SessionStatus;

        let (harness, host) = remote(Arc::new(|_| Ok(())), Some("installation".into())).await;
        let session = remote_key(&harness);
        tunnel_to(&harness, &session).await;
        for status in [
            SessionStatus::Exited { exit_code: Some(0) },
            SessionStatus::Running,
        ] {
            let shown = format!("{status:?}");
            harness
                .fleet
                .edit(host, |script| script.sessions[0].status = status);
            harness.refresh_to_completion(host).await;
            assert_pass_keeps(&harness, &session, &shown).await;
        }
    }

    /// R-71PG1's embedded-helm listener contract and triage outcome
    /// `tunnel-shadows-busy-wildcard-port.md` require address reuse off:
    /// macOS can otherwise shadow another program's wildcard listener.
    /// Linux rejects that shadowing either way, so read the socket option
    /// on the returned listener to catch a regression on both platforms,
    /// including a switch to the convenience bind that enables reuse.
    #[farhelm_testtrace::test]
    async fn tunnel_listener_binds_without_address_reuse() {
        use std::os::fd::AsRawFd;

        let listener = bind_listener(80).unwrap();
        let address = listener.local_addr().unwrap();
        assert!(
            address.is_ipv4(),
            "fixture must be an IPv4 listener: {address}"
        );
        assert_eq!(address.ip(), Ipv4Addr::LOCALHOST);
        let mut reuse: libc::c_int = -1;
        let mut length = std::mem::size_of_val(&reuse) as libc::socklen_t;
        // SAFETY: the listener owns a live socket throughout this call. Both
        // output pointers are writable for their declared sizes, and length
        // limits the kernel's option write to the integer's allocated storage.
        let result = unsafe {
            libc::getsockopt(
                listener.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_REUSEADDR,
                (&raw mut reuse).cast(),
                &raw mut length,
            )
        };
        assert_eq!(result, 0, "getsockopt: {}", std::io::Error::last_os_error());
        assert_eq!(length as usize, std::mem::size_of_val(&reuse));
        assert_eq!(reuse, 0, "tunnel listener must keep SO_REUSEADDR off");
    }

    /// An error returned by accept must leave the advertised port serving relays.
    /// The fixture injects one error without exhausting the process's descriptors.
    #[farhelm_testtrace::test]
    async fn tunnel_retries_accept_on_the_same_port() {
        let (harness, host, mut reader, _writer) = remote_peer().await;
        let session = remote_key(&harness);
        let (owner, _) = crate::sessions::route_active_session(&harness.state, &session)
            .await
            .unwrap();
        assert_eq!(owner.host, host);
        let listener = bind_listener(8080).unwrap();
        let address = listener.local_addr().unwrap();
        let (fault_seen, fault) = oneshot::channel();
        let mut fault_seen = Some(fault_seen);
        let (cancel, cancelled) = oneshot::channel();
        let task = tokio::spawn(accept_loop(
            Arc::downgrade(&harness.state),
            async move || {
                if let Some(seen) = fault_seen.take() {
                    let _ = seen.send(());
                    return Err(std::io::ErrorKind::ConnectionAborted.into());
                }
                listener.accept().await
            },
            session,
            owner,
            TunnelTarget {
                address: None,
                port: 8080,
            },
            cancelled,
        ));
        tokio::time::timeout(Duration::from_secs(10), fault)
            .await
            .expect("the accept operation was polled")
            .expect("the fixture returned its single error");
        let _socket = TcpStream::connect(address)
            .await
            .expect("the port stays bound");
        assert!(matches!(
            control(&mut reader).await,
            ControlMsg::BeginTcpRelay { port: 8080, .. }
        ));
        cancel.send(()).unwrap();
        tokio::time::timeout(Duration::from_secs(10), task)
            .await
            .expect("tunnel cancelled")
            .unwrap();
    }

    /// A tunnel never listens on the remote port number, even when it is free
    /// on the Mac (triage outcomes `tunnel-can-take-standalone-helm-port.md`
    /// and `tunnel-shadows-busy-wildcard-port.md`); manager destruction has no
    /// strong-state cycle and releases the listener.
    ///
    /// The remote port is freed right before the tunnel opens, which is the
    /// case where the old preference took it.
    #[farhelm_testtrace::test]
    async fn tunnel_takes_a_kernel_chosen_port_never_the_remote_one() {
        let (harness, _) = remote(Arc::new(|_| Ok(())), Some("installation".into())).await;
        consent(&harness, json!(true)).await;
        let reservation = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let remote_port = reservation.local_addr().unwrap().port();
        drop(reservation);
        let opened = open_url(
            &harness.state,
            &remote_key(&harness),
            &format!("http://localhost:{remote_port}/"),
        )
        .await
        .unwrap();
        assert_eq!(opened.tunnel.remote_port, remote_port);
        assert_ne!(opened.tunnel.local_port, remote_port);
        let port = opened.tunnel.local_port;
        assert_eq!(opened.url, format!("http://127.0.0.1:{port}/"));
        let weak = Arc::downgrade(&harness.state);
        drop(harness);
        assert!(
            weak.upgrade().is_none(),
            "accept task must not retain AppState"
        );
        // Rebinding observes actual listener release after async cancellation;
        // the bounded retry yields only, without inventing a readiness sleep.
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            loop {
                match TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await {
                    Ok(listener) => break listener,
                    Err(_) => tokio::task::yield_now().await,
                }
            }
        })
        .await
        .expect("Drop must release the listener");
    }

    /// A reconnect may change connection incarnation but never a known install or host.
    #[farhelm_testtrace::test]
    fn ownership_checks_preserve_identityless_recovery_without_retargeting() {
        let original = SessionClaim {
            host: 1,
            is_session_owned: false,
            entry_uuid: "00000000-0000-4000-8000-000000000001".into(),
            incarnation: 1,
            identity: Some("one".into()),
        };
        assert!(same_owner(
            &original,
            &SessionClaim {
                incarnation: 2,
                ..original.clone()
            }
        ));
        assert!(!same_owner(
            &original,
            &SessionClaim {
                identity: Some("two".into()),
                ..original.clone()
            }
        ));
        assert!(!same_owner(
            &original,
            &SessionClaim {
                identity: None,
                ..original.clone()
            }
        ));
        assert!(!same_owner(
            &original,
            &SessionClaim {
                host: 2,
                ..original.clone()
            }
        ));
        let unknown = SessionClaim {
            identity: None,
            ..original
        };
        assert!(same_owner(
            &unknown,
            &SessionClaim {
                incarnation: 2,
                ..unknown.clone()
            }
        ));
    }

    /// A retained listener must resolve the replacement client for each socket,
    /// including an identity-less host whose session ownership lives only in memory.
    #[farhelm_testtrace::test]
    async fn reconnect_uses_the_new_client_for_known_and_identityless_hosts() {
        for identity in [Some("installation".to_string()), None] {
            let (harness, host, mut reader, mut writer) = remote_peer_with_identity(identity).await;
            consent(&harness, json!(true)).await;
            let (opened, mut old_socket, _) = live_socket(&harness, &mut reader, &mut writer).await;
            harness.fleet.take_down(host);
            harness
                .await_state(host, |state| {
                    matches!(state, crate::manager::HostState::Unreachable { .. })
                })
                .await;
            assert_socket_closed(&mut old_socket).await;
            let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
            let peer = tokio::spawn(async move {
                let (read, write) = tokio::io::split(peer_side);
                let mut reader = FrameReader::new(read);
                let mut writer = FrameWriter::new(write);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                (reader, writer)
            });
            harness.fleet.edit(host, |script| {
                script.reachable = true;
                script.peer = Some(client_side);
            });
            harness.manager.retry_now(host).await.unwrap();
            harness.await_refreshed(host).await;
            let (mut new_reader, mut new_writer) = peer.await.unwrap();
            let reused = open_url(
                &harness.state,
                &remote_key(&harness),
                &format!("http://[::1]:{}/again", opened.tunnel.remote_port),
            )
            .await
            .unwrap();
            assert_eq!(reused.tunnel.id, opened.tunnel.id);
            let mut socket = TcpStream::connect((Ipv4Addr::LOCALHOST, opened.tunnel.local_port))
                .await
                .unwrap();
            let ControlMsg::BeginTcpRelay {
                req_id, channel, ..
            } = control(&mut new_reader).await
            else {
                panic!("replacement client must receive admission");
            };
            new_writer
                .write_control(&ControlMsg::TcpRelayStarted { req_id, channel })
                .await
                .unwrap();
            new_writer
                .write_frame(&Frame::data(channel, b"new".to_vec()))
                .await
                .unwrap();
            let mut bytes = [0; 3];
            tokio::time::timeout(
                std::time::Duration::from_secs(10),
                socket.read_exact(&mut bytes),
            )
            .await
            .unwrap()
            .unwrap();
            assert_eq!(&bytes, b"new");
            harness.state.tunnels.shutdown().await;
            assert_socket_closed(&mut socket).await;
        }
    }

    /// A failed persistence operation must not report success or revoke live resources.
    /// The old consent and actual byte stream survive until a later acknowledged write.
    #[farhelm_testtrace::test]
    async fn failed_consent_write_preserves_authorization_and_active_stream() {
        let (harness, _, mut reader, mut writer) = remote_peer().await;
        consent(&harness, json!(true)).await;
        let (opened, mut socket, channel) = live_socket(&harness, &mut reader, &mut writer).await;
        harness.store.connection_for_test().call("install preference refusal", |conn| {
            conn.execute_batch("CREATE TRIGGER refuse_consent BEFORE UPDATE OF tunnel_consent ON preferences BEGIN SELECT RAISE(ABORT, 'fixture consent refusal'); END;")?;
            Ok(())
        }).await.unwrap();
        let response = harness
            .router()
            .oneshot(request(
                Method::PUT,
                "/api/preferences",
                json!({"tunnel_consent":false}),
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            harness.store.preferences().await.unwrap().tunnel_consent,
            Some(true)
        );
        assert_eq!(
            harness.state.tunnels.list(&remote_key(&harness))[0].id,
            opened.tunnel.id
        );
        writer
            .write_frame(&Frame::data(channel, vec![9]))
            .await
            .unwrap();
        let mut byte = [0];
        tokio::time::timeout(
            std::time::Duration::from_secs(10),
            socket.read_exact(&mut byte),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(byte, [9]);
        harness
            .store
            .connection_for_test()
            .call("remove preference refusal", |conn| {
                conn.execute_batch("DROP TRIGGER refuse_consent;")?;
                Ok(())
            })
            .await
            .unwrap();
        consent(&harness, json!(false)).await;
        assert_socket_closed(&mut socket).await;
    }

    /// A create parked behind revocation must read consent after it acquires the gate.
    /// Otherwise it can publish a new listener using the authorization just revoked.
    #[farhelm_testtrace::test]
    async fn creation_waiting_on_mutation_gate_cannot_use_stale_consent() {
        use std::future::Future;
        let (harness, _) = remote(
            Arc::new(|_| panic!("revoked create must not open")),
            Some("installation".into()),
        )
        .await;
        consent(&harness, json!(true)).await;
        let gate = harness.state.tunnels.mutation.lock().await;
        let key = remote_key(&harness);
        let opening = open_url(&harness.state, &key, "http://localhost/");
        tokio::pin!(opening);
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(opening.as_mut().poll(&mut context).is_pending());
        harness
            .store
            .update_preferences(serde_json::from_value(json!({"tunnel_consent":false})).unwrap())
            .await
            .unwrap();
        drop(gate);
        let error = opening.await.err().unwrap();
        assert_eq!(crate::error_kind(&error), ErrorKind::Conflict);
        assert!(harness.state.tunnels.list(&remote_key(&harness)).is_empty());
    }

    /// Dropping the HTTP caller must not cancel a revocation already handed to
    /// its owned task. The admitted stream and host stay alive until that task
    /// crosses the gate, commits false and finishes its resource cleanup.
    #[farhelm_testtrace::test]
    async fn cancelled_consent_handler_still_commits_and_closes_active_relay() {
        use std::future::Future;
        let (harness, host, mut reader, mut writer) = remote_peer().await;
        consent(&harness, json!(true)).await;
        let (opened, mut socket, channel) = live_socket(&harness, &mut reader, &mut writer).await;

        let gate = harness.state.tunnels.mutation.lock().await;
        let mut caller = Box::pin(crate::preferences::put_preferences(
            State(Arc::clone(&harness.state)),
            axum::Json(serde_json::from_value(json!({"tunnel_consent":false})).unwrap()),
        ));
        // The handler has no await before spawning its consent transaction.
        // Its first Pending therefore means ownership has crossed to that task;
        // the gate prevents it from reaching persistence before cancellation.
        {
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            assert!(caller.as_mut().poll(&mut context).is_pending());
        }
        drop(caller);
        assert_eq!(
            harness.store.preferences().await.unwrap().tunnel_consent,
            Some(true)
        );
        assert_eq!(
            harness.state.tunnels.list(&remote_key(&harness))[0].id,
            opened.tunnel.id
        );
        writer
            .write_frame(&Frame::data(channel, vec![11]))
            .await
            .unwrap();
        let mut byte = [0];
        tokio::time::timeout(
            std::time::Duration::from_secs(10),
            socket.read_exact(&mut byte),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(byte, [11], "the held gate must preserve the actual stream");

        drop(gate);
        // EOF is the completion oracle: cleanup follows the successful write.
        assert_socket_closed(&mut socket).await;
        assert_eq!(
            harness.store.preferences().await.unwrap().tunnel_consent,
            Some(false)
        );
        assert!(harness.state.tunnels.list(&remote_key(&harness)).is_empty());
        assert_eq!(
            control(&mut reader).await,
            ControlMsg::CloseTcpRelay { channel }
        );
        assert!(matches!(
            harness.manager.status(host).unwrap().state,
            crate::manager::HostState::Connected { .. }
        ));
        assert!(
            TcpStream::connect((Ipv4Addr::LOCALHOST, opened.tunnel.local_port))
                .await
                .is_err()
        );
    }

    /// A grant from host A cannot become a tunnel to host B while creation
    /// waits behind consent serialization. Both connections remain alive;
    /// the refusal must follow the actual publication route, not host loss.
    #[farhelm_testtrace::test]
    async fn agent_origin_cannot_follow_session_reassignment_while_waiting_for_admission() {
        use std::future::Future;
        let opened = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observed = opened.clone();
        let (builder, first) = FleetBuilder::new()
            .await
            .link_opener(Arc::new(move |_| {
                observed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            }))
            .ssh(
                "first.example",
                HostScript {
                    identity: None,
                    sessions: vec![rest_harness::session("remote-session", 1)],
                    ..HostScript::default()
                },
            )
            .await;
        let (builder, second) = builder
            .ssh(
                "second.example",
                HostScript {
                    identity: None,
                    ..HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed(first).await;
        harness.await_refreshed(second).await;
        consent(&harness, json!(true)).await;
        let key = SessionKey::new(first, "remote-session");
        let (owner, client) = crate::sessions::route_session(&harness.state, &key)
            .await
            .unwrap();
        assert_eq!(owner.host, first);
        let origin = crate::agent_requests::AgentOrigin {
            agent_instance: None,
            generation: 0,
            host: first,
            connection: client.connection_id(),
        };
        assert!(
            crate::browser::tunnel_origin_matches(&harness.state, origin, &key)
                .await
                .unwrap()
        );

        let gate = harness.state.tunnels.mutation.lock().await;
        let mut opening = Box::pin(open_agent_url(
            &harness.state,
            origin,
            "remote-session",
            "http://localhost:5173/",
        ));
        {
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            assert!(opening.as_mut().poll(&mut context).is_pending());
        }
        let mut revisions = harness.manager.events().subscribe();
        harness.fleet.edit(first, |script| script.sessions.clear());
        harness.fleet.edit(second, |script| {
            script
                .sessions
                .push(rest_harness::session("remote-session", 2))
        });
        harness.manager.refresh_now(first);
        harness.manager.refresh_now(second);
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            loop {
                // Pair routing no longer lets the second host's presence prove the first
                // has withdrawn its own session. Establish both sides of the movement.
                let first_withdrawn = crate::sessions::route_session(&harness.state, &key)
                    .await
                    .is_err_and(|error| crate::error_kind(&error) == ErrorKind::NotFound);
                if first_withdrawn
                    && let Ok((claim, _)) = crate::sessions::route_session(
                        &harness.state,
                        &SessionKey::new(second, "remote-session"),
                    )
                    .await
                    && claim.host == second
                {
                    break;
                }
                revisions.changed().await.unwrap();
            }
        })
        .await
        .expect("the first entry must withdraw the suffix and the second must report it");
        assert!(
            crate::agent_requests::origin_is_live(&harness.state, origin),
            "the old connection must still be alive"
        );
        drop(gate);
        assert_eq!(
            crate::error_kind(
                &opening
                    .await
                    .err()
                    .expect("the old grant cannot authorize host B")
            ),
            ErrorKind::NotFound
        );
        assert!(harness.state.tunnels.list(&key).is_empty());
        assert_eq!(opened.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    /// Why: the user approves one agent's link. After a reconnect the same host
    /// entry can have another supervisor behind it (the user adopted it, or the
    /// host reports no identity), with a session of the same name that asked for
    /// nothing. Opening the tunnel anyway would spend the approval on it
    /// (R-GR4N4). So the helm compares connections, and refuses even when the
    /// same supervisor came back, as it does here. The test above never gets this far: there the
    /// host no longer lists the session, so it is refused before anyone compares
    /// connections.
    ///
    /// Specified: a request that waits for its turn while its host reconnects is
    /// refused as belonging to another connection, although the same host lists
    /// the same session again. No tunnel appears and no browser opens.
    #[farhelm_testtrace::test]
    async fn agent_origin_cannot_follow_a_reconnect_while_waiting_for_admission() {
        use std::future::Future;
        let opened = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observed = opened.clone();
        let (harness, host) = remote(
            Arc::new(move |_| {
                observed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            }),
            Some("installation".into()),
        )
        .await;
        consent(&harness, json!(true)).await;
        let key = SessionKey::new(host, "remote-session");
        let (_, client) = crate::sessions::route_session(&harness.state, &key)
            .await
            .unwrap();
        let origin = crate::agent_requests::AgentOrigin {
            agent_instance: None,
            generation: 0,
            host,
            connection: client.connection_id(),
        };

        let gate = harness.state.tunnels.mutation.lock().await;
        let mut opening = Box::pin(open_agent_url(
            &harness.state,
            origin,
            "remote-session",
            "http://localhost:5173/",
        ));
        {
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            assert!(opening.as_mut().poll(&mut context).is_pending());
        }
        let before = harness.manager.status(host).unwrap().incarnation;
        harness.fleet.kill_connection(host);
        harness.await_refreshed_after(host, before).await;
        let (owner, client) = crate::sessions::route_session(&harness.state, &key)
            .await
            .expect("premise: the session is listed again after the reconnect");
        assert_eq!(owner.host, host);
        assert_ne!(
            client.connection_id(),
            origin.connection,
            "premise: the host is on a new connection"
        );

        drop(gate);
        let error = opening
            .await
            .err()
            .expect("the approval is spent on the connection that asked");
        assert_eq!(crate::error_kind(&error), ErrorKind::Conflict);
        // Other refusals here are conflicts too, so the words tell which one this was.
        assert_eq!(
            error.to_string(),
            "the requesting session no longer belongs to this host connection; retry"
        );
        assert!(harness.state.tunnels.list(&key).is_empty());
        assert_eq!(opened.load(std::sync::atomic::Ordering::SeqCst), 0);
    }
}
