//! The channel's state machine against a scripted connector, on tokio's paused clock.
//!
//! Every test runs with `start_paused`, so tokio jumps the clock to the next timer whenever every task is idle. That
//! makes timing assertions exact (the watchdog fires at precisely 30 s of virtual time) without a wall-clock read or
//! a real wait. Elapsed times are measured with `tokio::time::Instant` for the same reason.

use super::*;
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionMeta, CollectionState,
};
use futures_util::FutureExt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

// ---------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------

/// A connector whose attempts the test answers one by one, recording when each attempt started.
#[derive(Clone)]
struct Script {
    results: Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<Result<Link, ConnectError>>>>,
    attempts: Arc<Mutex<Vec<Instant>>>,
}

impl Connector for Script {
    fn connect(&self) -> BoxFuture<'static, Result<Link, ConnectError>> {
        let script = self.clone();
        Box::pin(async move {
            script.attempts.lock().unwrap().push(Instant::now());
            match script.results.lock().await.recv().await {
                Some(result) => result,
                // An unanswered attempt hangs, which is how a test says "no more connections".
                None => std::future::pending().await,
            }
        })
    }
}

impl Script {
    fn attempts(&self) -> usize {
        self.attempts.lock().unwrap().len()
    }
}

/// The helm's end of a scripted link, served by a task that answers pings (unless told not to) and forwards
/// commands to the test. Dropping it hangs up: the task holds a sender of its own (for pongs), so the drop aborts the
/// task too, or the client would never see the link end.
struct Peer {
    to_client: mpsc::UnboundedSender<ServerMessage>,
    commands: mpsc::UnboundedReceiver<Command>,
    task: tokio::task::AbortHandle,
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Peer {
    fn send(&self, message: ServerMessage) {
        self.to_client.send(message).unwrap();
    }

    async fn command(&mut self) -> Command {
        self.commands.recv().await.expect("the link is open")
    }

    fn reply(&self, id: u64) {
        self.send(ServerMessage::Reply(Reply {
            duplicate_identity: None,
            id,
            status: 200,
            markers: Vec::new(),
            body: None,
        }));
    }
}

fn peer(answer_pings: bool) -> (Link, Peer) {
    let (tx, mut from_client) = mpsc::unbounded_channel();
    let (to_client, rx) = mpsc::unbounded_channel();
    let (commands_tx, commands) = mpsc::unbounded_channel();
    let pong = to_client.clone();
    let answer = Arc::new(AtomicBool::new(answer_pings));
    let task = tokio::spawn(async move {
        while let Some(message) = from_client.recv().await {
            match message {
                ClientMessage::Ping { n } if answer.load(Ordering::Relaxed) => {
                    let _ = pong.send(ServerMessage::Pong { n });
                }
                ClientMessage::Ping { .. } => {}
                ClientMessage::VoiceRecording { .. } => panic!("unexpected voice update"),
                ClientMessage::Command(command) => {
                    let _ = commands_tx.send(command);
                }
            }
        }
    });
    (
        Link { tx, rx },
        Peer {
            to_client,
            commands,
            task: task.abort_handle(),
        },
    )
}

struct Harness {
    script: Script,
    results: mpsc::UnboundedSender<Result<Link, ConnectError>>,
    handle: ChannelHandle,
    events: ChannelEvents,
}

fn start() -> Harness {
    let (results, results_rx) = mpsc::unbounded_channel();
    let script = Script {
        results: Arc::new(tokio::sync::Mutex::new(results_rx)),
        attempts: Arc::default(),
    };
    let (handle, events) = spawn_channel(Arc::new(script.clone()), ChannelConfig::default());
    Harness {
        script,
        results,
        handle,
        events,
    }
}

impl Harness {
    /// Answer the next attempt with a link whose peer has already sent its snapshot, and wait for `Connected`.
    async fn connect(&mut self, answer_pings: bool) -> Peer {
        let peer = self.open(answer_pings);
        peer.send(snapshot());
        self.until_state(ChannelState::Connected).await;
        peer
    }

