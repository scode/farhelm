//! A scripted fleet the REST tests stand the REAL serving path up on.
//!
//! Everything under test in `sessions.rs`, `uploads.rs`, `terminal.rs`,
//! `aggregate.rs`, and `hosts.rs` is
//! about what happens between a request and a host: the merged view, the
//! cursor, owner-lookup routing, the refusals. None of that is exercised by
//! calling a handler with a hand-made value, and all of it is exercised by
//! a real [`ConnectionManager`] over a real [`HelmStore`] with scripted
//! supervisors on the far end — which is what this module builds.
//!
//! ## The splice, and why it exists
//!
//! Two kinds of scripted host live here, and the second is the interesting
//! one.
//!
//! A **standalone** host answers its own handshake and serves a fixed
//! session list. That is enough for every test about the LIST: merging,
//! ordering, staleness, pagination, host management.
//!
//! A **spliced** host relays every message to a peer the test wrote itself,
//! EXCEPT `ListSessions`, which this module answers on that peer's behalf.
//! That exception is the whole trick. A connection manager refreshes its
//! cache on a cadence, so a test peer scripted to expect (say) a
//! `StopSession` would instead be handed the manager's housekeeping list
//! request and fall over — and every one of this crate's several dozen
//! REST tests scripts exactly that kind of one-shot exchange. Answering
//! `ListSessions` here keeps those peers written the way they read best
//! ("expect one request, reply once") while the manager underneath them
//! behaves exactly as it does in production. It also seeds the cache the
//! owner lookup routes through, which is what makes a spliced test's
//! session id routable at all.
//!
//! Connection setup is answered here for the same reason: browser
//! forwarding always, and credential file syncs unless the script sets
//! [`HostScript::peer_sees_credential_files`]. An ordinary SSH host's first
//! connect removes both of Farhelm's credential files (a NULL delivery
//! record says nothing about what the supervisor holds), so every spliced
//! SSH peer would otherwise be handed two `SyncCredentialFile` requests
//! before the one exchange it was written for. A test about the files
//! themselves opts in and answers them.
//!
//! A spliced peer's EXIT is deliberately not propagated: this module keeps
//! the manager-side connection open and goes on answering list requests
//! after the test's peer has finished its one exchange and returned. The
//! alternative — closing the manager's connection when the peer returns —
//! would flip the host out of `Connected` mid-test and turn every later
//! assertion in that test into a routing refusal.

use crate::AppState;
use crate::manager::{Cadence, ConnectionManager, HostState, HostTransport, RefreshHealth};
use crate::store::{HelmStore, HostId, HostRow};
use crate::transport::TransportConnection;
use farhelm_proto::io::{FrameReader, FrameWriter, parse_control};
use farhelm_proto::{ControlMsg, PROTOCOL_VERSION, RestartOffer, SessionInfo, SessionStatus};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, DuplexStream};
use tokio::sync::{broadcast, mpsc, watch};

/// How long a harness waits for a host to reach the state a test needs.
///
/// Generous rather than tight: these run alongside the rest of the crate's
/// suite on shared runners, and the failure this bound reports ("it never
/// got there") is not diagnosed any better by a shorter wait.
const SETTLE_TIMEOUT: Duration = Duration::from_secs(30);

/// Cadences for a REST test.
///
/// Two deliberate settings. The connect ladder is nearly instant, because
/// no test here is about retry timing — that is pinned on the virtual clock
/// in `manager.rs` — and a test that has to wait a real second for its
/// first connection is a test nobody runs. The refresh interval is an HOUR,
/// which given that the first refresh happens immediately on connect means
/// each connection refreshes exactly ONCE: the cache a test asserts against
/// is then the one its script produced, not whichever pass happened to land
/// last.
fn test_cadence() -> Cadence {
    Cadence {
        connect_backoff: vec![Duration::from_millis(10), Duration::from_millis(20)],
        reprobe: Duration::from_secs(3600),
        refresh: Duration::from_secs(3600),
        ..Cadence::default()
    }
}

/// A minimal session that round-trips — the filler every list-shaped test
/// needs and no test is about.
pub(crate) fn session(id: &str, created_at: i64) -> SessionInfo {
    SessionInfo {
        persistent_hook_setup: Default::default(),
        tracking_skip: None,
        terminal_missing: false,
        unsaved_conversation: None,
        launch_order: Default::default(),
        screen_yolo: false,
        permission_summary: None,
        claude_trust_prompt: false,
        unknown_authoritative: false,
        workspace_trust_prompt: false,
        agent_instance: None,
        restart_settling: false,
        has_background_work: false,
        background_work_unknown: false,
        agent_kind: farhelm_proto::AgentKind::Generic,
        id: id.to_string(),
        title: id.to_string(),
        created_at,
        last_activity_at: created_at,
        last_work_started_at: 0,
        creation_seq: None,
        cwd: format!("/{id}"),
        canonical_cwd: None,
        invocation: "agent".to_string(),
        launch: farhelm_proto::SessionLaunch::plain_command("agent"),
        status: SessionStatus::Running,
        annotation: None,
        restart_offer: RestartOffer::default(),
        tabs: Vec::new(),
        github_repo: None,
        working_copy: None,
        notifications: Vec::new(),
    }
}

/// What one scripted host does when dialed.
pub(crate) struct HostScript {
    /// `false` fails the DIAL itself — the host is down and no peer runs.
    pub(crate) reachable: bool,
    /// Model a supported session host by default, regardless of the test runner.
    pub(crate) claude_direct_supported: bool,
    pub(crate) protocol: u32,
    pub(crate) build: String,
    /// The identity the hello reports. `None` models a supervisor with
    /// none, which connects but caches nothing.
    pub(crate) identity: Option<String>,
    /// The scripted Tailscale pin is captured by each new dial just like peer identity.
    pub(crate) tailscale_peer: Option<crate::ssh::tailscale::TailscaleSshAccess>,
    /// The session list this host serves, whole, in one reply.
    pub(crate) sessions: Vec<SessionInfo>,
    /// The `truncated` flag that reply carries: the supervisor saying its
    /// list was cut at the wire's cap. A knob rather than a function of the
    /// list's length, because what the REST tests pin is the flag's journey
    /// to the reply body, not the supervisor's arithmetic.
    pub(crate) truncated: bool,
    /// Refuse the list instead of answering it, so that the refresh fails while
    /// the connection stays up.
    pub(crate) list_failure: bool,
    /// The `sealed` flag that reply carries: the supervisor saying a Delete
    /// sealed it (its environment's last session went), which the helm
    /// answers by destroying the environment.
    pub(crate) sealed: bool,
    /// A test-owned peer to splice this host's connection to (module
    /// docs). Taken on the first dial; a reconnect after that falls back to
    /// standalone behavior, which is the honest thing to do — the test's
    /// scripted exchange is spent.
    pub(crate) peer: Option<DuplexStream>,
    /// Whether a spliced `peer` receives the helm's `SyncCredentialFile`
    /// requests. `false` (the default) has the relay answer each as synced
    /// itself, as it does browser forwarding; see the module docs. Ignored
    /// without a `peer`: a standalone host always answers them.
    pub(crate) peer_sees_credential_files: bool,
    /// Fail the sign-in before the dial as SSH does once it has asked the
    /// user something, with this text as SSH's own output.
    pub(crate) sign_in_failure: Option<&'static str>,
    /// The TRANSPORT panics when this host is dialed — the stand-in for any
    /// bug that takes an actor's task down, which is what leaves an entry
    /// `retired`. There is no honest smaller stand-in, since a panic is
    /// exactly what an unexpected bug is.
    pub(crate) panic_on_dial: bool,
}

impl Default for HostScript {
    fn default() -> HostScript {
        HostScript {
            reachable: true,
            claude_direct_supported: true,
            protocol: PROTOCOL_VERSION,
            build: "peer-build".to_string(),
            identity: None,
            tailscale_peer: None,
            sessions: Vec::new(),
            truncated: false,
            list_failure: false,
            sealed: false,
            peer: None,
            peer_sees_credential_files: false,
            sign_in_failure: None,
            panic_on_dial: false,
        }
    }
}

/// The scripted transport: one [`HostScript`] per registry row.
pub(crate) struct ScriptedFleet {
    scripts: Mutex<HashMap<HostId, HostScript>>,
    /// Every dial, whole — which host, and the registry row it was pointed
    /// at.
    ///
    /// The ROW rather than a count, because several properties are only
    /// observable in what was dialed: that a retarget reached the transport
    /// rather than merely the registry, and that a host's
    /// `remote_farhelm`/`remote_state_dir` are handed to the thing that
    /// opens the connection rather than just recorded beside it. Both look
    /// identical in every API response if they are wrong.
    dials: Mutex<Vec<HostRow>>,
    release_gates: Mutex<HashMap<HostId, ReleaseGate>>,
    /// One kill channel PER HOST, not one for the whole fleet.
    ///
    /// Per-host because taking one host down must be observable as one host
    /// going down: a fleet-wide kill would bounce every other connection
    /// too, and a test asserting "only that host's rows went stale" would
    /// then be racing the others' reconnects rather than testing the merge.
    kills: Mutex<HashMap<HostId, broadcast::Sender<()>>>,
    /// Whether a host with no script of its own is DOWN rather than the
    /// ordinary reachable default — see [`Self::take_down_next_host`].
    unknown_hosts_are_down: std::sync::atomic::AtomicBool,
    /// Shared with every running peer: the list barrier and the request
    /// counter (see [`ListGate`]).
    gate: Arc<ListGate>,
}

/// Pause one master release and expose the route passed to the transport, independently of the current registry.
struct ReleaseGate {
    reached: tokio::sync::oneshot::Sender<HostRow>,
    proceed: tokio::sync::oneshot::Receiver<()>,
}

