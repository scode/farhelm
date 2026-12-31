//! The unbannered lifecycle coverage: create/attach/resize/stop/delete
//! session lifecycle, cgroup and process-tree teardown, and launch-artifact
//! handling. This region predates the file's
//! section-banner convention (and kept accumulating lifecycle tests after
//! it), so unlike the banner-derived modules it is not one
//! banner's worth of tests — it is what remains of the pre-banner region
//! once the shared infrastructure was extracted to `harness`, kept as one
//! unit because the source gives it no finer seams to split along. A few
//! small fixtures live here too (`ToggleWriteFailure`, `with_status`, and
//! friends) because nothing outside this module ever calls them.

use crate::harness::*;
use crate::host_tabs::ignores_hangup;

/// A duplex endpoint whose write direction can fail independently.
///
/// Real sockets can remain readable after their peer stops accepting
/// replies. Tokio's in-memory duplex stream does not expose that state,
/// so this wrapper lets the connection-lifecycle test reproduce it
/// without depending on transport-specific half-close behavior.
struct ToggleWriteFailure {
    inner: tokio::io::DuplexStream,
    fail_writes: Arc<AtomicBool>,
}

impl AsyncRead for ToggleWriteFailure {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl AsyncWrite for ToggleWriteFailure {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.fail_writes.load(Ordering::SeqCst) {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "injected server write failure",
            )));
        }
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

/// The size session `session`'s agent terminal is at, as "COLSxROWS":
/// the size its terminal host reports in force (the runtime's record of
/// the host's resize records).
async fn terminal_geometry(h: &Harness, session: &str) -> String {
    let host = h
        .sup
        .agent_host_for_test(session)
        .await
        .expect("premise: the session's agent runs in a terminal host");
    let size = host.size();
    format!("{}x{}", size.cols, size.rows)
}

/// Poll until `session`'s terminal reports `expected` ("COLSxROWS"),
/// failing the test if it never does. Resizes are fire-and-forget, so there
/// is no completion to await — polling is the only observation available.
async fn wait_for_geometry(h: &Harness, session: &str, expected: &str) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        let got = terminal_geometry(h, session).await;
        if got == expected {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "window geometry never reached {expected} (last: {got})"
        );
        // sleep-ok: the terminal applies the requested geometry asynchronously; poll it until the caller's target is visible.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Require the terminal's geometry to STAY at `expected` for a settle
/// window. Asserting an absence needs a period of observation, not a
/// single read: the resize that must be ignored is in flight, and a
/// single check could run before it would have landed.
async fn assert_geometry_stays(h: &Harness, session: &str, expected: &str, why: &str) {
    let settle = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < settle {
        assert_eq!(terminal_geometry(h, session).await, expected, "{why}");
        // sleep-ok: this helper observes a forbidden resize for the full window; an immediate check could precede the in-flight request.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Attach an expected `status` to a cloned `SessionInfo` before an
/// equality assertion.
///
/// `list_sessions` computes `status` fresh from the agent's terminal on every call
/// (`service.rs`'s `ListSessions` handler) rather than trusting whatever a
/// caller last saw — so a listing assertion built from a `SessionInfo`
/// returned by `create_session` (always `Unknown`, a create-time
/// placeholder — see `service.rs`'s `create_session` doc comment) must
/// say explicitly what status that same row is expected to carry by the
/// time THIS call observes it, instead of silently reusing the
/// create-time value (which would make the assertion pass or fail on an
/// unrelated coincidence whenever the two happen to agree).
fn with_status(mut session: SessionInfo, status: SessionStatus) -> SessionInfo {
    session.status = status;
    session
}

/// The core walking-skeleton path: create a session running the fake
/// agent through the real login-shell + shim launch chain, see its
/// output arrive over the attach stream, and round-trip input. This is
/// PLAN_M1.md acceptance criterion 5's "create, output rendering, input
/// round-trip" at the Rust layer.
#[farhelm_testtrace::test]
async fn create_attach_and_roundtrip_input() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;

    h.client.send_keys(chan, b"hello-farhelm\r".to_vec()).await;
    wait_for(&mut rx, &mut seen, "echo:", 10).await;
    wait_for(&mut rx, &mut seen, "hello-farhelm", 5).await;
}

/// A session's `last_activity_at` starts equal to its `created_at` and
/// moves only once the supervisor has actually WATCHED the terminal change.
///
/// The whole value of this field is as a sort key, and both halves of it
/// are only real end to end. A seeded value that arrived as 0 (or as some
/// re-minted "now" per reply) would look fine in a unit test and would
/// scramble the order of a real session list; an advance that never
/// happened would leave every session pinned at its creation forever, with
/// nothing anywhere reporting a problem. `ticker`'s own unit tests do
/// sample real terminals, and some of them run a real ticker task; what is
/// only available here is the whole chain — a real create through the
/// client, the terminal it launched, the ticker `serve` started, and the
/// `ListSessions` reply a UI would read — meeting in one process.
///
/// The quantum is injected as zero because the production one is a whole
/// minute: the alternative is a test that sleeps through it, which is not
/// a trade this suite makes. What that gives up is coverage of the gate
/// itself, which `ticker`'s own unit tests pin against the real value.
///
/// Input is sent on every poll rather than once, because a change is only
/// observed when two consecutive samples DIFFER — one burst of output
/// could land entirely between two samples and be gone by the next.
///
/// `serve` is spawned rather than relying on the harness alone, and that
/// is not incidental: every other test in this suite drives
/// `handle_connection` over an in-process pipe, and the ticker is started
/// by `serve` and nowhere else — so without it this test would sit for
/// thirty seconds watching a value nothing was ever going to move. Same
/// pattern `stdio_proxy_carries_a_real_session` uses further down, with
/// the loop's error parked where the assertions can report it: a `serve`
/// that failed at startup (a state directory already owned, a socket that
/// will not bind) otherwise shows up only as this test's own thirty-second
/// deadline, blaming the ticker for something that never got as far as
/// starting one.
///
/// The durable half is asserted at the end, from a SECOND connection to
/// the same database, and that is the assertion with the longest reach:
/// the whole justification for persisting this value — recorded in
/// `store`'s own docs against that module's rule that liveness is never
/// written down — is that a restarted supervisor keeps answering the
/// question. A version that advanced only the in-memory cell would satisfy
/// every assertion above and lose the field's entire point at the next
/// restart, silently.
#[farhelm_testtrace::test]
async fn a_session_dates_its_activity_to_creation_and_output_moves_it() {
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            activity_quantum: Duration::ZERO,
            ticker_interval: Duration::from_millis(100),
            ..scopeless_seams()
        },
    )
    .await;
    // Where the spawned accept loop reports an error nobody would
    // otherwise see; read into every deadline message below.
    let serve_failure: Arc<std::sync::Mutex<Option<String>>> =
        Arc::new(std::sync::Mutex::new(None));
    let serving = Arc::clone(&h.sup);
    let reported = Arc::clone(&serve_failure);
    let serve_task = tokio::spawn(async move {
        if let Err(error) = serving.serve().await {
            *reported.lock().expect("serve failure mutex") = Some(format!("{error:#}"));
        }
    });
    let why = || {
        serve_failure
            .lock()
            .expect("serve failure mutex")
            .clone()
            .unwrap_or_else(|| "serve() is still running".to_string())
    };
    wait_for_supervisor_ready(h.state.path()).await;

    let (session, _work) = basic_session(&h).await;
    assert_eq!(
        session.last_activity_at, session.created_at,
        "a session nobody has watched produce anything reports its creation time, so a \
         recency sort degrades to creation order rather than to the epoch"
    );

    let (chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;

    let advanced = wait_for_echo_activity(&h, &session, chan, &why).await;

    // The row, read through a second connection to the live supervisor's
    // own database — the same thing a restart would reload. Polled rather
    // than read once because the reply above is served from the in-memory
    // cell, which `ticker::note_activity` advances BEFORE it awaits the
    // write; a single read here would be racing a write that is merely in
    // flight, not one that is missing.
    let store = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .expect("open the supervisor's database read-side");
    wait_for_persisted_activity(&store, &session.id, advanced, &why).await;

    // Aborted rather than left detached: `serve` never returns on its own,
    // so a spawned loop would otherwise hold this state directory and its
    // supervisor alive for the rest of the test binary. Awaited so the
    // abort has actually taken effect before the harness's own teardown
    // starts pulling the directory out from under it.
    serve_task.abort();
    let _ = serve_task.await;
}

/// Observe the durable activity value through a separate database connection.
///
/// Listing state is updated before persistence completes. The durable value
/// must reach at least the caller's observation: activity writes only move
/// forward, so later output may legitimately overtake that sample before
/// this connection reads it. A value still below the sample does not prove
/// that the reported activity would survive a restart.
async fn wait_for_persisted_activity(
    store: &SessionStore,
    session_id: &str,
    advanced: i64,
    why: &impl Fn() -> String,
) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        let stored = store
            .session(session_id)
            .await
            .expect("read the session row")
            .expect("the created session has a row")
            .last_activity_at;
        if stored >= advanced {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the row ({stored}) never reached at least the advance the list reported ({advanced}); a \
             value that lives only in memory does not survive the restart this field exists \
             to answer across ({})",
            why()
        );
        // sleep-ok: the in-memory timestamp advances before its database write; observe the separate durable row at the original cadence.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Drive echoing input until the live ticker reports activity newer than creation.
///
/// The initial timestamp remains a lower bound on every observation. Keep
/// the serve-loop failure available in diagnostics so startup failures are
/// distinguishable from a ticker that never observes the fixture's output.
async fn wait_for_echo_activity(
    h: &Harness,
    session: &SessionInfo,
    chan: u32,
    why: &impl Fn() -> String,
) -> i64 {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    loop {
        h.client.send_keys(chan, b"nudge\r".to_vec()).await;
        let listed = h.client.list_sessions().await.expect("list");
        let found = listed
            .sessions
            .iter()
            .find(|s| s.id == session.id)
            .expect("the created session is listed");
        assert!(
            found.last_activity_at >= session.created_at,
            "the activity stamp may never move backwards past creation (was {}, created {})",
            found.last_activity_at,
            session.created_at
        );
        if found.last_activity_at > session.created_at {
            return found.last_activity_at;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "a terminal echoing input every poll never had its activity dated ({})",
            why()
        );
        // sleep-ok: keep producing bounded input while the live ticker observes activity; return only when the listing advances.
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Last attach wins (R-CQ5K5): a second attach visibly detaches the
/// first — the old stream gets a Detached event, and input keeps working
/// on the new attachment.
#[farhelm_testtrace::test]
async fn second_attach_detaches_first() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (_c1, rx1_replay, mut rx1) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach1");
    let mut seen1 = rx1_replay;
    wait_for(&mut rx1, &mut seen1, "FAKE-AGENT READY", 20).await;

    let (c2, rx2_replay, mut rx2) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach2");

    // First attachment must observe its own takeover.
    let deadline = Duration::from_secs(10);
    let detached = tokio::time::timeout(deadline, async {
        while let Some(ev) = rx1.recv().await {
            if let TermEvent::Detached(reason) = ev {
                return reason;
            }
        }
        panic!("first attachment stream ended without Detached");
    })
    .await
    .expect("timed out waiting for Detached on first attachment");
    assert_eq!(
        detached.code,
        farhelm_proto::DetachCode::TakenOver,
        "{detached}"
    );

    // Second attachment is live.
    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "FAKE-AGENT READY", 10).await;
    h.client.send_keys(c2, b"still-alive\r".to_vec()).await;
    wait_for(&mut rx2, &mut seen2, "still-alive", 10).await;
}

/// Two DISTINCT leases are two clients, so the second attach takes the
/// first over — R-CQ5K5's one-viewer-per-session rule, now enforced by
/// lease identity rather than by "any second attach wins" (PLAN_M4.md item 3).
///
/// The loser must learn about it (the takeover reason on its own channel)
/// AND stop typing into the winner's agent terminal. The second half is
/// the client's: told of the takeover, it refuses the ghost line itself, so
/// this shows what a viewer of Farhelm's own helm does and says nothing
/// about the supervisor's check. That check is pinned by the supervisor's
/// `typing_from_a_client_that_lost_a_takeover_never_reaches_the_terminal`,
/// whose raw peer sends anyway. The supervisor would drop the ghost line too,
/// so a client that stopped refusing does not fail this test on its own.
#[farhelm_testtrace::test]
async fn an_attach_under_a_different_lease_takes_over_and_silences_the_loser() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (loser_chan, rx1_replay, mut rx1) = h
        .client
        .attach_terminal_live(&session.id, 80, 24, TerminalSelector::Agent, "lease-one")
        .await
        .expect("attach1");
    let mut seen1 = rx1_replay;
    wait_for(&mut rx1, &mut seen1, "FAKE-AGENT READY", 20).await;

    let (winner_chan, rx2_replay, mut rx2) = h
        .client
        .attach_terminal_live(&session.id, 80, 24, TerminalSelector::Agent, "lease-two")
        .await
        .expect("attach2");
    let reason = expect_detached(&mut rx1, 10).await;
    assert!(
        reason.code == farhelm_proto::DetachCode::TakenOver,
        "the loser must be told it was taken over, got: {reason}"
    );

    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "FAKE-AGENT READY", 15).await;
    // Ghost then marker on the SAME connection, so a ghost that reached the
    // terminal would stand before the marker in the winner's transcript (the
    // ordering trick `kicked_client_cannot_still_send_input` uses).
    h.client
        .send_keys(loser_chan, b"ghost-lease\r".to_vec())
        .await;
    h.client
        .send_keys(winner_chan, b"marker-lease\r".to_vec())
        .await;
    wait_for(&mut rx2, &mut seen2, "marker-lease", 15).await;
    let transcript = String::from_utf8_lossy(&seen2);
    assert!(
        !transcript.contains("ghost-lease"),
        "input from a lease that lost the takeover reached the terminal:\n{transcript}"
    );
}

/// A NON-DISPLACING attach (`ControlMsg::Attach::if_unowned`) is refused
/// while another lease holds the session, and refuses without touching
/// anything — PLAN_M6.md item 7's auto-reconnect safety property, at the
/// layer that enforces it. The current helm never sends this attach (the
/// app is single-UI, R-A2QJ0, R-R9QBW); the
/// supervisor keeps it for older helms, which sent their automatic
/// reconnects this way, and this suite's read-only viewers use it.
///
/// The failure it exists to prevent, for those older helms, is an
/// eviction with nobody behind it.
/// A client recovering from transport loss has no socket, so a takeover
/// that happens while it is away reaches it nowhere; its next automatic
/// attach carries the same lease it always had, and a displacing one would
/// take the session back from whoever legitimately holds it now. Nobody
/// asked for that, and the displaced winner would learn about it as its own
/// terminal going dead.
///
/// Both halves are asserted because either alone is a different bug. The
/// refusal must be a CONFLICT carrying the takeover wording — that exact
/// string is what let the old browser client latch the refusal as the
/// takeover it is rather than show a mysterious error (the current helm
/// never makes this attach; the supervisor keeps it for older helms). And
/// the incumbent must still be LIVE afterwards: a refusal that swept first
/// and refused second would leave the winner detached by an attach that was
/// itself rejected, which is strictly worse than the displacement it was
/// meant to prevent.
#[farhelm_testtrace::test]
async fn an_unattended_attach_is_refused_while_another_lease_holds_the_session() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (owner_chan, owner_rx_replay, mut owner_rx) = h
        .client
        .attach_terminal_live(&session.id, 80, 24, TerminalSelector::Agent, "lease-owner")
        .await
        .expect("the owner attaches normally");
    let mut seen = owner_rx_replay;
    wait_for(&mut owner_rx, &mut seen, "FAKE-AGENT READY", 20).await;

    let refused = h
        .client
        .attach_terminal_if_unowned_at_boundary(
            &session.id,
            80,
            24,
            TerminalSelector::Agent,
            "lease-latecomer",
        )
        .await
        .expect_err("an unattended attach must not take a session someone else holds");
    let supervised = refused
        .downcast_ref::<farhelm_helm::SupervisorError>()
        .expect("the refusal is the supervisor's own error");
    assert_eq!(
        supervised.kind(),
        farhelm_proto::ErrorKind::TakenOver,
        "a session held by someone else is refused as taken over: the helm relays that kind as the \
         browser's taken_over code, which is what the browser decides from"
    );
    assert_eq!(
        supervised.message(),
        farhelm_proto::ATTACH_REFUSED_TAKEN_OVER,
        "the refusal still reads as the takeover wording a person sees"
    );

    // The owner never noticed: no detach notice, and input still lands.
    h.client
        .send_keys(owner_chan, b"still-mine\r".to_vec())
        .await;
    wait_for(&mut owner_rx, &mut seen, "still-mine", 15).await;

    // And the same client CAN still take the session deliberately — the
    // refusal is about unattended attaches, not about this lease.
    let (_taken, taken_rx_replay, mut taken_rx) = h
        .client
        .attach_terminal_live(
            &session.id,
            80,
            24,
            TerminalSelector::Agent,
            "lease-latecomer",
        )
        .await
        .expect("a displacing attach is unaffected");
    let reason = expect_detached(&mut owner_rx, 10).await;
    assert!(
        reason.code == farhelm_proto::DetachCode::TakenOver,
        "the deliberate takeover still displaces, got: {reason}"
    );
    let mut seen_taken = taken_rx_replay;
    wait_for(&mut taken_rx, &mut seen_taken, "FAKE-AGENT READY", 15).await;
}

/// The SAME lease reattaching to the SAME terminal is an ordinary
/// reconnect: the incumbent channel is still cut over, but it is told a
/// REPLACED reason rather than a takeover one.
///
/// Two failures in one test. The mechanism could plausibly go wrong in
/// the "helpful" direction — recognizing the incumbent as the same client
/// and leaving it in place would give one terminal two live forwarders,
/// the overlapping-control-client state the whole attach path exists to
/// avoid — so the cutover and its replay must still happen. And the
/// REASON must not be the takeover string: equal non-empty leases are one
/// client reconnecting (`ControlMsg::Attach`'s contract), so "another
/// client attached" would raise a takeover banner accusing a second user
/// who does not exist. A client that renders detach reasons verbatim
/// makes that difference visible to the user, which is why it is pinned
/// here rather than left to the supervisor's internal accounting.
#[farhelm_testtrace::test]
async fn a_same_lease_reattach_to_the_same_terminal_is_an_ordinary_cutover() {
    const LEASE: &str = "one-client-reconnecting";
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (chan1, rx1_replay, mut rx1) = h
        .client
        .attach_terminal_live(&session.id, 80, 24, TerminalSelector::Agent, LEASE)
        .await
        .expect("attach");
    let mut seen1 = rx1_replay;
    wait_for(&mut rx1, &mut seen1, "FAKE-AGENT READY", 20).await;
    h.client
        .send_keys(chan1, b"before-same-lease\r".to_vec())
        .await;
    wait_for(&mut rx1, &mut seen1, "before-same-lease", 15).await;

    let (chan2, rx2_replay, mut rx2) = h
        .client
        .attach_terminal_live(&session.id, 80, 24, TerminalSelector::Agent, LEASE)
        .await
        .expect("reattach");
    let reason = expect_detached(&mut rx1, 10).await;
    assert!(
        reason.code == farhelm_proto::DetachCode::Replaced,
        "a same-lease reattach must tell the incumbent it was replaced, got: {reason}"
    );
    assert!(
        reason.code != farhelm_proto::DetachCode::TakenOver,
        "a client reconnecting under its own lease must never be told another client took \
         over, got: {reason}"
    );

    // Replay, then live: exactly what a reconnect promises.
    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "before-same-lease", 20).await;
    h.client
        .send_keys(chan2, b"after-same-lease\r".to_vec())
        .await;
    wait_for(&mut rx2, &mut seen2, "after-same-lease", 15).await;
}

/// The empty lease is not a lease: an un-leased attach takes over a
/// leased one, and a leased attach takes over an un-leased one.
///
/// Both directions in one test because they are one rule — the empty
/// lease matches nothing, not even another empty lease — and it is the
/// entire compatibility story for every pre-M4 client (and for the helm,
/// which sends no lease until PLAN_M4.md item 5). Get it wrong by
/// treating empty as a shared identity and two unrelated legacy clients
/// silently share a session; get it wrong in the other direction and a
/// legacy client can never reclaim a session a leased client holds.
#[farhelm_testtrace::test]
async fn the_empty_lease_takes_over_everything_and_is_taken_over_by_anything() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    // Leased incumbent, un-leased newcomer.
    let (_leased_chan, leased_rx_replay, mut leased_rx) = h
        .client
        .attach_terminal_live(&session.id, 80, 24, TerminalSelector::Agent, "held-lease")
        .await
        .expect("leased attach");
    let mut leased_seen = leased_rx_replay;
    wait_for(&mut leased_rx, &mut leased_seen, "FAKE-AGENT READY", 20).await;

    let (_legacy_chan, legacy_rx_replay, mut legacy_rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("legacy");
    let reason = expect_detached(&mut leased_rx, 10).await;
    assert!(
        reason.code == farhelm_proto::DetachCode::TakenOver,
        "an un-leased attach must take over a leased holder, got: {reason}"
    );
    let mut legacy_seen = legacy_rx_replay;
    wait_for(&mut legacy_rx, &mut legacy_seen, "FAKE-AGENT READY", 15).await;

    // Un-leased incumbent, leased newcomer.
    let (_new_chan, new_rx_replay, mut new_rx) = h
        .client
        .attach_terminal_live(&session.id, 80, 24, TerminalSelector::Agent, "fresh-lease")
        .await
        .expect("leased reattach");
    let reason = expect_detached(&mut legacy_rx, 10).await;
    assert!(
        reason.code == farhelm_proto::DetachCode::TakenOver,
        "a leased attach must take over an un-leased holder, got: {reason}"
    );
    let mut new_seen = new_rx_replay;
    wait_for(&mut new_rx, &mut new_seen, "FAKE-AGENT READY", 15).await;
}

/// An over-cap lease is refused as a bad REQUEST, and refused before the
/// attach has taken anything over.
///
/// The lease is retained for the life of every attachment made under it,
/// so an unbounded one is retained memory a client can mint from a single
/// oversized control frame — the reason the cap exists at all. Both
/// halves matter: the refusal itself, and its placement ahead of the
/// takeover, because a check that ran after the lease sweep would let any
/// client detach any other by sending garbage it knows will be rejected.
#[farhelm_testtrace::test]
async fn an_over_cap_lease_is_refused_without_disturbing_the_incumbent() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (holder_chan, holder_rx_replay, mut holder_rx) = h
        .client
        .attach_terminal_live(
            &session.id,
            80,
            24,
            TerminalSelector::Agent,
            "holding-lease",
        )
        .await
        .expect("attach the agent terminal");
    let mut holder_seen = holder_rx_replay;
    wait_for(&mut holder_rx, &mut holder_seen, "FAKE-AGENT READY", 20).await;

    // One byte over: the cap is 128, and a request that is refused must
    // be refused for its size alone, not for anything else about it.
    let over_cap = "x".repeat(129);
    let err = h
        .client
        .attach_terminal_at_boundary(&session.id, 80, 24, TerminalSelector::Agent, &over_cap)
        .await
        .expect_err("an over-cap lease must be refused");
    assert!(
        err.to_string().contains("lease"),
        "the error must say which field was too big, got: {err:#}"
    );
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("an over-cap lease must carry a SupervisorError")
            .kind(),
        ErrorKind::InvalidRequest,
        "an over-cap lease is a malformed request, not a not-found or a server fault"
    );

    // The incumbent is untouched: no detach notice, and still typing.
    let detached = drain_for(&mut holder_rx, &mut holder_seen, Duration::from_secs(1)).await;
    assert_eq!(
        detached, None,
        "a refused over-cap attach detached the session's live attachment"
    );
    h.client
        .send_keys(holder_chan, b"survived-the-lease\r".to_vec())
        .await;
    wait_for(&mut holder_rx, &mut holder_seen, "survived-the-lease", 15).await;
}

/// The lease cap counts BYTES, not characters, and admits a lease that
/// sits exactly on it.
///
/// What is bounded is retained memory and frame content, both of which
/// are byte quantities — so a `chars().count()` cap would let a
/// multibyte lease carry several times the memory the cap names. The
/// exact-cap case is the other half of the same boundary: an off-by-one
/// that refused it would break any client that sizes its ids to the
/// documented limit.
#[farhelm_testtrace::test]
async fn the_lease_cap_counts_bytes_not_characters() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let exactly_at_cap = "x".repeat(128);
    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_terminal_live(
            &session.id,
            80,
            24,
            TerminalSelector::Agent,
            &exactly_at_cap,
        )
        .await
        .expect("a lease exactly at the cap must be accepted");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;

    // 64 two-byte characters: 128 bytes, right on the cap.
    let multibyte_at_cap = "é".repeat(64);
    assert_eq!(multibyte_at_cap.len(), 128, "test fixture is 128 bytes");
    let (_chan2, rx2_replay, mut rx2) = h
        .client
        .attach_terminal_live(
            &session.id,
            80,
            24,
            TerminalSelector::Agent,
            &multibyte_at_cap,
        )
        .await
        .expect("a multibyte lease at the byte cap must be accepted");
    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "FAKE-AGENT READY", 15).await;

    // 65 of them: 65 characters — comfortably under any character-count
    // reading of the cap — but 130 bytes, which is over it.
    let multibyte_over_cap = "é".repeat(65);
    assert_eq!(multibyte_over_cap.chars().count(), 65);
    assert_eq!(multibyte_over_cap.len(), 130);
    let err = h
        .client
        .attach_terminal_at_boundary(
            &session.id,
            80,
            24,
            TerminalSelector::Agent,
            &multibyte_over_cap,
        )
        .await
        .expect_err("a lease over the BYTE cap must be refused even when few characters");
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("an over-cap lease must carry a SupervisorError")
            .kind(),
        ErrorKind::InvalidRequest,
        "the cap must be counted in bytes, not characters"
    );
}