    /// Answer the next attempt with a link that has sent nothing yet.
    fn open(&self, answer_pings: bool) -> Peer {
        let (link, peer) = peer(answer_pings);
        self.results.send(Ok(link)).unwrap();
        peer
    }

    /// Await a command while draining events, as the GUI must: completions fire only as the feed is read.
    async fn run(&mut self, mut command: CommandFuture) -> Result<Reply, CommandError> {
        loop {
            tokio::select! {
                result = &mut command => return result,
                event = self.events.recv() => {
                    event.expect("the channel is alive");
                }
            }
        }
    }

    async fn until_state(&mut self, wanted: ChannelState) {
        loop {
            match self.events.recv().await.expect("the channel is alive") {
                ChannelEvent::State(state) if state == wanted => return,
                _ => {}
            }
        }
    }
}

/// A snapshot holding one empty collection (approvals), which is the one [`changes`] targets.
fn snapshot() -> ServerMessage {
    ServerMessage::Snapshot {
        collections: vec![CollectionState {
            collection: Collection::Approvals,
            meta: CollectionMeta {
                availability: Availability::Available,
                order: vec![],
                counts: None,
                selected_outside_query: None,
                selected_cut: false,
                session_groups: Vec::new(),
                late_rename: None,
            },
            entries: vec![],
        }],
    }
}

fn changes(order: &[&str]) -> ServerMessage {
    ServerMessage::Changes(CollectionChanges {
        collection: Collection::Approvals,
        meta: CollectionMeta {
            availability: Availability::Available,
            order: order.iter().map(|key| key.to_string()).collect(),
            counts: None,
            selected_outside_query: None,
            selected_cut: false,
            session_groups: Vec::new(),
            late_rename: None,
        },
        upsert: vec![],
        remove: vec![],
    })
}

fn path() -> ApiPath {
    ApiPath::api(&["preferences"]).unwrap()
}

// ---------------------------------------------------------------------------
// Ordering
// ---------------------------------------------------------------------------

/// A fast reconnect can finish while the GUI is still handling the previous session. A late recording start
/// must never keep the next connection's host awake. The old writer must also close without waiting for the GUI.
#[tokio::test(start_paused = true)]
async fn voice_activity_belongs_to_the_connection_the_gui_has_seen() {
    let mut harness = start();
    for (host, state) in [
        (17, ChannelState::Connecting),
        (42, ChannelState::Reconnecting),
    ] {
        let (tx, mut wire) = mpsc::unbounded_channel();
        let (helm, rx) = mpsc::unbounded_channel();
        harness.results.send(Ok(Link { tx, rx })).unwrap();
        helm.send(snapshot()).unwrap();
        assert_eq!(
            harness.events.recv().await,
            Some(ChannelEvent::State(state))
        );
        assert!(matches!(
            harness.events.recv().await.unwrap(),
            ChannelEvent::Snapshot(_)
        ));

        // The task has accepted the snapshot, but the GUI hasn't seen Connected yet.
        harness.handle.voice_recording(Some(99));
        harness.until_state(ChannelState::Connected).await;
        for expected in [Some(host), None, Some(host)] {
            harness.handle.voice_recording(expected);
            assert!(matches!(
                wire.try_recv().unwrap(),
                ClientMessage::VoiceRecording { host } if host == expected
            ));
        }
        drop(helm);
        assert!(wire.recv().await.is_none());
    }
}

/// The helm pushes a command's effects before its reply so the GUI can read the new state when the reply lands. Two
/// separate channels (one for events, one for the reply) would lose that order, so this pins that a reply resolves
/// only once the event feed has handed out everything sent before it.
#[tokio::test(start_paused = true)]
async fn a_reply_resolves_only_after_the_changes_sent_before_it() {
    let mut harness = start();
    let mut peer = harness.connect(true).await;
    let mut reply = harness.handle.command(Method::Put, path(), None);
    let command = peer.command().await;
    assert_eq!(
        (command.method.as_str(), command.path.as_str()),
        ("PUT", "/api/preferences")
    );

    peer.send(changes(&["first"]));
    peer.reply(command.id);
    peer.send(changes(&["after"]));

    assert!(
        matches!(harness.events.recv().await, Some(ChannelEvent::Changes(c)) if c.meta.order == ["first"])
    );
    assert!(
        (&mut reply).now_or_never().is_none(),
        "the reply resolved before its changes were read"
    );
    assert!(
        matches!(harness.events.recv().await, Some(ChannelEvent::Changes(c)) if c.meta.order == ["after"])
    );
    assert_eq!(reply.now_or_never().unwrap().unwrap().status, 200);
}

// ---------------------------------------------------------------------------
// The watchdog
// ---------------------------------------------------------------------------

/// A healthy scripted peer keeps answering heartbeats even if a regression removes a command deadline.
/// Bound the wait on the paused clock so a missing deadline fails without waiting for nextest to kill the test.
async fn expect_watchdog_reset(harness: &mut Harness, started: Instant, expected: Duration) {
    let deadline = started + expected + Duration::from_secs(1);
    tokio::time::timeout_at(deadline, harness.until_state(ChannelState::Reconnecting))
        .await
        .unwrap_or_else(|_| {
            panic!("no reset by {deadline:?} for the intentionally unanswered commands")
        });
    assert_eq!(started.elapsed(), expected);
}

/// An ordered command queued behind a slow ordered command has not started. Counting its time
/// from the send would break a healthy channel whenever two slow commands queue up; this pins that the clock starts
/// at admission (the previous reply). An unordered send after that admission has a later deadline.
#[tokio::test(start_paused = true)]
async fn the_watchdog_counts_a_queued_command_from_its_admission() {
    let mut harness = start();
    let mut peer = harness.connect(true).await;
    let started = Instant::now();
    let first = harness.handle.command(Method::Post, path(), None);
    let second = harness.handle.command(Method::Post, path(), None);
    let first_id = peer.command().await.id;
    peer.command().await;

    // sleep-ok: paused clock: the first reply arrives 20 s after admission, the stimulus under test
    tokio::time::sleep(Duration::from_secs(20)).await;
    peer.reply(first_id);
    assert_eq!(harness.run(first).await.unwrap().id, first_id);
    tokio::time::advance(Duration::from_secs(1)).await;
    let unordered = harness
        .handle
        .command_in_lane(Lane::Unordered, Method::Post, path(), None);
    assert_eq!(peer.command().await.lane, Lane::Unordered);
    expect_watchdog_reset(&mut harness, started, Duration::from_secs(50)).await;
    assert_eq!(harness.run(second).await, Err(CommandError::Reset));
    assert_eq!(harness.run(unordered).await, Err(CommandError::Reset));
    // A connection that had been up comes back at once, not after a backoff.
    // sleep-ok: paused clock: lets the channel task make its immediate reconnect attempt
    tokio::time::sleep(Duration::from_millis(1)).await;
    assert_eq!(harness.script.attempts(), 2);
}

/// An unordered reply can pass an earlier ordered command and an earlier unordered command. Each completion goes
/// to the caller that sent that ID, while a held ordered command retains its place.
#[tokio::test(start_paused = true)]
async fn unordered_replies_can_overtake_both_lanes() {
    let mut harness = start();
    let mut peer = harness.connect(true).await;
    let mut ordered = harness.handle.command(Method::Post, path(), None);
    let mut first = harness
        .handle
        .command_in_lane(Lane::Unordered, Method::Post, path(), None);
    let last = harness
        .handle
        .command_in_lane(Lane::Unordered, Method::Post, path(), None);
    let ordered_wire = peer.command().await;
    let first_wire = peer.command().await;
    let last_wire = peer.command().await;
    assert_eq!(
        [ordered_wire.lane, first_wire.lane, last_wire.lane],
        [Lane::Ordered, Lane::Unordered, Lane::Unordered],
    );

    peer.reply(last_wire.id);
    assert_eq!(harness.run(last).await.unwrap().id, last_wire.id);
    assert!((&mut ordered).now_or_never().is_none());
    assert!((&mut first).now_or_never().is_none());
    peer.reply(first_wire.id);
    peer.reply(ordered_wire.id);
    assert_eq!(harness.run(first).await.unwrap().id, first_wire.id);
    assert_eq!(harness.run(ordered).await.unwrap().id, ordered_wire.id);
}

/// Neither the ordered reply nor an unordered reply that overtakes an older one resets that older one's clock.
/// The reset is due 30 seconds after the oldest unanswered unordered send, ahead of the queued ordered command.
#[tokio::test(start_paused = true)]
async fn the_unordered_clock_starts_at_send_and_survives_other_replies() {
    let mut harness = start();
    let mut peer = harness.connect(true).await;
    let started = Instant::now();
    let first = harness.handle.command(Method::Post, path(), None);
    let queued = harness.handle.command(Method::Post, path(), None);
    let first_id = peer.command().await.id;
    peer.command().await;

    tokio::time::advance(Duration::from_secs(10)).await;
    let held = harness
        .handle
        .command_in_lane(Lane::Unordered, Method::Post, path(), None);
    assert_eq!(peer.command().await.lane, Lane::Unordered);
    let sent = Instant::now();
    assert_eq!(sent - started, Duration::from_secs(10));

    tokio::time::advance(Duration::from_secs(10)).await;
    let quick = harness
        .handle
        .command_in_lane(Lane::Unordered, Method::Post, path(), None);
    let quick_id = peer.command().await.id;
    peer.reply(quick_id);
    assert_eq!(harness.run(quick).await.unwrap().id, quick_id);
    peer.reply(first_id);
    assert_eq!(harness.run(first).await.unwrap().id, first_id);

    expect_watchdog_reset(&mut harness, sent, Duration::from_secs(30)).await;
    assert_eq!(harness.run(held).await, Err(CommandError::Reset));
    assert_eq!(harness.run(queued).await, Err(CommandError::Reset));
}

/// A busy unordered lane neither starts an ordered command's clock early nor makes it inherit an expired deadline.
/// The first ordered command is admitted at its own send even though an earlier unordered command is waiting.
#[tokio::test(start_paused = true)]
async fn an_ordered_command_keeps_its_own_deadline_behind_unordered_work() {
    let mut harness = start();
    let mut peer = harness.connect(true).await;
    let started = Instant::now();
    let slow = harness
        .handle
        .command_in_lane(Lane::Unordered, Method::Post, path(), None);
    let slow_wire = peer.command().await;

    tokio::time::advance(Duration::from_secs(10)).await;
    let ordered = harness.handle.command(Method::Post, path(), None);
    let ordered_wire = peer.command().await;
    assert_eq!(
        [slow_wire.lane, ordered_wire.lane],
        [Lane::Unordered, Lane::Ordered]
    );
    assert_eq!(started.elapsed(), Duration::from_secs(10));

    tokio::time::advance(Duration::from_secs(10)).await;
    peer.reply(slow_wire.id);
    assert_eq!(harness.run(slow).await.unwrap().id, slow_wire.id);

    expect_watchdog_reset(&mut harness, started, Duration::from_secs(40)).await;
    assert_eq!(harness.run(ordered).await, Err(CommandError::Reset));
}

/// Pings are what notice a dead helm while the GUI sends nothing, so an unanswered ping alone must break the
/// channel, one watchdog period after it was sent.
#[tokio::test(start_paused = true)]
async fn an_unanswered_ping_breaks_the_channel() {
    let mut harness = start();
    let _peer = harness.connect(false).await;
    let started = Instant::now();
    harness.until_state(ChannelState::Reconnecting).await;
    assert_eq!(started.elapsed(), Duration::from_secs(5 + 30));
}

/// A channel whose helm answers its pings stays up indefinitely; the heartbeat must not break a healthy idle channel.
#[tokio::test(start_paused = true)]
async fn an_idle_healthy_channel_stays_up() {
    let mut harness = start();
    let _peer = harness.connect(true).await;
    // sleep-ok: paused clock: an observation window long past every backoff and watchdog period
    tokio::time::sleep(Duration::from_secs(600)).await;
    assert_eq!(harness.events.try_recv(), None);
    assert_eq!(harness.script.attempts(), 1);
}

// ---------------------------------------------------------------------------
// Terminal states and reconnecting
// ---------------------------------------------------------------------------

/// Reconnecting after a displacement would take the seat back from the UI that just took it, so the two would steal
/// it from each other forever. Only the user's explicit take-back reconnects.
#[tokio::test(start_paused = true)]
async fn a_displaced_channel_reconnects_only_on_take_back() {
    let mut harness = start();
    let mut peer = harness.connect(true).await;
    let pending = harness.handle.command(Method::Post, path(), None);
    peer.command().await;
    peer.send(ServerMessage::Displaced);
    harness.until_state(ChannelState::Displaced).await;
    assert_eq!(harness.run(pending).await, Err(CommandError::Reset));

    harness.handle.retry();
    // sleep-ok: paused clock: an observation window long past every backoff and watchdog period
    tokio::time::sleep(Duration::from_secs(600)).await;
    assert_eq!(harness.script.attempts(), 1);
    let refused = harness.handle.command(Method::Get, path(), None);
    assert_eq!(harness.run(refused).await, Err(CommandError::Reset));

    harness.handle.take_back();
    harness.until_state(ChannelState::Reconnecting).await;
    harness.connect(true).await;
    assert_eq!(harness.script.attempts(), 2);
}

/// The permission to reconnect at once belongs to the connection that earned it by answering a heartbeat, not to the
/// channel. Before the shared reconnect policy, a channel-wide flag set by an earlier healthy connection survived a
/// displacement and take-back, so a later connection that dropped before ever answering a heartbeat reconnected at
/// once on stale evidence: the hot loop the policy exists to prevent. This pins that such a drop waits the initial
/// backoff.
#[tokio::test(start_paused = true)]
async fn a_take_back_connection_that_drops_unproven_waits_the_initial_backoff() {
    let mut harness = start();
    let first = harness.connect(true).await;
    // sleep-ok: paused clock: one ping interval, so the first connection answers a heartbeat (proves itself)
    tokio::time::sleep(Duration::from_secs(6)).await;
    first.send(ServerMessage::Displaced);
    harness.until_state(ChannelState::Displaced).await;
    drop(first);

    harness.handle.take_back();
    harness.until_state(ChannelState::Reconnecting).await;
    // The take-back connection delivers its snapshot and drops before its first heartbeat.
    let second = harness.connect(true).await;
    assert_eq!(
        harness.script.attempts(),
        2,
        "premise: the take-back made exactly one attempt"
    );
    let dropped_at = Instant::now();
    drop(second);
    harness.until_state(ChannelState::Reconnecting).await;
    let _third = harness.connect(true).await;
    let third_at = harness.script.attempts.lock().unwrap()[2];
    assert_eq!(
        third_at - dropped_at,
        ChannelConfig::default().reconnect_initial,
        "an unproven connection's drop waits the initial backoff, whatever an earlier connection proved"
    );
}

/// A refused credential cannot fix itself, so retrying on a timer would only hammer the helm; the channel waits for
/// the user's retry.
#[tokio::test(start_paused = true)]
async fn a_refused_credential_waits_for_retry() {
    let mut harness = start();
    harness
        .results
        .send(Err(ConnectError::Refused { status: 401 }))
        .unwrap();
    harness
        .until_state(ChannelState::CannotConnect { status: 401 })
        .await;
    // sleep-ok: paused clock: an observation window long past every backoff and watchdog period
    tokio::time::sleep(Duration::from_secs(600)).await;
    assert_eq!(harness.script.attempts(), 1);

    harness.handle.retry();
    harness.until_state(ChannelState::Reconnecting).await;
    harness.connect(true).await;
    assert_eq!(harness.script.attempts(), 2);
}

/// Failed attempts are serial and back off, doubling up to the cap, so a helm that is down is not hammered and two
/// attempts never race. Commands meanwhile fail at once rather than waiting for a connection, and the user's retry
/// cannot hurry an automatic reconnect (it exists only for a refused credential).
#[tokio::test(start_paused = true)]
async fn failed_attempts_back_off_one_at_a_time() {
    let mut harness = start();
    let started = Instant::now();
    for _ in 0..6 {
        harness
            .results
            .send(Err(ConnectError::Failed("refused".into())))
            .unwrap();
    }
    let refused = harness.handle.command(Method::Get, path(), None);
    assert_eq!(harness.run(refused).await, Err(CommandError::Reset));
    harness.handle.retry();
    let _peer = {
        // sleep-ok: paused clock: lets the scripted failures and their backoffs play out
        tokio::time::sleep(Duration::from_secs(30)).await;
        harness.connect(true).await
    };
    let offsets: Vec<u64> = harness
        .script
        .attempts
        .lock()
        .unwrap()
        .iter()
        .map(|at| (*at - started).as_secs())
        .collect();
    assert_eq!(offsets, [0, 1, 3, 7, 15, 23, 31]);
}

/// The embedder's report that the helm exited is final: no reconnect can reach a helm that is gone, and commands
/// fail at once from then on.
#[tokio::test(start_paused = true)]
async fn helm_ended_is_final() {
    let mut harness = start();
    let _peer = harness.connect(true).await;
    harness.handle.helm_ended();
    harness.until_state(ChannelState::HelmEnded).await;
    let refused = harness.handle.command(Method::Get, path(), None);
    assert_eq!(harness.run(refused).await, Err(CommandError::Reset));
    // sleep-ok: paused clock: an observation window long past every backoff and watchdog period
    tokio::time::sleep(Duration::from_secs(600)).await;
    assert_eq!(harness.script.attempts(), 1);
}

/// A helm that drops every connection right after its snapshot must not get a hot loop of snapshots and resets. Only
/// a connection that proved itself (answered a heartbeat) earns an immediate reconnect; one that merely delivered a
/// snapshot falls back to the doubling backoff from its second break on.
#[tokio::test(start_paused = true)]
async fn a_helm_that_drops_each_connection_after_its_snapshot_gets_a_backoff() {
    let mut harness = start();
    let started = Instant::now();
    // The first connection proves itself, so its break reconnects at once.
    let first = harness.connect(true).await;
    // sleep-ok: paused clock: one ping interval, so the first connection answers a heartbeat before it drops
    tokio::time::sleep(Duration::from_secs(6)).await;
    drop(first);
    harness.until_state(ChannelState::Reconnecting).await;
    for _ in 0..4 {
        // Each later connection delivers its snapshot and drops before any heartbeat.
        let peer = harness.open(true);
        peer.send(snapshot());
        harness.until_state(ChannelState::Connected).await;
        drop(peer);
        harness.until_state(ChannelState::Reconnecting).await;
    }
    let _last = harness.connect(true).await;
    let offsets: Vec<u64> = harness
        .script
        .attempts
        .lock()
        .unwrap()
        .iter()
        .map(|at| (*at - started).as_secs())
        .collect();
    assert_eq!(offsets, [0, 6, 7, 9, 13, 21]);
}

// ---------------------------------------------------------------------------
// Protocol violations
// ---------------------------------------------------------------------------

/// The snapshot is what makes a connection usable, so a helm that opens the socket and never sends one is as broken
/// as one that does not answer: the watchdog covers the snapshot too.
#[tokio::test(start_paused = true)]
async fn a_missing_snapshot_trips_the_watchdog() {
    let mut harness = start();
    let started = Instant::now();
    let _peer = harness.open(true);
    harness.until_state(ChannelState::Reconnecting).await;
    assert_eq!(started.elapsed(), Duration::from_secs(30));
}

/// The ordered lane still requires its next reply to name its first command. A protocol violation resets at once.
/// The watchdog could also reset the channel 30 seconds later, so the elapsed time identifies which rule fired.
#[tokio::test(start_paused = true)]
async fn an_out_of_order_reply_breaks_the_channel() {
    let mut harness = start();
    let mut peer = harness.connect(true).await;
    let mut first = harness.handle.command(Method::Post, path(), None);
    let second = harness.handle.command(Method::Post, path(), None);
    peer.command().await;
    let second_id = peer.command().await.id;
    let started = Instant::now();
    peer.reply(second_id);
    harness.until_state(ChannelState::Reconnecting).await;
    assert_eq!(
        started.elapsed(),
        Duration::ZERO,
        "the out-of-order reply did not break the channel itself"
    );
    assert!(
        (&mut first).now_or_never().is_none(),
        "reset state came first"
    );
    assert_eq!(harness.run(first).await, Err(CommandError::Reset));
    assert_eq!(harness.run(second).await, Err(CommandError::Reset));
}

/// A reply has exactly one pending destination. Both unknown and already completed IDs break the channel before
/// an innocent pending command can receive the reply or fail ahead of the reset state.
#[tokio::test(start_paused = true)]
async fn unknown_and_duplicate_reply_ids_break_the_channel() {
    for duplicate in [false, true] {
        let mut harness = start();
        let mut peer = harness.connect(true).await;
        let mut held = harness.handle.command(Method::Post, path(), None);
        let held_id = peer.command().await.id;
        let invalid_id = if duplicate {
            let answered =
                harness
                    .handle
                    .command_in_lane(Lane::Unordered, Method::Post, path(), None);
            let id = peer.command().await.id;
            peer.reply(id);
            assert_eq!(harness.run(answered).await.unwrap().id, id);
            id
        } else {
            held_id + 1
        };
        let started = Instant::now();
        peer.reply(invalid_id);
        harness.until_state(ChannelState::Reconnecting).await;
        assert_eq!(started.elapsed(), Duration::ZERO, "duplicate={duplicate}");
        assert!((&mut held).now_or_never().is_none());
        assert_eq!(harness.run(held).await, Err(CommandError::Reset));
    }
}

/// Two questions can leave in the same push for different reasons. The window must see exactly which one
/// expired with that removal, before an ordinary close could return keyboard focus to a terminal.
#[tokio::test(start_paused = true)]
async fn ssh_expiry_travels_with_the_removal() {
    use farhelm_proto::ui_channel::KeyedEntry;

    let mut harness = start();
    let peer = harness.open(true);
    let ServerMessage::Changes(mut removal) = changes(&[]) else {
        unreachable!()
    };
    removal.collection = Collection::SshQuestions;
    removal.remove = vec!["answered".into(), "expired".into()];
    let mut meta = removal.meta.clone();
    meta.order = removal.remove.clone();
    let entries = meta
        .order
        .iter()
        .map(|key| KeyedEntry {
            key: key.clone(),
            value: serde_json::json!({
                "id": key, "attempt": key, "draft": key, "purpose": "setup",
                "prompt": "Code", "notice": false, "expires_at": 123
            }),
        })
        .collect();
    peer.send(ServerMessage::Snapshot {
        collections: vec![CollectionState {
            collection: Collection::SshQuestions,
            meta,
            entries,
        }],
    });
    assert_eq!(
        harness.events.recv().await,
        Some(ChannelEvent::State(ChannelState::Connecting))
    );
    let Some(ChannelEvent::Snapshot(snapshot)) = harness.events.recv().await else {
        panic!("the question snapshot did not decode");
    };
    assert_eq!(snapshot[0].entries.len(), 2);
    assert_eq!(
        harness.events.recv().await,
        Some(ChannelEvent::State(ChannelState::Connected))
    );

    let message = ServerMessage::SshQuestionsExpired {
        changes: removal.clone(),
        expired: vec!["expired".into()],
    };
    let frame = serde_json::to_vec(&message).unwrap();
    peer.send(serde_json::from_slice(&frame).unwrap());
    let event = tokio::time::timeout(Duration::from_secs(1), harness.events.recv())
        .await
        .unwrap();
    let Some(ChannelEvent::Changes(applied)) = event else {
        panic!("expected a single change for both removals");
    };
    assert_eq!(applied.remove, removal.remove);
    assert_eq!(applied.expired_ssh_questions, ["expired"]);
}

/// The GUI's copy of pushed state is only right if every change lands on a collection a snapshot installed and every
/// entry decodes. Each of those failures is a disagreement about the protocol, and the one recovery for it is the
/// reset: break, reconnect, rebuild from a fresh snapshot. None of them may reach the GUI as an event. Each must break
/// the channel at once: a message dropped silently would still end in a break later (the snapshot watchdog, or a
/// command left unanswered), so the zero elapsed time is what shows the message itself was refused.
#[tokio::test(start_paused = true)]
async fn changes_the_gui_cannot_apply_break_the_channel() {
    let undecodable = ServerMessage::Changes(CollectionChanges {
        upsert: vec![farhelm_proto::ui_channel::KeyedEntry {
            key: "a".into(),
            value: serde_json::json!({"not": "an approval"}),
        }],
        ..match changes(&["a"]) {
            ServerMessage::Changes(c) => c,
            _ => unreachable!(),
        }
    });
    let not_installed = ServerMessage::Changes(CollectionChanges {
        collection: Collection::Hosts,
        ..match changes(&[]) {
            ServerMessage::Changes(c) => c,
            _ => unreachable!(),
        }
    });
    let mut harness = start();
    for (label, before_snapshot, message) in [
        ("changes before the snapshot", true, changes(&[])),
        (
            "changes to a collection the snapshot lacks",
            false,
            not_installed,
        ),
        ("an undecodable entry", false, undecodable),
        (
            "expiry on an unrelated collection",
            false,
            ServerMessage::SshQuestionsExpired {
                changes: CollectionChanges {
                    remove: vec!["a".into()],
                    ..match changes(&[]) {
                        ServerMessage::Changes(c) => c,
                        _ => unreachable!(),
                    }
                },
                expired: vec!["a".into()],
            },
        ),
    ] {
        let peer = harness.open(true);
        if !before_snapshot {
            peer.send(snapshot());
            harness.until_state(ChannelState::Connected).await;
        }
        let started = Instant::now();
        peer.send(message);
        loop {
            match harness.events.recv().await.expect("the channel is alive") {
                ChannelEvent::State(ChannelState::Reconnecting) => break,
                ChannelEvent::Changes(changes) => panic!("{label}: reached the GUI as {changes:?}"),
                _ => {}
            }
        }
        assert_eq!(
            started.elapsed(),
            Duration::ZERO,
            "{label}: the message did not break the channel itself"
        );
    }
}

// ---------------------------------------------------------------------------
// The reset
// ---------------------------------------------------------------------------

/// R-PFA82: a completion queued across a reset must not reach the new UI session. The GUI drops its UI-session owner
/// when it reads the new state, so the channel must announce the state before any lost command from either lane fails,
/// and must fail them all before the next snapshot can arrive.
#[tokio::test(start_paused = true)]
async fn a_completion_queued_across_a_reset_fires_after_the_state_and_before_the_new_snapshot() {
    let mut harness = start();
    let mut peer = harness.connect(true).await;
    let mut lost = harness.handle.command(Method::Post, path(), None);
    let mut unordered = harness
        .handle
        .command_in_lane(Lane::Unordered, Method::Post, path(), None);
    assert_eq!(peer.command().await.lane, Lane::Ordered);
    assert_eq!(peer.command().await.lane, Lane::Unordered);
    drop(peer);

    assert_eq!(
        harness.events.recv().await,
        Some(ChannelEvent::State(ChannelState::Reconnecting))
    );
    assert!(
        (&mut lost).now_or_never().is_none(),
        "the lost command failed before the GUI read the new state"
    );
    assert!(
        (&mut unordered).now_or_never().is_none(),
        "reset state came first"
    );
    let next = harness.open(true);
    // The next connection's snapshot is the next event; reading up to it fires the queued failure first.
    next.send(snapshot());
    assert!(matches!(
        harness.events.recv().await,
        Some(ChannelEvent::Snapshot(_))
    ));
    assert_eq!(lost.now_or_never(), Some(Err(CommandError::Reset)));
    assert_eq!(unordered.now_or_never(), Some(Err(CommandError::Reset)));
}