/// What a test can do to a scripted host's LIST replies from outside.
///
/// Separate from [`ScriptedFleet`] and `Arc`-shared because the peers need
/// it: the transport hands out `&self`, so a spawned peer cannot borrow the
/// fleet, and cloning one small shared thing is cleaner than teaching the
/// transport to hand out a `Weak`.
struct ListGate {
    /// A gate the NEXT list reply for a host must wait on — see
    /// [`ScriptedFleet::hold_next_list`].
    holds: Mutex<HashMap<HostId, tokio::sync::oneshot::Receiver<()>>>,
    /// How many `ListSessions` requests every host has received, so a test
    /// can wait for a refresh to have STARTED rather than sleep and hope.
    requests: watch::Sender<usize>,
    /// The same count, PER HOST — what a test needs to reason about one
    /// host's refresh loop while other hosts are also connected. The
    /// fleet-wide counter above cannot distinguish "this host refreshed
    /// again" from "some other host did", which is the difference between a
    /// deterministic barrier and a coincidence.
    per_host: watch::Sender<HashMap<HostId, usize>>,
    /// What each host's list currently contains, mirrored out of the
    /// scripts so a running peer can read it.
    ///
    /// LIVE rather than a snapshot taken when the connection was dialed: a
    /// host whose sessions never changed for the life of a connection
    /// cannot model the ordinary case where one appears, so a test that
    /// creates a session and then expects the host to report it had no way
    /// to say so. Each reply is built when its REQUEST arrives, which is
    /// what lets a held reply be genuinely stale relative to whatever
    /// happened while it was held.
    lists: Mutex<HashMap<HostId, Arc<ScriptedList>>>,
}

/// What one host's `SessionList` reply is built from: the rows and the
/// flags, mirrored out of its [`HostScript`] together so an edit to
/// either lands on the running peer at the same moment.
struct ScriptedList {
    sessions: Vec<SessionInfo>,
    truncated: bool,
    failure: bool,
    sealed: bool,
}

impl ScriptedList {
    fn of(script: &HostScript) -> Arc<ScriptedList> {
        Arc::new(ScriptedList {
            sessions: script.sessions.clone(),
            truncated: script.truncated,
            failure: script.list_failure,
            sealed: script.sealed,
        })
    }
}

impl ScriptedFleet {
    fn new() -> Arc<ScriptedFleet> {
        Arc::new(ScriptedFleet {
            scripts: Mutex::new(HashMap::new()),
            dials: Mutex::new(Vec::new()),
            release_gates: Mutex::new(HashMap::new()),
            kills: Mutex::new(HashMap::new()),
            unknown_hosts_are_down: std::sync::atomic::AtomicBool::new(false),
            gate: Arc::new(ListGate {
                holds: Mutex::new(HashMap::new()),
                requests: watch::Sender::new(0),
                per_host: watch::Sender::new(HashMap::new()),
                lists: Mutex::new(HashMap::new()),
            }),
        })
    }

    /// This host's kill channel, created on first use — which happens
    /// either when it is dialed or when a test kills it, whichever comes
    /// first.
    fn kill_channel(&self, host: HostId) -> broadcast::Sender<()> {
        self.kills
            .lock()
            .expect("kill mutex")
            .entry(host)
            .or_insert_with(|| broadcast::channel(8).0)
            .clone()
    }

    /// Make this host's NEXT list reply wait until the returned sender is
    /// used (or dropped).
    ///
    /// The barrier a refresh-versus-create race needs: it lets a test hold a
    /// drain that has already STARTED — so the reply it eventually gives
    /// genuinely predates whatever happened in between — instead of
    /// approximating that with a sleep, which is how a race test becomes a
    /// flake.
    pub(crate) fn hold_next_list(&self, host: HostId) -> tokio::sync::oneshot::Sender<()> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.gate.holds.lock().expect("hold mutex").insert(host, rx);
        tx
    }

    /// Wait until at least `n` list requests have been received across the
    /// fleet.
    pub(crate) async fn await_list_requests(&self, n: usize) {
        let mut rx = self.gate.requests.subscribe();
        let _ = rx.wait_for(|seen| *seen >= n).await;
    }

    /// How many `ListSessions` requests THIS host has received so far.
    ///
    /// Per-host rather than fleet-wide, and that is what makes it usable as a
    /// BARRIER: a test asserting that something did not happen during one
    /// host's refresh has to be able to tell that host's next request from
    /// some other host's, which the fleet-wide counter above cannot do. See
    /// [`Harness::refresh_to_completion`].
    pub(crate) fn host_requests(&self, host: HostId) -> usize {
        self.gate.per_host.borrow().get(&host).copied().unwrap_or(0)
    }

    /// Wait until `host` has claimed its hold for at least `n` list requests.
    ///
    /// This is a drain-start boundary, not proof that its reply was applied.
    /// Observers may arm a successor hold after it returns without replacing
    /// the hold belonging to the request they just observed.
    pub(crate) async fn await_host_requests(&self, host: HostId, n: usize) {
        let mut rx = self.gate.per_host.subscribe();
        let _ = rx
            .wait_for(|seen| seen.get(&host).copied().unwrap_or(0) >= n)
            .await;
    }

    /// How many times `host` has been dialed.
    pub(crate) fn dials(&self, host: HostId) -> usize {
        self.dialed_rows(host).len()
    }

    /// Every registry row `host` was dialed with, in order.
    pub(crate) fn dialed_rows(&self, host: HostId) -> Vec<HostRow> {
        self.dials
            .lock()
            .expect("dial log mutex")
            .iter()
            .filter(|row| row.id == host)
            .cloned()
            .collect()
    }

    /// Receive the route's saved row when release begins, then let it complete.
    pub(crate) fn hold_next_release(
        &self,
        host: HostId,
    ) -> (
        tokio::sync::oneshot::Receiver<HostRow>,
        tokio::sync::oneshot::Sender<()>,
    ) {
        let (reached, observation) = tokio::sync::oneshot::channel();
        let (release, proceed) = tokio::sync::oneshot::channel();
        self.release_gates
            .lock()
            .unwrap()
            .insert(host, ReleaseGate { reached, proceed });
        (observation, release)
    }

    /// Change a host's script in place — what the far side "becoming"
    /// something else looks like: a supervisor upgraded past this helm's
    /// protocol, a machine reinstalled under a new identity, a host
    /// switched off.
    ///
    /// Takes effect on the NEXT connection, since a hello is exchanged
    /// once; pair it with [`Self::kill_connection`] to make the change
    /// land now.
    pub(crate) fn edit(&self, host: HostId, edit: impl FnOnce(&mut HostScript)) {
        let mut scripts = self.scripts.lock().expect("script mutex");
        let script = scripts.entry(host).or_default();
        edit(script);
        // Mirrored out so running peers see it: a script edit that only
        // took effect on the NEXT connection could not model a session
        // appearing on a host that is already up.
        self.gate
            .lists
            .lock()
            .expect("list mutex")
            .insert(host, ScriptedList::of(script));
    }

    /// Drop this host's live connection — the helm sees EOF, exactly as
    /// when a supervisor is killed or an ssh channel dies. The next dial
    /// picks up whatever [`Self::edit`] has since changed.
    pub(crate) fn kill_connection(&self, host: HostId) {
        let _ = self.kill_channel(host).send(());
    }

    /// Make `host` unreachable and drop its connection, so it enters the
    /// reconnect path and stays there — the "someone switched that machine
    /// off" move.
    pub(crate) fn take_down(&self, host: HostId) {
        self.edit(host, |script| script.reachable = false);
        self.kill_connection(host);
    }

    /// Script the NEXT host to be dialed as unreachable, before its id
    /// exists.
    ///
    /// A test that registers a host through `POST /api/hosts` cannot script
    /// it first: the id is minted by the request. Taking it down afterwards
    /// is a different scenario — the host connected and then went away —
    /// and specifically not the one "add always registers" is about, which
    /// is a machine that is switched off at the moment it is added. Any id
    /// with no script yet answers from `HostScript::default()`, so this
    /// simply makes that default unreachable for ids not yet seen.
    pub(crate) fn take_down_next_host(&self) {
        self.unknown_hosts_are_down
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

impl HostTransport for ScriptedFleet {
    fn sign_in<'a>(
        &'a self,
        host: &'a HostRow,
        _deadline: Duration,
        _startup: bool,
        _on_question: &'a mut (dyn FnMut(bool) + Send),
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
        let printed = self
            .scripts
            .lock()
            .expect("script mutex")
            .get(&host.id)
            .and_then(|script| script.sign_in_failure);
        Box::pin(std::future::ready(match printed {
            Some(printed) => Err(
                anyhow::Error::new(crate::ssh_sign_in::SignInNeeded).context(
                    crate::diagnostic::CommandFailure::reason("SSH sign-in", true, printed),
                ),
            ),
            None => Ok(()),
        }))
    }

    fn release_shared_connections<'a>(
        &'a self,
        host: &'a HostRow,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        let gate = self.release_gates.lock().unwrap().remove(&host.id);
        Box::pin(async move {
            if let Some(gate) = gate {
                let _ = gate.reached.send(host.clone());
                let _ = gate.proceed.await;
            }
        })
    }

    fn connect<'a>(
        &'a self,
        host: &'a HostRow,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>> {
        let id = host.id;
        Box::pin(async move {
            self.dials
                .lock()
                .expect("dial log mutex")
                .push(host.clone());
            let (behavior, peer, tailscale_peer, peer_sees_credential_files) = {
                let mut scripts = self.scripts.lock().expect("script mutex");
                let unknown_is_down = self
                    .unknown_hosts_are_down
                    .load(std::sync::atomic::Ordering::Relaxed);
                let script = scripts.entry(id).or_insert_with(|| HostScript {
                    reachable: !unknown_is_down,
                    ..HostScript::default()
                });
                // Panicked with NO lock held below: the guard is dropped
                // with this block, so a scripted panic cannot poison a mutex
                // the rest of the fixture still needs.
                let panic_on_dial = script.panic_on_dial;
                if panic_on_dial {
                    drop(scripts);
                    panic!("scripted panic dialing host {id}");
                }
                if !script.reachable {
                    anyhow::bail!("scripted host {id} is down");
                }
                self.gate
                    .lists
                    .lock()
                    .expect("list mutex")
                    .entry(id)
                    .or_insert_with(|| ScriptedList::of(script));
                (
                    PeerBehavior {
                        protocol: script.protocol,
                        claude_direct_supported: script.claude_direct_supported,
                        build: script.build.clone(),
                        identity: script.identity.clone(),
                    },
                    script.peer.take(),
                    script.tailscale_peer.clone(),
                    script.peer_sees_credential_files,
                )
            };
            let (ours, theirs) = tokio::io::duplex(256 * 1024);
            let kill = self.kill_channel(id).subscribe();
            let gate = Arc::clone(&self.gate);
            // Standalone, or spliced to the test's own peer — see the
            // module docs for what the splice buys.
            tokio::spawn(async move {
                match peer {
                    None => run_standalone(theirs, behavior, gate, id, kill).await,
                    Some(peer) => {
                        run_spliced(
                            theirs,
                            behavior,
                            peer,
                            peer_sees_credential_files,
                            gate,
                            id,
                            kill,
                        )
                        .await
                    }
                }
            });
            let (r, w) = tokio::io::split(ours);
            let mut connection = TransportConnection::plain((
                Box::new(r) as Box<dyn AsyncRead + Send + Unpin>,
                Box::new(w) as Box<dyn AsyncWrite + Send + Unpin>,
            ));
            if host.tailscale {
                connection.tailscale_peer = tailscale_peer.map(Box::new);
            }
            Ok(connection)
        })
    }
}