/// Attaching a terminal tab is a `NotFound` that names the tab, because
/// no supervisor serves tabs yet (PLAN_M4.md item 2 is the next PR).
///
/// The alternative a selector-shaped attach path could drift into is
/// silently falling back to the agent terminal, which `TerminalSelector`
/// explicitly forbids: attaching the WRONG terminal is worse than
/// failing.
///
/// The refusal must also be free of SIDE EFFECTS, which the incumbent
/// under a different lease pins: terminal resolution happens before the
/// takeover, so an attach nobody can honor must never cost the session's
/// current client its attachment. Get that order wrong and any client
/// could detach any other by naming a tab that does not exist.
#[farhelm_testtrace::test]
async fn attaching_a_terminal_tab_is_a_not_found_that_names_the_tab() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (holder_chan, holder_rx_replay, mut holder_rx) = h
        .client
        .attach_terminal_live(
            &session.id,
            80,
            24,
            TerminalSelector::Agent,
            "holding-lease",
        )
        .await
        .expect("attach the agent terminal");
    let mut holder_seen = holder_rx_replay;
    wait_for(&mut holder_rx, &mut holder_seen, "FAKE-AGENT READY", 20).await;

    let err = h
        .client
        .attach_terminal_at_boundary(
            &session.id,
            80,
            24,
            TerminalSelector::Tab {
                id: "tab-does-not-exist".to_string(),
            },
            "intruding-lease",
        )
        .await
        .expect_err("attaching a tab must fail while no tabs exist");
    assert!(
        err.to_string().contains("tab-does-not-exist"),
        "the error must name the tab that could not be found, got: {err:#}"
    );
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("a tab attach must carry a SupervisorError")
            .kind(),
        ErrorKind::NotFound,
        "a terminal that does not exist is a not-found, not a bad request or a server fault"
    );

    // The incumbent is untouched: no detach notice, and still typing.
    let detached = drain_for(&mut holder_rx, &mut holder_seen, Duration::from_secs(1)).await;
    assert_eq!(
        detached, None,
        "a refused tab attach detached the session's live attachment"
    );
    h.client
        .send_keys(holder_chan, b"survived-the-tab\r".to_vec())
        .await;
    wait_for(&mut holder_rx, &mut holder_seen, "survived-the-tab", 15).await;
}

/// Spec: an `Attach` asking for a direct agent stream, sent to a terminal
/// agent's session whose terminal another client holds, is answered
/// `InvalidRequest` naming the stream the terminal does carry (R-HJEGZ),
/// and the holder keeps its attachment: no detach notice, and its typing is
/// still echoed back on its own channel.
///
/// Why: the stream an attachment carries is the session kind's, never the
/// viewer's choice. Answering a mismatched request with the grid, or taking
/// the terminal over first and refusing afterwards, would hand bytes to a
/// reader that cannot decode them or detach whoever was watching the
/// session. The raw peer is needed because `SupervisorClient` only ever
/// asks for a grid.
#[farhelm_testtrace::test]
async fn a_direct_agent_attach_to_a_terminal_session_is_refused_without_detaching_the_holder() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let (holder_chan, holder_rx_replay, mut holder_rx) = h
        .client
        .attach_terminal_live(
            &session.id,
            80,
            24,
            TerminalSelector::Agent,
            "holding-lease",
        )
        .await
        .expect("attach the agent terminal");
    let mut holder_seen = holder_rx_replay;
    wait_for(&mut holder_rx, &mut holder_seen, "FAKE-AGENT READY", 20).await;

    let mut peer = RawPeer::connect(&h.sup).await;
    peer.control(&ControlMsg::Attach {
        req_id: 1,
        session_id: session.id.clone(),
        channel: 7,
        cols: 80,
        rows: 24,
        terminal: TerminalSelector::Agent,
        lease: "direct-agent-lease".to_string(),
        if_unowned: false,
        stream: farhelm_proto::StreamKind::DirectAgent,
    })
    .await;
    let reply = peer.next_control(15).await;
    let ControlMsg::Error {
        req_id: 1,
        kind: ErrorKind::InvalidRequest,
        message,
        ..
    } = reply
    else {
        panic!("a direct agent attach must be refused as a bad request: {reply:?}");
    };
    assert!(message.contains("this terminal streams as"), "{message}");

    let detached = drain_for(&mut holder_rx, &mut holder_seen, Duration::from_secs(1)).await;
    assert_eq!(
        detached, None,
        "a refused direct agent attach detached the session's live attachment"
    );
    h.client
        .send_keys(holder_chan, b"survived-the-direct-attach\r".to_vec())
        .await;
    wait_for(
        &mut holder_rx,
        &mut holder_seen,
        "survived-the-direct-attach",
        15,
    )
    .await;
}

/// A zero in either dimension is a request error before terminal takeover.
/// The incumbent must still be able to type and keep its existing geometry.
#[farhelm_testtrace::test]
async fn attaching_at_zero_size_leaves_the_incumbent_and_its_size() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let (channel, mut seen, mut stream) = h
        .client
        .attach_live(&session.id, 100, 30)
        .await
        .expect("attach the incumbent at a valid size");
    wait_for_after(&mut stream, &mut seen, "FAKE-AGENT READY", ">", 20).await;
    wait_for_geometry(&h, &session.id, "100x30").await;

    let other = h.second_client().await;
    for (target, cols, rows) in [
        (session.id.as_str(), 0, 24),
        (session.id.as_str(), 80, 0),
        (session.id.as_str(), 0, 0),
        ("no-such-session", 0, 24),
    ] {
        let error = other
            .attach_at_boundary(target, cols, rows)
            .await
            .expect_err("an attach at zero size must be refused");
        let error = error.downcast_ref::<SupervisorError>().unwrap();
        assert_eq!(error.kind(), ErrorKind::InvalidRequest);
        assert!(
            error.message().contains("at least one column and one row")
                && error.message().contains(&format!("{cols}x{rows}")),
            "{error:#}"
        );
    }

    h.client
        .send_keys(channel, b"after-size-refusals\r".to_vec())
        .await;
    wait_for_after(&mut stream, &mut seen, "echo:", "after-size-refusals", 20).await;
    assert_geometry_stays(
        &h,
        &session.id,
        "100x30",
        "a refused attach must not resize",
    )
    .await;
}

/// Attachment channels are connection-local routing keys, so zero and
/// reuse are protocol errors rather than harmless client choices.
///
/// Reusing a live channel previously overwrote its input route while two
/// forwarders emitted onto the same data channel. The raw client is
/// intentional: `SupervisorClient` normally allocates unique channels
/// and cannot express the hostile protocol sequence this validates.
#[farhelm_testtrace::test]
async fn attachment_channels_must_be_nonzero_and_unique() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let (client_side, server_side) = tokio::io::duplex(1 << 20);
    let sup = Arc::clone(&h.sup);
    tokio::spawn(async move {
        let _ = handle_connection(sup, server_side).await;
    });
    let (read_half, write_half) = tokio::io::split(client_side);
    let mut reader = FrameReader::new(read_half);
    let mut writer = FrameWriter::new(write_half);
    handshake(&mut reader, &mut writer, "helm")
        .await
        .expect("handshake");

    writer
        .write_control(&ControlMsg::Attach {
            req_id: 1,
            session_id: session.id.clone(),
            channel: 0,
            cols: 80,
            rows: 24,
            // Vocabulary only for now: this test predates tabs/leases
            // (PLAN_M4.md step 4) and is only exercising the channel-0/
            // channel-reuse rejection paths, so the agent terminal with
            // no lease — today's only meaning — is exactly what belongs
            // here.
            terminal: TerminalSelector::default(),
            lease: String::new(),
            if_unowned: false,
            stream: farhelm_proto::StreamKind::Grid,
        })
        .await
        .unwrap();
    assert!(matches!(
        parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap(),
        ControlMsg::Error {
            req_id: 1,
            kind: ErrorKind::InvalidRequest,
            ..
        }
    ));

    writer
        .write_control(&ControlMsg::Attach {
            req_id: 2,
            session_id: session.id.clone(),
            channel: 7,
            cols: 80,
            rows: 24,
            terminal: TerminalSelector::default(),
            lease: String::new(),
            if_unowned: false,
            stream: farhelm_proto::StreamKind::Grid,
        })
        .await
        .unwrap();
    assert!(matches!(
        parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap(),
        ControlMsg::Attached {
            req_id: 2,
            channel: 7,
            ..
        }
    ));

    writer
        .write_control(&ControlMsg::Attach {
            req_id: 3,
            session_id: session.id,
            channel: 7,
            cols: 80,
            rows: 24,
            terminal: TerminalSelector::default(),
            lease: String::new(),
            if_unowned: false,
            stream: farhelm_proto::StreamKind::Grid,
        })
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let frame = reader.read_frame().await.unwrap().unwrap();
            if frame.kind != FrameKind::Control {
                continue;
            }
            match parse_control(&frame).unwrap() {
                ControlMsg::Error {
                    req_id: 3,
                    kind: ErrorKind::InvalidRequest,
                    ..
                } => break,
                ControlMsg::Attached { req_id: 3, .. } => {
                    panic!("duplicate attachment channel was accepted")
                }
                _ => {}
            }
        }
    })
    .await
    .expect("supervisor did not reject duplicate attachment channel");
}

/// A peer speaking protocol 14 is refused at the handshake, so no version-15
/// request can reach its handler.
///
/// Version 15 moved profile resolution into the helm and removed the
/// supervisor catalog wire. A version-14 supervisor could otherwise read a
/// resolved profile bundle as a raw create, discarding its new source
/// snapshot, while old profile CRUD tags no longer have a receiver. That
/// silent mixed state is exactly what R-7H7DZ's version rule forbids
/// ("Incompatible versions refuse to connect with a clear, actionable
/// error; there is no silent degradation"). Since the old binary cannot be
/// recompiled to prove that here, this proves the gate that makes it
/// unreachable: an old-version peer is refused before it can send anything,
/// with a diagnostic naming both versions.
///
/// The refusal is asserted to arrive as an unsolicited `Error` and to be
/// followed by teardown, because both halves matter to the fleet story: a
/// helm reads that message into its host's `version-skew` state (with the
/// remediation the panel renders), and the teardown is what stops the
/// connection from limping on in a state where attaches would be honored
/// with the wrong semantics.
#[farhelm_testtrace::test]
async fn a_peer_one_protocol_version_behind_is_refused_before_it_can_attach() {
    let h = harness().await;
    let (client_side, server_side) = tokio::io::duplex(1 << 20);
    let sup = Arc::clone(&h.sup);
    tokio::spawn(async move {
        let _ = handle_connection(sup, server_side).await;
    });
    let (read_half, write_half) = tokio::io::split(client_side);
    let mut reader = FrameReader::new(read_half);
    let mut writer = FrameWriter::new(write_half);

    // The exact predecessor whose profile-create interpretation is no longer
    // compatible with the current resolved-bundle wire.
    writer
        .write_control(&ControlMsg::Hello {
            database_schema: None,
            protocol_version: farhelm_proto::PROTOCOL_VERSION - 1,
            build_version: "0.0.0-before-if-unowned".to_string(),
            role: "helm".to_string(),
            host_identity: None,
            auth: None,
            helm: None,
            helm_owner_refusal: None,
            claude_direct_supported: false,
        })
        .await
        .unwrap();

    let _their_hello = reader.read_frame().await.unwrap().unwrap();
    let refusal =
        farhelm_proto::io::parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
    let ControlMsg::Error { message, kind, .. } = refusal else {
        panic!("a version-skewed peer must be refused, got {refusal:?}");
    };
    assert_eq!(kind, farhelm_proto::ErrorKind::Internal);
    // BOTH numbers, not just the shape of the complaint. Which side is
    // behind is the first thing anyone reading this asks, and it is what
    // the host's version-skew chip is built from — a diagnostic naming
    // only one version cannot answer it, and a test asserting only a
    // generic phrase would not notice if one went missing.
    assert!(
        message.contains("protocol version mismatch")
            && message.contains(&format!("v{}", farhelm_proto::PROTOCOL_VERSION - 1))
            && message.contains(&format!("v{}", farhelm_proto::PROTOCOL_VERSION))
            && message.contains("0.0.0-before-if-unowned"),
        "the refusal must name both protocol versions and the peer's build, so a host can render \
         it with a remedy: {message}"
    );

    // And the connection is gone: an attach sent after the refusal is not
    // answered, which is what makes the refusal a gate rather than a
    // warning.
    let _ = writer
        .write_control(&ControlMsg::Attach {
            req_id: 1,
            session_id: "whatever".to_string(),
            channel: 7,
            cols: 80,
            rows: 24,
            terminal: TerminalSelector::Agent,
            lease: "lease-from-an-old-peer".to_string(),
            if_unowned: true,
            stream: farhelm_proto::StreamKind::Grid,
        })
        .await;
    let outcome = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while let Ok(Some(frame)) = reader.read_frame().await {
            let msg = farhelm_proto::io::parse_control(&frame).unwrap();
            assert!(
                !matches!(msg, ControlMsg::Attached { .. }),
                "a refused peer must never get an attachment"
            );
        }
    })
    .await;
    outcome.expect("a version-refused connection must be torn down, not left serving");
}

/// An unknown control-message tag tears down the whole connection — the
/// loop-level half of the contract whose parse-layer half lives in the
/// proto crate (`unknown_control_message_tag_fails_decode`). This is the
/// behavior that forced PLAN_M2_5.md's `PROTOCOL_VERSION` bump to 4: new
/// `ControlMsg` variants are not additive, so a peer speaking a newer
/// message set must be kept out by the version handshake, because once
/// past it a single unknown message kills the connection. Pinning the
/// teardown here means a later refactor that catches and swallows the
/// parse error inside the connection loop — silently converting
/// "connection-fatal" into "ignored", and with it invalidating the whole
/// version-bump rationale — fails a test instead of going unnoticed.
#[farhelm_testtrace::test]
async fn unknown_control_message_tears_down_the_connection() {
    let h = harness().await;
    let (client_side, server_side) = tokio::io::duplex(1 << 20);
    let sup = Arc::clone(&h.sup);
    tokio::spawn(async move {
        let _ = handle_connection(sup, server_side).await;
    });
    let (read_half, write_half) = tokio::io::split(client_side);
    let mut reader = FrameReader::new(read_half);
    let mut writer = FrameWriter::new(write_half);
    handshake(&mut reader, &mut writer, "helm")
        .await
        .expect("handshake");

    writer
        .write_frame(&Frame {
            kind: FrameKind::Control,
            channel: 0,
            body: br#"{"type":"message_from_the_future"}"#.to_vec(),
        })
        .await
        .unwrap();

    // The connection must die: the reader sees EOF or an error, never a
    // reply, and never a silently-continuing session. A tolerant loop
    // would leave the stream open and this read hanging, so the timeout
    // is the failure detector for that regression.
    let outcome = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        loop {
            match reader.read_frame().await {
                Ok(Some(_)) => continue, // drain any in-flight frame
                Ok(None) => break,       // clean shutdown: connection torn down
                Err(_) => break,         // error shutdown: equally torn down
            }
        }
    })
    .await;
    outcome.expect("connection must be torn down after an unknown control message, not left open");
}

/// Precondition failures fail the create with a visible error and no
/// session (R-WN0VK).
///
/// The in-memory check alone only proves this process's own map stayed
/// empty; it says nothing about whether a row still landed in SQLite
/// despite the rejection (this validation runs before `create_session`
/// ever touches a terminal host or the store, so today it cannot, but a future
/// reordering could reintroduce exactly that gap silently). Constructing
/// a second, independent `Supervisor` on the same state dir and listing
/// through IT is what actually proves nothing was persisted — a row
/// present only in SQLite, invisible to the original process's map, would
/// still surface here.
#[farhelm_testtrace::test]
async fn create_in_missing_directory_errors() {
    let h = harness().await;
    let err = h
        .client
        .create_session("/nonexistent/definitely/not/here", "true", None, 80, 24)
        .await
        .expect_err("create should fail");
    assert!(err.to_string().contains("working directory does not exist"));
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("a bad-cwd failure must carry a SupervisorError")
            .kind(),
        ErrorKind::InvalidRequest,
        "a missing directory is the caller's mistake, not a server fault"
    );
    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());

    let sup2 = supervisor_on(h.state.path())
        .await
        .expect("second supervisor construction reading the same state dir");
    let client2 = connect_client(&sup2).await;
    assert!(
        client2.list_sessions().await.unwrap().sessions.is_empty(),
        "a rejected create must not have persisted a row visible to a fresh supervisor"
    );
}

/// A relative cwd must be refused at create time, not merely mis-resolved
/// later.
///
/// A relative working directory has no meaning on the supervisor's side:
/// resolved there, it depends on the SUPERVISOR DAEMON's own cwd, not the
/// client's — so accepting one here would store a path whose meaning
/// depends on wherever the daemon happened to be started, and would shift
/// again on every daemon restart (manually reproduced while one was still
/// accepted: a session created this way either failed to restart with
/// "working directory does not exist", or — if a same-named directory
/// happened to exist relative to the daemon's new cwd — silently
/// relaunched the agent in the wrong directory). A terminal host's child
/// spec takes only an absolute directory in any case. Refusing it up front in
/// `ensure_cwd_usable`, shared by create and restart, closes the create
/// path and also makes a pre-existing stored relative cwd refuse to
/// restart with a clear error instead of mis-resolving.
#[farhelm_testtrace::test]
async fn create_with_relative_cwd_is_rejected() {
    let h = harness().await;
    let err = h
        .client
        .create_session("crates", "true", None, 80, 24)
        .await
        .expect_err("create should reject a relative cwd");
    let message = err.to_string();
    assert!(
        message.contains("crates")
            && message.contains("absolute path starting with /")
            && message.contains("~/")
            && !message.contains("supervisor process"),
        "the refusal must name the folder and show how to write it: {message}"
    );
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("a relative-cwd failure must carry a SupervisorError")
            .kind(),
        ErrorKind::InvalidRequest,
        "a relative cwd is the caller's mistake, not a server fault"
    );
    assert!(
        h.client.list_sessions().await.unwrap().sessions.is_empty(),
        "a rejected create must not have created a session"
    );
    // The in-memory check above only proves the supervisor's own bookkeeping
    // saw nothing; a rejected create could in principle still have started
    // a terminal before validation ran. Look at the socket directory
    // directly.
    let hosts = std::fs::read_dir(farhelm_supervisor::hosts::hosts_dir(h.state.path()))
        .map(|entries| entries.count())
        .unwrap_or(0);
    assert_eq!(
        hosts, 0,
        "a rejected create must not have started a terminal host"
    );
}

/// A `~`-prefixed cwd expands against the SUPERVISOR's home, the session
/// DURABLY stores the expanded absolute path, and everything derived from
/// the cwd derives from the expanded form (BUGS_BURNDOWN.md issue 1).
///
/// The durable form matters as much as the acceptance: `~` is only safe
/// because expansion happens once, at create, against a home resolved at
/// supervisor construction — a stored literal `~` would re-resolve on
/// every restart and reintroduce exactly the drift the absolute-path rule
/// exists to prevent. The reply's `cwd` alone cannot prove that (reply
/// and row are built from the same in-memory value), so a SECOND
/// supervisor is constructed over the same state dir and asked — a row
/// holding `~` would surface here. The default titles pin the derivation
/// point: a title of `ws` (not `~`) means the basename came off the
/// expanded path. The home comes from the `user_home` seam because this
/// repo's tests never mutate the test process's environment.
#[farhelm_testtrace::test]
async fn create_with_tilde_cwd_expands_against_the_supervisors_home() {
    let home = farhelm_teststate::tempdir().unwrap();
    let workdir = home.path().join("ws");
    std::fs::create_dir(&workdir).unwrap();
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            user_home: Some(home.path().to_path_buf()),
            ..scopeless_seams()
        },
    )
    .await;

    // The invocation writes its own $PWD: metadata alone cannot prove the
    // LAUNCH happened in the expanded directory (the row could be right
    // while the terminal host was handed something else), but a marker file appearing
    // inside the expanded path can.
    let subdir = h
        .client
        .create_session("~/ws", "sh -c 'pwd > where-i-ran.txt'", None, 80, 24)
        .await
        .expect("a ~/path cwd should be accepted and expanded");
    assert_eq!(
        subdir.cwd,
        workdir.to_string_lossy(),
        "the stored cwd must be the expanded absolute path, not the literal ~ form"
    );
    assert_eq!(
        subdir.title, "ws",
        "the default title derives from the EXPANDED path's basename"
    );
    let marker = workdir.join("where-i-ran.txt");
    let contents = wait_for_launch_directory_report(&marker).await;
    assert_eq!(
        contents.trim(),
        workdir.to_string_lossy(),
        "the agent's own $PWD must be the expanded directory"
    );

    let bare = h
        .client
        .create_session("~", "true", None, 80, 24)
        .await
        .expect("a bare ~ cwd should be accepted and expanded");
    assert_eq!(
        bare.cwd,
        home.path().to_string_lossy(),
        "a bare ~ is the home directory itself"
    );
    assert_eq!(
        bare.title,
        home.path()
            .file_name()
            .expect("a tempdir has a basename")
            .to_string_lossy(),
        "a bare ~ create's default title is the home directory's basename, not ~"
    );

    let sup2 = supervisor_on(h.state.path())
        .await
        .expect("second supervisor construction reading the same state dir");
    let client2 = connect_client(&sup2).await;
    let listed = client2.list_sessions().await.unwrap().sessions;
    let stored = listed
        .iter()
        .find(|s| s.id == subdir.id)
        .expect("the ~/ws session is durably present");
    assert_eq!(
        stored.cwd,
        workdir.to_string_lossy(),
        "a fresh supervisor must see the expanded path — the durable row, not the reply"
    );
}

/// A `~user` refusal must explain which home paths work. A generic
/// relative-path error leaves the user guessing what went wrong with `~`.
#[farhelm_testtrace::test]
async fn create_with_tilde_user_cwd_is_rejected() {
    let h = harness().await;
    let err = h
        .client
        .create_session("~other/ws", "true", None, 80, 24)
        .await
        .expect_err("a ~user cwd must be refused");
    let message = err.to_string();
    assert!(
        message.contains("~other/ws")
            && message.contains("use ~ or ~/path or an absolute path")
            && !message.contains("supervisor's own home"),
        "the refusal must name the offending path and the supported forms: {message}"
    );
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("a ~user refusal must carry a SupervisorError")
            .kind(),
        ErrorKind::InvalidRequest,
        "a ~user cwd is the caller's mistake, not a server fault"
    );
    assert!(
        h.client.list_sessions().await.unwrap().sessions.is_empty(),
        "a rejected create must not have created a session"
    );
}

/// An existing file is a different caller error from a missing path.
/// Keeping that distinction visible prevents a correct path from being
/// misdiagnosed as a typo.
#[farhelm_testtrace::test]
async fn create_in_a_regular_file_reports_not_a_directory() {
    let h = harness().await;
    let file = tempfile::NamedTempFile::new().unwrap();
    let err = h
        .client
        .create_session(&file.path().to_string_lossy(), "true", None, 80, 24)
        .await
        .expect_err("create should reject a regular file as cwd");
    assert!(err.to_string().contains("is not a directory"));
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("a not-a-directory failure must carry a SupervisorError")
            .kind(),
        ErrorKind::InvalidRequest,
        "cwd being a file is the caller's mistake, not a server fault"
    );
    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());
}

/// A cwd nested UNDER a regular file (`/tmp/somefile/child`) is a
/// different OS error than either "missing" or "cwd itself is a file": the
/// non-final path component being a file surfaces as
/// `io::ErrorKind::NotADirectory`, not `NotFound`. Still the caller's
/// mistake — a typo'd path segment, most likely — so it must classify the
/// same way as the sibling cases above, not fall through to the
/// catch-all `Internal` default.
#[farhelm_testtrace::test]
async fn create_under_a_regular_file_is_invalid_request() {
    let h = harness().await;
    let file = tempfile::NamedTempFile::new().unwrap();
    let nested = file.path().join("child");
    let err = h
        .client
        .create_session(&nested.to_string_lossy(), "true", None, 80, 24)
        .await
        .expect_err("create should reject a cwd nested under a regular file");
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("a not-a-directory failure must carry a SupervisorError")
            .kind(),
        ErrorKind::InvalidRequest,
        "a path nested under a file is the caller's mistake, not a server fault"
    );
    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());
}

