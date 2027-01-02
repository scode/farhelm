//! The direct-agent codec on the one stream state machine, against the scripted helm of `terminal/tests.rs`.
//!
//! The state machine is shared with the grid ("Two codecs, one state machine" in `terminal.rs`), so these tests do not
//! repeat every grid test. They pin what the codec changes (the route's query, what decodes, what encodes, that no
//! size is ever sent) and re-pin the behaviors a direct-agent session leans on hardest: the catch-up's boundaries
//! around its snapshot, the detach policy, a slow viewer under a long reply, and the attachment stamps that keep a
//! prompt typed for one attachment out of the next. The ladder test runs on the paused clock against a scripted dial,
//! as `ladder.rs` does for the grid.

use super::*;
use farhelm_proto::direct_agent::{
    After, DIRECT_AGENT_MAX_PROMPT_MESSAGE, DirectAgentPhase, DirectAgentSnapshot, SessionMeta,
    StopTarget, Undelivered,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

// ---- Helpers ---------------------------------------------------------------------------------------------------------

/// A direct-agent attach for `session`. It has no size: the direct surface is not a grid.
pub(super) fn agent_attach(session: &str) -> DirectAgentAttach {
    DirectAgentAttach {
        agent_instance: None,
        session: session.into(),
        lease: AttachmentLease::new(),
    }
}

/// The snapshot every direct-agent attach starts with, carrying `reply` as its only transcript event so a test can tell
/// one attachment's snapshot from another's.
fn snapshot(reply: &str) -> DirectAgentOutput {
    DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
        conversation: 0,
        unexpected_reset: false,
        phase: DirectAgentPhase::Ready,
        run: farhelm_proto::FailedRun::Unknown,
        meta: SessionMeta::default(),
        plan: Vec::new(),
        turn: None,
        pending_permissions: Vec::new(),
        pending_questions: Vec::new(),
        subagents: Default::default(),
        unread_prompts: Vec::new(),
        queued_prompts: Vec::new(),
        pending: None,
        transcript: vec![delta(reply)],
        earlier_omitted: false,
    }))
}

/// Use a known observation so the codec checks catch timing lost in transit.
fn delta(text: &str) -> DirectAgentOutput {
    DirectAgentOutput::AssistantTextDelta {
        item_id: "reply".into(),
        revision: 1,
        replace: false,
        text: text.into(),
        observed_at_ms: Some(1_723_456_789_000),
    }
}

/// A prompt as the composer sends it.
fn prompt(text: &str) -> DirectAgentInput {
    DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        synthetic: false,
        text: text.into(),
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: "prompt-1".to_string(),
    }
}

/// Send one direct-agent output message as the helm relays it: one binary frame.
async fn send_output(socket: &mut WebSocketStream<TcpStream>, output: &DirectAgentOutput) {
    let frame = output.encode().unwrap();
    socket.send(Message::binary(frame)).await.unwrap();
}

/// Even a fresh session with no prompts has a final record message before the marker.
fn prompts() -> DirectAgentOutput {
    DirectAgentOutput::Prompts {
        ledger: "session".into(),
        accepted: 0,
        record: Vec::new(),
        undelivered: Vec::new(),
        last: true,
    }
}