/// The parts of a [`HostScript`] a running peer needs — everything except
/// the spliced stream, which is moved separately because it is not
/// clonable.
#[derive(Clone)]
struct PeerBehavior {
    protocol: u32,
    claude_direct_supported: bool,
    build: String,
    identity: Option<String>,
}

impl PeerBehavior {
    fn hello(&self) -> ControlMsg {
        ControlMsg::Hello {
            database_schema: None,
            protocol_version: self.protocol,
            build_version: self.build.clone(),
            role: "supervisor".to_string(),
            host_identity: self.identity.clone(),
            auth: None,
            helm: None,
            helm_owner_refusal: None,
            claude_direct_supported: self.claude_direct_supported,
        }
    }

    /// This host's whole session list, exactly as a real supervisor
    /// answers, or its refusal ([`HostScript::list_failure`]): one reply, cut
    /// only when the script says so ([`HostScript::truncated`]). How the drain
    /// treats the cap is pinned in `manager.rs` against a scripted peer.
    fn list_reply(&self, gate: &ListGate, host: HostId, req_id: u64) -> ControlMsg {
        let list = gate.lists.lock().expect("list mutex").get(&host).cloned();
        if list.as_ref().is_some_and(|l| l.failure) {
            return ControlMsg::Error {
                req_id,
                kind: farhelm_proto::ErrorKind::Internal,
                message: "the fixture refuses its session list".into(),
                create_unaccepted: false,
                lasting_refusal: false,
            };
        }
        ControlMsg::SessionList {
            sealed: list.as_ref().is_some_and(|l| l.sealed),
            req_id,
            sessions: list
                .as_ref()
                .map(|l| l.sessions.clone())
                .unwrap_or_default(),
            truncated: list.is_some_and(|l| l.truncated),
        }
    }
}

/// A whole scripted supervisor: hello, then a fixed list forever.
///
/// Writes its hello WITHOUT waiting for the helm's, matching the protocol's
/// crossing-hellos rule — a peer that waited would deadlock against a helm
/// that is also waiting.
impl ListGate {
    /// Record that a list request arrived, and hand back this host's
    /// barrier if a test armed one.
    ///
    /// Returns the gate rather than awaiting it, because the caller decides
    /// where the waiting may safely happen. In the spliced peer it may not
    /// happen inline: that task is the only reader of the helm-to-peer
    /// direction, so a held list reply would also hold up the CREATE the
    /// test is about to make, and the barrier would deadlock the very race
    /// it exists to stage.
    fn admit(&self, host: HostId) -> Option<tokio::sync::oneshot::Receiver<()>> {
        // Publish arrival only after claiming its hold. An observer may arm
        // the successor as soon as the counter advances; it must not replace
        // a hold this request still needs to remove.
        let held = self.holds.lock().expect("hold mutex").remove(&host);
        self.requests.send_modify(|seen| *seen += 1);
        self.per_host
            .send_modify(|seen| *seen.entry(host).or_insert(0) += 1);
        held
    }
}

async fn run_standalone(
    io: DuplexStream,
    behavior: PeerBehavior,
    gate: Arc<ListGate>,
    host: HostId,
    mut kill: broadcast::Receiver<()>,
) {
    let (r, w) = tokio::io::split(io);
    let mut reader = FrameReader::new(r);
    let mut writer = FrameWriter::new(w);
    if writer.write_control(&behavior.hello()).await.is_err() {
        return;
    }
    loop {
        let frame = tokio::select! {
            _ = kill.recv() => return,
            frame = reader.read_frame() => frame,
        };
        let Ok(Some(frame)) = frame else { return };
        let Ok(msg) = parse_control(&frame) else {
            continue;
        };
        if let ControlMsg::SetBrowserForwarding { req_id, .. } = msg {
            // Placement is connection setup, not a session operation. Scripted peers
            // must acknowledge it before the manager starts their list/REST exchange.
            if writer
                .write_control(&ControlMsg::BrowserForwardingSet { req_id })
                .await
                .is_err()
            {
                return;
            }
            continue;
        }
        if let ControlMsg::SyncCredentialFile { req_id, .. } = msg {
            // An ordinary SSH host's credential files arrive on its first
            // connect (removals, when nothing is chosen), on later connects
            // whose choices changed, and on every save. A host that ignored
            // them would hold its connect and each save's reply, so a
            // standalone host accepts them as installed; a test about the files
            // themselves splices its own peer and sees each request.
            if writer
                .write_control(&ControlMsg::CredentialFileSynced { req_id })
                .await
                .is_err()
            {
                return;
            }
            continue;
        }
        let ControlMsg::ListSessions { req_id, .. } = msg else {
            // Everything else is ignored rather than refused: a standalone
            // host exists to be listed, and a test that needs a session
            // operation answered splices its own peer instead.
            continue;
        };
        if let Some(held) = gate.admit(host) {
            // Standalone peers serve nothing but lists, so waiting inline
            // holds up nothing else.
            let _ = held.await;
        }
        if writer
            .write_control(&behavior.list_reply(&gate, host, req_id))
            .await
            .is_err()
        {
            return;
        }
    }
}

/// Relay the helm's connection to a test's peer, answering `ListSessions`
/// here instead of forwarding it (module docs).
///
/// The manager-side writer is owned by ONE task fed through a channel:
/// both the list answers and the peer's own replies have to reach it, and
/// two writers on one half would interleave partial frames.
async fn run_spliced(
    io: DuplexStream,
    behavior: PeerBehavior,
    peer: DuplexStream,
    peer_sees_credential_files: bool,
    gate: Arc<ListGate>,
    host: HostId,
    mut kill: broadcast::Receiver<()>,
) {
    let (helm_r, helm_w) = tokio::io::split(io);
    let (peer_r, peer_w) = tokio::io::split(peer);
    let (to_helm, mut outbound) = mpsc::channel::<farhelm_proto::Frame>(64);

    let writer_task = tokio::spawn(async move {
        let mut writer = FrameWriter::new(helm_w);
        while let Some(frame) = outbound.recv().await {
            if writer.write_frame(&frame).await.is_err() {
                return;
            }
        }
    });

    // Peer → helm, verbatim except for the hello's identity (see
    // `identified_hello`). Ends when the test's peer finishes its exchange;
    // the manager-side connection deliberately stays open (module docs), so
    // this task simply returns and the one below carries on.
    let upstream = tokio::spawn({
        let to_helm = to_helm.clone();
        let behavior = behavior.clone();
        async move {
            let mut reader = FrameReader::new(peer_r);
            while let Ok(Some(frame)) = reader.read_frame().await {
                let frame = identified_hello(frame, &behavior);
                if to_helm.send(frame).await.is_err() {
                    return;
                }
            }
        }
    });

    // Helm → peer, minus the list requests this harness answers itself.
    let downstream = async {
        let mut reader = FrameReader::new(helm_r);
        let mut writer = FrameWriter::new(peer_w);
        while let Ok(Some(frame)) = reader.read_frame().await {
            if let Ok(ControlMsg::SetBrowserForwarding { req_id, .. }) = parse_control(&frame) {
                // Keep the test's operation-specific peer independent of connection
                // setup, just as this relay already owns the periodic list replies.
                if to_helm
                    .send(farhelm_proto::Frame::control(
                        &ControlMsg::BrowserForwardingSet { req_id },
                    ))
                    .await
                    .is_err()
                {
                    return;
                }
                continue;
            }
            if !peer_sees_credential_files
                && let Ok(ControlMsg::SyncCredentialFile { req_id, .. }) = parse_control(&frame)
            {
                // Connection setup for an ordinary SSH host (module docs),
                // which a test peer written for one exchange must not see.
                if to_helm
                    .send(farhelm_proto::Frame::control(
                        &ControlMsg::CredentialFileSynced { req_id },
                    ))
                    .await
                    .is_err()
                {
                    return;
                }
                continue;
            }
            if let Ok(ControlMsg::ListSessions { req_id, .. }) = parse_control(&frame) {
                // Built when the REQUEST arrives, not when the reply is
                // sent: that is what makes a held reply genuinely describe
                // the world as it was before the barrier was released.
                let reply =
                    farhelm_proto::Frame::control(&behavior.list_reply(&gate, host, req_id));
                match gate.admit(host) {
                    // Held: answered from a task of its own so this relay
                    // keeps carrying everything else (see `ListGate::admit`).
                    Some(held) => {
                        let to_helm = to_helm.clone();
                        tokio::spawn(async move {
                            let _ = held.await;
                            let _ = to_helm.send(reply).await;
                        });
                    }
                    None if to_helm.send(reply).await.is_err() => return,
                    None => {}
                }
                continue;
            }
            if writer.write_frame(&frame).await.is_err() {
                return;
            }
        }
    };

    tokio::select! {
        _ = kill.recv() => {}
        _ = downstream => {}
    }
    upstream.abort();
    writer_task.abort();
}