/// A NUL byte in the cwd text cannot address anything on a POSIX
/// filesystem; the OS rejects it before `create_session` ever reaches a
/// syscall that could distinguish "missing" from "exists". This surfaces
/// as `io::ErrorKind::InvalidInput`, the same caller-fault bucket as the
/// other malformed-path cases.
#[farhelm_testtrace::test]
async fn create_with_nul_byte_in_cwd_is_invalid_request() {
    let h = harness().await;
    let cwd = "/tmp/has-a-\u{0}-nul-byte";
    let err = h
        .client
        .create_session(cwd, "true", None, 80, 24)
        .await
        .expect_err("create should reject a cwd containing a NUL byte");
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("an invalid-cwd-text failure must carry a SupervisorError")
            .kind(),
        ErrorKind::InvalidRequest,
        "a NUL byte in the cwd is the caller's mistake, not a server fault"
    );
    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());
}

/// The helm must claim its HTTP port before it touches anything else.
///
/// A bind failure is retryable, so it has to happen before any durable
/// side effect. Every production helm binds port 0, so this test is the only
/// launch that asks for a taken port. This test's subject moved with
/// PLAN_M6.md item 5: the argv startup session it used to guard is gone, and
/// what a premature failure would now strand is helm.db and anything
/// registered into it. The ordering rule is the same one, and it is asserted
/// against the strongest observable there is — the database file must not
/// exist at all.
///
/// The helm runs through the desktop app's embedded entry, and the failure
/// is read from the error that entry returns, which must keep the bind's
/// context.
#[farhelm_testtrace::test]
async fn helm_bind_failure_happens_before_any_durable_setup() {
    let state = farhelm_teststate::tempdir().expect("state");
    let occupied = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("reserve loopback port");
    let port = occupied.local_addr().unwrap().port();
    assert!(
        !state.path().join("helm.db").exists(),
        "premise: the fresh state directory holds no helm.db"
    );

    // The readiness bound is the promptness bound: a helm that neither fails
    // nor becomes ready within it fails the test there.
    let started = try_start_helm(
        farhelm_helm::HelmArgs {
            port,
            ..helm_args(state.path())
        },
        Duration::from_secs(10),
    )
    .await;
    let Err(error) = started else {
        panic!("occupied port must fail startup");
    };
    assert!(
        format!("{error:#}").contains("binding"),
        "bind failure should retain its context: {error:#}"
    );
    assert!(
        !state.path().join("helm.db").exists(),
        "the bind must fail before helm.db is created, and therefore before any host could be \
         registered into it"
    );
}

/// Replay must reach into scrollback, not just the visible screen.
///
/// This is the test that would fail if replay sent only the visible
/// screen: the earlier assertions all fit inside one 24-row viewport, so a
/// screen-only replay would pass them while silently violating the replay
/// floor (R-KXZG3, R-6F2BJ).
#[farhelm_testtrace::test]
async fn reattach_replays_content_scrolled_off_screen() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;

    // 80 lines against a 24-row window: spam-line-1 is far off screen by
    // the time spam-line-80 lands.
    h.client.send_keys(chan, b"spam 80\r".to_vec()).await;
    wait_for(&mut rx, &mut seen, "spam-line-80", 15).await;
    h.client.detach(chan).await;

    let (_chan2, rx2_replay, mut rx2) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("reattach");
    let mut replay = rx2_replay;
    wait_for(&mut rx2, &mut replay, "spam-line-1", 15).await;
}

/// Attach-time resize must happen before replay capture, not merely
/// before the attach request returns.
///
/// The payload fits on one 80-column row but reflows across rows at 40
/// columns. The old capture-before-resize ordering replayed the whole
/// payload contiguously even though the terminal itself already had the new
/// geometry. A fresh agent echo is the replay-completion barrier: it cannot
/// arrive before the replay queued ahead of it.
/// Before detaching, wait for the agent's colored echo rather than the
/// terminal's input echo, so delayed live output cannot masquerade as bad replay.
#[farhelm_testtrace::test]
async fn attach_replay_uses_the_requested_geometry() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (channel, first_replay, mut first) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut initial = first_replay;
    wait_for(&mut first, &mut initial, "FAKE-AGENT READY", 20).await;
    let payload = format!("geometry-{}", "x".repeat(50));
    h.client
        .send_keys(channel, format!("{payload}\r").into_bytes())
        .await;
    let echoed = agent_echo(&payload);
    wait_for(&mut first, &mut initial, &echoed, 10).await;
    h.client.detach(channel).await;

    let (channel, second_replay, mut second) = h
        .client
        .attach_live(&session.id, 40, 24)
        .await
        .expect("reattach");
    let mut replay = second_replay;
    h.client
        .send_keys(channel, b"geometry-barrier\r".to_vec())
        .await;
    let barrier = agent_echo("geometry-barrier");
    wait_for(&mut second, &mut replay, &barrier, 10).await;

    assert!(
        !replay
            .windows(payload.len())
            .any(|window| window == payload.as_bytes()),
        "payload stayed contiguous, so replay was captured before the attach-time resize"
    );
}

/// A resize from a kicked CONNECTION does not reflow the winner's terminal,
/// even though both connections number their channels from 1 and the ids
/// collide.
///
/// This covers what happens with Farhelm's own client, whose answer to a
/// takeover is a detach: by the time the late resize arrives, the kicked
/// connection has no route left for that channel, and the supervisor drops
/// the message there. It passes without the supervisor's ownership check.
/// The test that fails without either half of that check is the supervisor's
/// `a_resize_from_a_client_that_lost_a_takeover_never_reaches_the_terminal`,
/// whose raw peer does not detach.
#[farhelm_testtrace::test]
async fn resize_from_a_kicked_connection_is_ignored() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (loser_chan, rx1_replay, mut rx1) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach1");
    let mut seen1 = rx1_replay;
    wait_for(&mut rx1, &mut seen1, "FAKE-AGENT READY", 20).await;

    let winner = h.second_client().await;
    let (winner_chan, rx2_replay, mut rx2) = winner
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach2");
    // The colliding ids are the point: if this ever fails, the test has
    // stopped exercising the case it exists for.
    assert_eq!(loser_chan, winner_chan, "both connections number from 1");
    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "FAKE-AGENT READY", 15).await;

    // Winner establishes a known geometry first.
    winner.resize(&session.id, winner_chan, 100, 30).await;
    wait_for_geometry(&h, &session.id, "100x30").await;

    h.client.resize(&session.id, loser_chan, 111, 33).await;
    h.client
        .list_sessions()
        .await
        .expect("barrier after kicked resize");
    assert_geometry_stays(
        &h,
        &session.id,
        "100x30",
        "a kicked client's resize reflowed the winner's terminal",
    )
    .await;
}

/// A resize from a stale CHANNEL on the still-attached connection does not
/// reflow the terminal: the same as the test above, for two clients of one
/// helm, whose takeover gives the session a new channel on the same
/// connection.
///
/// As above, the client detaches the stale channel when it is told of the
/// takeover, so the supervisor drops the late resize for want of a route and
/// this passes without the ownership check, which the test named above pins.
#[farhelm_testtrace::test]
async fn resize_from_a_stale_channel_on_the_same_connection_is_ignored() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (stale_chan, rx1_replay, mut rx1) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach1");
    let mut seen1 = rx1_replay;
    wait_for(&mut rx1, &mut seen1, "FAKE-AGENT READY", 20).await;

    // Second attach on the SAME connection: new channel, kicks the first.
    let (live_chan, rx2_replay, mut rx2) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach2");
    assert_ne!(
        stale_chan, live_chan,
        "one connection numbers channels uniquely"
    );
    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "FAKE-AGENT READY", 15).await;

    h.client.resize(&session.id, live_chan, 100, 30).await;
    wait_for_geometry(&h, &session.id, "100x30").await;

    h.client.resize(&session.id, stale_chan, 111, 33).await;
    h.client
        .list_sessions()
        .await
        .expect("barrier after stale-channel resize");
    assert_geometry_stays(
        &h,
        &session.id,
        "100x30",
        "a stale channel's resize reflowed the live attachment's terminal",
    )
    .await;
}

/// Read the launched shell's directory witness before checking cwd expansion.
///
/// A correct stored directory does not prove the process used it. Preserve
/// the shell's newline-terminated report boundary and let the caller compare
/// the witness with the expanded path independently. Redirection creates the
/// file before `pwd` writes, so readability alone is not evidence of launch.
async fn wait_for_launch_directory_report(marker: &std::path::Path) -> String {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    loop {
        if let Ok(contents) = std::fs::read_to_string(marker)
            && contents.ends_with('\n')
        {
            return contents;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the launch never completed its directory report at {marker:?}"
        );
        // sleep-ok: poll for the launched shell's complete newline-terminated directory witness.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// A session whose agent exits stays viewable and replayable.
///
/// R-7BF1B: a stopped or exited session's terminal stays viewable while its
/// host is up. A terminal host keeps its exited child's final screen, so the
/// reattach below must succeed.
#[farhelm_testtrace::test]
async fn exited_agent_leaves_a_viewable_terminal() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let (chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    h.client.send_keys(chan, b"quit\r".to_vec()).await;

    quit_until_agent_exits(&h, &session.id, chan, &rx).await;
    h.client.detach(chan).await;

    // The attach succeeding IS the contract: a terminal that went away with
    // its process leaves nothing to attach to. (The replayed content is
    // deliberately not asserted — an exited terminal's screen depends on
    // what the exiting program left behind.)
    let (_chan2, _rx2) = attach_exited_terminal(&h, &session.id).await;
}

/// Drive the basic fixture to its exit while observing attachment loss.
///
/// The caller is testing retained terminal state after exit. Farewell text
/// alone is not the exit boundary, and a detached peer cannot receive the
/// idempotent quit stimulus this helper repeats while waiting for the exit.
async fn quit_until_agent_exits(h: &Harness, session: &str, chan: u32, rx: &TermStream) {
    // Wait for the agent to have actually exited by asking its terminal
    // (`agent_has_exited`), not by watching for the agent's farewell text. Output-watching would race
    // the process teardown this test deliberately provokes; the host's
    // exit record is the state the assertion below actually depends on.
    //
    // There is no `Detached` to WAIT for — the terminal host keeps the
    // terminal after the process dies, which is the property under
    // test — but one ARRIVING means this attachment is gone and no further
    // `quit` can ever reach the agent, so the wait below would burn its
    // whole budget on an outcome already decided. That is monitored
    // through the DETACH SIGNAL rather than by draining the event queue:
    // the signal is out of band precisely so a consumer parked on
    // something else can be woken by it, and `TermStream`'s queue-facing
    // API deliberately prefers buffered data over the detach — so a poll
    // of the queue can be empty for the entire life of a detached
    // attachment and never report it.
    let mut detached = rx.detach_signal();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    loop {
        if agent_has_exited(h, session).await {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "agent never exited after quit"
        );
        // Re-sent every pass, not just once. `quit` is idempotent against
        // the basic fake agent (it exits on the first one, and later ones
        // reach a terminal with nothing reading), so repeating it is
        // harmless and keeps this loop from depending on any one send's
        // timing.
        h.client.send_keys(chan, b"quit\r".to_vec()).await;
        // The pause between polls is also where the detach is watched.
        // Both arms of this select are cancel-safe (a watch `changed()`
        // and a sleep), so losing either race costs nothing.
        tokio::select! {
            reason = detached.detached() => match reason {
                Some(reason) => panic!(
                    "the attachment was detached ({reason}) before the agent exited; no \
                     further quit can reach the agent"
                ),
                None => panic!(
                    "the supervisor client went away before the agent exited; no further \
                     quit can reach the agent"
                ),
            },
            // sleep-ok: pace the idempotent quit stimulus and exit polls while the other select arm watches peer loss.
            () = tokio::time::sleep(Duration::from_millis(100)) => {}
        }
    }
}

/// Attach to a session whose agent exited, without consuming replay: the
/// terminal host keeps the exited terminal, so the attach must succeed at
/// once, and any refusal fails the test with the supervisor's reason.
async fn attach_exited_terminal(h: &Harness, session_id: &str) -> (u32, TermStream) {
    h.client
        .attach_at_boundary(session_id, 80, 24)
        .await
        .unwrap_or_else(|e| panic!("a session whose agent exited must still be attachable: {e:#}"))
}

/// PLAN_M2.md's list-status contract: once an agent exits ON ITS OWN — no
/// stop or delete involved — the next `ListSessions` must reflect that as
/// `Exited` with the exact exit code the terminal observed, not stay live
/// forever. `exited_agent_leaves_a_viewable_terminal` already proves the
/// terminal itself survives; this proves the status field tracks the same
/// event. The basic fake agent's own `quit` path exits 0, which is what
/// makes this an easy code to pin exactly (unlike a signal death).
#[farhelm_testtrace::test]
async fn exited_agent_lists_as_exited_with_its_exit_code() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let (chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    h.client.send_keys(chan, b"quit\r".to_vec()).await;

    // Exit-code precision, version-gated: see `wait_for_exit_code`.
    wait_for_exit_code(&h.client, &session.id, 0, 30).await;
}

/// A nonzero exit is reported precisely, not just "not alive" — the whole
/// point of carrying `exit_code` through instead of a boolean liveness
/// flag. A plain shell exit needs no fake-agent script at all: its code
/// is exactly what the terminal host records for its exited child.
///
/// The child exits at once, with no pause first: a terminal host spawns
/// its child itself, reaps it and journals the exit whether or not any
/// client is connected yet, and every stream it later serves carries that
/// exit record, so no setup step can lose the code. See
/// `crates/terminal-host/SPEC.md`, "Child exit and end of output".
#[farhelm_testtrace::test]
async fn nonzero_exit_lists_with_its_precise_code() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            "sh -c 'exit 3'",
            None,
            80,
            24,
        )
        .await
        .expect("create");

    // Exit-code precision, version-gated: see `wait_for_exit_code`.
    wait_for_exit_code(&h.client, &session.id, 3, 30).await;
}

/// Invocations that cannot become an argv fail the create outright, with
/// no session left behind — the same contract as a missing directory.
#[farhelm_testtrace::test]
async fn unparseable_invocations_error_without_creating_a_session() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let cwd = work.path().to_string_lossy().into_owned();

    let empty = h
        .client
        .create_session(&cwd, "", None, 80, 24)
        .await
        .expect_err("empty invocation must fail");
    assert!(empty.to_string().contains("empty"));
    assert_eq!(
        empty
            .downcast_ref::<SupervisorError>()
            .expect("an empty invocation must carry a SupervisorError")
            .kind(),
        ErrorKind::InvalidRequest,
        "an empty invocation is the caller's mistake, not a server fault"
    );

    let unterminated = h
        .client
        .create_session(&cwd, "claude 'unterminated", None, 80, 24)
        .await
        .expect_err("unparseable invocation must fail");
    let unterminated_text = unterminated.to_string();
    assert!(
        unterminated_text.contains("command: "),
        "the refusal names the field that failed to parse: {unterminated_text}"
    );
    // `RequestError` is attached as `.context(...)` over the `shell_words`
    // parse failure specifically so its own diagnostic keeps reaching the
    // user (see that struct's docs) — pin that it actually does, not just
    // that our own classification message survives.
    assert!(
        unterminated_text.contains("missing closing quote"),
        "error lost shell_words's own diagnostic: {unterminated_text}"
    );
    assert_eq!(
        unterminated
            .downcast_ref::<SupervisorError>()
            .expect("an unparseable invocation must carry a SupervisorError")
            .kind(),
        ErrorKind::InvalidRequest,
        "a shell-syntax error in the invocation is the caller's mistake, not a server fault"
    );

    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());
}

/// The launch shim's sentinel is what separates "could not start" from
/// "ran and exited" (R-158VX's error/exited split), and it is the entire
/// reason the shim exists — a shell-side sentinel after `exec` never
/// fires under zsh. Both directions are checked: failure writes it,
/// success does not. The shim must also unlink the spec on every path —
/// exec failure, malformed spec, and success alike — because it holds
/// the agent's full command line plus its spawn bearer credential, and
/// nothing else removes it before the next supervisor restart's sweep.
///
/// A plain `#[test]`: everything here is synchronous process spawning,
/// and it needs no terminal host, no supervisor, and no runtime.
#[farhelm_testtrace::test]
fn launch_shim_records_exec_failure_only_on_failure() {
    let dir = farhelm_teststate::tempdir().unwrap();

    let write_spec = |name: &str, argv: Vec<&str>| {
        let status_file = dir.path().join(format!("{name}.status"));
        let spec_path = dir.path().join(format!("{name}.json"));
        let spec = serde_json::json!({
            "argv": argv,
            "status_file": status_file.to_string_lossy(),
            "session_id": format!("test-{name}"),
            "session_token": format!("credential-{name}"),
            "supervisor_sock": dir.path().join("supervisor.sock"),
            "farhelm_bin_dir": dir.path(),
        });
        std::fs::write(&spec_path, spec.to_string()).unwrap();
        (spec_path, status_file)
    };

    let missing = dir.path().join("definitely-not-here");
    assert!(!missing.try_exists().unwrap());
    let (bad_spec, bad_status) = write_spec("bad", vec![missing.to_str().unwrap()]);
    let out = std::process::Command::new(farhelm_bin())
        .args(["internal", "launch"])
        .arg(&bad_spec)
        .output()
        .expect("run shim");
    assert!(!out.status.success(), "failed exec must exit nonzero");
    let sentinel = std::fs::read_to_string(&bad_status).expect("sentinel must exist");
    assert!(
        sentinel.contains("Farhelm could not run")
            && sentinel.contains(missing.to_str().unwrap())
            && sentinel.contains(&std::io::Error::from_raw_os_error(libc::ENOENT).to_string()),
        "sentinel must name the failure and its errno, got: {sentinel}"
    );
    assert!(
        !bad_spec.exists(),
        "the shim must unlink the credential-bearing spec even when exec fails"
    );

    let (ok_spec, ok_status) = write_spec("ok", vec!["true"]);
    let out = std::process::Command::new(farhelm_bin())
        .args(["internal", "launch"])
        .arg(&ok_spec)
        .output()
        .expect("run shim");
    assert!(out.status.success(), "successful exec must exit zero");
    assert!(
        !ok_status.exists(),
        "a successful exec must leave no sentinel — its absence is what makes an exit 'exited', not 'error'"
    );
    assert!(
        !ok_spec.exists(),
        "the shim must unlink the spec before exec — after it, no code of ours runs"
    );

    // A malformed spec takes the early-return path, which must unlink
    // too: a truncated spec still holds a credential prefix.
    let malformed_spec = dir.path().join("malformed.json");
    std::fs::write(&malformed_spec, b"{ not json").unwrap();
    let out = std::process::Command::new(farhelm_bin())
        .args(["internal", "launch"])
        .arg(&malformed_spec)
        .output()
        .expect("run shim");
    assert!(!out.status.success(), "malformed spec must exit nonzero");
    assert!(
        !malformed_spec.exists(),
        "the shim must unlink the spec even when it cannot parse it"
    );
}

/// A client kicked by a takeover does not keep typing into the terminal,
/// when both viewers share one connection.
///
/// This is the client's side of it: `SupervisorClient` refuses input on a
/// channel it was told is detached, so the ghost line never leaves it. The
/// supervisor enforces the same rather than trusting clients to stop, and
/// its `typing_from_a_client_that_lost_a_takeover_never_reaches_the_terminal`
/// is the test that fails without that check. Either check alone keeps this
/// test passing.
#[farhelm_testtrace::test]
async fn kicked_client_cannot_still_send_input() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (c1, rx1_replay, mut rx1) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach1");
    let mut seen1 = rx1_replay;
    wait_for(&mut rx1, &mut seen1, "FAKE-AGENT READY", 20).await;

    let (c2, rx2_replay, mut rx2) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach2");
    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "FAKE-AGENT READY", 15).await;

    // Ghost first, marker second, both on the same connection, so by the
    // time the marker echo arrives a ghost that reached the terminal would
    // show too.
    h.client.send_keys(c1, b"ghost-input\r".to_vec()).await;
    h.client.send_keys(c2, b"marker-input\r".to_vec()).await;
    wait_for(&mut rx2, &mut seen2, "marker-input", 15).await;

    let transcript = String::from_utf8_lossy(&seen2);
    assert!(
        !transcript.contains("ghost-input"),
        "input from a kicked attachment reached the terminal:\n{transcript}"
    );
}

/// A client kicked by a takeover from ANOTHER connection does not keep typing
/// either.
///
/// Channel ids are only unique per connection — every client numbers
/// from 1 — so the winner's channel id collides with the kicked client's.
/// The kicked client still learns of the takeover on its own connection and
/// refuses the ghost line itself, which is all this test shows. The
/// supervisor's own check compares the connection as well as the channel;
/// `typing_from_a_client_that_lost_a_takeover_never_reaches_the_terminal`
/// in its suite has a case for each half.
#[farhelm_testtrace::test]
async fn input_from_a_kicked_connection_is_dropped() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (loser_chan, rx1_replay, mut rx1) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach1");
    let mut seen1 = rx1_replay;
    wait_for(&mut rx1, &mut seen1, "FAKE-AGENT READY", 20).await;

    let winner = h.second_client().await;
    let (winner_chan, rx2_replay, mut rx2) = winner
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach2");
    assert_eq!(loser_chan, winner_chan, "both connections number from 1");
    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "FAKE-AGENT READY", 15).await;

    // The two inputs travel on different connections, so the winner's
    // later marker is not an ordering barrier for the loser. A
    // request/reply on the LOSING connection is: its reply proves the
    // supervisor processed whatever that client sent before the winner
    // marker lets this test finish.
    h.client
        .send_keys(loser_chan, b"ghost-xconn\r".to_vec())
        .await;
    h.client
        .list_sessions()
        .await
        .expect("barrier after kicked input");
    winner
        .send_keys(winner_chan, b"marker-xconn\r".to_vec())
        .await;
    wait_for(&mut rx2, &mut seen2, "marker-xconn", 15).await;

    let transcript = String::from_utf8_lossy(&seen2);
    assert!(
        !transcript.contains("ghost-xconn"),
        "input from a kicked connection reached the terminal:\n{transcript}"
    );
}

/// Losing the supervisor connection must fail everything promptly:
/// attached terminals get an explicit `Detached`, and later requests
/// error instead of hanging their HTTP handler forever. The client
/// carries a deliberate lock-ordering invariant for exactly this
/// (`fail_all`), and nothing else exercises it. Every wait is under a
/// timeout because a hang is precisely the failure under test.
#[farhelm_testtrace::test]
async fn connection_loss_detaches_terminals_and_fails_requests() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();

    // A separate connection routed through a severable relay: two duplex
    // pipes joined by copy tasks. Aborting the copy tasks drops every
    // relay half at once, so BOTH endpoints see a dead transport — which
    // is what a dead socket or broken ssh pipe looks like. (Aborting the
    // server's connection task instead would not work: the split write
    // half lives on in its writer task, so the client would never see
    // EOF.)
    let (client_side, relay_a) = tokio::io::duplex(1 << 20);
    let (relay_b, server_side) = tokio::io::duplex(1 << 20);
    let sup = Arc::clone(&h.sup);
    tokio::spawn(async move {
        let _ = handle_connection(sup, server_side).await;
    });
    let (mut ar, mut aw) = tokio::io::split(relay_a);
    let (mut br, mut bw) = tokio::io::split(relay_b);
    let relay_up = tokio::spawn(async move {
        let _ = tokio::io::copy(&mut ar, &mut bw).await;
    });
    let relay_down = tokio::spawn(async move {
        let _ = tokio::io::copy(&mut br, &mut aw).await;
    });
    let (r, w) = tokio::io::split(client_side);
    let client = SupervisorClient::start(r, w).await.expect("handshake");

    let session = client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script basic"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let (_chan, rx_replay, mut rx) = client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;

    // Sever the transport.
    relay_up.abort();
    relay_down.abort();

    let detached = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match rx.recv().await {
                Some(TermEvent::Detached(reason)) => return reason,
                // The replay-complete marker (PLAN_M5.md item 4) is
                // presentation metadata this loop is only waiting past,
                // exactly like ordinary data — its ordering contract has
                // its own coverage in the supervisor's `service::grid_stream`
                // tests and, helm-side, in
                // farhelm-helm's client.rs/lib.rs.
                Some(TermEvent::Data(_)) | Some(TermEvent::ReplayComplete) => continue,
                None => panic!("terminal stream closed without a Detached event"),
            }
        }
    })
    .await
    .expect("timed out waiting for Detached after connection loss");
    assert!(
        detached.reason.contains("connection lost"),
        "detach reason should say the connection is gone, got: {detached}"
    );

    let err = tokio::time::timeout(Duration::from_secs(10), client.list_sessions())
        .await
        .expect("request after connection loss must fail fast, not hang")
        .expect_err("request on a dead connection must error");
    assert!(
        err.to_string().contains("connection closed"),
        "unexpected error: {err:#}"
    );

    // The session must still be usable from a healthy connection. This
    // is the third trigger of the frozen-replay hazard (the other two —
    // takeover and voluntary detach — have their own tests): the dead
    // connection's forwarder must be aborted AND awaited before a new
    // attach opens its control-mode client, or the reattach renders the
    // replay and then never updates. Asserting on a FRESH echo, not the
    // replay, is what tells those apart — replay alone arrives either
    // way.
    let (chan, rx2_replay, mut rx2) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("reattach");
    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "FAKE-AGENT READY", 20).await;
    h.client
        .send_keys(chan, b"alive-after-loss\r".to_vec())
        .await;
    wait_for(&mut rx2, &mut seen2, "echo:", 15).await;
    wait_for(&mut rx2, &mut seen2, "alive-after-loss", 10).await;
}