/// Deliver the complete catch-up in the order a real supervisor uses.
pub(super) async fn agent_replay(socket: &mut WebSocketStream<TcpStream>, reply: &str) {
    send_output(socket, &snapshot(reply)).await;
    send_output(socket, &prompts()).await;
    socket
        .send(Message::text(r#"{"type":"replay_complete"}"#))
        .await
        .unwrap();
}

/// The next event on a direct-agent feed.
async fn next_agent(events: &mut DirectAgentEvents) -> DirectAgentEvent {
    events.recv().await.expect("the stream task is alive")
}

/// Read events until `wanted`, discarding the ones before it.
pub(super) async fn until_agent(events: &mut DirectAgentEvents, wanted: DirectAgentEvent) {
    while next_agent(events).await != wanted {}
}

/// Read the next binary frame the client sent, skipping its pings and other control messages, as a direct-agent input.
async fn next_input(socket: &mut WebSocketStream<TcpStream>) -> DirectAgentInput {
    loop {
        match socket.next().await {
            Some(Ok(Message::Binary(bytes))) => return DirectAgentInput::decode(&bytes).unwrap(),
            Some(Ok(_)) => {}
            other => panic!("the socket ended before an input frame: {other:?}"),
        }
    }
}

/// Open a direct-agent stream against the scripted server and complete its first attachment.
async fn agent_attached(
    config: ChannelConfig,
) -> (
    DirectAgentHandle,
    DirectAgentEvents,
    mpsc::UnboundedReceiver<Accepted>,
    Accepted,
) {
    let (addr, mut accepted) = server().await;
    let (handle, mut events) = open_direct_agent(
        HelmEndpoint::new(addr, "test-secret"),
        agent_attach("s1"),
        config,
    );
    assert_eq!(
        next_agent(&mut events).await,
        DirectAgentEvent::State(StreamState::Attaching)
    );
    let mut socket = accepted.recv().await.unwrap();
    agent_replay(&mut socket.socket, "first").await;
    until_agent(&mut events, DirectAgentEvent::ReplayComplete).await;
    (handle, events, accepted, socket)
}

// ---- The route and the catch-up --------------------------------------------------------------------------------------

/// Why: the helm serves the grid when the attach names no stream, so a direct-agent attach that forgot `stream=` would
/// get a grid it cannot decode, and one that sent a size would ask the supervisor to resize a surface that has none.
/// Every reattach must carry the same lease, or the supervisor would treat it as another viewer taking over.
///
/// Spec: the first attach and a reconnect after a drop both ask for `/api/sessions/<id>/term?lease=<lease>&stream=
/// direct_agent`, with the session id kept to one segment and no `cols`, `rows` or `tab`. The catch-up arrives as
/// `Attached`, the snapshot, the prompt record, then `ReplayComplete`, then live events. A prompt sent once
/// live reaches the helm as one binary frame that decodes as the same `SendPrompt`.
#[tokio::test]
async fn a_direct_agent_attach_names_its_stream_and_relays_the_catch_up_in_order() {
    tokio::time::timeout(Duration::from_secs(60), async {
        let (addr, mut accepted) = server().await;
        let attach = agent_attach("host:1/s 1");
        let lease = attach.lease.0.clone();
        let (handle, mut events) = open_direct_agent(
            HelmEndpoint::new(addr, "test-secret"),
            attach,
            ChannelConfig {
                terminal_ladder: ladder(&[10], 10),
                ..ChannelConfig::default()
            },
        );
        assert_eq!(
            next_agent(&mut events).await,
            DirectAgentEvent::State(StreamState::Attaching)
        );
        let expected_uri =
            format!("/api/sessions/host%3A1%2Fs%201/term?lease={lease}&stream=direct_agent");

        let mut first = accepted.recv().await.unwrap();
        assert_eq!(first.uri, expected_uri);
        agent_replay(&mut first.socket, "earlier").await;
        send_output(&mut first.socket, &delta("live")).await;
        let expected = [
            DirectAgentEvent::State(StreamState::Attached(Attachment(1))),
            DirectAgentEvent::Output(snapshot("earlier")),
            DirectAgentEvent::Output(prompts()),
            DirectAgentEvent::ReplayComplete,
            DirectAgentEvent::Output(delta("live")),
        ];
        for want in expected {
            assert_eq!(next_agent(&mut events).await, want);
        }

        handle.input(Attachment(1), vec![prompt("fix the bug")]);
        assert_eq!(next_input(&mut first.socket).await, prompt("fix the bug"));

        drop(first);
        until_agent(&mut events, after_disconnect(1, None, None, false)).await;
        let second = accepted.recv().await.unwrap();
        assert_eq!(second.uri, expected_uri, "the reconnect's query");
    })
    .await
    .expect("the stream test finished in time");
}

/// Wait for the actual idle event before sending anything after the snapshot. The marker and the last record
/// part can each be the next message, and their order matters even after the idle timer has fired.
async fn idle_after_snapshot() -> (DirectAgentHandle, DirectAgentEvents, Accepted) {
    let (addr, mut accepted) = server().await;
    let (handle, mut events) = open_direct_agent(
        HelmEndpoint::new(addr, "test-secret"),
        agent_attach("s1"),
        ChannelConfig {
            replay_idle: Duration::from_millis(200),
            ..ChannelConfig::default()
        },
    );
    let mut socket = accepted.recv().await.unwrap();
    send_output(&mut socket.socket, &snapshot("quiet")).await;
    let expected = [
        DirectAgentEvent::State(StreamState::Attaching),
        DirectAgentEvent::State(StreamState::Attached(Attachment(1))),
        DirectAgentEvent::Output(snapshot("quiet")),
        DirectAgentEvent::ReplayIdle,
    ];
    for want in expected {
        assert_eq!(next_agent(&mut events).await, want);
    }
    (handle, events, socket)
}

/// A marker before the final record part must reach the viewer even after idle (R-48NJ4). If the stream
/// swallowed it, the viewer could accept the out-of-order record that follows. Ignore a duplicate marker.
#[tokio::test]
async fn a_marker_after_idle_cannot_overtake_the_prompt_record() {
    tokio::time::timeout(Duration::from_secs(60), async {
        let (_handle, mut events, mut socket) = idle_after_snapshot().await;
        for _ in 0..2 {
            socket
                .socket
                .send(Message::text(r#"{"type":"replay_complete"}"#))
                .await
                .unwrap();
        }
        send_output(&mut socket.socket, &prompts()).await;
        assert_eq!(
            next_agent(&mut events).await,
            DirectAgentEvent::ReplayComplete
        );
        assert_eq!(
            next_agent(&mut events).await,
            DirectAgentEvent::Output(prompts())
        );
    })
    .await
    .expect("the stream test finished in time");
}

/// The host can learn of a discard before the next checkpoint. The viewer needs the addition
/// and the save in order, even though catch-up used the same `Prompts` tag as the addition.
#[tokio::test]
async fn a_live_undelivered_prompt_arrives_before_its_save() {
    tokio::time::timeout(Duration::from_secs(60), async {
        let (handle, mut events, _accepted, mut peer) =
            agent_attached(ChannelConfig::default()).await;
        handle.input(Attachment(1), vec![prompt("fix the bug")]);
        assert_eq!(next_input(&mut peer.socket).await, prompt("fix the bug"));
        let addition = DirectAgentOutput::Prompts {
            ledger: "session".into(),
            accepted: 1,
            record: Vec::new(),
            undelivered: vec![Undelivered {
                prompt_id: "prompt-1".into(),
                synthetic: false,
                text: Some("fix the bug".into()),
                attachments: Vec::new(),
                missing_files: 0,
                uncertain: false,
                after: After::First,
            }],
            last: true,
        };
        let save = DirectAgentOutput::PromptsSaved {
            prompt_ids: vec!["prompt-1".into()],
            accepted: 1,
        };
        send_output(&mut peer.socket, &addition).await;
        send_output(&mut peer.socket, &save).await;
        for expected in [addition, save] {
            assert_eq!(
                next_agent(&mut events).await,
                DirectAgentEvent::Output(expected)
            );
        }
    })
    .await
    .expect("the stream test finished in time");
}

/// The transport can go quiet while a large prompt record is still crossing a slow link. It must
/// deliver the record even after `ReplayIdle`, or the viewer could never finish settling drafts.
///
/// Spec: with a short catch-up bound, a snapshot followed by silence is delivered after `Attached` and then ended by
/// the stream's own `ReplayIdle`. The record still arrives and a stop for that attachment reaches the helm.
#[tokio::test]
async fn a_snapshot_followed_by_silence_ends_the_catch_up_by_itself() {
    tokio::time::timeout(Duration::from_secs(60), async {
        let (handle, mut events, mut socket) = idle_after_snapshot().await;
        send_output(&mut socket.socket, &prompts()).await;
        assert_eq!(
            next_agent(&mut events).await,
            DirectAgentEvent::Output(prompts())
        );
        handle.input(
            Attachment(1),
            vec![DirectAgentInput::Stop {
                target: StopTarget::Turn { turn: 1 },
            }],
        );
        assert_eq!(
            next_input(&mut socket.socket).await,
            DirectAgentInput::Stop {
                target: StopTarget::Turn { turn: 1 },
            }
        );
    })
    .await
    .expect("the stream test finished in time");
}

/// Answer every ping on `socket` until cancelled, counting them in `answered`: a healthy link to a helm that has
/// nothing whole to pass on yet.
async fn answer_pings(socket: &mut WebSocketStream<TcpStream>, answered: &AtomicUsize) {
    while let Some(Ok(message)) = socket.next().await {
        if matches!(&message, Message::Text(text) if text.as_str() == r#"{"type":"ping"}"#) {
            socket.send(Message::text(PONG)).await.unwrap();
            answered.fetch_add(1, Ordering::SeqCst);
        }
    }
}

/// Why: a direct agent's first message is its whole snapshot. Bounded at 5 s, like the silence between later messages,
/// a long conversation on a slow connection never opened: each attempt was given up before the snapshot was in, and the
/// next one started over (R-FCWQN). The connection's own liveness check must not cut the wait short either.
///
/// Spec: a snapshot that comes after several of the idle bounds, and after longer than a ping may stay unanswered, on
/// a link that answers its pings, attaches at the first attempt. After it the ordinary idle bound holds, so silence
/// ends the catch-up. The default wait is 60 s, against 5 s between the messages after it.
#[tokio::test]
async fn a_snapshot_that_takes_long_to_arrive_still_attaches() {
    let default = ChannelConfig::default();
    assert_eq!(
        (default.first_snapshot, default.replay_idle),
        (Duration::from_secs(60), Duration::from_secs(5))
    );
    tokio::time::timeout(Duration::from_secs(60), async {
        let (addr, mut accepted) = server().await;
        let (_handle, mut events) = open_direct_agent(
            HelmEndpoint::new(addr, "test-secret"),
            agent_attach("s1"),
            ChannelConfig {
                ping_interval: Duration::from_millis(50),
                watchdog: Duration::from_millis(500),
                replay_idle: Duration::from_millis(200),
                // The first message's wait stays at its default, so that giving it to the silence after the snapshot
                // too would outlast this test.
                ..default
            },
        );
        let mut socket = accepted.recv().await.unwrap();
        // Three watchdog periods and more than seven idle bounds.
        let held = Duration::from_millis(1500);
        let answered = AtomicUsize::new(0);
        let answering =
            tokio::time::timeout(held, answer_pings(&mut socket.socket, &answered)).await;
        assert!(answering.is_err(), "premise: the link stayed up");
        assert!(
            answered.load(Ordering::SeqCst) > 0,
            "premise: the client checked the link while it waited"
        );
        send_output(&mut socket.socket, &snapshot("long")).await;
        let expected = [
            DirectAgentEvent::State(StreamState::Attaching),
            DirectAgentEvent::State(StreamState::Attached(Attachment(1))),
            DirectAgentEvent::Output(snapshot("long")),
            DirectAgentEvent::ReplayIdle,
        ];
        for want in expected {
            assert_eq!(next_agent(&mut events).await, want);
        }
    })
    .await
    .expect("the stream test finished in time");
}

/// Why: the wait for a snapshot is long for one that is on its way. Until the supervisor has answered the attach, the
/// helm answers no pings, and a stalled helm must not keep the view waiting for the whole of it.
///
/// Spec: after a working attachment drops, a reattach the helm accepts and answers nothing for, not even a ping, ends
/// by the watchdog as a failed attempt, long before the default 60 s wait for the first snapshot.
#[tokio::test]
async fn a_reattach_that_answers_no_ping_ends_before_the_wait_for_its_snapshot() {
    tokio::time::timeout(Duration::from_secs(20), async {
        let (_handle, mut events, mut accepted, first) = agent_attached(quick_watchdog()).await;
        drop(first);
        for wait in [Some(10), None] {
            assert_eq!(
                next_agent(&mut events).await,
                after_disconnect(3, wait, None, false)
            );
        }
        let mut silent = accepted.recv().await.unwrap();
        read_ping(&mut silent.socket).await;
        assert_eq!(
            next_agent(&mut events).await,
            reconnecting(2, 3, ReconnectPhase::Retrying, Some(10))
        );
    })
    .await
    .expect("the stream test finished in time");
}

/// Why: the longer wait is still a bound. An attach the helm accepted and then sent nothing for keeps a link that
/// answers pings, and without an end the view would sit behind its reconnect card until the connection dropped.
///
/// Spec: after a working attachment drops, a reattach that answers pings and brings no message ends no sooner than
/// the wait for the first snapshot, several idle bounds long. It counts as a failed attempt: no `Attached`, and the
/// ladder's second rung.
#[tokio::test]
async fn an_attach_that_brings_no_snapshot_climbs_the_ladder_after_the_longer_wait() {
    tokio::time::timeout(Duration::from_secs(60), async {
        let first_snapshot = Duration::from_millis(1500);
        let (_handle, mut events, mut accepted, first) = agent_attached(ChannelConfig {
            ping_interval: Duration::from_millis(50),
            terminal_ladder: ladder(&[10, 20], 30),
            replay_idle: Duration::from_millis(300),
            first_snapshot,
            ..ChannelConfig::default()
        })
        .await;
        let dropped = std::time::Instant::now();
        drop(first);
        for wait in [Some(10), None] {
            assert_eq!(
                next_agent(&mut events).await,
                after_disconnect(2, wait, None, false)
            );
        }
        let mut silent = accepted.recv().await.unwrap();
        let answered = AtomicUsize::new(0);
        let ended = tokio::select! {
            event = next_agent(&mut events) => event,
            () = answer_pings(&mut silent.socket, &answered) => next_agent(&mut events).await,
        };
        assert!(
            answered.load(Ordering::SeqCst) > 0,
            "premise: the silent helm answered pings"
        );
        assert_eq!(
            ended,
            reconnecting(2, 2, ReconnectPhase::Retrying, Some(20))
        );
        assert!(
            dropped.elapsed() >= first_snapshot,
            "{:?}",
            dropped.elapsed()
        );
    })
    .await
    .expect("the stream test finished in time");
}

// ---- Faults and the detach policy ------------------------------------------------------------------------------------

/// Why: a message this viewer cannot decode (here a grid message, as a helm that ignored `stream=` would send) is a
/// protocol fault that would likely recur. Skipped, it would leave a transcript with a silent hole in it; reconnected
/// inside the stream, it would replay the transcript on the ladder forever, hidden from the view whose fault ladder
/// bounds repeated faults (R-6TMK4, R-48NJ4). So it must reach the caller as a fault and end the stream.
///
/// Spec: a grid frame on a live direct-agent attachment shows `ProtocolFault`, then `Closed`, and the feed ends; so
/// does a grid frame as a fresh stream's first message, with no `Attached` before it.
#[tokio::test]
async fn an_undecodable_message_ends_the_stream_as_a_protocol_fault() {
    tokio::time::timeout(Duration::from_secs(60), async {
        let grid = GridOutput::HistoryReset { origin: None }.encode().unwrap();
        let (_handle, mut events, _accepted, mut first) =
            agent_attached(ChannelConfig::default()).await;
        first
            .socket
            .send(Message::binary(grid.clone()))
            .await
            .unwrap();
        assert_eq!(
            next_agent(&mut events).await,
            DirectAgentEvent::ProtocolFault
        );
        assert_eq!(
            next_agent(&mut events).await,
            DirectAgentEvent::State(StreamState::Closed)
        );
        assert_eq!(events.recv().await, None, "the stream ended");

        let (addr, mut accepted) = server().await;
        let (_handle, mut events) = open_direct_agent(
            HelmEndpoint::new(addr, "test-secret"),
            agent_attach("s1"),
            ChannelConfig::default(),
        );
        assert_eq!(
            next_agent(&mut events).await,
            DirectAgentEvent::State(StreamState::Attaching)
        );
        let mut socket = accepted.recv().await.unwrap();
        socket.socket.send(Message::binary(grid)).await.unwrap();
        assert_eq!(
            next_agent(&mut events).await,
            DirectAgentEvent::ProtocolFault
        );
        assert_eq!(
            next_agent(&mut events).await,
            DirectAgentEvent::State(StreamState::Closed)
        );
        assert_eq!(events.recv().await, None, "the stream ended");
    })
    .await
    .expect("the stream test finished in time");
}

/// Why: the detach policy (R-NVPBC) is the codec-independent half of reconnecting, and a direct-agent session meets
/// every code a terminal does (`tab_closed` cannot come for the main surface, but the policy must not depend on that).
///
/// Spec: `tab_closed` and `stalled` show `Detached` and wait for the user. The others report the disconnect
/// reason and attach again with the original query. Even `input_failed` raises no terminal warning on chat.
#[tokio::test]
async fn each_detach_code_stops_or_reattaches_a_direct_agent_stream_as_the_policy_says() {
    tokio::time::timeout(Duration::from_secs(60), async {
        let quick = ChannelConfig {
            terminal_ladder: ladder(&[10], 10),
            ..ChannelConfig::default()
        };
        for (code, stops) in [
            ("tab_closed", true),
            ("stalled", true),
            ("replaced", false),
            ("taken_over", false),
            ("input_failed", false),
            ("other", false),
        ] {
            let (_handle, mut events, mut accepted, mut first) =
                agent_attached(quick.clone()).await;
            let notice = format!(r#"{{"type":"detached","reason":"why","code":"{code}"}}"#);
            first.socket.send(Message::text(notice)).await.unwrap();
            let expected = if stops {
                let code = serde_json::from_value(serde_json::json!(code)).unwrap();
                DirectAgentEvent::State(StreamState::Detached {
                    code: Some(code),
                    reason: "why".into(),
                    tab_unavailable: false,
                })
            } else {
                after_disconnect(1, Some(10), Some("why"), false)
            };
            assert_eq!(next_agent(&mut events).await, expected, "{code}");
            if !stops {
                assert_eq!(
                    next_agent(&mut events).await,
                    after_disconnect(1, None, Some("why"), false)
                );
                let again = accepted.recv().await.unwrap();
                assert_eq!(again.uri, first.uri, "{code}: the reattach's query");
            }
        }
    })
    .await
    .expect("the stream test finished in time");
}

// ---- Input ------------------------------------------------------------------------------------------------------------

/// Why: a prompt sent while the view showed one attachment must never be delivered on the next (R-PXT0D: input is never
/// resent). A stale group slipping through on the new attachment could run a prompt twice after the view hands
/// it back (R-A70GF). A retraction is stamped the same way (R-GTBE3). One aimed at the queue the first attachment
/// showed must not reach the supervisor on the next.
///
/// After a drop and a reattach, the first attachment's prompt, retraction and Compact never reach the helm.
/// The second group's commands arrive in order, including the Stop aimed at that particular compaction.
#[tokio::test]
async fn a_prompt_reaches_only_the_attachment_it_was_stamped_for() {
    tokio::time::timeout(Duration::from_secs(60), async {
        let (handle, mut events, mut accepted, first) = agent_attached(ChannelConfig {
            terminal_ladder: ladder(&[10], 10),
            ..ChannelConfig::default()
        })
        .await;
        drop(first);
        let mut second = accepted.recv().await.unwrap();
        agent_replay(&mut second.socket, "second").await;
        until_agent(
            &mut events,
            DirectAgentEvent::State(StreamState::Attached(Attachment(2))),
        )
        .await;
        until_agent(&mut events, DirectAgentEvent::ReplayComplete).await;
        let take_back = |id: &str| DirectAgentInput::Stop {
            target: StopTarget::Queued {
                prompt_id: id.into(),
            },
        };
        let compact = |id: &str| DirectAgentInput::Compact {
            request_id: id.into(),
            run: farhelm_proto::FailedRun::Id([1; 16]),
            conversation: 1,
        };
        let stop_compact = DirectAgentInput::Stop {
            target: StopTarget::Compact {
                request_id: "live".into(),
            },
        };
        handle.input(
            Attachment(1),
            vec![prompt("stale"), take_back("first"), compact("old")],
        );
        handle.input(
            Attachment(2),
            vec![
                prompt("one"),
                take_back("second"),
                DirectAgentInput::Stop {
                    target: StopTarget::Turn { turn: 1 },
                },
                compact("live"),
                stop_compact.clone(),
            ],
        );
        // Requests are handled in order, so the closing marker shows whether the stale group was written.
        handle.input(Attachment(2), vec![prompt("marker")]);
        let mut frames = Vec::new();
        loop {
            let input = next_input(&mut second.socket).await;
            if input == prompt("marker") {
                break;
            }
            frames.push(input);
        }
        assert_eq!(
            frames,
            [
                prompt("one"),
                take_back("second"),
                DirectAgentInput::Stop {
                    target: StopTarget::Turn { turn: 1 },
                },
                compact("live"),
                stop_compact,
            ]
        );
    })
    .await
    .expect("the stream test finished in time");
}

/// Why: the helm ends an attachment whose client frame passes its ceiling (R-4DZA6), so a prompt over the codec's
/// bound must never reach the wire; the composer refuses one itself, and the stream is the backstop when it does not.
///
/// Spec: a group holding a prompt over [`DIRECT_AGENT_MAX_PROMPT_MESSAGE`] is dropped whole, the attachment stays up,
/// and the next group arrives.
#[tokio::test]
async fn a_prompt_over_the_bound_is_dropped_without_ending_the_attachment() {
    tokio::time::timeout(Duration::from_secs(60), async {
        let (handle, _events, mut accepted, mut first) =
            agent_attached(ChannelConfig::default()).await;
        let huge = "x".repeat(DIRECT_AGENT_MAX_PROMPT_MESSAGE);
        handle.input(Attachment(1), vec![prompt("before"), prompt(&huge)]);
        handle.input(Attachment(1), vec![prompt("after")]);
        assert_eq!(next_input(&mut first.socket).await, prompt("after"));
        assert!(
            accepted.try_recv().is_err(),
            "the over-long prompt ended the attachment"
        );
    })
    .await
    .expect("the stream test finished in time");
}

// ---- A slow viewer ----------------------------------------------------------------------------------------------------

/// Why: an agent streams its reply as many small deltas, so a viewer that falls behind while rendering a long reply
/// is ordinary, and it must slow the stream rather than grow an unbounded queue or have its delay charged to the link
/// (the same two mechanisms the grid's flood test pins, here through the direct-agent codec).
///
/// Spec: with a ping outstanding and the caller reading nothing for four watchdog periods, the queue holds exactly
/// its bound of deltas; the rest arrive in order once the caller reads again, and the stream never reconnects.
#[tokio::test]
async fn a_viewer_behind_a_long_reply_slows_the_stream_instead_of_breaking_it() {
    tokio::time::timeout(Duration::from_secs(60), async {
        let config = ChannelConfig {
            ping_interval: Duration::from_millis(50),
            watchdog: Duration::from_millis(200),
            ..ChannelConfig::default()
        };
        let (_handle, mut events, mut accepted, first) = agent_attached(config).await;
        let (mut sink, mut source) = first.socket.split();
        // Premise: a ping is outstanding before the flood starts, so the watchdog is armed while the caller is behind.
        let Some(Ok(Message::Text(ping))) = source.next().await else {
            panic!("no ping frame")
        };
        assert_eq!(ping.as_str(), r#"{"type":"ping"}"#);
        const FLOOD: usize = EVENT_QUEUE * 2 + 88;
        let frame = delta("more").encode().unwrap();
        tokio::spawn(async move {
            for _ in 0..FLOOD {
                sink.send(Message::binary(frame.clone())).await.unwrap();
            }
            sink.send(Message::text(PONG)).await.unwrap();
            while let Some(Ok(message)) = source.next().await {
                if matches!(&message, Message::Text(text) if text.as_str() == r#"{"type":"ping"}"#)
                {
                    let _ = sink.send(Message::text(PONG)).await;
                }
            }
        });

        // sleep-ok: the caller's deliberate stall, four watchdog periods long
        tokio::time::sleep(Duration::from_millis(800)).await;

        // On this single-threaded runtime the stream cannot run while these non-blocking reads loop, so they see
        // exactly what the queue held.
        let mut received = 0;
        while let Some(event) = events.try_recv() {
            assert_eq!(event, DirectAgentEvent::Output(delta("more")));
            received += 1;
        }
        assert_eq!(received, EVENT_QUEUE, "the queue held more than its bound");
        while received < FLOOD {
            assert_eq!(
                next_agent(&mut events).await,
                DirectAgentEvent::Output(delta("more")),
                "after {received} deltas"
            );
            received += 1;
        }
        assert!(
            accepted.try_recv().is_err(),
            "the stream reconnected while the caller was behind"
        );
    })
    .await
    .expect("the stream test finished in time");
}

// ---- The ladder -------------------------------------------------------------------------------------------------------

/// Why: the direct surface promises the same recovery as a terminal (R-QX3VH): bounded retries on the approved
/// ladder, then probing, never giving up, and every attempt through the direct-agent route.
///
/// Spec: on the paused clock with every attempt failing, the first attach and the next seven attempts start at 0, 0.5,
/// 1.5, 3.5, 7.5, 15.5, 30.5 and 60.5 s, the feed shows each wait and each attempt (the seventh already probing), and
/// every attempt asks for `stream=direct_agent` with no size.
#[tokio::test(start_paused = true)]
async fn an_unreachable_direct_agent_climbs_the_terminal_ladder() {
    let started = Instant::now();
    let attempts: Arc<Mutex<Vec<(Duration, String)>>> = Arc::default();
    let record = attempts.clone();
    let dial: Dial = Box::new(move |path: ApiPath| {
        record
            .lock()
            .unwrap()
            .push((started.elapsed(), path.as_str().to_owned()));
        Box::pin(async { Err(ConnectError::Failed("refused".into())) })
    });
    let (_handle, mut events) =
        spawn_direct_agent_stream(agent_attach("s1"), ChannelConfig::default(), dial);
    let mut expected = vec![DirectAgentEvent::State(StreamState::Attaching)];
    for (attempt, wait) in (1..).zip([500, 1_000, 2_000, 4_000, 8_000, 15_000, 30_000]) {
        let phase = if attempt <= 6 {
            ReconnectPhase::Retrying
        } else {
            ReconnectPhase::Probing
        };
        expected.push(reconnecting(attempt, 6, phase, Some(wait)));
        expected.push(reconnecting(attempt, 6, phase, None));
    }
    // The eighth attempt's wait: shown only after the seventh was made, so the record below is complete.
    expected.push(reconnecting(8, 6, ReconnectPhase::Probing, Some(30_000)));
    for want in expected {
        let event = timeout(Duration::from_secs(3600), events.recv())
            .await
            .expect("the stream kept climbing")
            .expect("the stream task is alive");
        assert_eq!(event, want);
    }
    let attempts = attempts.lock().unwrap();
    let offsets: Vec<u128> = attempts.iter().map(|(at, _)| at.as_millis()).collect();
    assert_eq!(
        offsets,
        [0, 500, 1_500, 3_500, 7_500, 15_500, 30_500, 60_500]
    );
    for (_, path) in attempts.iter() {
        assert!(path.starts_with("/api/sessions/s1/term?lease="), "{path}");
        assert!(path.ends_with("&stream=direct_agent"), "{path}");
        assert!(!path.contains("cols="), "{path}");
    }
}