/// Give a spliced peer's hello the host identity it did not report.
///
/// The one place this harness rewrites what a test's peer said, and it
/// earns the exception. Test peers complete their handshake with
/// `io::handshake`, which has no identity parameter at all, so every one of
/// them reports `None` — and a supervisor reporting no identity connects
/// but writes NO cache, since the cache's identity binding has nothing to
/// bind to. That is correct production behavior and exactly wrong for a
/// fixture: the session those tests operate on would never reach the cache,
/// so owner-lookup routing would 404 every single one of them. A real M6
/// supervisor always mints an identity, so injecting one here makes the
/// spliced peer MORE faithful, not less.
///
/// Supply the scripted platform along with the scripted identity.
/// Anything that is not a hello, and a hello that already carries an
/// identity, passes through untouched.
fn identified_hello(frame: farhelm_proto::Frame, behavior: &PeerBehavior) -> farhelm_proto::Frame {
    let Some(identity) = behavior.identity.as_ref() else {
        return frame;
    };
    match parse_control(&frame) {
        Ok(ControlMsg::Hello {
            protocol_version,
            build_version,
            role,
            host_identity: None,
            auth: None,
            database_schema,
            helm,
            helm_owner_refusal,
            ..
        }) => farhelm_proto::Frame::control(&ControlMsg::Hello {
            database_schema,
            protocol_version,
            build_version,
            role,
            host_identity: Some(identity.clone()),
            auth: None,
            helm,
            helm_owner_refusal,
            claude_direct_supported: behavior.claude_direct_supported,
        }),
        _ => frame,
    }
}

/// A running scripted fleet plus the real router over it.
///
/// FIELD ORDER IS DROP ORDER, and it is load-bearing here: struct fields
/// drop in DECLARATION order, so the temp directory has to come LAST or it
/// is deleted out from under a store and a manager that are still using it
/// (an earlier version declared it first, with a comment claiming the
/// opposite). `served` precedes the rest for the same reason in the other
/// direction: the listeners it holds must stop before the state they serve
/// goes away.
pub(crate) struct Harness {
    /// Guards for every loopback server [`Self::serve`] started, aborted
    /// when this harness drops.
    served: Vec<ServerGuard>,
    pub(crate) store: HelmStore,
    pub(crate) manager: Arc<ConnectionManager>,
    pub(crate) fleet: Arc<ScriptedFleet>,
    pub(crate) state: Arc<AppState>,
    port: u16,
    /// Declared LAST so it is dropped last — see this struct's own docs.
    _dir: tempfile::TempDir,
}

/// An axum server aborted when dropped.
///
/// `axum::serve` never returns on its own, so a spawned one outlives the
/// test that started it — holding a loopback port and, through the router,
/// a whole fleet of connection actors — for the rest of the test BINARY.
/// Drop-based rather than an explicit teardown because a test that fails an
/// assertion never reaches an explicit anything, which is exactly when a
/// leaked server does the most damage.
struct ServerGuard(tokio::task::JoinHandle<()>);

impl Drop for ServerGuard {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Apply the harness's real persisted device credential to every request.
///
/// This is deliberately outside the production router. Tests still traverse
/// the real auth middleware and storage lookup, but the hundreds of fixtures
/// whose subject is a handler do not each repeat exchange ceremony. Both
/// explicit transports are supplied because a raw WebSocket upgrade does not
/// use the REST authorization header.
fn authenticated_router(router: axum::Router, secret: String) -> axum::Router {
    let authorization = axum::http::HeaderValue::from_str(&format!("Bearer {secret}"))
        .expect("the harness secret is an Authorization value");
    let protocols = axum::http::HeaderValue::from_str(&format!(
        "{}, farhelm-device-{secret}",
        crate::auth::WS_PROTOCOL
    ))
    .expect("the harness secret is a WebSocket protocol value");
    router.layer(axum::middleware::from_fn(
        move |mut request: axum::extract::Request, next: axum::middleware::Next| {
            let authorization = authorization.clone();
            let protocols = protocols.clone();
            async move {
                request
                    .headers_mut()
                    .insert(axum::http::header::AUTHORIZATION, authorization);
                request
                    .headers_mut()
                    .insert(axum::http::header::SEC_WEBSOCKET_PROTOCOL, protocols);
                next.run(request).await
            }
        },
    ))
}

impl Harness {
    /// Build an expected public reference from the fixture's explicit host ownership.
    ///
    /// This deliberately uses plain formatting rather than the production projection:
    /// a projection bug must change the actual response without changing its oracle.
    /// Capture this value before removing a host; a later entry has a different UUID.
    pub(crate) fn session_ref(&self, host: HostId, bare: &str) -> String {
        let status = self
            .manager
            .status(host)
            .expect("the fixture host has an actor");
        format!("{}:{bare}", status.entry_uuid)
    }

    /// Qualify an already encoded session route while preserving its operation and query.
    ///
    /// Only the entry prefix is added. The supervisor's encoded session segment and
    /// everything after it remain byte-for-byte fixture input, including escaped colons.
    /// Callers still use the raw HTTP helpers to exercise malformed or bare references.
    pub(crate) fn session_uri(&self, host: HostId, uri: &str) -> String {
        let suffix = uri.strip_prefix("/api/sessions/").expect("a session route");
        assert!(!suffix.is_empty(), "a session route has an id segment");
        format!("/api/sessions/{}", self.session_ref(host, suffix))
    }

    /// The reserved local entry is the only implicit owner a fixture may select.
    /// Remote fixtures must name their host explicitly, even when bare IDs are unique.
    pub(crate) fn local_session_ref(&self, bare: &str) -> String {
        let local = self
            .manager
            .snapshots()
            .into_iter()
            .find(|host| host.kind == crate::store::HostKind::Local)
            .expect("the reserved local actor exists")
            .id;
        self.session_ref(local, bare)
    }

    /// Build a local session route without changing the fixture's encoded suffix.
    pub(crate) fn local_session_uri(&self, uri: &str) -> String {
        let suffix = uri.strip_prefix("/api/sessions/").expect("a session route");
        assert!(!suffix.is_empty(), "a session route has an id segment");
        format!("/api/sessions/{}", self.local_session_ref(suffix))
    }

    /// The real router, middleware and all — what `tower::ServiceExt::oneshot`
    /// drives.
    pub(crate) fn router(&self) -> axum::Router {
        authenticated_router(
            crate::build_router(Arc::clone(&self.state), self.port),
            self.device_secret(),
        )
    }

    /// A device credential the current `state` accepts, minted on each call.
    ///
    /// Minted rather than stored because credentials live only in the
    /// `AuthState` that minted them, and tests replace `state` (a restart,
    /// an injected provisioning service): a stored secret
    /// from the old state would be refused with 401 by the new one.
    fn device_secret(&self) -> String {
        self.state
            .auth
            .mint_device()
            .expect("mint the harness device credential")
    }

    /// The real router without the harness's synthetic device secret.
    pub(crate) fn unauthenticated_router(&self) -> axum::Router {
        crate::build_router(Arc::clone(&self.state), self.port)
    }