/// A client may stop reading while it continues writing. The
/// supervisor's writer failure must terminate `handle_connection`
/// without waiting for read EOF, or that half-broken connection retains
/// its attachment state indefinitely.
#[farhelm_testtrace::test]
async fn supervisor_writer_failure_ends_a_half_broken_connection() {
    let h = harness().await;
    let (client_side, server_inner) = tokio::io::duplex(64 * 1024);
    let fail_writes = Arc::new(AtomicBool::new(false));
    let server_side = ToggleWriteFailure {
        inner: server_inner,
        fail_writes: Arc::clone(&fail_writes),
    };
    let sup = Arc::clone(&h.sup);
    let connection = tokio::spawn(async move { handle_connection(sup, server_side).await });
    let (read_half, write_half) = tokio::io::split(client_side);
    let mut reader = FrameReader::new(read_half);
    let mut writer = FrameWriter::new(write_half);
    handshake(&mut reader, &mut writer, "helm")
        .await
        .expect("handshake");

    // Keep the request direction healthy while making the supervisor's
    // next reply fail. The connection task must not wait for us to close
    // the still-open request writer.
    fail_writes.store(true, Ordering::SeqCst);
    writer
        .write_control(&ControlMsg::ListSessions { req_id: 42 })
        .await
        .expect("request reaches supervisor");

    let result = tokio::time::timeout(Duration::from_secs(5), connection)
        .await
        .expect("supervisor connection task hung after writer failure")
        .expect("connection task panicked");
    assert!(
        result
            .expect_err("writer failure must end the connection")
            .to_string()
            .contains("frame write to client failed")
    );
}

/// A peer that stops reading — without ever erroring — must not pin
/// `handle_connection` open forever.
///
/// Before `WRITER_DRAIN_TIMEOUT` existed, the shutdown tail did
/// `drop(tx); writer_task.await;` unconditionally. That is fine for the
/// write-*error* case (the `writer_failed` oneshot already ends the
/// connection promptly, pinned by the test above), but it has no answer
/// for a peer that just stops reading: a full TCP/pipe window with
/// nothing on the other end. The writer task's `write_frame` call parks
/// with no error to report, `writer_task.await` never resolves, and
/// `handle_connection` — plus every reply still queued for it — leaks
/// for the process lifetime. This test reproduces exactly that: flood
/// the supervisor with requests without ever reading a reply (so a real
/// backlog queues up), then close only the peer's write half so the
/// supervisor's read loop sees EOF and runs the shutdown tail with the
/// writer parked mid-write and a backlog behind it. This peer makes zero
/// progress for the rest of the test, so it stays a "gone" peer under
/// `drain_writer`'s no-progress window too — the case that test coverage
/// still holds for, even though the shutdown tail no longer enforces a
/// flat deadline. Without the fix this hangs forever; with it,
/// `handle_connection` returns once a full `WRITER_DRAIN_TIMEOUT` window
/// passes without a frame landing.
///
/// M2.5 bounded the writer queue, which changed how this same peer
/// misbehaves and made the test's original shape unable to reach its own
/// half-close: a peer that never reads still stalls the read loop on the
/// inline replies it sends to the full writer queue, so the flood below
/// backs up into the request direction. The request count below fits
/// inside the transport buffer even if the read loop stops draining it,
/// so the peer can reach its half-close without a writer stall timeout.
/// Keep that timeout longer than the test's 30-second deadline: otherwise
/// it could release an unconditional writer join and mask a missing
/// drain bound.
#[farhelm_testtrace::test]
async fn writer_never_reading_peer_does_not_hang_connection_shutdown() {
    let h = harness_with_timeouts(SupervisorTimeouts {
        writer_stall: Duration::from_secs(60),
        ..SupervisorTimeouts::default()
    })
    .await;

    // A SMALL duplex buffer — unlike the 1 MiB transports the other
    // tests in this file use — so the reply direction fills from a
    // modest, fast-to-send backlog instead of requiring an impractical
    // flood to reproduce the stall.
    let (client_side, server_side) = tokio::io::duplex(4 * 1024);
    let sup = Arc::clone(&h.sup);
    let handle = tokio::spawn(async move { handle_connection(sup, server_side).await });

    let (read_half, write_half) = tokio::io::split(client_side);
    let mut reader = FrameReader::new(read_half);
    let mut writer = FrameWriter::new(write_half);
    handshake(&mut reader, &mut writer, "helm")
        .await
        .expect("handshake");

    // Enough cheap requests to overflow the reply direction (about 4.6 KB
    // of replies against a 4 KiB buffer) and park the writer, but
    // few enough (a `ListSessions` request is a few dozen bytes) that
    // they all fit in this 4 KiB transport buffer on their own. That
    // second property is what keeps the flood from blocking the TEST:
    // since M2.5's bounded writer queue, the supervisor's read loop can
    // itself stall behind a peer that never reads, so this must not
    // depend on the read loop keeping up.
    for req_id in 0..64u64 {
        writer
            .write_control(&ControlMsg::ListSessions { req_id })
            .await
            .expect("request direction stays open; the supervisor keeps reading it");
    }

    // Half-close: the write half goes away while the read half (which
    // this test never touches) stays open. That is what makes the
    // supervisor's read loop observe EOF and enter the shutdown tail —
    // with the writer task still parked on an unwritable reply and a
    // full backlog queued behind it.
    writer.shutdown().await.expect("half-close write side");
    let shutdown_started = std::time::Instant::now();

    tokio::time::timeout(Duration::from_secs(30), handle)
        .await
        .expect("handle_connection must return within the bounded writer drain, not hang forever")
        .expect("connection task panicked")
        .expect("a peer closing its write half cleanly is not itself a connection error");
    // The premise is a writer parked on undeliverable replies, so only the
    // drain bound can end the connection. A return well before that bound
    // means every reply fit and the test exercised nothing; load can only
    // lengthen this, never shorten it.
    assert!(
        shutdown_started.elapsed() >= Duration::from_secs(4),
        "the writer must have been parked so the drain window ended the connection; returned after {:?}",
        shutdown_started.elapsed()
    );
}

/// The real socket transport: `Supervisor::serve` plus
/// `farhelm internal stdio`, which is the remote-host path with ssh
/// removed. Every other test bypasses both via an in-process pipe, so
/// without this the proxy's half-close, its final flush, and the
/// socket-path agreement between serve and connect are unexercised.
///
/// This is also the one test that sees the served socket on disk, so it
/// doubles as the check on serve()'s security-boundary side effects:
/// the launch-dir and socket modes (the ONLY authentication the
/// protocol has — dropping either mode-setting call silently yields
/// world-readable defaults under umask 022), and the startup sweep of
/// orphaned launch specs.
#[farhelm_testtrace::test]
async fn stdio_proxy_carries_a_real_session() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let state = farhelm_teststate::tempdir().expect("tempdir");
    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .expect("supervisor");
    // The state directory's `TestDir` ends this supervisor's hosts at drop,
    // panic or not.

    // An orphaned launch spec from a "previous run": serve() must sweep
    // it once — and only once — it owns the socket. It holds an agent
    // command line, which is why nothing may leave it behind.
    // Named the way a real launch names its files — per session AND
    // generation (`launch::spec_path_for_launch`) — because the sweep
    // recognizes its own naming and leaves anything else alone.
    let orphan = spec_path_for_launch(state.path(), "orphan", 0);
    std::fs::write(&orphan, b"{}").expect("plant orphan spec");

    let serving = Arc::clone(&sup);
    tokio::spawn(async move {
        let _ = serving.serve().await;
    });
    wait_for_supervisor_ready(state.path()).await;

    let mut child = tokio::process::Command::new(farhelm_bin())
        .args(["internal", "stdio", "--state-dir"])
        .arg(state.path())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn stdio proxy");
    let stdout = child.stdout.take().expect("piped stdout");
    let stdin = child.stdin.take().expect("piped stdin");
    let client = SupervisorClient::start(stdout, stdin)
        .await
        .expect("handshake over the stdio proxy");

    // The handshake above required serve()'s accept loop, which starts
    // only after the sweep — so the orphan must be gone by now.
    assert!(
        !orphan.exists(),
        "serve() must sweep orphaned launch specs at startup"
    );
    {
        use std::os::unix::fs::PermissionsExt;
        // The launch dir, not the state dir: tempfile creates the state
        // dir 0700 itself, so asserting on it would pass with the mode
        // logic deleted. The launch dir is created by ensure_private_dir
        // in this very flow, so its mode is actually the code's doing.
        let launch = state.path().join("launch");
        let dir_mode = std::fs::metadata(&launch).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700, "launch dir must be owner-only");
        let sock = state.path().join("supervisor.sock");
        let sock_mode = std::fs::metadata(&sock).unwrap().permissions().mode() & 0o777;
        assert_eq!(sock_mode, 0o600, "supervisor socket must be owner-only");
    }

    let work = farhelm_teststate::tempdir().unwrap();
    let session = client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script basic"),
            None,
            80,
            24,
        )
        .await
        .expect("create over proxy");
    let (chan, rx_replay, mut rx) = client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 25).await;
    client
        .send_keys(chan, b"through-the-proxy\r".to_vec())
        .await;
    wait_for(&mut rx, &mut seen, "through-the-proxy", 15).await;
}

/// An untitled session takes its title from the working directory, and a
/// created session actually appears in the list — the positive form of
/// the assertion the error tests only make negatively.
#[farhelm_testtrace::test]
async fn created_sessions_are_listed_with_a_derived_title() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let basename = work
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let invocation = fixture_cmd("fake-agent --script basic");

    let session = h
        .client
        .create_session(&work.path().to_string_lossy(), &invocation, None, 80, 24)
        .await
        .expect("create");
    assert_eq!(session.title, basename);
    assert_eq!(
        session.status,
        SessionStatus::Unknown,
        "SessionCreated's own reply must carry the create-time placeholder, not a fabricated \
         live — creation establishes only that the session and terminal exist, not that the \
         agent's exec succeeded (see ControlMsg::SessionCreated's own docs)"
    );

    let listed = h.client.list_sessions().await.expect("list");
    // Liveness and metadata are asserted SEPARATELY, deliberately: which
    // live status a session reports is the sampler's business (and changes
    // as it sharpens), while "every other field round-trips" is this
    // test's. Comparing the whole record against one hard-coded live
    // status would couple this test to a classification it is not about.
    let [row] = listed.sessions.as_slice() else {
        panic!(
            "exactly one session must be listed, got {:?}",
            listed.sessions
        );
    };
    assert_eq!(
        *row,
        with_status(session.clone(), row.status.clone()),
        "and every other field must match what the create reply reported"
    );
    assert_eq!(listed.sessions[0].invocation, invocation);
    // This first reply proves the create's metadata reached the list intact.
    // Liveness is sampled from the terminal and may lag that reply, so it has its own
    // bounded observation rather than weakening the metadata assertion.
    wait_for_live_status(&h.client, &session.id, 30).await;
}

/// Attaching to a session id the supervisor does not know must fail with
/// an error naming the session, and must not damage the connection — the
/// handler's contract is that per-request failures answer with an Error
/// message, never by killing the shared connection. This also exercises
/// the client's attach-failure cleanup (the pre-registered terminal
/// channel must be released, not leaked).
#[farhelm_testtrace::test]
async fn attach_to_unknown_session_errors_and_connection_survives() {
    let h = harness().await;

    let err = h
        .client
        .attach_at_boundary("definitely-not-a-session", 80, 24)
        .await
        .expect_err("attach to an unknown session must fail");
    assert!(
        err.to_string().contains("no such session"),
        "error must name the problem, got: {err:#}"
    );
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("an unknown-session attach must carry a SupervisorError")
            .kind(),
        ErrorKind::NotFound,
        "an unknown session id is a not-found, not a bad request or server fault"
    );

    // The connection is still serviceable after the refused request.
    assert!(
        h.client
            .list_sessions()
            .await
            .expect("connection must survive a refused attach")
            .sessions
            .is_empty()
    );
}

/// Two supervisors must never own one state dir: the second `serve()`
/// has to refuse while the first is alive (atomically — the lock, not a
/// probe-then-remove dance, is what prevents the TOCTOU where the loser
/// unlinks the winner's freshly bound socket), and a stale socket file
/// left by a dead supervisor must not block the next one from binding.
#[farhelm_testtrace::test]
async fn serve_refuses_a_second_supervisor_but_replaces_a_stale_socket() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");

    // Half 1: live supervisor → second serve() refuses.
    let state = farhelm_teststate::tempdir().expect("tempdir");
    let sup1 = supervisor_on(state.path()).await.expect("supervisor 1");
    let serving = Arc::clone(&sup1);
    tokio::spawn(async move {
        let _ = serving.serve().await;
    });
    let sock = state.path().join("supervisor.sock");
    wait_for_supervisor_ready(state.path()).await;
    let sup2 = supervisor_on(state.path()).await.expect("supervisor 2");
    let err = sup2
        .serve()
        .await
        .expect_err("a second supervisor on the same state dir must refuse");
    assert!(
        err.to_string().contains("already running"),
        "refusal must say why, got: {err:#}"
    );
    // The winner's socket must still be there — the loser must not have
    // unlinked it on its way out.
    assert!(
        sock.exists(),
        "refused supervisor must not remove the live socket"
    );

    // Half 2: stale socket file (no listener behind it) → serve() binds.
    let state2 = farhelm_teststate::tempdir().expect("tempdir");
    let sup3 = supervisor_on(state2.path()).await.expect("supervisor 3");
    let stale = state2.path().join("supervisor.sock");
    std::fs::write(&stale, b"").expect("plant stale socket file");
    let serving = Arc::clone(&sup3);
    tokio::spawn(async move {
        let _ = serving.serve().await;
    });
    wait_for_stale_socket_replacement(state2.path()).await;
}

/// Prove a replacement supervisor accepts connections despite a stale path.
///
/// Path existence cannot distinguish the planted stale socket file from
/// a bound listener. Keep the ten-second cancellation bound around the
/// complete connection attempt, as in the original ownership test.
async fn wait_for_stale_socket_replacement(state: &std::path::Path) {
    let connected = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if farhelm_supervisor::service::connect(state).await.is_ok() {
                return;
            }
            // sleep-ok: observe an accepted connection after the replacement server binds; the planted path alone is not readiness.
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await;
    assert!(
        connected.is_ok(),
        "a stale socket file must not stop the next supervisor from binding"
    );
}

/// The stdio proxy's half-close contract: stdin EOF must not tear the
/// proxy down before replies still in flight from the supervisor reach
/// stdout — and once the supervisor closes, the proxy process must
/// actually exit (its stdin read parks on the blocking pool, which a
/// plain runtime drop would wait on forever; over ssh a lingering proxy
/// keeps the channel open and turns a supervisor crash into a silently
/// frozen terminal). The wait_with_output timeout pins the exit; the
/// reply assertion pins the half-close.
#[farhelm_testtrace::test]
async fn stdio_proxy_half_close_delivers_in_flight_replies() {
    use tokio::io::AsyncWriteExt;

    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let state = farhelm_teststate::tempdir().expect("tempdir");
    let sup = supervisor_on(state.path()).await.expect("supervisor");
    let serving = Arc::clone(&sup);
    tokio::spawn(async move {
        let _ = serving.serve().await;
    });
    wait_for_supervisor_ready(state.path()).await;

    // Raw frames, no SupervisorClient: hello then a request, then EOF —
    // the reply is "in flight" precisely because stdin closed first.
    let mut input = Vec::new();
    Frame::control(&ControlMsg::hello("helm"))
        .encode(&mut input)
        .unwrap();
    Frame::control(&ControlMsg::ListSessions { req_id: 1 })
        .encode(&mut input)
        .unwrap();

    let mut child = tokio::process::Command::new(farhelm_bin())
        .args(["internal", "stdio", "--state-dir"])
        .arg(state.path())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn stdio proxy");
    let mut stdin = child.stdin.take().expect("piped stdin");
    stdin.write_all(&input).await.expect("write frames");
    drop(stdin); // EOF: half-closes the proxy's upstream

    let out = tokio::time::timeout(Duration::from_secs(15), child.wait_with_output())
        .await
        .expect("proxy must exit once the supervisor side closes — a hang here is the bug")
        .expect("proxy output");
    assert!(out.status.success(), "proxy must exit cleanly");

    let mut rest: &[u8] = &out.stdout;
    let mut got_reply = false;
    while let Some((frame, used)) = Frame::decode(rest).expect("well-formed frames on stdout") {
        if frame.kind == FrameKind::Control
            && let Ok(ControlMsg::SessionList { req_id: 1, .. }) = parse_control(&frame)
        {
            got_reply = true;
        }
        rest = &rest[used..];
    }
    assert!(
        got_reply,
        "the reply in flight at stdin EOF must still reach stdout"
    );
}

/// A Detach from a kicked connection must not tear down the winner's
/// attachment.
///
/// The helm calls `detach` unconditionally on every terminal teardown
/// path, so after a cross-connection takeover the kicked helm's routine
/// cleanup carries the COLLIDING channel id (both connections number
/// from 1) — only the connection-identity half of the Detach guard
/// stands between that cleanup and the winner's live attachment. Its
/// siblings (input, resize) have this exact test; before this one,
/// deleting `same_channel` from the Detach arm failed nothing.
#[farhelm_testtrace::test]
async fn detach_from_a_kicked_connection_does_not_kill_the_winner() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (loser_chan, rx1_replay, mut rx1) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach1");
    let mut seen1 = rx1_replay;
    wait_for(&mut rx1, &mut seen1, "FAKE-AGENT READY", 20).await;

    let winner = h.second_client().await;
    let (winner_chan, rx2_replay, mut rx2) = winner
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach2");
    assert_eq!(loser_chan, winner_chan, "both connections number from 1");
    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "FAKE-AGENT READY", 15).await;

    // The kicked helm's routine cleanup: same channel id, wrong
    // connection. The winner's terminal must stay live — proven by a
    // fresh echo, which a torn-down forwarder can never deliver.
    h.client.detach(loser_chan).await;
    h.client
        .list_sessions()
        .await
        .expect("barrier after foreign detach");
    winner
        .send_keys(winner_chan, b"survived-foreign-detach\r".to_vec())
        .await;
    wait_for(&mut rx2, &mut seen2, "survived-foreign-detach", 15).await;
}

/// Creating a session with degenerate dimensions must clamp, exactly
/// like the resize path: a terminal host refuses a spec outside its size
/// range, so without the clamp the create fails outright — and every other
/// test creates at sane sizes, so deleting the clamp used to fail nothing.
#[farhelm_testtrace::test]
async fn create_with_degenerate_size_clamps_to_1x1() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();

    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script basic"),
            None,
            0,
            0,
        )
        .await
        .expect("create with 0x0 must succeed via the clamp");
    wait_for_geometry(&h, &session.id, "1x1").await;

    // And the session is real, not just accepted: it must be listed.
    let listed = h.client.list_sessions().await.expect("list");
    assert!(listed.sessions.iter().any(|s| s.id == session.id));
}

/// PLAN_M2.md's headline SQLite behavior: session metadata must survive
/// the supervisor process, not just the terminal underneath it.
///
/// The harness's supervisor is drained and replaced by a brand-new one on
/// the same state dir (`Harness::restart_supervisor`), standing in for a
/// restarted process. The session's terminal host is left running
/// throughout, which is the normal shape PLAN_M2.md describes: the terminal
/// outliving a supervisor restart. Listing alone would not catch a bug that
/// persists metadata but loses the live reconnect, so this also attaches and
/// round-trips input through the reloaded entry.
#[farhelm_testtrace::test]
async fn persisted_sessions_survive_a_supervisor_restart() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let h = h
        .restart_supervisor(|state| async move {
            crate::harness::new_supervisor(
                &state,
                farhelm_bin().into(),
                SupervisorTimeouts::default(),
                scopeless_seams(),
            )
            .await
            .expect("second supervisor construction on the same state dir")
        })
        .await;
    let (sup2, client2) = (Arc::clone(&h.sup), Arc::clone(&h.client));

    // The in-process replacement has no activity ticker, so its deliberately
    // provisional status remains `Unknown` even though its terminal already
    // runs. Assert the lifecycle fact directly before reading the durable
    // row whose status may still await sampler evidence.
    wait_for_live_agent(&sup2, h.state.path(), &session.id, 30).await;
    let listed = client2
        .list_sessions()
        .await
        .expect("the restarted supervisor must list the persisted session")
        .sessions;
    let [row] = listed.as_slice() else {
        panic!("exactly one session must be listed, got {listed:?}");
    };
    assert!(
        row.status.is_live() || row.status == SessionStatus::Unknown,
        "a session whose terminal host survived the restart must not list as exited: {row:?}"
    );
    assert_eq!(
        *row,
        with_status(session.clone(), row.status.clone()),
        "and its metadata must round-trip identically from SQLite"
    );

    let (chan, rx_replay, mut rx) = client2
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach must succeed: the terminal host is still running");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    client2.send_keys(chan, b"still-alive\r".to_vec()).await;
    wait_for(&mut rx, &mut seen, "echo:", 10).await;
    wait_for(&mut rx, &mut seen, "still-alive", 5).await;
}

/// PLAN_M2.md's "restart gap": a session whose terminal did NOT survive a
/// supervisor restart must still be listed — the whole point of persisting
/// metadata separately from terminal liveness — but attaching to it must
/// fail loudly rather than fabricate a terminal that no longer exists.
///
/// Every terminal of the state directory is ended directly
/// (`end_all_terminals`), standing in for "the machine rebooted" or "the
/// terminal died independently of the supervisor" — the case M1 had no
/// answer for at all (the session simply vanished from the in-memory map).
/// The second supervisor finds no host at the row's socket, so the reloaded
/// row's terminal genuinely is not there — this is not a mocked failure.
#[farhelm_testtrace::test]
async fn restart_gap_lists_sessions_without_a_terminal_and_attach_fails() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    end_all_terminals(h.state.path()).await;

    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state)
                .await
                .expect("second supervisor construction after the terminals were ended")
        })
        .await;
    let client2 = Arc::clone(&h.client);

    let listed = client2
        .list_sessions()
        .await
        .expect("list after restart gap");
    // The persisted row survives the loss of the terminal it described, and
    // says that it has none, so the app offers recovery instead of attaching.
    let mut expected = with_status(session.clone(), SessionStatus::Exited { exit_code: None });
    expected.terminal_missing = true;
    assert_eq!(
        listed.sessions,
        vec![expected],
        "a session must stay listed even once its terminal is gone — vanishing is \
         exactly what this PR exists to prevent — and the restart-gap entry (no terminal \
         at all) must list as exited with no exit code to fabricate, PLAN_M2.md's \
         restart-gap status contract"
    );

    let err = client2
        .attach_at_boundary(&session.id, 80, 24)
        .await
        .expect_err("attach must fail: this entry's terminal did not survive the restart");
    assert!(
        err.to_string()
            .contains("terminal is not available on this host"),
        "error must name the missing terminal, got: {err:#}"
    );
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("a terminal-less attach must carry a SupervisorError")
            .kind(),
        ErrorKind::NotFound,
        "a vanished terminal is a not-found, not a bad request or server fault"
    );
}