    /// Serve the real router on a loopback port, for the tests that need a
    /// genuine byte stream (every WebSocket one).
    ///
    /// Takes `&mut self` so the server's guard is RETAINED by the harness:
    /// the returned address is only useful while the harness is alive, and
    /// tying the two together is what stops a test from leaking a listener
    /// and its actors past its own end.
    pub(crate) async fn serve(&mut self) -> std::net::SocketAddr {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind loopback");
        let addr = listener.local_addr().expect("local addr");
        let app = authenticated_router(
            crate::build_router(Arc::clone(&self.state), addr.port()),
            self.device_secret(),
        );
        self.served.push(ServerGuard(tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        })));
        addr
    }

    /// Serve without supplying a device secret, for tests of pre-upgrade
    /// WebSocket refusal and the public exchange route.
    pub(crate) async fn serve_unauthenticated(&mut self) -> std::net::SocketAddr {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind loopback");
        let addr = listener.local_addr().expect("local addr");
        let app = crate::build_router(Arc::clone(&self.state), addr.port());
        self.served.push(ServerGuard(tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        })));
        addr
    }

    /// Wait until `host` is connected with a completed refresh behind it —
    /// the state every list and routing assertion is made against, since a
    /// host whose first refresh has not landed has nothing in the cache to
    /// route by.
    pub(crate) async fn await_refreshed(&self, host: HostId) {
        self.await_state(host, |state| {
            matches!(
                state,
                HostState::Connected {
                    last_refresh: RefreshHealth::Ok { .. },
                    ..
                }
            )
        })
        .await;
    }

    /// Wait until `host` has refreshed on a connection newer than
    /// `previous_incarnation`.
    ///
    /// The incarnation is the barrier rather than an intermediate
    /// disconnected state because actor status travels through a `watch`
    /// channel. A fast reconnect can replace `Connecting` with `Connected`
    /// before a waiter observes it, but the newer incarnation remains visible.
    /// Fleet revisions wake this loop without polling; the manager snapshot
    /// keeps the connection token and refresh state from straddling a change.
    pub(crate) async fn await_refreshed_after(&self, host: HostId, previous_incarnation: u64) {
        let mut revisions = self.manager.events().subscribe();
        tokio::time::timeout(SETTLE_TIMEOUT, async {
            loop {
                if let Some(status) = self.manager.status(host)
                    && status.incarnation > previous_incarnation
                    && matches!(
                        status.state,
                        HostState::Connected {
                            last_refresh: RefreshHealth::Ok { .. },
                            ..
                        }
                    )
                {
                    return;
                }
                revisions
                    .changed()
                    .await
                    .expect("the harness keeps the fleet event publisher alive");
            }
        })
        .await
        .unwrap_or_else(|_| {
            let status = self.manager.status(host);
            panic!(
                "host {host} never refreshed after incarnation {previous_incarnation}; last seen \
                 state {:?} on incarnation {:?}",
                status.as_ref().map(|status| &status.state),
                status.as_ref().map(|status| status.incarnation)
            )
        })
    }

    /// Stand a NEW helm up over the same helm.db, after letting `rescript`
    /// change what the far side does.
    ///
    /// A real restart, not a reset: the store is reopened from the same
    /// file, and the manager, its actors, and the router are all built from
    /// scratch — which is what makes an assertion about what survived
    /// actually about the DATABASE rather than about in-memory state that
    /// happened to stay put. The old harness is consumed, so nothing can
    /// accidentally keep serving from it.
    ///
    /// The scripted fleet is shared between the two, deliberately: the
    /// "hosts" are the far side of the network and do not restart just
    /// because the helm did.
    ///
    /// The restarted helm's state mints its own device credentials, as a
    /// real restart would (see [`Self::device_secret`]).
    pub(crate) async fn restart_with(self, rescript: impl FnOnce(&ScriptedFleet)) -> Harness {
        rescript(&self.fleet);
        let Harness {
            served,
            store,
            manager,
            fleet,
            state,
            port,
            _dir,
        } = self;
        // Everything the old helm owned goes first, in order: its servers,
        // its router state, then its actors. Only the temp directory (and
        // therefore helm.db) survives into the new one, plus the feedback
        // forwarder, so a restarted test helm still never posts feedback to
        // the production endpoint.
        let feedback = state.feedback.clone();
        drop(served);
        drop(state);
        manager.shutdown();
        drop(manager);
        drop(store);

        let store = HelmStore::open(&_dir.path().join("helm.db"))
            .await
            .expect("reopen helm.db");
        let sources = crate::provisioning::ProductionProvisioning::new(
            store.clone(),
            _dir.path(),
            crate::provisioning::PayloadSelection::Default,
            crate::RELEASE_BUILD,
            None,
        )
        .expect("select restarted provisioning seams");
        // Assemble immutable provider slots before actors can observe them.
        // Tests may later replace the adapter's real service while preserving
        // scripted observations; that requires this same registry on restart.
        let tensorlake = crate::tensorlake::Tensorlake::production_with_delivery(
            store.clone(),
            _dir.path(),
            Arc::clone(&sources.delivery),
            sources.snapshot_preparer(_dir.path()),
        )
        .expect("build the restarted Tensorlake service");
        let manager = ConnectionManager::start_with_providers(
            store.clone(),
            Arc::clone(&fleet) as Arc<dyn HostTransport>,
            test_cadence(),
            crate::environment::Providers::with_tensorlake(Arc::new(tensorlake.clone())),
            Some(Arc::clone(&sources.delivery)),
        )
        .await
        .expect("start the restarted manager");
        let state = Arc::new(AppState {
            feedback,
            ..AppState::new(
                Arc::clone(&manager),
                store.clone(),
                tensorlake,
                None,
                _dir.path().to_path_buf(),
                sources,
            )
            .expect("build restarted app state")
        });
        Harness {
            served: Vec::new(),
            store: store.clone(),
            state,
            manager,
            fleet,
            port,
            _dir,
        }
    }

    /// Wait until `host` is connected UNDER `identity` with a refresh of
    /// exactly `sessions` entries behind it.
    ///
    /// The precise version of [`Self::await_refreshed`], and the one a test
    /// that re-scripts a host must use. A host registered through
    /// `POST /api/hosts` connects immediately under whatever script it had
    /// at the time — by default no identity and no sessions — and that
    /// refresh already satisfies "connected and refreshed". A test that
    /// then edits the script, retries, and waits for the loose condition can
    /// therefore observe the INITIAL refresh and assert against an empty
    /// list (observed failing a full-crate run with `total == 0`). Naming
    /// the identity and the count makes the wait mean the state the test
    /// actually set up.
    pub(crate) async fn await_refreshed_as(&self, host: HostId, identity: &str, sessions: usize) {
        self.await_state(host, |state| {
            matches!(
                state,
                HostState::Connected {
                    identity: Some(seen),
                    last_refresh: RefreshHealth::Ok { sessions: count },
                    ..
                } if seen == identity && *count == sessions
            )
        })
        .await;
    }

    /// Drive one refresh of `host` all the way to COMPLETION — its cache
    /// write committed and its status published — and return.
    ///
    /// The barrier a NEGATIVE assertion needs, and the reason it cannot be a
    /// timeout. "A no-op refresh publishes nothing" is only provable against
    /// a refresh that has actually finished: synchronizing on the list
    /// REQUEST proves the drain started, and a test that then waits a couple
    /// of hundred milliseconds for silence passes just as happily when the
    /// refresh was slow and its bump lands afterwards — the exact false pass
    /// a negative test exists to rule out.
    ///
    /// The happens-before is the actor's own loop, not a sleep: one actor
    /// serves one host sequentially, and it does not ask for another session
    /// list until the previous refresh has committed and published. So the
    /// SECOND request arriving is proof that the FIRST refresh is done. That
    /// is why this drives two.
    ///
    /// The second refresh is still in flight when this returns, deliberately
    /// — waiting for a third would only move the same one-refresh tail — so
    /// a caller asserting silence is asserting it about a completed no-op
    /// plus an identical in-flight one, neither of which may publish
    /// anything. A caller expecting a CHANGE should wait for the change
    /// instead; this is the barrier for expecting nothing.
    pub(crate) async fn refresh_to_completion(&self, host: HostId) {
        let before = self.fleet.host_requests(host);
        self.manager.refresh_now(host);
        self.fleet.await_host_requests(host, before + 1).await;
        self.manager.refresh_now(host);
        self.fleet.await_host_requests(host, before + 2).await;
    }

    /// Wait until `host`'s state satisfies `predicate`, failing the test
    /// with the last seen state rather than hanging.
    pub(crate) async fn await_state(
        &self,
        host: HostId,
        predicate: impl FnMut(&HostState) -> bool,
    ) -> HostState {
        tokio::time::timeout(SETTLE_TIMEOUT, self.manager.wait_for_state(host, predicate))
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "host {host} never reached the expected state; last seen {:?}",
                    self.manager.state(host)
                )
            })
            .expect("an actor is running for this host")
    }
}

/// Builds a [`Harness`]: register hosts and their scripts, then start.
///
/// Split from `Harness` because every row must exist BEFORE the manager
/// starts — an actor already dialing while a test is still writing rows
/// would race its own fixture — and a builder makes that ordering
/// impossible to get wrong.
pub(crate) struct FleetBuilder {
    dir: tempfile::TempDir,
    store: HelmStore,
    fleet: Arc<ScriptedFleet>,
    port: u16,
    /// Overrides [`test_cadence`]'s hour-long refresh interval for the one
    /// kind of test that needs refreshes to actually recur — the ones about
    /// a refresh RACING something else.
    refresh: Option<Duration>,
    /// A stand-in for the desktop-only admitted link opener; tests never open a real browser.
    link_opener: Option<crate::LinkOpener>,
    /// Where `POST /api/feedback` sends, when a test points it at a
    /// stand-in endpoint; `None` gives the helm an offline forwarder whose
    /// every send fails, never the production one.
    feedback: Option<crate::feedback::FeedbackForwarder>,
    /// Alert tests inject a loopback client; all other fixture helms stay offline.
    ntfy_client: Option<reqwest::Client>,
    /// How long agent requests wait for approval; `None` is production's.
    approval_wait: Option<std::time::Duration>,
    /// The Tensorlake API behind the helm, when a test points it at a stub
    /// server; `None` keeps every fixture helm's Tensorlake offline.
    tensorlake_api: Option<Arc<dyn crate::tensorlake::api::TensorlakeApi>>,
    /// The shell behind the helm's snapshot builds, when a test scripts it;
    /// `None` keeps it offline.
    tensorlake_shell: Option<Arc<dyn crate::tensorlake::shell::SandboxShell>>,
    /// What writes Farhelm's Tensorlake ssh key, when a test stands in for
    /// `ssh-keygen`; `None` runs the real one.
    tensorlake_keygen: Option<Arc<dyn crate::tensorlake::ssh_key::Keygen>>,
    /// What the actors ask before dialing a Tensorlake host, when a test
    /// scripts it; otherwise the manager's "cannot ask" default.
    sandboxes: Option<Arc<dyn crate::environment::EnvironmentProvider>>,
    /// The Podman provider the actors ask about container hosts, when a test
    /// stands one in; `None` leaves the slot empty, so a container row never
    /// dials ("this helm has no Podman provider").
    podman: Option<Arc<dyn crate::environment::EnvironmentProvider>>,
    /// The commands the helm's Podman check runs, when a test scripts them;
    /// `None` keeps the production commands.
    place_commands: Option<Arc<dyn crate::environment::podman_probe::PlaceCommands>>,
    /// Fill the providers' Podman slot with the production provider
    /// ([`Self::production_podman`]).
    production_podman: bool,
}

impl FleetBuilder {
    /// Seed state that an actor must see on its first read, such as a seal recorded by an earlier helm.
    pub(crate) fn store(&self) -> &HelmStore {
        &self.store
    }

    /// Install the alert sender's client before host actors start, without
    /// changing process configuration or allowing unrelated tests outbound access.
    pub(crate) fn ntfy_client(mut self, client: reqwest::Client) -> Self {
        self.ntfy_client = Some(client);
        self
    }
    /// Put `api` behind the helm's Tensorlake service in place of the
    /// offline default, without any process configuration.
    pub(crate) fn tensorlake_api(
        mut self,
        api: Arc<dyn crate::tensorlake::api::TensorlakeApi>,
    ) -> Self {
        self.tensorlake_api = Some(api);
        self
    }
    /// Put `shell` behind the helm's snapshot builds in place of the offline
    /// default.
    pub(crate) fn tensorlake_shell(
        mut self,
        shell: Arc<dyn crate::tensorlake::shell::SandboxShell>,
    ) -> Self {
        self.tensorlake_shell = Some(shell);
        self
    }
    /// Have `keygen` write Farhelm's Tensorlake ssh key in place of
    /// `ssh-keygen`.
    pub(crate) fn tensorlake_keygen(
        mut self,
        keygen: Arc<dyn crate::tensorlake::ssh_key::Keygen>,
    ) -> Self {
        self.tensorlake_keygen = Some(keygen);
        self
    }
    /// Let the actors ask `sandboxes` about Tensorlake hosts' sandboxes, so
    /// a test can put a planted Tensorlake host into the Suspended state.
    pub(crate) fn sandboxes(
        mut self,
        sandboxes: Arc<dyn crate::environment::EnvironmentProvider>,
    ) -> Self {
        self.sandboxes = Some(sandboxes);
        self
    }
    /// Put `podman` in the helm's Podman provider slot, so a test can plant a
    /// connected container session's host the way [`Self::sandboxes`] lets it
    /// plant a Tensorlake one.
    pub(crate) fn podman(
        mut self,
        podman: Arc<dyn crate::environment::EnvironmentProvider>,
    ) -> Self {
        self.podman = Some(podman);
        self
    }
    /// Run the helm's Podman checks through `commands`, so a test can hold a
    /// check mid-flight and choose its result without a real engine.
    pub(crate) fn place_commands(
        mut self,
        commands: Arc<dyn crate::environment::podman_probe::PlaceCommands>,
    ) -> Self {
        self.place_commands = Some(commands);
        self
    }
    /// Put a production Podman provider in the providers' Podman slot, the
    /// one actors, lifecycle dispatch and the recipe and environment place
    /// lists ask, built over this helm's own store, place cache (scripted by
    /// [`Self::place_commands`], if set), credential delivery, recipe registry
    /// and environment installer. So recipe places list the container-capable
    /// hosts as they do in production. Only that slot is filled: the helm
    /// state's own Podman handle (`AppState::podman`, behind the Containers
    /// routes) stays unset. It cannot be combined with [`Self::podman`], which
    /// fills the same slot; `start` refuses the pair. A test that never builds
    /// lets it run no command.
    pub(crate) fn production_podman(mut self) -> Self {
        self.production_podman = true;
        self
    }
    /// A fresh helm.db with only its reserved local row, and a local host
    /// scripted UNREACHABLE.
    ///
    /// Unreachable by default because the local row exists in every
    /// registry and therefore gets an actor in every test, while most tests
    /// are about something else — a local host that connected would
    /// interleave its own hello and refresh into whatever is being watched,
    /// and would put its own (empty) list into the merged view. A test that
    /// is about the local row scripts it explicitly.
    pub(crate) async fn new() -> FleetBuilder {
        let dir = tempfile::tempdir().expect("temp state dir");
        let store = HelmStore::open_fixture(&dir.path().join("helm.db"))
            .await
            .expect("open helm.db");
        let fleet = ScriptedFleet::new();
        let local = local_id(&store).await;
        fleet.scripts.lock().expect("script mutex").insert(
            local,
            HostScript {
                reachable: false,
                ..HostScript::default()
            },
        );
        FleetBuilder {
            ntfy_client: None,
            dir,
            store,
            fleet,
            // The default port the pre-M6 tests' `Host: 127.0.0.1:7433`
            // headers were written against; the origin guard compares
            // against it, so it is part of what those tests exercise.
            port: 7433,
            refresh: None,
            link_opener: None,
            feedback: None,
            approval_wait: None,
            tensorlake_api: None,
            tensorlake_shell: None,
            tensorlake_keygen: None,
            sandboxes: None,
            podman: None,
            place_commands: None,
            production_podman: false,
        }
    }

    /// Send `POST /api/feedback` through this forwarder instead of the
    /// production endpoint, so feedback tests reach a stand-in server they
    /// started themselves and nothing leaves the machine.
    pub(crate) fn feedback(
        mut self,
        forwarder: crate::feedback::FeedbackForwarder,
    ) -> FleetBuilder {
        self.feedback = Some(forwarder);
        self
    }

    /// Observe native opening after admission without reaching the operating system's browser.
    pub(crate) fn link_opener(mut self, opener: crate::LinkOpener) -> FleetBuilder {
        self.link_opener = Some(opener);
        self
    }

    /// Let agent requests wait `wait` for the user's approval instead of the
    /// production nine minutes, so a test can observe the expiry.
    pub(crate) fn approval_wait(mut self, wait: std::time::Duration) -> FleetBuilder {
        self.approval_wait = Some(wait);
        self
    }

    /// Hold `host`'s FIRST list reply until the returned sender is used or
    /// dropped.
    ///
    /// [`ScriptedFleet::hold_next_list`] can only be armed once the harness
    /// is running, by which time the connection's first refresh has usually
    /// completed. A test about the window BEFORE any refresh has succeeded
    /// needs the barrier in place before the actor ever dials.
    pub(crate) fn hold_first_list(&self, host: HostId) -> tokio::sync::oneshot::Sender<()> {
        self.fleet.hold_next_list(host)
    }

    /// Refresh this fleet on `interval` instead of once an hour.
    ///
    /// Only for tests whose subject IS the refresh loop's interleaving with
    /// something else; every other test wants exactly one refresh per
    /// connection, so that what it asserts against is the list its script
    /// produced rather than whichever pass landed last.
    pub(crate) fn refresh_every(mut self, interval: Duration) -> FleetBuilder {
        self.refresh = Some(interval);
        self
    }

    /// Script the reserved local row.
    pub(crate) async fn local(self, script: HostScript) -> FleetBuilder {
        let id = local_id(&self.store).await;
        self.script(id, script);
        self
    }

    /// Register an ssh host at `destination` and script it. Returns the
    /// builder and the new host's id.
    pub(crate) async fn ssh(self, destination: &str, script: HostScript) -> (FleetBuilder, HostId) {
        self.ssh_at(destination, None, None, script).await
    }

    /// [`Self::ssh`] with the row's install paths set, for a test whose
    /// later steps must find the row already pointing where they would
    /// point it (a provisioning run otherwise rewrites the paths, and that
    /// rewrite reconnects the host).
    pub(crate) async fn ssh_at(
        self,
        destination: &str,
        remote_farhelm: Option<&str>,
        remote_state_dir: Option<&str>,
        script: HostScript,
    ) -> (FleetBuilder, HostId) {
        let id = self
            .store
            .add_ssh_host(destination, remote_farhelm, remote_state_dir)
            .await
            .expect("register ssh host");
        self.script(id, script);
        (self, id)
    }

    fn script(&self, host: HostId, script: HostScript) {
        self.fleet
            .gate
            .lists
            .lock()
            .expect("list mutex")
            .insert(host, ScriptedList::of(&script));
        self.fleet
            .scripts
            .lock()
            .expect("script mutex")
            .insert(host, script);
    }

    /// Start the manager and assemble the shared state the router reads.
    pub(crate) async fn start(self) -> Harness {
        let state_dir = self.dir.path().to_path_buf();
        let sources = crate::provisioning::ProductionProvisioning::new(
            self.store.clone(),
            &state_dir,
            crate::provisioning::PayloadSelection::Default,
            crate::RELEASE_BUILD,
            None,
        )
        .expect("select harness provisioning seams");
        let sources = match self.place_commands {
            Some(commands) => sources.with_place_commands(self.store.clone(), commands),
            None => sources,
        };
        let cadence = Cadence {
            refresh: self.refresh.unwrap_or(test_cadence().refresh),
            ..test_cadence()
        };
        let mut tensorlake = crate::tensorlake::Tensorlake::production_with_delivery(
            self.store.clone(),
            &state_dir,
            Arc::clone(&sources.delivery),
            sources.snapshot_preparer(&state_dir),
        )
        .expect("build the harness Tensorlake service");
        if let Some(api) = self.tensorlake_api {
            tensorlake = tensorlake.with_api(api);
        }
        if let Some(shell) = self.tensorlake_shell {
            tensorlake = tensorlake.with_shell(shell);
        }
        if let Some(keygen) = self.tensorlake_keygen {
            tensorlake = tensorlake.with_keygen(keygen);
        }
        let mut providers = if let Some(observations) = self.sandboxes {
            crate::environment::Providers::with_scripted_tensorlake(
                observations,
                Arc::new(tensorlake.clone()),
            )
        } else {
            crate::environment::Providers::with_tensorlake(Arc::new(tensorlake.clone()))
        };
        let had_podman = self.podman.is_some();
        if let Some(podman) = self.podman {
            providers.set_test_podman(podman);
        }
        if self.production_podman {
            assert!(
                !had_podman,
                "production_podman() and podman(..) fill the same slot; pick one"
            );
            providers.set_test_podman(Arc::new(crate::environment::podman::Podman::new(
                self.store.clone(),
                sources.delivery.places(),
                Arc::clone(&sources.delivery),
                Arc::clone(tensorlake.builds()),
                sources.environment_preparer(&state_dir),
            )));
        }
        let manager = if let Some(client) = self.ntfy_client {
            ConnectionManager::start_with_ntfy_and_providers(
                self.store.clone(),
                Arc::clone(&self.fleet) as Arc<dyn HostTransport>,
                cadence,
                client,
                providers,
                Some(Arc::clone(&sources.delivery)),
            )
            .await
        } else {
            ConnectionManager::start_with_providers(
                self.store.clone(),
                Arc::clone(&self.fleet) as Arc<dyn HostTransport>,
                cadence,
                providers,
                Some(Arc::clone(&sources.delivery)),
            )
            .await
        }
        .expect("start manager");
        let approvals = crate::approvals::Approvals::new(
            self.approval_wait
                .unwrap_or(farhelm_proto::approvals::APPROVAL_WAIT),
        );
        let state = AppState {
            link_opener: self.link_opener,
            // Offline unless a test injected a stand-in, like every
            // test-built helm (`AppState::with_provisioning`).
            feedback: self
                .feedback
                .unwrap_or_else(crate::feedback::FeedbackForwarder::offline),
            approvals,
            ..AppState::new(
                Arc::clone(&manager),
                self.store.clone(),
                tensorlake,
                None,
                state_dir,
                sources,
            )
            .expect("build harness app state")
        };
        let state = Arc::new(state);
        Harness {
            served: Vec::new(),
            store: state.store.clone(),
            state,
            manager,
            fleet: self.fleet,
            port: self.port,
            _dir: self.dir,
        }
    }
}