/// The restart-gap decision is PER SESSION, not one answer applied to the
/// whole reloaded batch.
///
/// Two sessions exist; only one's terminal is ended directly (the other is
/// left untouched). An implementation that probes once and reuses the
/// answer for every row — or that otherwise conflates "every terminal is
/// gone" with "this one session's terminal is gone" — would either lose
/// the live session too or
/// wrongly keep the dead one attachable; this test fails either way,
/// which is exactly the coverage gap a single-session restart-gap test
/// cannot close.
#[farhelm_testtrace::test]
async fn restart_gap_is_decided_per_session() {
    let h = harness().await;
    let (alive_session, _work1) = basic_session(&h).await;
    let (dead_session, _work2) = basic_session(&h).await;

    end_agent_terminal(Some(&h.sup), h.state.path(), &dead_session.id).await;

    let h = h
        .restart_supervisor(|state| async move {
            crate::harness::new_supervisor(
                &state,
                farhelm_bin().into(),
                SupervisorTimeouts::default(),
                scopeless_seams(),
            )
            .await
            .expect("second supervisor construction after one session's terminal was ended")
        })
        .await;
    let (sup2, client2) = (Arc::clone(&h.sup), Arc::clone(&h.client));

    // As above, the replacement has no sampler task in this in-process
    // harness. The terminal is the lifecycle oracle; status may remain
    // provisional.
    wait_for_live_agent(&sup2, h.state.path(), &alive_session.id, 30).await;
    let mut listed = client2
        .list_sessions()
        .await
        .expect("the replacement supervisor must list both sessions")
        .sessions;
    listed.sort_by(|a, b| a.id.cmp(&b.id));
    let find = |id: &str| {
        listed
            .iter()
            .find(|s| s.id == id)
            .unwrap_or_else(|| panic!("session {id} missing from the list: {listed:?}"))
    };
    // The surviving session's live status is asserted as LIVENESS while
    // the dead one's is asserted exactly: which of running/waiting/idle a
    // healthy agent reports is the sampler's call, but "exited with no
    // code" is a specific claim about a session whose terminal really is gone.
    let survivor = find(&alive_session.id);
    assert!(
        survivor.status.is_live() || survivor.status == SessionStatus::Unknown,
        "the session whose terminal host survived must not list as exited: {survivor:?}"
    );
    assert_eq!(
        *survivor,
        with_status(alive_session.clone(), survivor.status.clone()),
        "and the rest of its metadata must round-trip unchanged"
    );
    // The dead row keeps its metadata, lists as exited, and says its
    // terminal is missing; the survivor's comparison above says it is not.
    let mut expected_dead = with_status(
        dead_session.clone(),
        SessionStatus::Exited { exit_code: None },
    );
    expected_dead.terminal_missing = true;
    assert_eq!(
        *find(&dead_session.id),
        expected_dead,
        "only the one whose terminal was actually ended must list as exited"
    );
    assert_eq!(
        listed.len(),
        2,
        "both sessions must remain listed regardless of which one's terminal died"
    );

    let (chan, rx_replay, mut rx) = client2
        .attach_live(&alive_session.id, 80, 24)
        .await
        .expect("the untouched session must still attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    client2.send_keys(chan, b"still-alive\r".to_vec()).await;
    wait_for(&mut rx, &mut seen, "echo:", 10).await;
    wait_for(&mut rx, &mut seen, "still-alive", 5).await;

    let err = client2
        .attach_at_boundary(&dead_session.id, 80, 24)
        .await
        .expect_err("the killed session's attach must fail");
    assert!(
        err.to_string()
            .contains("terminal is not available on this host"),
        "error must name the missing terminal, got: {err:#}"
    );
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("a terminal-less attach must carry a SupervisorError")
            .kind(),
        ErrorKind::NotFound,
        "a vanished terminal is a not-found, not a bad request or server fault"
    );
}

// Not tested here: a DB write failure during `create_session` (the
// unwind path that ends the just-started terminal host). Reproducing it needs
// fault injection into the SQLite connection or the filesystem beneath
// it, which M3 is expected to bring a seam for (PLAN.md's milestone
// ladder). A filesystem hack (a read-only database file, say) would buy
// little signal this far ahead of that seam existing, so it is skipped
// rather than improvised. The unwind logic itself — end the host, still
// return the DB error — is covered by code review and the ordinary
// create-path tests exercising the happy side of the same call.

/// The acceptance test for process-tree stop (PLAN_M2.md step 4 / M2
/// acceptance criterion 2): stopping a session must kill not just the
/// agent but every descendant it spawned, three levels deep — the
/// spawner process itself, the `sh` it forks, and the `sleep` `sh` forks
/// in turn. The `spawner` fixture exists exactly for this — a plain
/// script has nothing whose death would prove tree-kill rather than
/// single-process kill. The `sh` and the `sleep` ignore SIGHUP, which the
/// test checks first: otherwise the kernel's hangup after the agent's death
/// would end them, and a stop that killed only the agent would pass.
///
/// Also covers stop's other headline properties in the same run: the
/// session stays listed (both through this process's own client AND a
/// FRESH `Supervisor` on the same state dir, which is what actually
/// proves the DB row survived rather than merely this process's
/// in-memory map), and a fresh attach still works and replays the
/// pre-stop scrollback — stop leaves the terminal viewable, it does not
/// tear anything down.
#[farhelm_testtrace::test]
async fn stop_kills_the_whole_process_tree() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let self_pid = extract_pid(&seen, "SELF-PID:");
    let child_pid = extract_pid(&seen, "CHILD-PID:");
    assert_ne!(
        self_pid, child_pid,
        "test fixture must report two distinct pids"
    );
    let grandchild_pid = wait_for_child(child_pid, 10).await;
    assert!(
        ignores_hangup(grandchild_pid),
        "premise: only the stop may end the agent's descendants, not the terminal's hangup"
    );

    h.client.stop_session(&session.id).await.expect("stop");

    wait_until_pid_gone(self_pid, 15).await;
    wait_until_pid_gone(child_pid, 15).await;
    wait_until_pid_gone(grandchild_pid, 15).await;

    // Status is computed fresh from the terminal at list time, not pushed,
    // so the agent's death being recorded and this list call race each
    // other — this polls for the EVENTUAL exited classification rather
    // than asserting on a single read that might land before the flip.
    // What is under test is only that the session ends up classified
    // `Exited`, not which exact code it carries: PLAN_M2.md's status test
    // list, item (e), says "assert exited, don't over-pin the code" —
    // so a SIGKILL death's recorded code is deliberately left unasserted.
    let found = wait_for_non_live_status(&h.client, &session.id, 15).await;
    assert_eq!(found.id, session.id);
    assert_eq!(found.title, session.title);
    assert_eq!(found.cwd, session.cwd);
    assert_eq!(found.invocation, session.invocation);
    assert!(
        matches!(found.status, SessionStatus::Exited { .. }),
        "a stopped session must list as exited, got {:?}",
        found.status
    );

    // A fresh Supervisor on the same state dir is what actually proves
    // the row survived in SQLite, not just this process's own map — the
    // same reasoning `persisted_sessions_survive_a_supervisor_restart`
    // applies to create.
    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state)
                .await
                .expect("second supervisor construction on the same state dir")
        })
        .await;
    let client2 = Arc::clone(&h.client);
    let listed2 = client2
        .list_sessions()
        .await
        .expect("list from fresh supervisor");
    assert_eq!(
        listed2.sessions.len(),
        1,
        "a stopped session's row must survive a supervisor restart"
    );
    assert_eq!(listed2.sessions[0].id, session.id);
    assert!(
        matches!(listed2.sessions[0].status, SessionStatus::Exited { .. }),
        "the row's session is still dead after the restart too, got {:?}",
        listed2.sessions[0].status
    );

    h.client.detach(chan).await;
    let (_chan2, rx2_replay, mut rx2) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("a stopped session's terminal must still be attachable");
    let mut replay = rx2_replay;
    wait_for(&mut rx2, &mut replay, "SELF-PID", 15).await;
}

/// The SIGKILL half of `kill_process_tree`'s sequence: a child that traps
/// and discards SIGTERM must still die, because the sweep escalates to
/// SIGSTOP-quiesce and then SIGKILL rather than giving up once SIGTERM
/// alone fails. The `spawner-stubborn` fixture's child would survive
/// forever under a SIGTERM-only kill, so its death here is what pins the
/// escalation actually runs, not just that SIGTERM is sent.
///
/// The plain harness launches without a cgroup scope, so it is
/// `kill_process_tree`'s escalation this pins. `kill_scope`'s own, by
/// `systemctl kill`, is the scope-gated tests' subject. The child ignores
/// HUP as well as TERM on purpose: otherwise it can die to the pty hangup
/// moments after the root process, and this test pass without any SIGKILL
/// ever being sent.
///
/// Waits for `stubborn-ready` (written by the child itself, AFTER
/// installing the trap) before stopping — without that wait, a stop
/// racing the child's own startup could catch it before `trap ''` has
/// run, and SIGTERM would kill it the ordinary way, silently defeating
/// the point of this test.
/// The session marker owns the whole stubborn tree from creation, even
/// if attachment or readiness fails before either PID can be extracted.
#[farhelm_testtrace::test]
async fn stop_kills_a_child_that_ignores_sigterm() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner-stubborn"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let self_pid = extract_pid(&seen, "SELF-PID:");
    let child_pid = extract_pid(&seen, "CHILD-PID:");
    // The ignored HUP/TERM dispositions survive exec into the child's
    // `sleep`. This targeted guard complements the marker's whole-tree
    // cleanup, covering the published PID even if it later loses its marker.
    // Its start-time check keeps it harmless after a successful stop has
    // already reaped and recycled the pid.
    let _child_cleanup = PidKillGuard::arm(child_pid);
    wait_for_file(&work.path().join("stubborn-ready"), 10).await;

    h.client.stop_session(&session.id).await.expect("stop");

    wait_until_pid_gone(self_pid, 15).await;
    wait_until_pid_gone(child_pid, 15).await;
}

/// The whole point of spawning `ListSessions`/`StopSession`/
/// `DeleteSession` (`service.rs`'s `handle_control`, per those arms' own
/// comments): a slow one in flight must not stall a cheap, unrelated
/// request on the SAME connection behind it. `stop_session` against a
/// `spawner-stubborn` session is the slow one here: its child ignores
/// SIGTERM (and SIGHUP), so the stop waits out its whole grace before the
/// SIGKILL — `kill_process_tree`'s, since the plain harness launches
/// without a scope. It ends early only once EVERY signalled process is
/// gone, and this child never is until the SIGKILL.
/// An unknown-session `attach` is about as cheap as a request gets: one
/// lock-guarded map lookup, nothing that reaches a terminal host.
///
/// The observable that teardown has BEGUN is the agent process's own death:
/// the fake agent itself dies to the SIGTERM within milliseconds, while
/// the stubborn child keeps the stop in flight for the rest of the grace.
/// A plain `spawner` child would not do: it dies to SIGTERM too, which
/// ends the grace at once and leaves no window for the cheap request.
///
/// Reverting the handlers to plain inline `await`s would fail this: the
/// connection's single serial read loop would not even read the attach
/// request's frame off the wire until the stop request ahead of it had
/// been handled to completion, let alone reply to it first.
/// Whole-tree cleanup is armed at creation because a readiness failure
/// must not leave the ignored-signal child alive outside this test.
#[farhelm_testtrace::test]
async fn cheap_request_completes_before_a_slow_spawned_handler_in_flight() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner-stubborn"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());
    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    // Written by the child AFTER its trap is installed: a stop racing the
    // child's own startup would otherwise kill it the ordinary way and end
    // the grace at once, silently removing the window this test needs.
    wait_for_file(&work.path().join("stubborn-ready"), 10).await;

    let self_pid = extract_pid(&seen, "SELF-PID:");
    let child_pid = extract_pid(&seen, "CHILD-PID:");
    let _child_cleanup = PidKillGuard::arm(child_pid);

    assert!(
        observed_process_can_run(self_pid).await,
        "test setup: the root process must be alive before stop"
    );
    assert!(
        observed_process_can_run(child_pid).await,
        "test setup: the published stubborn child must be alive before stop"
    );

    // Kick off the slow stop without awaiting it yet.
    let stop_client = Arc::clone(&h.client);
    let stop_session_id = session.id.clone();
    let stop_done = Arc::new(AtomicBool::new(false));
    let stop_done_writer = Arc::clone(&stop_done);
    let stop_task = tokio::spawn(async move {
        stop_client
            .stop_session(&stop_session_id)
            .await
            .expect("stop");
        stop_done_writer.store(true, Ordering::SeqCst);
    });

    // The root process cannot exit normally during this test, so its death
    // proves the server has started teardown (spawning the client task
    // proves nothing about server dispatch), while the stubborn child is
    // what keeps that teardown in flight. Keep both completion assertions:
    // the death alone does not prove that stop remains in flight while the
    // cheap request is handled.
    wait_for_observed_process_exit(self_pid).await;
    assert!(
        observed_process_can_run(child_pid).await,
        "test setup: the stubborn child must still be alive, holding the stop in its grace"
    );
    assert!(
        !stop_done.load(Ordering::SeqCst),
        "test setup: the slow stop must still be in flight at this point"
    );

    let cheap_result = h
        .client
        .attach_at_boundary("definitely-not-a-session", 80, 24)
        .await;
    assert!(
        cheap_result.is_err(),
        "an unknown-session attach must still fail fast"
    );
    assert!(
        !stop_done.load(Ordering::SeqCst),
        "the cheap request must complete WHILE the slow stop is still in flight"
    );

    stop_task.await.expect("stop task panicked");
}

/// Observe one fixture PID without interpreting unreadable process data as exit.
///
/// Both supported platforms provide `ps`; macOS has no `/proc`. Zombies
/// count as exited because they cannot execute, even when an orphan's new
/// parent has not reaped it. An empty process selection is accepted only
/// when a kernel existence probe also confirms absence. Other observation
/// failures are setup failures, never evidence that stop was dispatched.
async fn observed_process_can_run(pid: u32) -> bool {
    let output = tokio::time::timeout(
        Duration::from_secs(3),
        tokio::process::Command::new("ps")
            .args(["-p", &pid.to_string(), "-o", "stat="])
            .env("LC_ALL", "C")
            .kill_on_drop(true)
            .output(),
    )
    .await
    .expect("process-state observation timed out")
    .expect("run ps for the fixture PID");
    let state = std::str::from_utf8(&output.stdout)
        .expect("ps state must be UTF-8")
        .trim();
    if state.is_empty() && output.status.code() == Some(1) && output.stderr.is_empty() {
        // SAFETY: signal zero does not signal the process; it asks the
        // kernel whether this positive, fixture-owned PID still exists.
        assert!(pid > 0 && pid <= i32::MAX as u32);
        let result = unsafe { libc::kill(pid as i32, 0) };
        let error = std::io::Error::last_os_error();
        assert!(
            result == -1 && error.raw_os_error() == Some(libc::ESRCH),
            "ps omitted fixture pid {pid} without confirmed kernel absence: {result}, {error}"
        );
        return false;
    }
    assert!(
        output.status.success()
            && output.stderr.is_empty()
            && state.split_whitespace().count() == 1,
        "cannot observe fixture pid {pid}: {output:?}"
    );
    let status = state.as_bytes()[0];
    assert!(
        b"RSDTtIWUZ".contains(&status),
        "unexpected process state for fixture pid {pid}: {state:?}"
    );
    status != b'Z'
}

/// Wait for the child observed alive before stop to become unable to execute.
///
/// This supplies a server-side teardown witness for the dispatch test;
/// the caller must still prove that stop has not completed when the cheap
/// request returns. Missing inspection facilities must fail this wait.
async fn wait_for_observed_process_exit(pid: u32) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while observed_process_can_run(pid).await {
        assert!(
            tokio::time::Instant::now() < deadline,
            "fixture pid {pid} never exited"
        );
        // sleep-ok: poll the previously live child for teardown while preserving the caller's separate in-flight completion checks.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Stop must be idempotent both in the ordinary sense (calling it twice on
/// a live session) and across the restart gap (a session whose terminal
/// never came back has nothing running, so "make sure nothing is running"
/// already holds).
#[farhelm_testtrace::test]
async fn stop_is_idempotent() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    h.client
        .stop_session(&session.id)
        .await
        .expect("first stop");
    h.client
        .stop_session(&session.id)
        .await
        .expect("second stop on an already-stopped session must also succeed");

    // A restart-gap (terminal-less) session, mirroring
    // `restart_gap_lists_sessions_without_a_terminal_and_attach_fails`.
    let (gap_session, _work2) = basic_session(&h).await;
    end_agent_terminal(Some(&h.sup), h.state.path(), &gap_session.id).await;
    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state)
                .await
                .expect("second supervisor construction after one session's terminal was ended")
        })
        .await;
    let client2 = Arc::clone(&h.client);
    client2
        .stop_session(&gap_session.id)
        .await
        .expect("stopping a terminal-less session must succeed: nothing can be running");
}

/// Unknown ids are the one failure mode stop and delete share, and both
/// must report it the same way `Attach` does.
#[farhelm_testtrace::test]
async fn stop_unknown_session_is_not_found() {
    let h = harness().await;
    let err = h
        .client
        .stop_session("does-not-exist")
        .await
        .expect_err("stop of an unknown session must fail");
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("must carry a SupervisorError")
            .kind(),
        ErrorKind::NotFound
    );
}

/// See `stop_unknown_session_is_not_found`.
#[farhelm_testtrace::test]
async fn delete_unknown_session_is_not_found() {
    let h = harness().await;
    let err = h
        .client
        .delete_session("does-not-exist")
        .await
        .expect_err("delete of an unknown session must fail");
    assert_eq!(
        err.downcast_ref::<SupervisorError>()
            .expect("must carry a SupervisorError")
            .kind(),
        ErrorKind::NotFound
    );
}

/// Delete must remove all three of a session's traces: the in-memory
/// entry, the terminal backing it, and the SQLite row —
/// the last checked through a SECOND, independent `Supervisor` on the same
/// state dir, exactly like `create_in_missing_directory_errors` does for
/// creation, since only that proves the row is really gone rather than
/// merely absent from this one process's map.
#[farhelm_testtrace::test]
async fn delete_removes_session_terminal_and_row() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let terminal = RecordedTerminal::of(h.state.path(), &session.id).await;
    assert!(
        terminal.exists().await,
        "premise: the session's terminal runs"
    );

    h.client.delete_session(&session.id).await.expect("delete");

    assert!(
        h.client.list_sessions().await.unwrap().sessions.is_empty(),
        "a deleted session must not stay listed"
    );

    assert!(
        !terminal.exists().await,
        "the terminal backing a deleted session must be gone"
    );

    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state)
                .await
                .expect("second supervisor construction on the same state dir")
        })
        .await;
    let client2 = Arc::clone(&h.client);
    assert!(
        client2.list_sessions().await.unwrap().sessions.is_empty(),
        "the row must really be gone, not just absent from the original process's map"
    );
}

/// Why this matters: the desktop app can delete a session whose row says
/// its agent ended without asking first, and that row can be stale (another
/// client or an agent restarted it, or a cached status right after a
/// relaunch), so an unconditional delete could kill a live agent nobody
/// agreed to stop. With `DeleteGuard::NothingAlive` the supervisor itself
/// refuses with `Conflict` while the agent is running or any terminal tab
/// is open, and deletes once nothing is alive.
#[farhelm_testtrace::test]
async fn an_unconfirmed_delete_is_refused_while_anything_is_alive() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let conflict = |err: anyhow::Error| {
        err.downcast_ref::<SupervisorError>()
            .map(|error| (error.kind(), error.message().to_owned()))
            .expect("a refused delete carries a SupervisorError")
    };

    // A live agent: refused, and the session stays.
    let (kind, message) = conflict(
        h.client
            .delete_session_with(&session.id, farhelm_proto::DeleteGuard::NothingAlive)
            .await
            .expect_err("a live agent must not be deleted unconfirmed"),
    );
    assert_eq!(kind, ErrorKind::Conflict);
    assert!(message.contains("agent is still running"), "{message}");
    assert_eq!(h.client.list_sessions().await.unwrap().sessions.len(), 1);

    // Agent ended, one tab open: still refused, because of the tab.
    h.client.stop_session(&session.id).await.expect("stop");
    wait_for_non_live_status(&h.client, &session.id, 15).await;
    let tab = h.client.open_tab(&session.id).await.expect("open a tab");
    let (kind, message) = conflict(
        h.client
            .delete_session_with(&session.id, farhelm_proto::DeleteGuard::NothingAlive)
            .await
            .expect_err("an open tab must not be deleted unconfirmed"),
    );
    assert_eq!(kind, ErrorKind::Conflict);
    assert!(message.contains("1 terminal tab open"), "{message}");

    // Nothing alive any more: the same request deletes.
    h.client
        .close_tab(&session.id, &tab.id)
        .await
        .expect("close the tab");
    h.client
        .delete_session_with(&session.id, farhelm_proto::DeleteGuard::NothingAlive)
        .await
        .expect("with nothing alive the precondition holds and the delete goes ahead");
    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());

    // Explicit permission to end everything still covers a live agent.
    let (live, _work2) = basic_session(&h).await;
    h.client
        .delete_session(&live.id)
        .await
        .expect("an unconditional delete can end the agent");
    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());
}

/// A new tab can open after the frame that authorized stopping the agent.
/// The supervisor must keep both programs alive until a Delete covers the
/// tab too or the tab closes. Refusing every running agent would also
/// protect that tab, so check that closing it alone lets Delete proceed.
#[farhelm_testtrace::test]
async fn an_agent_only_confirmation_refuses_a_new_tab() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let agent = agent_host(&h.sup, h.state.path(), &session.id).await;
    let shown = h.client.list_sessions().await.unwrap().sessions.remove(0);
    assert_eq!(shown.id, session.id);
    assert!(shown.tabs.is_empty());
    let guard = farhelm_proto::DeleteGuard::for_session(&shown);
    assert_eq!(guard, farhelm_proto::DeleteGuard::NoTabs);

    let tab = h.client.open_tab(&session.id).await.expect("open a tab");
    let shell = crate::host_tabs::tab_host(&h.sup, &session.id, &tab.id).await;
    assert!(agent.child_root().is_some(), "premise: the agent runs");
    assert!(shell.child_root().is_some(), "premise: the tab runs");
    let refused = h
        .client
        .delete_session_with(&session.id, guard)
        .await
        .expect_err("the confirmation covered only the agent");
    let error = refused.downcast_ref::<SupervisorError>().unwrap();
    assert_eq!(error.kind(), ErrorKind::Conflict);
    assert!(error.message().contains("1 terminal tab open"), "{error}");
    assert!(agent.child_root().is_some(), "Delete stopped the agent");
    assert!(shell.child_root().is_some(), "Delete closed the tab");
    assert_eq!(
        crate::terminal_tabs::listed_tabs(&h.client, &session.id).await,
        vec![tab.id.clone()]
    );

    h.client.close_tab(&session.id, &tab.id).await.unwrap();
    assert!(agent.child_root().is_some(), "the agent still runs");
    h.client
        .delete_session_with(&session.id, guard)
        .await
        .expect("stopping the agent alone was authorized");
    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());
}

/// Why this matters: a delete prompt that warned only about open tabs (the
/// agent had ended) authorizes closing tabs, not killing an agent that the
/// command line or an agent restarted before the click. Spec
/// (`farhelm_proto::DeleteGuard::AgentEnded`, R-MSEN9, R-9BG71): with that
/// guard the supervisor refuses with `Conflict` while the agent is
/// running, and once the agent has ended it deletes the session, closing
/// an open tab, where `NothingAlive` would refuse.
#[farhelm_testtrace::test]
async fn a_tabs_only_confirmation_refuses_a_running_agent_but_closes_tabs() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let guard = farhelm_proto::DeleteGuard::AgentEnded;

    // A live agent: refused, and the session stays.
    let refused = h
        .client
        .delete_session_with(&session.id, guard)
        .await
        .expect_err("a running agent must not be deleted under a tabs-only confirmation");
    let error = refused
        .downcast_ref::<SupervisorError>()
        .expect("a refused delete carries a SupervisorError");
    assert_eq!(error.kind(), ErrorKind::Conflict);
    assert!(
        error.message().contains("agent is still running"),
        "{}",
        error.message()
    );
    assert_eq!(h.client.list_sessions().await.unwrap().sessions.len(), 1);

    // Agent ended, one tab open: the premise `NothingAlive` refuses ...
    h.client.stop_session(&session.id).await.expect("stop");
    wait_for_non_live_status(&h.client, &session.id, 15).await;
    h.client.open_tab(&session.id).await.expect("open a tab");
    let refused = h
        .client
        .delete_session_with(&session.id, farhelm_proto::DeleteGuard::NothingAlive)
        .await
        .expect_err("premise: the stricter guard refuses an open tab");
    let error = refused
        .downcast_ref::<SupervisorError>()
        .expect("premise: the stricter guard's refusal carries a SupervisorError");
    assert_eq!(
        error.kind(),
        ErrorKind::Conflict,
        "premise: {}",
        error.message()
    );
    assert!(
        error.message().contains("1 terminal tab open"),
        "premise: the stricter guard refuses because of the live tab, not for another reason: {}",
        error.message()
    );

    // ... and the tabs-only guard deletes, tab and all.
    h.client
        .delete_session_with(&session.id, guard)
        .await
        .expect("an ended agent satisfies the tabs-only guard, which closes the tab");
    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());
}

/// Deleting a session out from under an attached client must detach it
/// with an explicit notice rather than leaving its stream hanging —
/// mirroring how `second_attach_detaches_first` asserts a takeover's
/// `Detached` event.
#[farhelm_testtrace::test]
async fn delete_while_attached_detaches_the_client() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;

    let deleter = h.second_client().await;
    deleter
        .delete_session(&session.id)
        .await
        .expect("delete from a second client");

    let detached = tokio::time::timeout(Duration::from_secs(10), async {
        while let Some(ev) = rx.recv().await {
            if let TermEvent::Detached(reason) = ev {
                return reason;
            }
        }
        panic!("attached client's stream ended without a Detached event");
    })
    .await
    .expect("timed out waiting for Detached after delete");
    assert!(
        detached.reason.contains("deleted"),
        "detach reason should say the session was deleted, got: {detached}"
    );
}

/// Delete must work on a restart-gap (terminal-less) session too — R-K3WPG
/// promises delete "in any state" — mirroring the restart-gap setup in
/// `restart_gap_lists_sessions_without_a_terminal_and_attach_fails`.
#[farhelm_testtrace::test]
async fn delete_works_on_a_terminal_less_session() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    end_all_terminals(h.state.path()).await;

    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state)
                .await
                .expect("second supervisor construction after the terminals were ended")
        })
        .await;
    let client2 = Arc::clone(&h.client);

    client2
        .delete_session(&session.id)
        .await
        .expect("delete on a terminal-less session must succeed");
    assert!(
        client2.list_sessions().await.unwrap().sessions.is_empty(),
        "a deleted session must not stay listed"
    );
}