/// The reserved local row's id, which `HelmStore::open` mints first.
pub(crate) async fn local_id(store: &HelmStore) -> HostId {
    store.list_hosts().await.expect("list hosts")[0].id
}

/// The single-host arrangement almost every pre-M6 REST test wants: the
/// local host connected, its connection spliced to the test's own scripted
/// peer, and one session (`sess-1`) in its list.
///
/// `sess-1` is what those tests' URLs already name, so seeding it is what
/// makes owner-lookup routing find them a host without every test having to
/// describe a fleet. `sess-missing` and friends are deliberately NOT
/// seeded: a 404 from the merged view before any host is contacted is the
/// contract for an id nobody owns.
///
/// Returns once the host is connected and its first refresh has landed, so
/// a caller can issue requests immediately.
pub(crate) async fn spliced_helm(peer: DuplexStream) -> Harness {
    spliced_helm_listing(peer, vec![session("sess-1", 1_700_000_000)]).await
}

/// A helm whose one connected host answers its handshake and its list and
/// nothing else — for the tests whose requests never reach a handler at
/// all.
///
/// A refused origin never gets past the middleware, so scripting a
/// supervisor exchange for it would be scenery. What is still needed is a
/// REAL fleet behind the router, because the routes those tests name are
/// session routes and a router with no hosts would answer differently for
/// the wrong reason.
pub(crate) async fn idle_helm() -> Harness {
    helm_listing(vec![session("sess-1", 1_700_000_000)]).await
}