/// Delete's process-tree reaping is the same `kill_process_tree` stop
/// uses, but exercised on its own path (delete's handler, not stop's) and
/// down to the same three-level chain — every discovered descendant
/// (agent, its `sh` child, that child's own `sleep`) must be gone, not
/// merely the terminal removed around them. The test polls after delete
/// returns, so it does not show the order R-W1MDY promises. Removing the
/// terminal hangs its processes up, so the test first checks that the
/// descendants ignore that; a delete that swept nothing below the agent
/// would otherwise pass.
#[farhelm_testtrace::test]
async fn delete_kills_the_whole_process_tree() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let self_pid = extract_pid(&seen, "SELF-PID:");
    let child_pid = extract_pid(&seen, "CHILD-PID:");
    let grandchild_pid = wait_for_child(child_pid, 10).await;
    assert!(
        ignores_hangup(grandchild_pid),
        "premise: only the delete may end the agent's descendants, not the terminal's hangup"
    );

    h.client.delete_session(&session.id).await.expect("delete");

    wait_until_pid_gone(self_pid, 15).await;
    wait_until_pid_gone(child_pid, 15).await;
    wait_until_pid_gone(grandchild_pid, 15).await;
}

/// Stop must leave an existing attachment exactly as it was: no
/// unexpected `Detached`, and the attachment stays a normal, kickable one
/// — a second client attaching afterwards must produce the ordinary
/// takeover notice on the first, proving stop did not itself already
/// tear the attachment down or leave it in some half-detached state.
#[farhelm_testtrace::test]
async fn stop_does_not_disturb_the_existing_attachment() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let (_chan1, rx1_replay, mut rx1) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen1 = rx1_replay;
    wait_for(&mut rx1, &mut seen1, "FAKE-AGENT READY", 20).await;

    h.client.stop_session(&session.id).await.expect("stop");

    // Give stop a moment, then require that nothing unexpected arrived on
    // the existing attachment: no Detached (stop must not touch it) and
    // no closed stream. The three arms below are all ordinary: trailing
    // pre-stop output racing the agent's death; a still-open connection
    // with nothing new; and a catch-up marker (PLAN_M5.md item 4) queued
    // right behind the replay that contained "FAKE-AGENT READY" — `wait_for`
    // above returns the instant its needle appears, without necessarily
    // having drained everything already queued behind it, so finding the
    // marker here is the ordinary shape of a healthy attach, not a race.
    // The marker's own ordering contract has its coverage elsewhere
    // (the supervisor's `service::grid_stream` tests; farhelm-helm's
    // client.rs/lib.rs) — this test's
    // only concern is that stop does not itself disturb the attachment.
    match tokio::time::timeout(Duration::from_millis(500), rx1.recv()).await {
        Err(_) | Ok(Some(TermEvent::Data(_))) | Ok(Some(TermEvent::ReplayComplete)) => {}
        Ok(Some(TermEvent::Detached(reason))) => {
            panic!("stop must not detach the existing attachment: {reason}")
        }
        Ok(None) => panic!("attachment stream closed unexpectedly after stop"),
    }

    // The attachment must still be live and kickable: a second attach
    // takes it over exactly like `second_attach_detaches_first`.
    let (chan2, rx2_replay, mut rx2) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("second attach");
    let detached = tokio::time::timeout(Duration::from_secs(10), async {
        while let Some(ev) = rx1.recv().await {
            if let TermEvent::Detached(reason) = ev {
                return reason;
            }
        }
        panic!("first attachment stream ended without a takeover Detached");
    })
    .await
    .expect("timed out waiting for the takeover Detached");
    assert_eq!(
        detached.code,
        farhelm_proto::DetachCode::TakenOver,
        "a takeover must carry the taken-over code: {detached}"
    );
    // The second attachment is otherwise ordinary — same session, same
    // (now-dead) terminal, still attachable.
    let mut seen2 = rx2_replay;
    wait_for(&mut rx2, &mut seen2, "FAKE-AGENT READY", 15).await;
    h.client.detach(chan2).await;
}

/// Stop followed by delete on the same live session must both succeed:
/// delete's own query of the agent's terminal must see the by-then-exited
/// agent and go straight to ending its host rather than erroring on an
/// already-stopped agent.
#[farhelm_testtrace::test]
async fn stop_then_delete_both_succeed() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    h.client.stop_session(&session.id).await.expect("stop");
    h.client
        .delete_session(&session.id)
        .await
        .expect("delete after stop must succeed");
    assert!(
        h.client.list_sessions().await.unwrap().sessions.is_empty(),
        "a deleted session must not stay listed"
    );
}

/// Attaching after Stop replays the original terminal, as R-7BF1B
/// describes. The regression checks that Stop does not store a separate
/// capture or append it to the exited terminal's replay.
///
/// The `altscreen` fixture restores the primary screen on SIGTERM (like
/// claude). The alternate grid can remain in the emulator's inactive
/// buffer. Replay draws the primary grid, which is active after the exit.
/// The test drains through the replay-complete marker before checking for
/// absence, so the assertions cover the whole replay.
#[farhelm_testtrace::test]
async fn stop_takes_no_screen_capture_and_replays_none() {
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script altscreen"),
            None,
            80,
            24,
        )
        .await
        .expect("create");

    // See the frame live first, so its later absence is meaningful.
    let (chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    // READY follows the frame and installation of the SIGTERM handler that restores the primary screen.
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let frame = String::from_utf8_lossy(&seen);
    assert!(
        frame.contains("ALT-SCREEN APP") && frame.contains("STATUS BAR"),
        "both alternate-screen labels must be visible before Stop: {frame}"
    );
    h.client.detach(chan).await;

    h.client.stop_session(&session.id).await.expect("stop");
    wait_for_non_live_status(&h.client, &session.id, 30).await;

    // `attach_live` already drained this attachment's ReplayComplete before
    // returning. Its replay vector is therefore the whole dead-terminal prefill;
    // keep the receiver alive through the assertions so this remains a real
    // attachment rather than a copied fixture transcript.
    let (_chan2, replay, _rx2) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach after stop");
    let text = String::from_utf8_lossy(&replay);
    assert!(
        !text.contains("ALT-SCREEN APP"),
        "the stopped app's alternate-screen banner must be absent from replay: {text}"
    );
    assert!(
        !text.contains("STATUS BAR"),
        "the stopped app's alternate-screen status label must be absent from replay: {text}"
    );
    assert!(
        !h.state.path().join("snapshots").exists(),
        "stop must not create a snapshot store under the state dir"
    );
}

/// The legacy-snapshots sweep must be wired into real supervisor STARTUP,
/// not merely exist: its unit tests call `sweep_legacy_snapshots_dir`
/// directly and would stay green if the production call in `serve` were
/// dropped or moved. This drives the actual `supervisor run` CLI (the
/// in-process harness never runs `serve`, so it cannot exercise the
/// wiring) over a state directory planted with an older build's
/// `snapshots/` tree, and requires startup to remove it.
///
/// Polled rather than asserted once: the sweep runs after the socket
/// binds, so "the socket exists" — which is all the spawn helper waits
/// for — does not yet mean "the sweep ran".
#[farhelm_testtrace::test]
async fn startup_removes_an_older_builds_snapshots_directory() {
    let state = farhelm_teststate::tempdir().expect("state dir");
    let snapshots = state.path().join("snapshots");
    std::fs::create_dir_all(&snapshots).expect("plant snapshots dir");
    std::fs::write(snapshots.join("stale-session-id"), b"captured frame").expect("plant frame");
    // A sibling directory the sweep has no business touching, planted
    // beside the target so a state-dir-wide wipe would be caught.
    std::fs::create_dir_all(state.path().join("launch")).expect("plant sibling");

    let supervisor = supervisor_process_on_state(state, std::iter::empty()).await;

    wait_for_obsolete_snapshots_removed(&snapshots).await;
    assert!(
        supervisor.state.path().join("launch").exists(),
        "the startup sweep must touch nothing but the snapshots directory"
    );
}

/// Observe startup's removal of the obsolete snapshot directory.
///
/// The process fixture only promises that its socket path exists. The
/// caller separately checks that current launch artifacts survived the
/// sweep, so this waiter must stay scoped to the obsolete directory.
async fn wait_for_obsolete_snapshots_removed(snapshots: &std::path::Path) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while snapshots.exists() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "startup never removed the older build's snapshots directory"
        );
        // sleep-ok: startup removes the obsolete directory asynchronously; observe that exact path before checking preserved artifacts.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Release connection-owned supervisor references before a restart fixture.
///
/// Dropping the client starts asynchronous connection cleanup. The caller
/// retains the one reference this helper permits, then drops it before
/// constructing the replacement supervisor against the same state.
async fn wait_for_supervisor_connections_to_drain(sup: &Arc<Supervisor>) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while Arc::strong_count(sup) > 1 {
        assert!(tokio::time::Instant::now() < deadline, "connection drain");
        // sleep-ok: the dropped client's connection tasks must release their references before the fixture can restart the supervisor.
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Delete must tolerate a terminal that disappeared out from under a LIVE
/// `SessionEntry` — someone (or something) else ended it directly, distinct
/// from the restart-gap case (`delete_works_on_a_terminal_less_session`)
/// where every terminal, not just this session's, failed to survive. The
/// session's host is ended through its own protocol, and Delete must find
/// it gone and succeed rather than fail closed.
#[farhelm_testtrace::test]
async fn delete_after_its_terminal_was_ended_externally_succeeds() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    end_agent_terminal(Some(&h.sup), h.state.path(), &session.id).await;

    // This process's own Supervisor still has a LIVE SessionEntry for
    // this session (entries are never demoted from Some to None within
    // one process's lifetime) — unlike the restart-gap tests, no second
    // Supervisor construction is involved here.
    h.client
        .delete_session(&session.id)
        .await
        .expect("delete must tolerate an externally ended terminal host");
    assert!(
        h.client.list_sessions().await.unwrap().sessions.is_empty(),
        "a deleted session must not stay listed"
    );
}

/// The acceptance test for the environment-marker half of
/// `kill_process_tree` (lore/2026-07-27-m2-process-tree-stop.md): a
/// daemon that has fully reparented to init — no longer any descendant of
/// the terminal's root process at all — must still be killed, because only the
/// `FARHELM_SESSION_ID` marker (never a PPID walk) can find it. This must
/// fail if EITHER half of that mechanism is removed: marker injection at
/// launch (`launch.rs`'s `SESSION_ID_ENV_VAR`) or marker enumeration
/// during the sweep (`environ_has_marker`/`enumerate_tree`) — a bare PPID
/// closure from the terminal root would never reach this pid at all.
/// Scopes are disabled and the stored launch must confirm that: a scope
/// kill would otherwise hide a missing marker-discovery path.
#[farhelm_testtrace::test]
async fn stop_kills_a_reparented_marked_daemon() {
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
            ..scopeless_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner-reparent"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let self_pid = extract_pid(&seen, "SELF-PID:");
    let daemon_pid = wait_for_pid_file(&work.path().join("reparented.pid"), 10).await;
    assert_ne!(
        self_pid, daemon_pid,
        "the reparented daemon must be a genuinely different process"
    );
    assert_eq!(launch_scope_of(&h, &session.id).await, None);

    h.client.stop_session(&session.id).await.expect("stop");

    wait_until_pid_gone(self_pid, 15).await;
    wait_until_pid_gone(daemon_pid, 15).await;
}

/// The marker-only sweep must find and kill a REAL reparented survivor
/// even when there is no live root process at all to walk ancestry
/// from — not a hypothetical, but the exact scenario `kill_process_tree`'s
/// `root_pid: None` handling exists for (see that function's docs). This
/// must fail if stop ever goes back to SKIPPING the sweep when the terminal
/// looks dead or absent, which is what the first cut of this code did.
///
/// The agent is made dead by killing its process directly (not by calling
/// stop first, which would already reap the daemon via the live-agent path
/// and prove nothing about the dead-agent path specifically). Its terminal
/// stays to report the exit (a terminal host keeps its exited child's
/// status), exactly like
/// `exited_agent_leaves_a_viewable_terminal` relies on elsewhere.
#[farhelm_testtrace::test]
async fn stop_kills_a_reparented_daemon_with_no_live_root_to_walk_from() {
    // A scope kill would reach the survivor even if the dead-terminal sweep were
    // broken. Disable that competing mechanism and verify the stored launch.
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
            ..scopeless_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner-reparent"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let self_pid = extract_pid(&seen, "SELF-PID:");
    let daemon_pid = wait_for_pid_file(&work.path().join("reparented.pid"), 10).await;

    assert_eq!(launch_scope_of(&h, &session.id).await, None);
    assert!(
        !process_is_gone(daemon_pid),
        "the survivor must be alive before the agent dies"
    );
    // Kill the agent's own process directly: its terminal ends (the host
    // keeps the ended terminal viewable), leaving no live pid for
    // kill_process_tree to walk ancestry from at all.
    // SAFETY: self_pid is a real, currently-live pid this test just
    // extracted from the fake agent's own output.
    unsafe {
        libc::kill(self_pid as libc::pid_t, libc::SIGKILL);
    }
    wait_until_pid_gone(self_pid, 10).await;

    h.client.stop_session(&session.id).await.expect("stop");
    wait_until_pid_gone(daemon_pid, 15).await;
}

/// Closure seeding, not just the marker scan alone: the reparented
/// daemon's own child has its `FARHELM_SESSION_ID` marker deliberately
/// stripped (`env -u`), so the marker scan alone would never find it —
/// only reaching it by walking the PPID closure FROM the daemon proves
/// that marker pids seed the closure before it expands, per
/// `enumerate_tree`'s docs. This must fail if that seeding is ever
/// demoted back to appending marker pids as closure LEAVES instead of
/// roots.
#[farhelm_testtrace::test]
async fn stop_kills_an_unmarked_child_of_a_reparented_daemon_via_closure_seeding() {
    /// Read the live parent edge this test is about without treating an
    /// unreadable or zombie process as successful setup.
    fn live_parent(pid: u32) -> (u32, String) {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .unwrap_or_else(|e| panic!("test setup: reading /proc/{pid}/stat: {e}"));
        let tail = &stat[stat
            .rfind(')')
            .unwrap_or_else(|| panic!("test setup: malformed /proc/{pid}/stat: {stat:?}"))
            + 1..];
        let mut fields = tail.split_whitespace();
        let state = fields
            .next()
            .unwrap_or_else(|| panic!("test setup: missing state in /proc/{pid}/stat: {stat:?}"));
        let parent = fields
            .next()
            .and_then(|field| field.parse::<u32>().ok())
            .unwrap_or_else(|| panic!("test setup: missing ppid in /proc/{pid}/stat: {stat:?}"));
        assert_ne!(
            state, "Z",
            "test setup: pid {pid} became a zombie before stop_session"
        );
        (parent, state.to_string())
    }

    // Scope cleanup must not substitute for discovering the unmarked child
    // through its marked parent; only the portable closure is under test.
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
            ..scopeless_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner-reparent"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    assert_eq!(launch_scope_of(&h, &session.id).await, None);
    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let daemon_pid = wait_for_pid_file(&work.path().join("reparented.pid"), 10).await;
    let unmarked_child_pid = wait_for_pid_file(&work.path().join("unmarked-child.pid"), 10).await;
    let unmarked_ready = work.path().join("unmarked-child.ready");
    // `$!` is available as soon as the marked daemon forks, before the
    // child's `env -u` has necessarily execed. The ready file is written
    // by the replacement shell, so only it makes the negative marker
    // assertion a statement about the intended fixture rather than that
    // transient inherited image.
    wait_for_file(&unmarked_ready, 10).await;
    let marked = marked_pids(&session.id);
    assert!(
        marked.contains(&daemon_pid),
        "test setup: the daemon must actually carry the marker; marked={marked:?}"
    );
    let child_cmdline = std::fs::read(format!("/proc/{unmarked_child_pid}/cmdline"))
        .map(|bytes| String::from_utf8_lossy(&bytes).replace('\0', " "));
    assert!(
        !marked.contains(&unmarked_child_pid),
        "test setup: the post-exec child must NOT carry the marker — that is the point; \
         ready={}, cmdline={child_cmdline:?}, marked={marked:?}",
        unmarked_ready.display()
    );

    // Re-read both rows at the operation boundary. The ready file and
    // marker scan describe earlier instants; only this check proves the
    // live unmarked process is still the daemon's child when closure
    // seeding begins.
    let (daemon_parent, daemon_state) = live_parent(daemon_pid);
    let (child_parent, child_state) = live_parent(unmarked_child_pid);
    assert_eq!(
        child_parent,
        daemon_pid,
        "test setup: the live unmarked child must still hang from the marked daemon; \
         daemon={daemon_pid} parent={daemon_parent} state={daemon_state}, \
         child={unmarked_child_pid} parent={child_parent} state={child_state}, \
         ready={}, cmdline={child_cmdline:?}, marked={marked:?}",
        unmarked_ready.display()
    );

    h.client.stop_session(&session.id).await.expect("stop");

    wait_until_pid_gone(daemon_pid, 15).await;
    wait_until_pid_gone(unmarked_child_pid, 15).await;
}

/// A confirmed scoped Stop kills contained daemons without scanning for
/// processes that merely wear the session's marker outside its scope.
///
/// This distinguishes the scope-only decision from the old always-run
/// backstop: the cloaked daemon dies, while the marked decoy survives.
///
/// - the cloaked daemon (double-forked to init, marker stripped) is
///   invisible to both halves of `kill_process_tree`, so its death can
///   only have come from the cgroup;
/// - the marked decoy is outside the scope entirely and the agent's tree,
///   so a portable marker sweep would kill it. Its survival at Stop's
///   return makes omission of that sweep observable.
///
/// Readiness, live process state, actual cgroup membership and the recorded
/// launch selection establish the fixture before Stop; a fallback launch
/// cannot accidentally satisfy this test's containment premise.
#[farhelm_testtrace::test]
async fn a_scope_launched_stop_kills_through_the_cgroup_without_the_marker_sweep() {
    let Some((h, _scopes)) = scope_gated_harness(
        "a_scope_launched_stop_kills_through_the_cgroup_without_the_marker_sweep",
    )
    .await
    else {
        return;
    };
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner-cloaked"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let self_pid = extract_pid(&seen, "SELF-PID:");
    let cloaked_pid = wait_for_pid_file(&work.path().join("cloaked.pid"), 10).await;
    let _cloaked_cleanup = PidKillGuard::arm(cloaked_pid);
    assert!(
        !marked_pids(&session.id).contains(&cloaked_pid),
        "test setup: the cloaked daemon must NOT carry the marker — the whole point is that \
         only a cgroup can find it"
    );

    // The tree-shape audit, asserted rather than merely reasoned about:
    // `systemd-run --user --scope` must `exec` in place, so the terminal's
    // process IS the agent, exactly as it is without the wrapper. Anything
    // that forked instead would leave the terminal's child an intermediary
    // — and the terminal's liveness, its exit codes, and the sweep's PPID
    // closure all read that pid.
    assert_eq!(
        agent_pid(&h, &session.id).await,
        self_pid,
        "the scope wrapper must exec in place: the terminal's process must still be the agent \
         itself, with nothing spliced in between"
    );

    let decoy = MarkedDecoy::spawn(&session.id);
    let decoy_pid = decoy.pid();
    let unit = format!("farhelm-{}-0.scope", session.id);

    assert_eq!(
        launch_scope_of(&h, &session.id).await,
        Some(unit.clone()),
        "a launch on a manager-equipped host must record its generation-scoped unit"
    );
    let scope_suffix = format!("/{unit}");
    for pid in [self_pid, cloaked_pid, decoy_pid] {
        assert!(
            !process_is_gone(pid),
            "test setup: fixture process {pid} must still be alive before Stop"
        );
        let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
            .expect("the owned fixture's cgroup must be readable");
        let in_scope = cgroup
            .lines()
            .any(|line| line.trim_end_matches('/').ends_with(&scope_suffix));
        assert_eq!(
            in_scope,
            pid != decoy_pid,
            "test setup: only the agent and cloaked daemon belong to {unit}; \
             pid {pid} has cgroup {cgroup:?}"
        );
    }
    assert!(
        marked_pids(&session.id).contains(&decoy_pid),
        "test setup: the outside decoy must carry the session marker the skipped scan would find"
    );

    h.client.stop_session(&session.id).await.expect("stop");

    assert!(
        !process_is_gone(decoy_pid),
        "the marker-only decoy outside the launch's scope must survive when Stop returns"
    );
    wait_until_pid_gone(self_pid, 15).await;
    wait_until_pid_gone(cloaked_pid, 15).await;
}

/// Ends the stock tmux server that
/// `a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server` has its
/// session start, by asking it (`tmux -S <socket> kill-server`) on drop.
///
/// Why: the session starts that server, so nothing else owns it until the test
/// learns its pid from the file the launch script writes. A test that fails
/// in that window (a session that never writes the file, a panic before
/// `PidKillGuard` is armed) would otherwise leave a live server behind on a
/// shared machine. It does not reach the pane job, which ignores the HUP
/// `kill-server` sends; that job's own `sleep 120` and its `PidKillGuard`
/// bound it instead. On the passing path Stop has already ended the server,
/// so the command finding no server is the expected outcome and not reported
/// as a failure.
///
/// The command runs through `run_bounded`, so a wedged server cannot hang the
/// teardown; the outcome goes to the test's trace capture only. The limits are
/// built in `arm`, so a bad configuration fails the test there rather than
/// panicking inside `Drop`, where a panic during unwind would abort.
struct StockTmuxKillGuard {
    program: std::path::PathBuf,
    socket: std::path::PathBuf,
    limits: farhelm_teststate::process::CommandRunLimits,
}

impl StockTmuxKillGuard {
    fn arm(program: &std::path::Path, socket: std::path::PathBuf) -> Self {
        let limits = farhelm_teststate::process::CommandRunLimits::new(
            Duration::from_secs(5),
            Duration::from_millis(250),
            4096,
            4096,
            8192,
        )
        .expect("valid kill-server limits");
        Self {
            program: program.to_path_buf(),
            socket,
            limits,
        }
    }
}

impl Drop for StockTmuxKillGuard {
    fn drop(&mut self) {
        let mut command = std::process::Command::new(&self.program);
        command.arg("-S").arg(&self.socket).arg("kill-server");
        let outcome = farhelm_teststate::process::run_bounded(&mut command, &self.limits);
        tracing::info!(?outcome, "stock tmux kill-server at teardown");
    }
}