/// An idle, connected local fixture with an injected native opener. The callback is the
/// observation oracle: successful admission must reach it, and refusals must leave it untouched.
pub(crate) async fn idle_helm_with_link_opener(opener: crate::LinkOpener) -> Harness {
    let harness = FleetBuilder::new()
        .await
        .link_opener(opener)
        .local(HostScript {
            identity: Some("local-identity".to_string()),
            sessions: vec![session("sess-1", 1_700_000_000)],
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let local = local_id(&harness.store).await;
    harness.await_refreshed(local).await;
    harness
}

/// [`idle_helm`] with an explicit session list — for the tests where the
/// list IS the fixture and no supervisor exchange is scripted at all.
pub(crate) async fn helm_listing(sessions: Vec<SessionInfo>) -> Harness {
    let harness = FleetBuilder::new()
        .await
        .local(HostScript {
            identity: Some("local-identity".to_string()),
            sessions,
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let local = local_id(&harness.store).await;
    harness.await_refreshed(local).await;
    harness
}

/// [`spliced_helm`] with an explicit session list — for the tests that
/// assert on what the LIST route reports, where the list is the fixture.
pub(crate) async fn spliced_helm_listing(
    peer: DuplexStream,
    sessions: Vec<SessionInfo>,
) -> Harness {
    let harness = FleetBuilder::new()
        .await
        .local(HostScript {
            identity: Some("local-identity".to_string()),
            sessions,
            peer: Some(peer),
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let local = local_id(&harness.store).await;
    harness.await_refreshed(local).await;
    harness
}

// The two peer/client doubles below are here for the same reason the fleet
// is: more than one test module needs them. `silent_supervisor` is the far
// end of every "the helm refused this by itself" assertion, and
// `WsTestClient` is the near end of every terminal-socket test — and the
// session-routing tests reach for both.

/// A scripted supervisor that must be asked NOTHING.
///
/// The far side of every "the helm refused this by itself" assertion:
/// it completes the handshake, so its host really is connected and
/// routable, and then fails if any request arrives at all. The returned
/// signal starts a two-second observation window after the caller's last
/// request. Keep the harness alive until joining: manager shutdown cancels
/// queued writes, so EOF after shutdown cannot prove that nothing was sent.
pub(crate) fn silent_supervisor(
    peer_side: tokio::io::DuplexStream,
) -> (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<()>,
) {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake};

    let (start, after_request) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let read = reader.read_frame();
        tokio::pin!(read);
        tokio::select! {
            observed = &mut read => panic!("silent peer ended before post-request observation: {observed:?}"),
            started = after_request => started.expect("caller must start post-request observation"),
        }
        match tokio::time::timeout(Duration::from_secs(2), read).await {
            Err(_) => {}
            Ok(observed) => {
                panic!("silent peer must remain connected without receiving a frame: {observed:?}")
            }
        }
    });
    (start, task)
}

/// The supervisor end of a spliced host, as a test script drives it: the
/// handshake already answered, then one control message in and one out at
/// a time.
///
/// The REST tests used to open-code this for every exchange: split the
/// duplex, wrap both halves, answer the hello, read a frame, decode it,
/// write a reply. That is five lines of plumbing per peer and about a
/// hundred and eighty copies across the helm's tests, all of which a
/// handshake or framing change would have to touch. A test now writes only
/// what it is about: which request it expects and what it answers.
///
/// Reads wait without a deadline of their own, as the code this replaced
/// did: many of these tests run on a paused clock, where any timeout would
/// fire in virtual time long before the helm's own deadlines. A request
/// that never comes is bounded by the test runner's per-test timeout.
pub(crate) struct FakeSupervisor {
    reader: FrameReader<tokio::io::ReadHalf<DuplexStream>>,
    writer: FrameWriter<tokio::io::WriteHalf<DuplexStream>>,
}

impl FakeSupervisor {
    /// Hold a cache sweep open until the test sends the correlated reply.
    /// Checking scope here catches a switch-off that would also evict the
    /// shared repository cache.
    pub(crate) async fn recv_cache_clear(
        &mut self,
        expected: farhelm_proto::CheckoutCacheClearScope,
    ) -> u64 {
        let message = self.recv().await;
        let ControlMsg::ClearCheckoutCaches { req_id, scope } = message else {
            panic!("expected a cache clear, got {message:?}");
        };
        assert_eq!(scope, expected);
        req_id
    }

    /// Send a real data frame for receive-direction streaming tests. Tests
    /// share the production framing rather than inventing byte demux doubles.
    pub(crate) async fn send_frame(&mut self, frame: &farhelm_proto::Frame) {
        self.writer
            .write_frame(frame)
            .await
            .expect("writing to the helm");
    }

    /// Answer the helm's handshake on `peer_side` as a supervisor.
    pub(crate) async fn accept(peer_side: DuplexStream) -> FakeSupervisor {
        let (read, write) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(read);
        let mut writer = FrameWriter::new(write);
        farhelm_proto::io::handshake(&mut reader, &mut writer, "supervisor")
            .await
            .expect("the helm's handshake");
        FakeSupervisor { reader, writer }
    }

    /// The helm's next frame, of any kind. Panics if the stream closes
    /// first.
    pub(crate) async fn recv_frame(&mut self) -> farhelm_proto::Frame {
        self.reader
            .read_frame()
            .await
            .expect("reading the helm's frame")
            .expect("the helm closed the connection")
    }

    /// The helm's next frame, decoded as a control message.
    pub(crate) async fn recv(&mut self) -> ControlMsg {
        let frame = self.recv_frame().await;
        parse_control(&frame).expect("a control frame")
    }

    /// Send one control message to the helm.
    pub(crate) async fn send(&mut self, message: &ControlMsg) {
        self.writer
            .write_control(message)
            .await
            .expect("writing to the helm");
    }
}

/// A deliberately minimal WebSocket client: enough to complete the
/// upgrade, send text/binary frames, and — crucially — to STOP
/// READING whenever a test wants to model a wedged client.
///
/// Hand-rolled rather than pulled from a crate because no WebSocket
/// client is a dependency of this workspace, and the two behaviors
/// these tests need are precisely the ones a real client library goes
/// out of its way to hide: never draining the socket, and observing
/// the server's close. Only the subset actually used is implemented —
/// client frames are always masked and always short, which is all a
/// pause/resume message or a keystroke ever is.
/// The mask every client frame this suite sends is XORed with.
///
/// Fixed rather than random: masking is a proxy-cache defence, and a server
/// that unmasks correctly does so for any key. A constant one keeps a failing
/// frame reproducible byte for byte.
const MASK: [u8; 4] = [0x37, 0xfa, 0x21, 0x3d];

/// One client frame's header, in whichever of the protocol's three length
/// forms `declared` needs, with the mask bit set.
///
/// Split from the payload so a test can send a header whose declared length
/// is a LIE about what follows — see [`WsTestClient::send_frame_header`],
/// which is the only way to observe a frame-size bound rejecting on the
/// declaration rather than on bytes it has already buffered.
fn frame_header(fin: bool, opcode: u8, declared: usize) -> Vec<u8> {
    let mut header = vec![if fin { 0x80 | opcode } else { opcode }];
    match declared {
        len if len < 126 => header.push(0x80 | len as u8),
        len if len <= u16::MAX as usize => {
            header.push(0x80 | 126);
            header.extend_from_slice(&(len as u16).to_be_bytes());
        }
        len => {
            header.push(0x80 | 127);
            header.extend_from_slice(&(len as u64).to_be_bytes());
        }
    }
    header.extend_from_slice(&MASK);
    header
}

pub(crate) struct WsTestClient {
    stream: tokio::net::TcpStream,
    /// Bytes read from the socket but not yet parsed into a frame.
    buffered: Vec<u8>,
}

impl WsTestClient {
    pub(crate) async fn connect(addr: std::net::SocketAddr, path: &str) -> WsTestClient {
        WsTestClient::try_connect(addr, path)
            .await
            .unwrap_or_else(|status| panic!("WebSocket upgrade refused with HTTP {status}"))
    }

    /// Attempt the upgrade, returning the HTTP status line's code instead of
    /// panicking when the server refuses.
    ///
    /// Exists for the tests whose subject IS the refusal — a missing
    /// credential refused BEFORE the upgrade answers an ordinary HTTP status,
    /// and the difference between that and a socket that opens and
    /// immediately closes is the whole point of refusing early.
    pub(crate) async fn try_connect(
        addr: std::net::SocketAddr,
        path: &str,
    ) -> Result<WsTestClient, u16> {
        let stream = tokio::net::TcpStream::connect(addr).await.expect("connect");
        WsTestClient::upgrade(stream, addr, path).await
    }

    /// [`Self::connect`], over a socket whose receive buffer is asked to be
    /// `bytes` before it connects.
    ///
    /// For the tests whose premise is a client that stopped reading with
    /// the server's sends genuinely blocked: a loopback socket's receive
    /// buffer otherwise grows to megabytes, which would hide how much the
    /// server has queued behind it. The kernel rounds the request up to its
    /// own minimum, so this bounds the buffer rather than setting it.
    pub(crate) async fn connect_with_receive_buffer(
        addr: std::net::SocketAddr,
        path: &str,
        bytes: u32,
    ) -> WsTestClient {
        let socket = if addr.is_ipv4() {
            tokio::net::TcpSocket::new_v4()
        } else {
            tokio::net::TcpSocket::new_v6()
        }
        .expect("socket");
        socket
            .set_recv_buffer_size(bytes)
            .expect("set the receive buffer size");
        let stream = socket.connect(addr).await.expect("connect");
        WsTestClient::upgrade(stream, addr, path)
            .await
            .unwrap_or_else(|status| panic!("WebSocket upgrade refused with HTTP {status}"))
    }

    /// Send the upgrade request on `stream` and read the response up to the
    /// end of its headers.
    async fn upgrade(
        mut stream: tokio::net::TcpStream,
        addr: std::net::SocketAddr,
        path: &str,
    ) -> Result<WsTestClient, u16> {
        // A fixed key is fine: nothing here verifies the accept hash,
        // which exists to defend against caching proxies, not tests.
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: Upgrade\r\n\
             Upgrade: websocket\r\nSec-WebSocket-Version: 13\r\n\
             Sec-WebSocket-Key: AAAAAAAAAAAAAAAAAAAAAA==\r\n\r\n",
            addr.port()
        );
        stream
            .write_all(request.as_bytes())
            .await
            .expect("send upgrade");
        // Read exactly up to the end of the response headers, leaving
        // any frame bytes that followed them in the buffer.
        let mut buffered = Vec::new();
        let mut byte = [0u8; 1];
        while !buffered.ends_with(b"\r\n\r\n") {
            let n = stream.read(&mut byte).await.expect("read upgrade response");
            assert!(n > 0, "connection closed during the WebSocket upgrade");
            buffered.push(byte[0]);
        }
        let response = String::from_utf8_lossy(&buffered).into_owned();
        let code: u16 = response
            .split_whitespace()
            .nth(1)
            .and_then(|code| code.parse().ok())
            .unwrap_or_else(|| panic!("unreadable HTTP status line: {response}"));
        if code != 101 {
            return Err(code);
        }
        Ok(WsTestClient {
            stream,
            buffered: Vec::new(),
        })
    }

    /// Send one masked client frame. `opcode` is 1 for text, 2 for
    /// binary — the only two this suite sends.
    pub(crate) async fn send(&mut self, opcode: u8, payload: &[u8]) {
        assert!(
            payload.len() < 126,
            "test frames stay in the short-length form"
        );
        self.send_frame(true, opcode, payload).await;
    }

    /// Send one masked client frame in whatever length form its payload
    /// needs, with `fin` under the caller's control.
    ///
    /// The general form [`Self::send`] is the short case of, and it exists
    /// for exactly one kind of test: the ones about a server's INBOUND
    /// bounds. Those need what a well-behaved client library goes out of its
    /// way not to produce — a single frame far larger than any limit, and a
    /// run of individually-legal fragments that assemble into an oversized
    /// message. `fin: false` is what makes the second of those constructible
    /// at all (a continuation frame carries opcode 0).
    pub(crate) async fn send_frame(&mut self, fin: bool, opcode: u8, payload: &[u8]) {
        let mask = MASK;
        let mut frame = frame_header(fin, opcode, payload.len());
        frame.extend(
            payload
                .iter()
                .enumerate()
                .map(|(i, byte)| byte ^ mask[i % 4]),
        );
        // Ignored rather than unwrapped: a server that refuses an oversized
        // frame may close before this whole write lands, and that close IS
        // the behaviour under test.
        let _ = self.stream.write_all(&frame).await;
    }

    /// Build adjacent masked client frames in one buffer so a test can
    /// start sending the sequence without waiting for an intermediate reply.
    /// The peer can receive a prefix before the rest is written.
    pub(crate) async fn send_frames(&mut self, frames: &[(u8, &[u8])]) {
        let mut bytes = Vec::new();
        for (opcode, payload) in frames {
            bytes.extend(frame_header(true, *opcode, payload.len()));
            bytes.extend(
                payload
                    .iter()
                    .enumerate()
                    .map(|(i, byte)| byte ^ MASK[i % 4]),
            );
        }
        // Ignored as in `send_frame`: a server that refuses one of these may
        // close before the whole write lands.
        let _ = self.stream.write_all(&bytes).await;
    }

    /// Send only a frame's HEADER, declaring `declared` payload bytes that
    /// never arrive.
    ///
    /// The one shape that can tell a server's FRAME bound from its MESSAGE
    /// bound. A server enforcing the frame bound refuses on the declared
    /// length alone, before a single payload byte exists; one enforcing only
    /// the message bound has nothing to measure yet and waits — which is
    /// exactly the buffering the frame bound exists to prevent, and is
    /// indistinguishable from correct behaviour if the test sends the body
    /// too.
    ///
    /// No real client library will ever emit this, which is the point: it is
    /// what a hostile or broken peer emits.
    pub(crate) async fn send_frame_header(&mut self, opcode: u8, declared: usize) {
        let header = frame_header(true, opcode, declared);
        let _ = self.stream.write_all(&header).await;
    }

    pub(crate) async fn send_text(&mut self, text: &str) {
        self.send(1, text.as_bytes()).await;
    }

    /// Read one server frame's (opcode, payload), or `None` once the
    /// server closes. Server frames are never masked.
    pub(crate) async fn recv(&mut self) -> Option<(u8, Vec<u8>)> {
        loop {
            if let Some(frame) = self.take_buffered_frame() {
                return Some(frame);
            }
            let mut chunk = [0u8; 8192];
            let n = self.stream.read(&mut chunk).await.ok()?;
            if n == 0 {
                return None;
            }
            self.buffered.extend_from_slice(&chunk[..n]);
        }
    }

    /// Decode one complete frame out of `buffered`, if there is one.
    /// Handles the two length forms axum actually emits for the sizes
    /// these tests produce.
    fn take_buffered_frame(&mut self) -> Option<(u8, Vec<u8>)> {
        if self.buffered.len() < 2 {
            return None;
        }
        let opcode = self.buffered[0] & 0x0f;
        let short = (self.buffered[1] & 0x7f) as usize;
        let (len, header) = match short {
            126 => {
                if self.buffered.len() < 4 {
                    return None;
                }
                (
                    u16::from_be_bytes([self.buffered[2], self.buffered[3]]) as usize,
                    4,
                )
            }
            127 => {
                if self.buffered.len() < 10 {
                    return None;
                }
                let mut bytes = [0u8; 8];
                bytes.copy_from_slice(&self.buffered[2..10]);
                (u64::from_be_bytes(bytes) as usize, 10)
            }
            other => (other, 2),
        };
        if self.buffered.len() < header + len {
            return None;
        }
        let payload = self.buffered[header..header + len].to_vec();
        self.buffered.drain(..header + len);
        Some((opcode, payload))
    }
}

// ---- The host reply bound -----------------------------------------------------------------------------------------

/// Await a route's reply, failing the test with a message once `HOST_REPLY_BOUND` and a second have passed without
/// one. Under a paused clock, a route that lost its bound would otherwise wait on a held host forever and hang the
/// test until the runner kills it.
pub(crate) async fn within_reply_bound<T>(reply: impl Future<Output = T>) -> T {
    tokio::time::timeout(
        crate::sessions::HOST_REPLY_BOUND + Duration::from_secs(1),
        reply,
    )
    .await
    .expect("answered by the host reply bound")
}

/// Assert that `what` answered at `HOST_REPLY_BOUND` itself, `waited` being measured on a paused clock. The GUI
/// resets the window when a command stays unanswered for 30 seconds, whichever lane it is on, so a route that
/// waits on a host must give up at the bound: neither earlier (a premature refusal) nor later. The timer wheel rounds a
/// deadline up to its next millisecond, which is the only slack allowed. That holds only under the caller's premise:
/// the clock is paused, and nothing on the reply's path after the bound fires waits on a timer or on I/O outside the
/// blocking pool, since either would let auto-advance move the clock on (to a fake's next hold poll, say) before the
/// reply is measured.
pub(crate) fn assert_answered_at_reply_bound(waited: Duration, what: &str) {
    let bound = crate::sessions::HOST_REPLY_BOUND;
    assert!(
        waited >= bound && waited <= bound + Duration::from_millis(1),
        "{what} answered after {waited:?}"
    );
}