/// A scoped Stop ends a user-run tmux server while its migrated jobs survive.
///
/// Stock tmux linked with systemd moves panes into sibling `tmux-spawn`
/// scopes. Killing only Farhelm's scope therefore ends the server but misses
/// a pane job that ignores SIGHUP. This is the accepted containment boundary,
/// without a tmux-driven marker sweep. Actual server and pane membership,
/// the job's ignored-signal mask, and its marker establish this distinction;
/// a tmux build without pane migration cannot exercise this regression.
#[farhelm_testtrace::test]
async fn a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server() {
    let stock_tmux = std::path::Path::new("/usr/bin/tmux");
    if !stock_tmux.is_file() {
        eprintln!(
            "SKIPPED a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server: \
             no stock tmux at /usr/bin/tmux, the distribution build whose pane migration this tests"
        );
        return;
    }
    let Some((h, _scopes)) =
        scope_gated_harness("a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server")
            .await
    else {
        return;
    };
    let version = tokio::time::timeout(
        Duration::from_secs(5),
        tokio::process::Command::new(stock_tmux)
            .arg("-V")
            .kill_on_drop(true)
            .output(),
    )
    .await
    .expect("stock tmux version query must finish")
    .expect("stock tmux must execute");
    assert!(version.status.success(), "{version:?}");
    eprintln!(
        "stock tmux scoped-cleanup substrate: {}",
        String::from_utf8_lossy(&version.stdout).trim()
    );

    let work = farhelm_teststate::tempdir().unwrap();
    let socket = work.path().join("user-tmux.sock");
    let pane_script = work.path().join("tmux-pane.sh");
    let launch_script = work.path().join("start-user-tmux.sh");
    let job_pid_path = work.path().join("tmux-job.pid");
    let server_pid_path = work.path().join("tmux-server.pid");
    // The pane publishes only after ignoring HUP, and exec preserves that
    // disposition. Both sleeps bound leaks if the whole test process dies.
    std::fs::write(
        &pane_script,
        format!(
            "trap '' HUP\nprintf '%s\\n' \"$$\" > {}\nexec /usr/bin/sleep 120\n",
            shell_words::quote(&job_pid_path.to_string_lossy())
        ),
    )
    .unwrap();
    std::fs::write(
        &launch_script,
        format!(
            "/usr/bin/tmux -S {socket} -f /dev/null new-session -d -s owned-stock \
             {pane_command} || exit 1\n\
             /usr/bin/tmux -S {socket} display-message -p -t owned-stock '#{{pid}}' \
             > {server} || exit 1\nexec /usr/bin/sleep 120\n",
            socket = shell_words::quote(&socket.to_string_lossy()),
            pane_command = shell_words::quote(&format!(
                "/bin/sh {}",
                shell_words::quote(&pane_script.to_string_lossy())
            )),
            server = shell_words::quote(&server_pid_path.to_string_lossy()),
        ),
    )
    .unwrap();
    // Armed before the session exists, so a failure between launch and the
    // server pid file still ends the server. It owns only this test's socket.
    let _stock_server = StockTmuxKillGuard::arm(stock_tmux, socket);
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &format!(
                "/bin/sh {}",
                shell_words::quote(&launch_script.to_string_lossy())
            ),
            None,
            80,
            24,
        )
        .await
        .expect("create session that starts its own stock tmux server");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());
    let server_pid = wait_for_pid_file(&server_pid_path, 15).await;
    let _server_cleanup = PidKillGuard::arm(server_pid);
    let job_pid = wait_for_pid_file(&job_pid_path, 15).await;
    let _job_cleanup = PidKillGuard::arm(job_pid);

    let maps = std::fs::read_to_string(format!("/proc/{server_pid}/maps"))
        .expect("the owned stock server's mappings must be readable");
    if !maps.lines().any(|line| line.contains("libsystemd.so")) {
        eprintln!(
            "SKIPPED a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server: \
             stock tmux is not linked with systemd, so it does not supply the pane-migration premise"
        );
        return;
    }
    assert_eq!(
        std::fs::read_link(format!("/proc/{server_pid}/exe")).unwrap(),
        stock_tmux.canonicalize().unwrap(),
        "the fixture must run the stock executable, not another tmux on PATH"
    );
    assert_eq!(
        std::fs::read_to_string(format!("/proc/{server_pid}/comm"))
            .unwrap()
            .trim(),
        "tmux: server",
        "the fixture must identify the real server rather than its exited client"
    );
    let unit = format!("farhelm-{}-0.scope", session.id);
    assert_eq!(launch_scope_of(&h, &session.id).await, Some(unit.clone()));
    let scope_suffix = format!("/{unit}");
    for pid in [agent_pid(&h, &session.id).await, server_pid, job_pid] {
        assert!(
            !process_is_gone(pid),
            "fixture premise: process {pid} must be alive before Stop"
        );
        let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
            .expect("the owned fixture's cgroup must be readable");
        assert_eq!(
            cgroup
                .lines()
                .any(|line| line.trim_end_matches('/').ends_with(&scope_suffix)),
            pid != job_pid,
            "fixture premise: the server, but not its pane job, belongs to {unit}; \
             pid {pid} has cgroup {cgroup:?}"
        );
        if pid == job_pid {
            assert!(
                cgroup.lines().any(|line| {
                    line.rsplit('/').next().is_some_and(|name| {
                        name.starts_with("tmux-spawn-") && name.ends_with(".scope")
                    })
                }),
                "stock tmux must actually have moved its pane to a tmux-spawn scope: {cgroup:?}"
            );
        }
    }
    let status = std::fs::read_to_string(format!("/proc/{job_pid}/status")).unwrap();
    let ignored = status
        .lines()
        .find_map(|line| line.strip_prefix("SigIgn:"))
        .map(|mask| u64::from_str_radix(mask.trim(), 16).unwrap())
        .expect("the job's ignored-signal mask");
    assert_ne!(
        ignored & (1 << (libc::SIGHUP - 1)),
        0,
        "the pane job must ignore HUP, so server death alone cannot satisfy the test"
    );
    assert!(
        marked_pids(&session.id).contains(&job_pid),
        "the out-of-scope job must retain the marker the portable fallback uses"
    );

    h.client.stop_session(&session.id).await.expect("stop");

    assert!(
        !process_is_gone(job_pid),
        "the SIGHUP-immune stock-tmux pane job must survive Stop outside Farhelm's scope"
    );
    assert!(
        process_is_gone(server_pid),
        "the owned server must also end"
    );
}

/// The recorded selection must survive a supervisor restart, and the
/// RESTARTED supervisor must still be able to kill through the scope
/// (PLAN_M3.md item 10's reload interplay, acceptance 10).
///
/// This is the case the durable column exists for: the restarted process
/// never ran the launch, never saw the probe that chose the scope, and
/// re-derives the unit name from the row's id and generation. If the
/// column were dropped — or the name derived from anything the restart
/// changes — the cloaked daemon would survive, since nothing else in the
/// system can reach it.
///
/// The restarted supervisor below is deliberately seamed with the SAME
/// probed `ScopeManager` the first one used, rather than left to build its
/// own — a test-only choice, not a claim about production. In production a
/// restart genuinely re-probes (a real reboot can gain or lose a user
/// manager between runs, and re-probing is the correct answer to that).
/// Here it would just be a second independent probe of a manager that
/// has not gone anywhere, and `exists`/`kill` — which the stop below
/// reaches — touch that probe on their own first call exactly as
/// `available` does. Leaving the restart unseamed would reopen, on the
/// SECOND supervisor, the exact divergence this file's `scope_gated_harness`
/// exists to close on the first.
#[farhelm_testtrace::test]
async fn a_recorded_scope_survives_a_supervisor_restart_and_still_kills() {
    let Some((h, scopes)) =
        scope_gated_harness("a_recorded_scope_survives_a_supervisor_restart_and_still_kills").await
    else {
        return;
    };
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner-cloaked"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let cloaked_pid = wait_for_pid_file(&work.path().join("cloaked.pid"), 10).await;
    let _cloaked_cleanup = PidKillGuard::arm(cloaked_pid);
    let scope_before = launch_scope_of(&h, &session.id).await;
    assert!(
        scope_before.is_some(),
        "test setup: this launch must be scoped"
    );

    // The predecessor is RELEASED before its replacement is built, and the
    // replacement's ownership is asserted rather than assumed. An
    // overlapping successor starts read-only (`Supervisor::owns_state_dir`)
    // and reconciles nothing, so a test that skipped this would exercise a
    // path production never takes — and, worse here, would prove nothing
    // about the restart at all: a read-only supervisor's stop is not the
    // stop under test.
    let Harness {
        client,
        sup,
        state,
        _slot,
    } = h;
    drop(client);
    wait_for_supervisor_connections_to_drain(&sup).await;
    drop(sup);

    // The SAME probed manager, not a fresh `ScopeManager::for_platform()`: the
    // stop below reaches `exists`/`kill` (sweep.rs's `kill_scope`), and
    // those ask the manager's cached verdict on their own first call exactly
    // as `available` does — independent of the FIRST supervisor's verdict.
    // A restarted supervisor built with default seams would re-probe right
    // here, under the same load that can make any probe lose, and this
    // test's assertion that the restart still kills through the cgroup
    // would flake for the identical reason `scope_gated_harness` exists to
    // prevent on the first supervisor. See `probed_scope_manager`'s docs.
    let restarted = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        // Built by hand for the scope seam below rather than through
        // `harness_with_seams`.
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes,
            ..scopeless_seams()
        },
    )
    .await
    .expect("second supervisor construction on the same state dir");
    assert!(
        restarted.owns_state_dir(),
        "the predecessor must be gone, or this proves nothing about a restart"
    );
    let client2 = connect_client(&restarted).await;
    assert_eq!(
        stored_launch_scope(state.path(), &session.id).await,
        scope_before,
        "the recorded selection must be unchanged by a supervisor restart"
    );

    client2
        .stop_session(&session.id)
        .await
        .expect("stop through the restarted supervisor");
    wait_until_pid_gone(cloaked_pid, 15).await;
}

/// A session an earlier release started without a scope gets one when it is
/// restarted, and every later Restart gives the new launch its own.
///
/// Why: such sessions keep running across an update (R-5519D), and their
/// Restart is what ends the weaker cleanup they live with (R-CEY1Z). It is
/// also this suite's one Restart on the real user manager: a scope name that
/// clashed with the previous launch's, or a scope that was made for the
/// wrong process, shows only there.
///
/// Specified: a session started with scopes off is listed without one. Under
/// the next supervisor, which has the real user manager (else `SKIPPED`), a
/// Restart puts the new agent in the scope of launch 1 and a second Restart
/// in that of launch 2, with launch 1's scope gone. Stop then ends the last.
#[farhelm_testtrace::test]
async fn an_unscoped_session_from_an_earlier_release_restarts_into_a_scope() {
    let Some(scopes) =
        probed_scope_manager("an_unscoped_session_from_an_earlier_release_restarts_into_a_scope")
            .await
    else {
        return;
    };
    let h = harness().await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = create_resumable_session(
        &h,
        &work.path().to_string_lossy(),
        &fixture_cmd("fake-agent --script basic"),
        80,
        24,
    )
    .await;
    wait_for_agent_ready(&h, &session.id).await;
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());
    assert_eq!(
        launch_scope_of(&h, &session.id).await,
        None,
        "premise: the earlier release's launch has no scope"
    );
    let seams = scopes.clone();
    let h = h
        .restart_supervisor(|state| async move {
            crate::harness::new_supervisor(
                &state,
                farhelm_bin().into(),
                SupervisorTimeouts::default(),
                SupervisorSeams {
                    scopes: seams,
                    ..SupervisorSeams::default()
                },
            )
            .await
            .expect("the updated supervisor")
        })
        .await;

    let unit = |generation| {
        farhelm_supervisor::scope::unit_name(&session.id, generation).expect("a unit name")
    };
    for generation in [1, 2] {
        h.client
            .restart_session(&session.id, true)
            .await
            .expect("restart");
        wait_for_agent_ready(&h, &session.id).await;
        assert_eq!(
            launch_scope_of(&h, &session.id).await,
            Some(unit(generation))
        );
        let agent = h
            .sup
            .agent_host_for_test(&session.id)
            .await
            .expect("the agent's terminal")
            .probe()
            .expect("read the agent's terminal")
            .live_pid()
            .expect("the agent runs");
        let cgroup = std::fs::read_to_string(format!("/proc/{agent}/cgroup")).unwrap();
        assert!(
            cgroup.contains(&unit(generation)),
            "launch {generation} runs in its own scope: {cgroup}"
        );
    }
    wait_until_scope_gone(&scopes, &unit(1), 15).await;
    h.client.stop_session(&session.id).await.expect("stop");
    wait_until_scope_gone(&scopes, &unit(2), 15).await;
}

/// Delete must still succeed through the cgroup when the agent is
/// MULTITHREADED and ignores SIGTERM — the fixture shape that trips a
/// systemd 255 quirk: `systemctl --user kill --signal=SIGKILL` against a
/// scope whose sole member is a multithreaded process can exit 1 ("Failed
/// to send signal SIGKILL to auxiliary processes: Invalid argument") even
/// though the kill worked and the scope is retired within the same
/// second (reproduced on this project's own Ubuntu/systemd 255.4/kernel
/// 6.8 development host; see [`Script::StubbornThreads`]'s own docs for
/// the exact repro). `reap_process_tree` fails for ANY scope it could not
/// confirm gone, which keeps the row for delete, even when — as here — the
/// process-tree sweep run immediately afterward finds nothing left alive at
/// all.
///
/// This is not a test of `kill_scope`'s internals; it holds delete to
/// what a real user experiences with a real multithreaded agent (every
/// node-based one, `claude` chiefly) that does not exit within the
/// SIGTERM grace period, on an affected host. The contract it pins:
/// delete returns `Ok`, the root process is gone, the row is gone, and
/// the scope unit is collected — the manager's exit status for the kill
/// never decides the outcome, the unit's disappearance does. On
/// 0.6.0-rc.4 this exact sequence failed with `kill_scope`'s refusal
/// message quoting the systemd text above (every Replace of a running
/// claude session hit it), which is the regression this test guards.
#[farhelm_testtrace::test]
async fn a_multithreaded_sigterm_ignoring_agent_can_still_be_deleted_through_the_cgroup() {
    let Some((h, scopes)) = scope_gated_harness(
        "a_multithreaded_sigterm_ignoring_agent_can_still_be_deleted_through_the_cgroup",
    )
    .await
    else {
        return;
    };
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script stubborn-threads"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let self_pid = extract_pid(&seen, "SELF-PID:");
    let _pid_cleanup = PidKillGuard::arm(self_pid);

    // The fixture premise: a LIVE, multithreaded, SIGTERM-ignoring root
    // process under a recorded launch scope. Without both halves of this
    // holding at once, a pass here would prove nothing about the quirk
    // under test.
    assert!(
        !process_is_gone(self_pid),
        "test setup: the fixture must still be running before delete is asked to tear it down"
    );
    let unit = launch_scope_of(&h, &session.id)
        .await
        .expect("test setup: a launch on a manager-equipped host must record its scope");
    assert_stubborn_threads_premise(self_pid, Some(&unit));

    h.client.delete_session(&session.id).await.expect("delete");

    wait_until_pid_gone(self_pid, 15).await;
    assert!(
        h.client
            .list_sessions()
            .await
            .expect("list after delete")
            .sessions
            .into_iter()
            .all(|row| row.id != session.id),
        "delete must remove the session row"
    );
    wait_until_scope_gone(&scopes, &unit, 5).await;
}

/// Standalone reproduction of the systemd 255 quirk the delete tests above
/// document — with no supervisor and no terminal host anywhere in the
/// loop, so it isolates the quirk to systemd's own behavior rather than to
/// anything farhelm's launch or teardown path does.
///
/// Against a scope whose sole member is a MULTITHREADED process,
/// `systemctl --user kill --signal=SIGKILL` can exit 1 ("Failed to send
/// signal SIGKILL to auxiliary processes: Invalid argument") even though
/// the kill itself worked and the unit is retired within the same second
/// (reproduced empirically on Ubuntu/systemd 255.4/cgroup v2/kernel 6.8).
/// This test PASSES on this tree, and passes just as well on a systemd
/// build without the quirk — a plain successful kill reaches the same end
/// state through the unremarkable path. Its purpose is not to fix
/// anything here: it exists so that a later cleanup of the `kill_scope`
/// workaround this quirk provoked cannot casually go back to trusting
/// `systemctl kill`'s own exit status again, because this fixture is
/// exactly the input that exit status lies about.
/// The child handle owns cleanup before readiness is awaited; systemd-run
/// execs the fixture in place, so a failed readiness check must kill it too.
#[farhelm_testtrace::test]
async fn a_systemd_255_sigkill_of_a_multithreaded_scope_member_still_tears_it_down() {
    let Some(scopes) = probed_scope_manager(
        "a_systemd_255_sigkill_of_a_multithreaded_scope_member_still_tears_it_down",
    )
    .await
    else {
        return;
    };

    // A fresh, unrecorded session id: this scope belongs to no supervisor
    // launch at all, so `unit_name`'s generation-0 shape only needs to be
    // syntactically valid, never durable.
    let session_id = uuid::Uuid::new_v4().to_string();
    let unit = farhelm_supervisor::scope::unit_name(&session_id, 0)
        .expect("a freshly minted v4 UUID is always unit-name-shaped");

    let mut child = tokio::process::Command::new("systemd-run")
        .arg("--user")
        .arg("--scope")
        .arg("--collect")
        .arg(format!("--unit={unit}"))
        .arg("--")
        .arg(fixtures_bin())
        .arg("fake-agent")
        .arg("--script")
        .arg("stubborn-threads")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("spawning the stubborn-threads fixture under systemd-run");

    let seen = wait_for_ready_on_stdout(
        child
            .stdout
            .take()
            .expect("this child was spawned with a piped stdout"),
        20,
    )
    .await;
    let pid = extract_pid(&seen, "SELF-PID:");
    let _pid_cleanup = PidKillGuard::arm(pid);

    // `systemd-run --scope` execs in place (see `scope.rs`'s module docs),
    // so the child handle's own pid must still name the same process the
    // fixture reported — the same tree-shape audit the cgroup stop test
    // above performs on a session's terminal, adapted to a plain child handle here.
    assert_eq!(
        child.id(),
        Some(pid),
        "systemd-run must exec in place: the spawned child's pid must still be the fixture's own"
    );

    assert!(
        matches!(scopes.exists(&unit).await, Ok(true)),
        "test setup: the transient scope must exist before its kill is asked to tear it down"
    );
    assert_stubborn_threads_premise(pid, Some(&unit));

    // DELIBERATELY IGNORED as a `Result` a caller would act on: the whole
    // point of this test is the systemd 255 host where this exact call
    // reports failure despite the kill actually working. Recorded only so
    // a failure below can name what the call reported, never used to gate
    // anything.
    let kill_result = scopes.kill(&unit, "SIGKILL").await;

    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    loop {
        if let Ok(false) = scopes.exists(&unit).await {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "scope {unit} was still reported as existing 2s after SIGKILL (the kill call \
             itself reported: {kill_result:?})"
        );
        // sleep-ok: poll the systemd user manager's own view of unit existence within the bounded 2s confirmation window production's own workaround uses.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(
        process_is_gone(pid),
        "the SIGKILL must have actually reached the multithreaded root process regardless of \
         what systemctl's exit status claimed (the kill call itself reported: {kill_result:?})"
    );

    let _ = child.wait().await;
}

/// Read `stdout` until `FAKE-AGENT READY` appears in the accumulated
/// bytes, returning everything read so far — so a caller can still pull a
/// marker like `SELF-PID:` out of it with [`extract_pid`].
///
/// A dedicated reader rather than routing through the harness's
/// `TermStream`-based [`wait_for`]: the systemd-255 probe test this
/// serves deliberately runs with no terminal host and no supervisor anywhere in
/// the loop, so its fixture's only output surface is an ordinary pipe.
async fn wait_for_ready_on_stdout(stdout: tokio::process::ChildStdout, secs: u64) -> Vec<u8> {
    use tokio::io::AsyncBufReadExt as _;

    let mut lines = tokio::io::BufReader::new(stdout).lines();
    let mut seen = Vec::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        if String::from_utf8_lossy(&seen).contains("FAKE-AGENT READY") {
            return seen;
        }
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        assert!(
            !remaining.is_zero(),
            "the fixture never printed FAKE-AGENT READY within {secs}s; seen so far: {}",
            String::from_utf8_lossy(&seen)
        );
        // Bounded by the overall deadline above, not by a fixed poll step:
        // this waits directly on the next line of real output rather than
        // sleeping and re-checking, so no `sleep-ok` accounting applies —
        // `timeout` here bounds one read attempt, not an unconditional
        // delay.
        match tokio::time::timeout(remaining, lines.next_line()).await {
            Ok(Ok(Some(line))) => {
                seen.extend_from_slice(line.as_bytes());
                seen.push(b'\n');
            }
            Ok(Ok(None)) => panic!(
                "the fixture's stdout closed before FAKE-AGENT READY; seen so far: {}",
                String::from_utf8_lossy(&seen)
            ),
            Ok(Err(e)) => panic!("reading the fixture's stdout: {e:#}"),
            Err(_) => {}
        }
    }
}

/// A launch whose cgroup WRAPPER failed must classify as error, not as a
/// plain exit — PLAN_M3.md item 10's one new failure mode, and the one gap
/// the wrapper opened in item 3's sentinel contract.
///
/// The gap: every other launch failure is reported by farhelm's own exec
/// shim, which writes a sentinel before dying. `systemd-run` runs BEFORE the
/// shim, so a wrapper that fails (the user manager died since the probe, the
/// unit was refused) exits the agent with no sentinel at all — leaving a
/// session that reports "your agent ran and finished" about an agent that
/// never started, and a launch spec holding its full command line on disk
/// with nothing left to consume it.
///
/// The shape is PLANTED rather than provoked, exactly as
/// `a_planted_malformed_spec_sentinel_classifies_error_with_its_detail`
/// plants its sentinel: making a real `systemd-run` fail from inside a test
/// would mean sabotaging the host's user manager. What is planted is only
/// the evidence — an unconsumed spec on a dead terminal — while the scope
/// selection under it is the real one this host's real probe made.
#[farhelm_testtrace::test]
async fn a_failed_scope_wrapper_classifies_as_error_rather_than_a_plain_exit() {
    let Some((h, _scopes)) =
        scope_gated_harness("a_failed_scope_wrapper_classifies_as_error_rather_than_a_plain_exit")
            .await
    else {
        return;
    };
    // Waits for the agent to have execed: the launch must really have been
    // scoped — and have reached its agent — for the planted never-started
    // shape below to be about THIS launch rather than a real early death.
    let (session, _work) = basic_session(&h).await;
    assert!(
        launch_scope_of(&h, &session.id).await.is_some(),
        "test setup: this launch must have selected a scope"
    );
    let spec = spec_path_for_launch(h.state.path(), &session.id, 0);
    let waypoint = farhelm_supervisor::launch::waypoint_path_for_spec(&spec);
    assert!(
        waypoint.exists(),
        "fixture premise: this launch reached its wrapper"
    );
    // Plant before death: an observer that sees the dead terminal before this
    // spec could settle its negative reads and never revisit the evidence.
    // The real agent already passed the shim and cannot consume it again.
    std::fs::write(&spec, br#"{"scope_waypoint_expected":true}"#)
        .expect("plant an unconsumed launch spec with this build's waypoint contract");

    // Kill the agent outright so its terminal holds an exited agent with no
    // sentinel — the state a failed wrapper leaves, reached the only way a
    // test can.
    let root_pid = agent_pid(&h, &session.id).await;
    // SAFETY: a real, currently-live pid this test just read from the
    // agent's terminal.
    unsafe {
        libc::kill(root_pid as libc::pid_t, libc::SIGKILL);
    }
    wait_until_pid_gone(root_pid, 10).await;

    let found = wait_for_reconciled_listing(
        &h.sup,
        &h.client,
        15,
        "wrapper failure classified as error",
        |sessions| {
            sessions.iter().any(|row| {
                row.id == session.id && matches!(row.status, SessionStatus::Error { .. })
            })
        },
    )
    .await
    .into_iter()
    .find(|row| row.id == session.id)
    .expect("the error predicate matched this session");
    let SessionStatus::Error { detail, .. } = &found.status else {
        panic!("a launch that never reached the shim must classify as error, got {found:?}");
    };
    assert!(
        detail.contains("systemd scope wrapper exited")
            && detail.contains("the session's program never started")
            && !detail.contains("starting the agent"),
        "the waypoint must distinguish wrapper failure from shell failure, got {detail:?}"
    );
    assert!(
        !spec.exists(),
        "classifying the failure must also clean up the credential-bearing spec the wrapper \
         left behind"
    );
    assert!(
        !waypoint.exists(),
        "settled failure cleanup removes the waypoint too"
    );
}

/// A real interactive shell startup file can exit before it executes the
/// launch command. The unscoped path must report that failure and its code,
/// rather than claiming the requested agent ran and exited. An explicit
/// rcfile keeps the fixture independent of the operator's startup files.
/// Its own explanation must survive removal of the dead terminal: persisting
/// the verdict alone would lose the useful part of this startup diagnosis.
/// The supervisor looks at the session again once the terminal is gone, and
/// neither what it lists nor what it stored may change to something vaguer
/// for want of the output it once read.
#[farhelm_testtrace::test]
async fn an_unscoped_login_shell_startup_failure_classifies_as_error() {
    use std::os::unix::fs::PermissionsExt;
    let work = farhelm_teststate::tempdir().unwrap();
    let rc = work.path().join("startup.rc");
    let shell = work.path().join("login-shell");
    let proof = work.path().join("startup-ran");
    let agent_proof = work.path().join("agent-ran");
    std::fs::write(
        &rc,
        format!(
            "printf 'startup failed\\n'; touch {}; exit 23\n",
            shell_words::quote(&proof.to_string_lossy())
        ),
    )
    .unwrap();
    // The injected shell receives -l -i -c SCRIPT. Bash's explicit rcfile
    // exercises actual interactive startup without reading a real home.
    std::fs::write(
        &shell,
        format!(
            "#!/bin/sh\nexec /bin/bash --noprofile --rcfile {} -i -c \"$4\"\n",
            shell_words::quote(&rc.to_string_lossy())
        ),
    )
    .unwrap();
    std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o700)).unwrap();
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_shell: Some(shell.to_string_lossy().into_owned()),
            scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
            ..scopeless_seams()
        },
    )
    .await;
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &format!(
                "touch {}",
                shell_words::quote(&agent_proof.to_string_lossy())
            ),
            None,
            80,
            24,
        )
        .await
        .unwrap();
    let rows = wait_for_reconciled_listing(&h.sup, &h.client, 15, "startup shell error", |rows| {
        rows.iter()
            .any(|row| row.id == session.id && matches!(row.status, SessionStatus::Error { .. }))
    })
    .await;
    assert!(
        proof.exists(),
        "fixture premise: the startup file really ran"
    );
    assert!(
        !agent_proof.exists(),
        "the startup exit must prevent the agent command"
    );
    assert!(launch_scope_of(&h, &session.id).await.is_none());
    let row = rows.iter().find(|row| row.id == session.id).unwrap();
    let SessionStatus::Error { detail, .. } = &row.status else {
        panic!("{row:?}")
    };
    assert!(
        detail.contains("your login shell exited (code 23)")
            && detail.contains("the session's program never started"),
        "{detail}"
    );
    assert!(
        detail.contains("; last terminal output: startup failed"),
        "the real shell's startup output must follow Farhelm's diagnosis: {detail:?}"
    );
    let store = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .unwrap();
    assert_eq!(
        store.session(&session.id).await.unwrap().unwrap().outcome,
        LastOutcome::Error {
            detail: detail.clone()
        },
        "the quote must be durable, not only a live-terminal diagnostic"
    );
    end_agent_terminal(Some(&h.sup), h.state.path(), &session.id).await;
    // Nothing looks at sessions by itself in this harness, so without this
    // pass the checks below would only read the same row again.
    h.sup.reconcile_for_test().await;
    let listing = h.client.list_sessions().await.expect("list").sessions;
    let listed = listing.iter().find(|row| row.id == session.id).unwrap();
    assert!(
        matches!(&listed.status, SessionStatus::Error { detail: listed, .. } if listed == detail),
        "without its terminal the session must still list its startup error, got {:?}",
        listed.status
    );
    assert_eq!(
        store.session(&session.id).await.unwrap().unwrap().outcome,
        LastOutcome::Error {
            detail: detail.clone()
        },
        "removing the terminal must leave its bounded startup explanation intact"
    );
}

/// Stop during interactive startup is an intentional stop even though the
/// launch spec remains unconsumed. The classifier must not later turn that
/// same dead-terminal shape into an error about a shell that failed on its own.
#[farhelm_testtrace::test]
async fn stopping_during_login_shell_startup_keeps_the_stop_annotation() {
    assert_stop_during_login_shell_startup(false).await;
}

/// A usable systemd manager selects the scoped startup path, but Stop during
/// the login shell must still say the user stopped startup. This deliberately
/// stops before the shell reaches its wrapper; no host manager is sabotaged.
#[farhelm_testtrace::test]
async fn stopping_during_scoped_login_shell_startup_keeps_the_stop_annotation() {
    assert_stop_during_login_shell_startup(true).await;
}

/// Hold the real interactive startup at an explicit readiness boundary.
/// Both manager choices share this fixture so their difference is the scope
/// selection, with the same unread spec and still-live shell before Stop.
async fn assert_stop_during_login_shell_startup(scoped: bool) {
    use std::os::unix::fs::PermissionsExt;
    let scopes = if scoped {
        let Some(scopes) = probed_scope_manager(
            "stopping_during_scoped_login_shell_startup_keeps_the_stop_annotation",
        )
        .await
        else {
            return;
        };
        scopes
    } else {
        Arc::new(farhelm_supervisor::scope::ScopeManager::disabled())
    };
    let work = farhelm_teststate::tempdir().unwrap();
    let rc = work.path().join("startup.rc");
    let shell = work.path().join("login-shell");
    let ready = work.path().join("startup-ready");
    std::fs::write(
        &rc,
        format!(
            "touch {}; read -r line; exit 23\n",
            shell_words::quote(&ready.to_string_lossy())
        ),
    )
    .unwrap();
    std::fs::write(
        &shell,
        format!(
            "#!/bin/sh\nexec /bin/bash --noprofile --rcfile {} -i -c \"$4\"\n",
            shell_words::quote(&rc.to_string_lossy())
        ),
    )
    .unwrap();
    std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o700)).unwrap();
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_shell: Some(shell.to_string_lossy().into_owned()),
            scopes,
            ..scopeless_seams()
        },
    )
    .await;
    let session = h
        .client
        .create_session(&work.path().to_string_lossy(), "true", None, 80, 24)
        .await
        .unwrap();
    wait_for_file(&ready, 15).await;
    let spec = spec_path_for_launch(h.state.path(), &session.id, 0);
    assert!(
        spec.exists(),
        "fixture premise: the shell has not reached the shim"
    );
    assert!(
        !agent_has_exited(&h, &session.id).await,
        "fixture premise: startup is still live"
    );
    assert_eq!(
        launch_scope_of(&h, &session.id).await.is_some(),
        scoped,
        "premise: this launch used the intended manager selection"
    );
    h.client.stop_session(&session.id).await.unwrap();
    let rows = wait_for_reconciled_listing(&h.sup, &h.client, 15, "startup stop", |rows| {
        rows.iter()
            .any(|row| row.id == session.id && matches!(row.status, SessionStatus::Exited { .. }))
    })
    .await;
    let row = rows.iter().find(|row| row.id == session.id).unwrap();
    assert!(
        matches!(row.status, SessionStatus::Exited { .. }),
        "{row:?}"
    );
    assert_eq!(
        row.annotation.as_deref(),
        Some(farhelm_proto::STOP_BEFORE_START_ANNOTATION),
        "Stop must explain the interrupted startup: {row:?}"
    );
    let store = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .unwrap();
    assert!(matches!(
        store.session(&session.id).await.unwrap().unwrap().outcome,
        LastOutcome::Exited {
            annotation: Some(annotation),
            ..
        } if annotation == farhelm_proto::STOP_BEFORE_START_ANNOTATION
    ));
}

/// On a platform without scopes a launch records none and stops exactly as
/// M2 did, by the process-tree sweep alone (PLAN_M3.md item 10, acceptance
/// 10's second half).
///
/// macOS works this way, and the injected `ScopeManager::disabled()` stands
/// in for it, so that a Linux machine runs this too. The assertion that
/// matters most (`launch_scope` is NULL, so stop is sweep-only) runs beside
/// the scope path it must stay distinguishable from.
///
/// The cloaked daemon is deliberately NOT part of this test: with no
/// cgroup, nothing can reach it, and asserting its survival would pin a
/// known gap as if it were a feature.
#[farhelm_testtrace::test]
async fn a_launch_on_a_platform_without_scopes_records_none_and_stops_like_m2() {
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
            ..scopeless_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner-reparent"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;
    let self_pid = extract_pid(&seen, "SELF-PID:");
    let daemon_pid = wait_for_pid_file(&work.path().join("reparented.pid"), 10).await;

    assert_eq!(
        launch_scope_of(&h, &session.id).await,
        None,
        "a launch without a scope must durably say so"
    );

    h.client.stop_session(&session.id).await.expect("stop");

    // Exactly M2's guarantee, unchanged: the root process itself and the
    // reparented marked daemon both die to the sweep alone.
    wait_until_pid_gone(self_pid, 15).await;
    wait_until_pid_gone(daemon_pid, 15).await;
}

/// `FARHELM_TEST_NO_SCOPES=1` on a real `farhelm supervisor run` makes it
/// launch without a scope where the same launch otherwise gets one, and only
/// in a build with debug assertions (R-S4XJZ).
///
/// Why: the variable is read in the command line's own arm, which every test
/// that builds a `SupervisorStartup` in Rust skips. If the read or its
/// hand-over broke, a harness on a private session bus would go back to
/// asking for a user manager it cannot reach. Specified, on a host with a
/// usable manager only (elsewhere the launch without the variable is
/// refused): the launch by a debug supervisor given the variable
/// records no scope, and the launch by one without it does. An optimized
/// run of this test starts an optimized supervisor, which must give both
/// launches a scope.
///
/// Each supervisor asks the manager for itself, so a manager that goes
/// silent after this test's own check fails the create of the launch without
/// the variable.
#[farhelm_testtrace::test]
async fn the_scope_opt_out_reaches_a_real_supervisor_process() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    if probed_scope_manager("the_scope_opt_out_reaches_a_real_supervisor_process")
        .await
        .is_none()
    {
        return;
    }
    for (value, scoped) in [("1", !cfg!(debug_assertions)), ("0", true)] {
        let supervisor = supervisor_process_with_env([(NO_SCOPES, value.into())]).await;
        wait_for_supervisor_ready(supervisor.state.path()).await;
        let stream = farhelm_supervisor::service::connect(supervisor.state.path())
            .await
            .expect("dial the real supervisor's socket");
        let (r, w) = tokio::io::split(stream);
        let client = SupervisorClient::start(r, w).await.expect("handshake");
        let work = farhelm_teststate::tempdir().unwrap();
        let session = client
            .create_session(
                &work.path().to_string_lossy(),
                &fixture_cmd("fake-agent"),
                None,
                80,
                24,
            )
            .await
            .expect("create");
        let scope = stored_launch_scope(supervisor.state.path(), &session.id).await;
        assert_eq!(
            scope.is_some(),
            scoped,
            "FARHELM_TEST_NO_SCOPES={value}: the launch recorded {scope:?}"
        );
        client.delete_session(&session.id).await.expect("delete");
    }
}

/// Read one session's recorded cgroup SELECTION straight out of SQLite,
/// together with the unit name that selection derives.
///
/// Through the store rather than through any wire reply on purpose: the
/// selection is deliberately NOT wire vocabulary (PLAN_M3.md item 1 froze
/// M3's protocol before item 10 landed), so the durable column is the only
/// place it exists — and the durability is the property the tests are
/// actually about. The NAME is derived here exactly as the supervisor
/// derives it, never read back, because the database deliberately does not
/// store one (`store::StoredSession::launch_scoped`).
///
pub(crate) async fn launch_scope_of(h: &Harness, session_id: &str) -> Option<String> {
    stored_launch_scope(h.state.path(), session_id).await
}

/// [`launch_scope_of`] for tests that have already dropped their harness
/// or run their own supervisor, as the real-agent drift tests do.
pub(crate) async fn stored_launch_scope(
    state_dir: &std::path::Path,
    session_id: &str,
) -> Option<String> {
    let store = SessionStore::open(&state_dir.join("supervisor.db"), false)
        .await
        .expect("opening the supervisor database read-only");
    let row = store
        .session(session_id)
        .await
        .expect("reading the session row")
        .expect("the session must still have a row");
    row.launch_scoped
        .then(|| farhelm_supervisor::scope::unit_name(session_id, row.generation))
        .flatten()
}

/// Delete must remove a session's launch artifacts, not just the row and
/// the terminal — `launch/<id>.json` can hold the agent's full command
/// line (credentials included, per launch.rs's own docs), and the shim
/// usually unlinks both files itself, but the ordinary case is exactly
/// what makes this easy to leave untested: this plants both files by hand
/// (standing in for a delete that outraces the shim, or a spec that was
/// never launched at all) so the removal path actually runs.
#[farhelm_testtrace::test]
async fn delete_removes_launch_artifacts() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    // Named per LAUNCH, not per session (`launch::spec_path_for_launch`):
    // this session has only ever launched once, so generation 0 is where
    // its files live.
    let spec_path = spec_path_for_launch(h.state.path(), &session.id, 0);
    let status_path = status_path_for_spec(&spec_path);
    wait_for_shim_to_consume_spec(&spec_path).await;
    std::fs::write(&spec_path, b"{}").expect("plant a launch spec");
    std::fs::write(&status_path, b"exec_failed").expect("plant a launch status file");

    h.client.delete_session(&session.id).await.expect("delete");

    assert!(
        !spec_path.exists(),
        "delete must remove the launch spec, which may hold credentials"
    );
    assert!(
        !status_path.exists(),
        "delete must remove the launch status file"
    );
}

/// Wait for the shim to have consumed and unlinked the REAL launch spec
/// at `spec_path` before a test plants a fake one at the same path —
/// otherwise planting could race the shim's own read and hand it garbage
/// instead of the real spec it needs to exec the fake agent.
async fn wait_for_shim_to_consume_spec(spec_path: &std::path::Path) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while spec_path.exists() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the real launch spec was never consumed by the shim"
        );
        // sleep-ok: the shim removes its spec after reading it; observe removal before a test replaces that artifact.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Fail-closed artifact removal (R-1N89H;
/// lore/2026-07-27-m2-process-tree-stop.md): a real launch spec that
/// cannot be removed must fail the WHOLE delete, row and map entry intact
/// — never silently proceed and lose the last handle on a file that may
/// hold credentials. Removing WRITE permission on the launch directory
/// itself (not the file) is what actually makes a file undeletable on
/// POSIX: `unlink` needs write+exec on the containing directory, not any
/// particular mode on the file.
///
/// The replacement must use the generation-qualified path the supervisor
/// actually owns. This test once planted the old unqualified `<id>.json`
/// name; delete's `parse_launch_file_name` did not recognize it, so the
/// sweep found no artifact to remove and correctly succeeded. Under load
/// that looked like the shim consuming the replacement, but the test had
/// never synchronized with the real `<id>.0.json` spec at all.
///
/// Only the spec remains when directory writes are blocked. Scoped launches
/// also leave a waypoint, and Delete's directory enumeration has no fixed order;
/// with both files blocked, a correct refusal may name the waypoint first.
///
/// Skipped under euid 0: root bypasses directory permission checks
/// entirely, which would make this test pass trivially without
/// exercising the fail-closed path it exists to pin.
#[farhelm_testtrace::test]
async fn delete_fails_closed_when_a_launch_artifact_cannot_be_removed() {
    // SAFETY: geteuid takes no arguments and cannot fail.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!(
            "skipping: running as root, which bypasses the directory permission this test relies on"
        );
        return;
    }

    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let launch_dir = h.state.path().join("launch");
    let spec_path = spec_path_for_launch(h.state.path(), &session.id, 0);
    wait_for_shim_to_consume_spec(&spec_path).await;
    // `exec_launch_spec_with_seam` reads and unlinks this launch's spec
    // exactly once before it execs the agent. This test never restarts the
    // session, so that shim has already passed its sole consume step and
    // cannot take the replacement planted at the same generation path.
    std::fs::write(&spec_path, b"{}").expect("plant a launch spec");

    // basic_session waited for the agent's post-exec readiness, so any scoped
    // wrapper has already created its waypoint and cannot recreate it later.
    // Leave one blocked file: the exact-path assertion below must identify the
    // intended unlink without assuming an order among multiple owned artifacts.
    let waypoint = farhelm_supervisor::launch::waypoint_path_for_spec(&spec_path);
    match std::fs::remove_file(&waypoint) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("remove the fixture's completed wrapper waypoint: {error}"),
    }
    // Remove the host record too. Delete unlinks the artifacts in directory
    // order, so a second blocked file could hide the failure at the spec.
    // Delete can still end this host through the agent's runtime.
    let host_record = crate::host_relaunches::record_path(h.state.path(), &session.id, 0);
    std::fs::remove_file(host_record).expect("remove the session's host launch record");
    // The launch's handoff marker (`<id>.0.handoff`, written once the shell hands
    // the terminal to the agent command) is another artifact the same removal
    // unlinks. basic_session waited for the agent, so the marker is already
    // written and nothing recreates it; remove it for the same reason as the
    // host record.
    let handoff_marker = spec_path.with_extension("handoff");
    match std::fs::remove_file(&handoff_marker) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("remove the launch's handoff marker: {error}"),
    }
    let entries: Vec<_> = std::fs::read_dir(&launch_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(
        entries.as_slice(),
        std::slice::from_ref(&spec_path),
        "only the planted spec is blocked"
    );

    use std::os::unix::fs::PermissionsExt;
    let original_mode = std::fs::metadata(&launch_dir)
        .expect("stat launch dir")
        .permissions()
        .mode();
    std::fs::set_permissions(&launch_dir, std::fs::Permissions::from_mode(0o500))
        .expect("restrict launch dir to read+execute only");

    let result = h.client.delete_session(&session.id).await;

    // Restored FIRST and unconditionally, before any assertion that could
    // panic — a permission-broken state dir must not outlive this test
    // regardless of how it ends.
    std::fs::set_permissions(&launch_dir, std::fs::Permissions::from_mode(original_mode))
        .expect("restore launch dir permissions");

    let err = result.expect_err("delete must fail closed when a launch artifact cannot be removed");
    let failure = err
        .downcast_ref::<SupervisorError>()
        .expect("must carry a SupervisorError");
    assert_eq!(
        failure.kind(),
        ErrorKind::Internal,
        "an unremovable artifact is a server-side sweep problem, not a caller precondition"
    );
    // `Internal` alone is not enough: the teardown steps before the artifact
    // sweep (process sweeping, ending the terminal, scope enumeration) report
    // the same kind and would leave the same exited row behind, so an unrelated
    // failure could impersonate this one. The message names the removal and
    // the exact path, and the file it could not remove is still there.
    assert!(
        failure.message().starts_with("removing ")
            && failure.message().contains(&spec_path.display().to_string()),
        "the failure must be the artifact removal of {}, got: {}",
        spec_path.display(),
        failure.message()
    );
    assert!(
        spec_path.exists(),
        "a delete that failed closed must leave the artifact it could not remove in place"
    );
    // The live supervisor keeps its map entry as well as the durable row; a
    // fresh supervisor below proves the row, this proves the entry, and a
    // regression that dropped the entry before returning the error would
    // pass the row check alone.
    let still_listed = h
        .client
        .list_sessions()
        .await
        .expect("list from the live supervisor after the failed delete");
    assert!(
        still_listed.sessions.iter().any(|s| s.id == session.id),
        "the live supervisor must still list a session whose delete failed closed"
    );

    let h = h
        .restart_supervisor(|state| async move {
            supervisor_on(&state)
                .await
                .expect("second supervisor construction on the same state dir")
        })
        .await;
    let client2 = Arc::clone(&h.client);
    // Delete's process-tree sweep ran to completion (it happens before
    // the artifact removal that actually failed — see the handler's
    // ordering), so the agent is already dead by the time the row is
    // still-listed here — but it must be a genuinely EXITED row, not
    // live, even though the delete itself failed closed. Status is
    // computed from the terminal at list time (and a reloaded host row is
    // provisional until read), so this polls rather than a single read
    // (same reasoning as `wait_for_non_live_status`'s docs).
    let found = wait_for_non_live_status(&client2, &session.id, 15).await;
    assert_eq!(found.id, session.id);
    assert_eq!(found.title, session.title);
    assert_eq!(found.cwd, session.cwd);
    assert_eq!(found.invocation, session.invocation);
    assert!(
        matches!(found.status, SessionStatus::Exited { .. }),
        "a delete that already killed the process tree before failing closed must still \
         list the row as exited, not live, got {:?}",
        found.status
    );
    assert_eq!(
        client2
            .list_sessions()
            .await
            .expect("list from fresh supervisor")
            .sessions
            .len(),
        1,
        "a failed delete must leave the row in place for a retry, provable only through a \
         SEPARATE supervisor construction, not this process's own map"
    );

    let _ = std::fs::remove_file(&spec_path);
}

/// A best-effort race: attach from a second client, in a retry loop,
/// concurrently with a delete in flight. `DeleteSession`'s teardown sweep
/// deliberately runs BEFORE it takes the `attachments` lock (see that
/// handler's own comment), which is exactly what lets a concurrent Attach
/// install itself while the sweep is still running — the lock-held phase
/// then tears down WHATEVER attachment exists once it runs, new or old.
/// This test does not try to land in one specific interleaving; it
/// asserts that WHICHEVER one happens is internally consistent: an
/// attach either fails `NotFound` (delete's row/map removal already
/// happened) or succeeds and then receives a `Detached` (the lock-held
/// phase caught it) — never a hang, and never a "succeeded and stayed
/// attached forever" outcome once delete has actually finished. The
/// session must be gone by the end either way.
#[farhelm_testtrace::test]
async fn attach_during_delete_race_ends_in_a_consistent_state() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let deleter = Arc::clone(&h.client);
    let delete_session_id = session.id.clone();
    let delete_task = tokio::spawn(async move { deleter.delete_session(&delete_session_id).await });

    let second = h.second_client().await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    loop {
        assert!(
            tokio::time::Instant::now() < deadline,
            "attach-during-delete race never reached a consistent outcome"
        );
        // The successful side of this race must still be attached when delete
        // sends its reason; waiting for replay could consume that observation.
        match second.attach_at_boundary(&session.id, 80, 24).await {
            Ok((_channel, mut rx)) => {
                // An attach that succeeded must be told WHY it no longer
                // holds the session, truthfully — a `Detached` naming
                // deletion, exactly as `DeleteSession`'s handler sends
                // once the row is confirmed gone (see its "notice after
                // commit" comment). A bare stream close (`None`) is NOT
                // an acceptable alternative: it would mean the client
                // learned the session vanished with no explanation, which
                // is the same silent-disappearance failure the handler's
                // ordering exists to prevent.
                let reason = tokio::time::timeout(Duration::from_secs(15), async {
                    loop {
                        match rx.recv().await {
                            Some(TermEvent::Detached(reason)) => return reason,
                            // Presentation metadata this loop is only
                            // waiting past — see the identical treatment
                            // (and its rationale) in
                            // `connection_loss_detaches_terminals_and_fails_requests`
                            // above.
                            Some(TermEvent::Data(_)) | Some(TermEvent::ReplayComplete) => continue,
                            None => panic!(
                                "an attachment that raced a delete closed without a Detached \
                                 notice — the client learned nothing about why"
                            ),
                        }
                    }
                })
                .await
                .expect("an attachment that raced a delete must resolve to Detached");
                assert!(
                    reason.reason.contains("delete"),
                    "Detached reason for a racer that saw a successful delete must name \
                     deletion, got: {reason:?}"
                );
                break;
            }
            Err(e) => {
                // `NotFound` is delete's row/map removal having already
                // landed: a consistent outcome of "delete got there
                // first". An attach to a host that ended underneath an
                // entry still in the map has no failure of its own: the
                // attach takes the host runtime as it is and the delete's
                // `Detached` follows. Two replies mean the race has not
                // settled yet and are retried, bounded by the outer
                // deadline: `Unavailable` (a host the runtime cannot read
                // right now) and `Conflict` (the entry changed while the
                // attach revalidated it). Any other failure, `Internal`
                // above all, is a bug the race exposed, so it fails the
                // test rather than being retried until a later attach
                // happens to see `NotFound`.
                let kind = e
                    .downcast_ref::<SupervisorError>()
                    .map(SupervisorError::kind);
                match kind {
                    Some(ErrorKind::NotFound) => break,
                    Some(ErrorKind::Unavailable | ErrorKind::Conflict) => {}
                    _ => panic!("an attach racing a delete failed unexpectedly: {e:#}"),
                }
            }
        }
    }

    delete_task
        .await
        .expect("delete task panicked")
        .expect("delete must succeed");
    assert!(
        h.client.list_sessions().await.unwrap().sessions.is_empty(),
        "the session must be gone once the race settles"
    );
}

/// The acceptance test for `kill_process_tree`'s SIGSTOP-quiesce phase: a
/// child that continuously forks new marked grandchildren — each one
/// deliberately long-lived (`sleep 120`, outlasting the stop window) —
/// must leave NONE alive after stop, including ones that forked in the
/// narrow gap between SIGTERM and the sweep's later signals — the exact
/// race quiesce exists to close (see that function's docs and
/// lore/2026-07-27-m2-process-tree-stop.md).
///
/// Long-lived grandchildren are the point, not an incidental detail: a
/// SHORT-lived grandchild dies of natural causes within a few hundred
/// milliseconds regardless of whether the sweep ever reaches it, which
/// would let this test pass even with quiescing removed — the opposite
/// of what it exists to catch. Checked immediately after `stop_session`
/// returns, with no bounded retry: `kill_process_tree` already waits out
/// its own confirmation window (`confirm_gone`) before returning `Ok`, so
/// a survivor at this point is a survivor, not a straggler about to die
/// on its own.
///
/// This test's discriminating power was verified empirically while
/// writing it: temporarily disabling BOTH the post-grace SIGSTOP
/// re-enumeration and the `for _ in 0..MAX_QUIESCE_PASSES` fixpoint loop
/// in `kill_process_tree` (so the sweep goes straight from round one's
/// SIGTERM snapshot to a final SIGKILL of that same stale set, with no
/// re-enumeration at all) made this test fail reliably — a marked
/// grandchild that forked during the grace period, after round one's
/// snapshot, survived indefinitely, since nothing ever signaled it —
/// across repeated runs, while the real code passes just as reliably.
/// (An earlier attempt at this same verification, with the fork-storm
/// fixture's forking loop process left to die to a plain `SIGTERM`,
/// passed even with quiescing disabled: the loop's own death — and, it
/// turned out, a `SIGHUP` cascade to its whole foreground process group
/// once the terminal's session-leader process died — stopped the storm
/// almost immediately either way, closing the race window before it
/// could matter. That is why the fixture ignores both `TERM` and `HUP`.)
/// The disabling change was reverted before this test was committed; it
/// must never be left disabled in the source.
#[farhelm_testtrace::test]
async fn stop_quiesce_survives_no_marked_process() {
    // Killing a launch scope could end the storm before quiescing ever runs.
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
            ..scopeless_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner-fork-storm"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_chan, rx_replay, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    let mut seen = rx_replay;
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;

    // READY publishes the storm shell's PID, but does not promise that
    // it has forked yet. Observe its next generation before stopping;
    // the marker scan alone could see only the agent and storm shell.
    let storm_pid = extract_pid(&seen, "CHILD-PID:");
    assert_eq!(launch_scope_of(&h, &session.id).await, None);
    wait_for_child(storm_pid, 10).await;
    assert!(
        !marked_pids(&session.id).is_empty(),
        "test setup: the running fixture must carry its session marker"
    );

    h.client.stop_session(&session.id).await.expect("stop");

    let survivors = marked_pids(&session.id);
    assert!(
        survivors.is_empty(),
        "marked process(es) survived stop: {survivors:?} — the quiesce fixpoint let a fork \
         through"
    );
}
