//! The supervisor's agent→helm relay, driven end to end against a real
//! supervisor: a session-authenticated peer asks, the supervisor forwards
//! to the newest connection that declared itself the owning helm in its
//! hello, and the answer comes back under the asking peer's own request id.
//! Whether anything is attached to the asking session plays no part, so
//! most tests here attach nothing.
//!
//! Everything here is about the SUPERVISOR's half. The helm-side
//! projection (which host is `current`, what a status word is) is unit
//! tested where it lives, in `farhelm-helm`'s `agent_requests`, and the
//! helm client's own upcall behavior (the handler slot's startup window,
//! keeping a slow handler off the demultiplexer, admission, oversized
//! replies) in `farhelm-helm`'s `client`. What cannot be tested in either
//! is the part that only exists when several real connections are open at
//! once — the routing rule, the two request-id namespaces, credential
//! revocation on an already-open socket, and the ways an upcall can fail to
//! produce an answer.

use crate::harness::*;
use farhelm_helm::agent_requests::{AgentRequestHandler, AgentRequestSlot};
use farhelm_proto::io::handshake_with_session_auth;
use farhelm_proto::{AgentOutcome, AgentReply, AgentVerb, HelmHello, HelmIdentity, SessionAuth};

/// Both attachment fixtures model the same helm reconnecting.
fn fixture_helm_hello() -> HelmHello {
    HelmHello {
        identity: HelmIdentity {
            id: "a".repeat(64),
            tag: "ab12".into(),
        },
        answers_agent_requests: true,
        expected_host_identity: None,
        take_over: None,
    }
}

/// A helm-side handler under the test's control.
///
/// Answers whatever the test told it to and records what it was asked, so
/// a test can assert that the SUPERVISOR passed the session id and verb
/// through unchanged — the relay's only job, and one that no assertion on
/// the returned value alone can distinguish from a lucky default.
///
/// The optional GATE is what lets a test hold several upcalls in flight at
/// once and finish them in an order of its choosing: it announces every
/// call on `entered` and then waits for a permit. Without that, a test
/// about two concurrent upcalls could only ever observe them one at a time.
pub(crate) struct ScriptedHandler {
    reply: Option<AgentReply>,
    pub(crate) asked: std::sync::Mutex<Vec<(String, AgentVerb)>>,
    entered: Option<tokio::sync::mpsc::Sender<String>>,
    /// Per-session gates, so a test can release the two peers' upcalls in
    /// whichever order it wants to prove routing against.
    gates: std::sync::Mutex<std::collections::HashMap<String, Arc<tokio::sync::Semaphore>>>,
}

impl ScriptedHandler {
    /// A handler that answers with `reply`.
    pub(crate) fn answering(reply: AgentReply) -> Arc<ScriptedHandler> {
        Arc::new(ScriptedHandler {
            reply: Some(reply),
            asked: std::sync::Mutex::new(Vec::new()),
            entered: None,
            gates: std::sync::Mutex::new(std::collections::HashMap::new()),
        })
    }

    /// A handler that never answers — the wedged-helm case the upcall
    /// timeout exists for. `None` is the whole script: `handle` parks
    /// forever rather than returning.
    fn silent() -> Arc<ScriptedHandler> {
        Arc::new(ScriptedHandler {
            reply: None,
            asked: std::sync::Mutex::new(Vec::new()),
            entered: None,
            gates: std::sync::Mutex::new(std::collections::HashMap::new()),
        })
    }

    /// A handler that announces each call and then waits to be released.
    ///
    /// It answers with a `Hosts` reply whose single host is named after the
    /// asking session, which is what makes one peer's answer distinguishable
    /// from the other's — the whole point when two are in flight.
    fn gated() -> (Arc<ScriptedHandler>, tokio::sync::mpsc::Receiver<String>) {
        let (entered, calls) = tokio::sync::mpsc::channel(8);
        (
            Arc::new(ScriptedHandler {
                reply: None,
                asked: std::sync::Mutex::new(Vec::new()),
                entered: Some(entered),
                gates: std::sync::Mutex::new(std::collections::HashMap::new()),
            }),
            calls,
        )
    }

    /// The gate for `session`, created on first use by whichever side gets
    /// there first — the handler entering, or the test releasing.
    fn gate(&self, session: &str) -> Arc<tokio::sync::Semaphore> {
        Arc::clone(
            self.gates
                .lock()
                .unwrap()
                .entry(session.to_string())
                .or_insert_with(|| Arc::new(tokio::sync::Semaphore::new(0))),
        )
    }

    /// Let `session`'s parked upcall finish.
    fn release(&self, session: &str) {
        self.gate(session).add_permits(1);
    }
}

#[async_trait::async_trait]
impl AgentRequestHandler for ScriptedHandler {
    async fn handle(
        &self,
        _origin: farhelm_helm::agent_requests::AgentOrigin<'_>,
        session_id: &str,
        verb: AgentVerb,
    ) -> AgentOutcome {
        self.asked
            .lock()
            .unwrap()
            .push((session_id.to_string(), verb));
        if let Some(entered) = &self.entered {
            let _ = entered.send(session_id.to_string()).await;
            let gate = self.gate(session_id);
            // Consumed, not returned: each `release` lets exactly one parked
            // call through, so a later call from the same session parks again.
            gate.acquire()
                .await
                .expect("the gate is never closed")
                .forget();
            return AgentOutcome::Ok {
                reply: AgentReply::Hosts {
                    caller_host_id: "host-local".to_string(),
                    hosts: vec![farhelm_proto::AgentHost {
                        id: "host-local".to_string(),
                        name: session_id.to_string(),
                        kind: "local".to_string(),
                        state: "connected".to_string(),
                        current: true,
                        tailscale: false,
                    }],
                    complete: true,
                },
            };
        }
        match &self.reply {
            Some(reply) => AgentOutcome::Ok {
                reply: reply.clone(),
            },
            None => std::future::pending().await,
        }
    }
}

/// Connect a client that answers agent upcalls with `handler`.
///
/// `harness::connect_client`'s twin, kept here rather than in the harness
/// because few other modules need a connection with an upcall handler on
/// it. Built the way the helm's host connection is (`start_for_host`), so
/// its hello declares it the owning helm and the supervisor routes agent
/// requests to it; the harness's own client does not declare, which is
/// what lets every test here show that a connected non-declaring client is
/// skipped. Registry id 1 is arbitrary: the supervisor never inspects it,
/// and the helm-side meaning of the id (which host is `current`) is tested
/// where that projection lives.
pub(crate) async fn connect_helm(
    sup: &Arc<Supervisor>,
    handler: Arc<dyn AgentRequestHandler>,
) -> Arc<SupervisorClient> {
    let (client_side, server_side) = tokio::io::duplex(1 << 20);
    let sup = Arc::clone(sup);
    tokio::spawn(async move {
        let _ = handle_connection(sup, server_side).await;
    });
    let (r, w) = tokio::io::split(client_side);
    let slot: AgentRequestSlot = Arc::new(std::sync::OnceLock::from(handler));
    SupervisorClient::start_for_host(r, w, slot, 1, fixture_helm_hello())
        .await
        .expect("handshake")
}

/// Like [`connect_helm`], but with a frame-level TAP on the supervisor's
/// outbound leg, recording the `req_id` of every `AgentRequest` the
/// supervisor sends UP this connection.
///
/// The tap exists because the two request-id namespaces are otherwise
/// unobservable from a test. A handler is handed the session id and the
/// verb — everything except the number the supervisor minted — so a relay
/// that forwarded the asking peer's `req_id` unchanged looks identical from
/// inside the handler. Splicing a relay between the two duplex halves is
/// the smallest way to see the actual frames without reimplementing the
/// helm's client.
async fn connect_helm_tapping_request_ids(
    sup: &Arc<Supervisor>,
    handler: Arc<dyn AgentRequestHandler>,
) -> (Arc<SupervisorClient>, Arc<std::sync::Mutex<Vec<u64>>>) {
    let (supervisor_side, server_side) = tokio::io::duplex(1 << 20);
    let sup_for_conn = Arc::clone(sup);
    tokio::spawn(async move {
        let _ = handle_connection(sup_for_conn, server_side).await;
    });

    let (helm_side, tap_side) = tokio::io::duplex(1 << 20);
    let seen: Arc<std::sync::Mutex<Vec<u64>>> = Arc::new(std::sync::Mutex::new(Vec::new()));

    let (sup_read, sup_write) = tokio::io::split(supervisor_side);
    let (tap_read, tap_write) = tokio::io::split(tap_side);
    // Supervisor → helm, inspected on the way past.
    let recorder = Arc::clone(&seen);
    tokio::spawn(async move {
        let mut reader = FrameReader::new(sup_read);
        let mut writer = FrameWriter::new(tap_write);
        while let Ok(Some(frame)) = reader.read_frame().await {
            if let Ok(ControlMsg::AgentRequest { req_id, .. }) = parse_control(&frame) {
                recorder.lock().unwrap().push(req_id);
            }
            if writer.write_frame(&frame).await.is_err() {
                break;
            }
        }
    });
    // Helm → supervisor, forwarded untouched.
    tokio::spawn(async move {
        let mut reader = FrameReader::new(tap_read);
        let mut writer = FrameWriter::new(sup_write);
        while let Ok(Some(frame)) = reader.read_frame().await {
            if writer.write_frame(&frame).await.is_err() {
                break;
            }
        }
    });

    let (r, w) = tokio::io::split(helm_side);
    let slot: AgentRequestSlot = Arc::new(std::sync::OnceLock::from(handler));
    let client = SupervisorClient::start_for_host(r, w, slot, 1, fixture_helm_hello())
        .await
        .expect("handshake");
    (client, seen)
}

/// One raw session-authenticated peer, as `farhelm agent` is: hello with
/// the session credential, then frames by hand.
///
/// Deliberately NOT a `SupervisorClient`: that type is the helm's
/// full-authority client, and the whole point of these tests is the
/// narrow admission a session credential buys. Driving frames directly is
/// also what lets a test send a `session_id` that does not match its
/// credential, which no typed client would let it construct.
/// A session-authenticated protocol peer for e2e modules that need to prove
/// the restricted spawn boundary. The helper intentionally exposes only the
/// raw control exchange: callers still choose the exact request shape whose
/// admission they are testing.
pub(crate) struct SessionPeer {
    reader: FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
    writer: FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
}

impl SessionPeer {
    pub(crate) async fn connect(
        sup: &Arc<Supervisor>,
        session_id: &str,
        token: &str,
    ) -> SessionPeer {
        let (client_side, server_side) = tokio::io::duplex(1 << 20);
        let sup = Arc::clone(sup);
        tokio::spawn(async move {
            let _ = handle_connection(sup, server_side).await;
        });
        let (r, w) = tokio::io::split(client_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake_with_session_auth(
            &mut reader,
            &mut writer,
            SessionAuth {
                session_id: session_id.to_string(),
                token: token.to_string(),
            },
        )
        .await
        .expect("authenticated handshake");
        SessionPeer { reader, writer }
    }

    /// Send one question without waiting for its answer.
    ///
    /// Split from [`Self::ask`] so a test can hold several peers' requests
    /// in flight at once, which is the only way to observe that the relay
    /// keeps two connection-local `req_id` 1s apart.
    ///
    /// `asking_as` is separate from the credential on purpose: the
    /// mismatch case needs to name a session this peer is not. The `req_id`
    /// is always 1 — every peer numbers its own connection from 1, which is
    /// exactly the collision the relay has to survive.
    async fn send(&mut self, asking_as: &str, request: AgentVerb) {
        self.writer
            .write_control(&ControlMsg::AgentRequest {
                req_id: 1,
                session_id: asking_as.to_string(),
                agent_instance: None,
                generation: 0,
                request,
            })
            .await
            .expect("send the agent request");
    }

    /// Read the single frame answering this peer's outstanding request.
    async fn answer(&mut self) -> ControlMsg {
        let frame = tokio::time::timeout(Duration::from_secs(20), self.reader.read_frame())
            .await
            .expect("the supervisor never answered the agent request")
            .expect("read the answer")
            .expect("the supervisor closed instead of answering");
        parse_control(&frame).expect("decode the answer")
    }

    /// Ask one question and read the single frame that answers it.
    pub(crate) async fn ask(&mut self, asking_as: &str, request: AgentVerb) -> ControlMsg {
        self.send(asking_as, request).await;
        self.answer().await
    }

    /// Send a raw restricted-control message and read its correlated reply.
    ///
    /// Every spawn now uses the `AgentRequest` envelope (protocol 41); this
    /// raw seam is what lets a regression send the `CreateSession` shape a
    /// session can no longer have answered, and see it refused.
    pub(crate) async fn control(&mut self, request: ControlMsg) -> ControlMsg {
        self.writer
            .write_control(&request)
            .await
            .expect("send the restricted control request");
        self.answer().await
    }
}

/// The outcome of an `AgentResponse` correlated with the peer's own
/// request id, failing loudly on anything else — a bare `Error`, or a
/// response for some other request.
fn outcome_of(reply: ControlMsg) -> AgentOutcome {
    match reply {
        ControlMsg::AgentResponse { req_id: 1, outcome } => outcome,
        other => panic!("expected an AgentResponse for req_id 1, got {other:?}"),
    }
}

/// The token the supervisor minted for `session`, read out of its own
/// database — the credential a real `farhelm agent` finds in its
/// environment.
/// Read the ephemeral credential minted for an owned fixture session.
///
/// Production agents receive this value through their launch environment;
/// e2e tests read the same durable source so they can exercise the restricted
/// connection without copying or weakening the authentication protocol.
pub(crate) async fn credential_for(h: &Harness, session: &str) -> String {
    let store = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .expect("open the supervisor's store");
    store
        .session_token(session)
        .await
        .expect("read the session token")
        .expect("a created session has a credential")
}

/// Spec: a session-authenticated `AgentRequest` from a session that no
/// client is attached to reaches the handler of the connection that
/// declared itself the owning helm, with the session id and verb intact,
/// and the handler's reply comes back to the asking peer under the peer's
/// own request id.
///
/// This is the whole feature in one test, and every clause is load-bearing.
/// Nothing in this test attaches to the session, which is the ordinary
/// state of every session the user is not looking at: before protocol 73
/// the relay asked only the connection holding the session's attachment,
/// so an agent in a background session was refused although its helm was
/// connected. The harness's own client is connected the whole time and does
/// not declare itself, so it must NOT be the one asked; a relay that took
/// "any full-authority connection" would reach it instead. The two
/// request-id namespaces get their own test below, where two peers can
/// collide on the same local number.
#[farhelm_testtrace::test]
async fn an_agent_request_from_an_unattached_session_is_answered_by_the_owning_helm() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let token = credential_for(&h, &session.id).await;

    let handler = ScriptedHandler::answering(AgentReply::Hosts {
        caller_host_id: "host-local".to_string(),
        hosts: vec![farhelm_proto::AgentHost {
            id: "host-local".to_string(),
            name: "this machine".to_string(),
            kind: "local".to_string(),
            state: "connected".to_string(),
            current: true,
            tailscale: false,
        }],
        complete: true,
    });
    // Held for the rest of the test: dropping the client would close the
    // connection and take its link out of the registry.
    let _helm = connect_helm(&h.sup, handler.clone()).await;

    let mut peer = SessionPeer::connect(&h.sup, &session.id, &token).await;
    let outcome = outcome_of(peer.ask(&session.id, AgentVerb::Hosts {}).await);

    match outcome {
        AgentOutcome::Ok {
            reply: AgentReply::Hosts { hosts, .. },
        } => {
            assert_eq!(hosts.len(), 1);
            assert_eq!(hosts[0].name, "this machine");
            assert!(hosts[0].current);
        }
        other => panic!("expected the handler's own reply, got {other:?}"),
    }
    assert_eq!(
        *handler.asked.lock().unwrap(),
        vec![(session.id.clone(), AgentVerb::Hosts {})],
        "the relay must forward the asking session and verb unchanged"
    );
}

/// A multiline first message crosses the authenticated relay as literal
/// template edits. This proves transport and reply correlation; the helm's
/// approval and supervisor's launch-spec tests cover their own boundaries.
#[farhelm_testtrace::test]
async fn initial_prompt_create_relay_preserves_literal_message() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let token = credential_for(&h, &session.id).await;
    let reply = AgentReply::Created {
        session: farhelm_proto::AgentSession {
            agent_instance: None,
            id: "created-child".into(),
            host_id: "host".into(),
            host: Some("host".into()),
            title: "child".into(),
            cwd: "/work".into(),
            agent: "codex".into(),
            launch: None,
            status: String::new(),
            current: false,
            stale: false,
            restart_offer: farhelm_proto::RestartOffer::default(),
        },
    };
    let handler = ScriptedHandler::answering(reply.clone());
    let _helm = connect_helm(&h.sup, handler.clone()).await;
    let mut peer = SessionPeer::connect(&h.sup, &session.id, &token).await;
    let verb = AgentVerb::Create {
        conversation: None,
        host: Some("host".into()),
        templates: vec![],
        edits: farhelm_proto::launcher::TemplateFields {
            agent: Some(farhelm_proto::LaunchHarness::Codex),
            prompt: Some("--literal\n\t{farhelm_args}".into()),
            destination: Some(farhelm_proto::launcher::TemplateDestination::Folder(
                "/work".into(),
            )),
            ..Default::default()
        },
        intent_key: None,
        confirm_yolo: false,
        spawn: None,
    };
    assert_eq!(
        outcome_of(peer.ask(&session.id, verb.clone()).await),
        AgentOutcome::Ok { reply }
    );
    assert_eq!(
        *handler.asked.lock().unwrap(),
        vec![(session.id.clone(), verb)]
    );
}

/// Delete reaches the owning helm with its explicit target and consent, and its
/// Delete notice (a leftover checkout here) survives both relay hops. A
/// self-delete is refused locally before the helm is asked, avoiding its own
/// retained request fence.
#[farhelm_testtrace::test]
async fn agent_delete_relay_preserves_consent_and_refuses_self() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let token = credential_for(&h, &session.id).await;
    let reply = AgentReply::Deleted {
        outcome: farhelm_proto::SessionDeleteOutcome {
            notice_paths: Vec::new(),
            notice: Some("checkout preserved".into()),
            archived: false,
            notice_id: None,
            environment_remaining: None,
        },
    };
    let handler = ScriptedHandler::answering(reply.clone());
    let _helm = connect_helm(&h.sup, handler.clone()).await;
    let mut peer = SessionPeer::connect(&h.sup, &session.id, &token).await;
    let verb = AgentVerb::Delete {
        session_id: Some("another-session".into()),
        stop_if_running: true,
    };
    let outcome = outcome_of(peer.ask(&session.id, verb.clone()).await);
    assert_eq!(outcome, AgentOutcome::Ok { reply });
    assert_eq!(
        *handler.asked.lock().unwrap(),
        vec![(session.id.clone(), verb)]
    );
    let refused = outcome_of(
        peer.ask(
            &session.id,
            AgentVerb::Delete {
                session_id: Some(session.id.clone()),
                stop_if_running: true,
            },
        )
        .await,
    );
    assert!(
        matches!(refused, AgentOutcome::Err { kind: farhelm_proto::ErrorKind::InvalidRequest, ref message } if message.contains("cannot delete itself")),
        "{refused:?}"
    );
    assert_eq!(
        handler.asked.lock().unwrap().len(),
        1,
        "self-delete must not reach the helm"
    );
}

/// Spec: when only connections that did NOT declare themselves the owning
/// helm are up, the peer is refused at once as `Unavailable`, with the
/// relay's exact "no helm is connected to this host" message and its shared
/// remedy, and no request is forwarded anywhere.
///
/// Two premises are covered in one fixture, and both matter. A non-declaring
/// full-authority connection must never receive an agent request: in
/// production that is the provisioning and update probe, which sends the
/// same diagnostic `role` as the helm, answers nothing, and can be connected
/// while the helm's own host connection is down or not yet up. And the
/// refusal must be the honest one: the design routes EVERY verb through
/// the helm so there is one code path and one place for policy, so with
/// nobody to ask the agent is told so instead of being silently answered
/// from local knowledge.
///
/// The second client also ATTACHES to the asking session, so both rules
/// this replaced or rejected would pick it: before protocol 73 the relay
/// asked the connection holding the attachment, and "the newest
/// full-authority connection" was rejected for exactly this race. Such a
/// client answers an upcall with a refusal of its own (it has no handler),
/// so the exact-equality check below would catch a request that reached it.
#[farhelm_testtrace::test]
async fn with_only_non_declaring_connections_the_request_is_refused() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let token = credential_for(&h, &session.id).await;
    // The harness's own client is the first non-declaring connection; this
    // is the second, and the newest, and it holds the session's attachment.
    let bystander = connect_client(&h.sup).await;
    let (_channel, _replay, _stream) = bystander
        .attach_live(&session.id, 80, 24)
        .await
        .expect("the non-declaring client attaches to the asking session");

    let mut peer = SessionPeer::connect(&h.sup, &session.id, &token).await;
    match outcome_of(peer.ask(&session.id, AgentVerb::Hosts {}).await) {
        AgentOutcome::Err { kind, message } => {
            assert_eq!(kind, ErrorKind::Unavailable);
            assert_eq!(
                message,
                format!(
                    "no helm is connected to this host — {}",
                    farhelm_proto::AGENT_UNAVAILABLE_REMEDY
                )
            );
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// Spec: a helm that takes the request and never answers costs the asking
/// session one upcall budget and then a `Timeout`, not a hang.
///
/// The asking process has no deadline of its own — deliberately, since only
/// the supervisor can tell "nobody to ask" from "asked, still waiting" —
/// so this bound is the only thing between a wedged helm and an agent's
/// shell command blocked forever. `Timeout` rather than `Unavailable`
/// because the request was queued and may have reached the helm
/// (R-56C4C). A listing changes nothing, so its message still says that
/// trying again is safe.
#[farhelm_testtrace::test]
async fn a_helm_that_never_answers_times_the_request_out() {
    let h = harness_with_timeouts(SupervisorTimeouts {
        // Short enough to wait out in a test, long enough that a merely
        // busy runner cannot reach it before the handler has parked.
        agent_upcall: Duration::from_millis(500),
        ..SupervisorTimeouts::default()
    })
    .await;
    let (session, _work) = basic_session(&h).await;
    let token = credential_for(&h, &session.id).await;

    let _helm = connect_helm(&h.sup, ScriptedHandler::silent()).await;

    let mut peer = SessionPeer::connect(&h.sup, &session.id, &token).await;
    match outcome_of(peer.ask(&session.id, AgentVerb::Sessions {}).await) {
        AgentOutcome::Err { kind, message } => {
            assert_eq!(kind, ErrorKind::Timeout);
            assert!(
                message.contains("did not answer"),
                "the timeout must say what did not happen, got: {message}"
            );
            assert!(message.contains("Nothing was changed."), "{message}");
        }
        other => panic!("expected a timeout refusal, got {other:?}"),
    }
}

/// Spec: a verb the helm may hold for the user's approval keeps waiting past
/// the relay's ordinary answer budget, up to the approval wait on top of it,
/// and gets the helm's late answer; a listing held the same way still times
/// out at the ordinary budget.
///
/// Why: the helm waits up to nine minutes for the user before it answers an
/// acting verb (R-DKHMF). A relay that kept the
/// 30-second budget for those would report every card answered after half a
/// minute as an unknown outcome while the user's approval still went
/// through, and would keep the asking session fenced besides. Listings are
/// never held, so they keep the short budget that catches a wedged helm.
#[farhelm_testtrace::test]
async fn an_acting_verb_waits_for_the_users_answer_past_the_ordinary_budget() {
    let ordinary = Duration::from_millis(300);
    let h = harness_with_timeouts(SupervisorTimeouts {
        agent_upcall: ordinary,
        agent_approval_wait: Duration::from_secs(60),
        ..SupervisorTimeouts::default()
    })
    .await;
    let (session, _work) = basic_session(&h).await;
    let token = credential_for(&h, &session.id).await;
    let (handler, mut calls) = ScriptedHandler::gated();
    let _helm = connect_helm(&h.sup, handler.clone()).await;

    let mut peer = SessionPeer::connect(&h.sup, &session.id, &token).await;
    let stop = AgentVerb::Stop {
        session_id: Some(session.id.clone()),
    };
    let asking = session.id.clone();
    let waiting = tokio::spawn(async move { peer.ask(&asking, stop).await });
    assert_eq!(
        calls.recv().await.as_deref(),
        Some(session.id.as_str()),
        "premise: the helm is holding the stop"
    );
    // sleep-ok: the stimulus is time itself; the user "answers" only after the ordinary budget has passed.
    tokio::time::sleep(ordinary * 3).await;
    assert!(
        !waiting.is_finished(),
        "the stop is still waiting for its answer"
    );
    handler.release(&session.id);
    match outcome_of(waiting.await.unwrap()) {
        AgentOutcome::Ok { .. } => {}
        other => panic!("the late answer must reach the session, got {other:?}"),
    }

    let mut peer = SessionPeer::connect(&h.sup, &session.id, &token).await;
    let asking = session.id.clone();
    let listing = tokio::spawn(async move { peer.ask(&asking, AgentVerb::Sessions {}).await });
    assert_eq!(calls.recv().await.as_deref(), Some(session.id.as_str()));
    match outcome_of(listing.await.unwrap()) {
        AgentOutcome::Err { kind, .. } => assert_eq!(kind, ErrorKind::Timeout),
        other => panic!("a held listing times out at the ordinary budget, got {other:?}"),
    }
    handler.release(&session.id);
}

/// Spec: a credential for one session is not authority to ask as another;
/// the mismatch is refused `Unauthorized` before anything is forwarded.
///
/// The check has to live at this hop and nowhere else. The helm never sees
/// the credential — by the time a request reaches it, `session_id` is the
/// only claim about who is asking — so a supervisor that forwarded an
/// unchecked id would hand the helm a lie it has no way to detect, and
/// every later verb (rename or stop) would act on it. That is also why the
/// refusal alone proves too little: a supervisor that forwarded first and
/// refused afterwards would answer the same, with the other session already
/// stopped. The scripted helm therefore has to have been asked nothing,
/// for a request that only reads and for one that changes something, which
/// the supervisor admits on a path of its own.
#[farhelm_testtrace::test]
async fn a_peer_may_not_ask_as_another_session() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let (other, _other_work) = basic_session(&h).await;
    let token = credential_for(&h, &session.id).await;

    let handler = ScriptedHandler::answering(AgentReply::Hosts {
        caller_host_id: "host-local".to_string(),
        hosts: Vec::new(),
        complete: true,
    });
    let _helm = connect_helm(&h.sup, handler.clone()).await;

    let mut peer = SessionPeer::connect(&h.sup, &session.id, &token).await;
    // Complete as written, so that only the asking identity is wrong with it.
    let stop = AgentVerb::Stop {
        session_id: Some(other.id.clone()),
    };
    for verb in [AgentVerb::Hosts {}, stop] {
        match outcome_of(peer.ask(&other.id, verb.clone()).await) {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::Unauthorized, "{verb:?}");
                assert!(
                    message.contains("under its own identity"),
                    "the refusal must say what the rule is, got: {message}"
                );
                // The rule bounds WHO IS ASKING, not what may be acted on, and
                // the refusal has to make that clear: a reader who took it as
                // "you may not touch another session" would conclude the
                // lifecycle verbs' documented fleet-wide target was a lie.
                assert!(
                    message.contains("name that session as the verb's own target"),
                    "the refusal must point at the target field it is NOT about, got: {message}"
                );
            }
            other => panic!("expected an authorization refusal of {verb:?}, got {other:?}"),
        }
        assert!(
            handler.asked.lock().unwrap().is_empty(),
            "{verb:?} in another session's name reached the helm before it was refused"
        );
    }
}

/// Spec: two peers that both number their request `1` are relayed under
/// DIFFERENT supervisor-side request ids, and each answer comes back to the
/// peer that asked — even when the helm answers them in the opposite order.
///
/// The two legs live in separate `req_id` namespaces, and the reason is
/// structural rather than stylistic: `req_id` has only ever meant "request N
/// on THIS connection", so every peer starts at 1 and two peers colliding
/// is the ordinary case rather than an edge one. A relay that forwarded the
/// asking peer's number would put two entries under key 1 in one link's
/// pending table, and the first would be silently overwritten.
///
/// The tap is what makes the claim checkable. A handler sees only the
/// session id and the verb, so the forwarded number is invisible from
/// inside it — an implementation that reused the downstream id would look
/// identical there. Reverse-order release covers the other half: two
/// answers arriving out of order must still be matched by id rather than by
/// arrival.
#[farhelm_testtrace::test]
async fn two_peers_using_the_same_request_id_are_relayed_and_answered_apart() {
    let h = harness().await;
    let (first, _first_work) = basic_session(&h).await;
    let (second, _second_work) = basic_session(&h).await;
    let first_token = credential_for(&h, &first.id).await;
    let second_token = credential_for(&h, &second.id).await;

    let (handler, mut calls) = ScriptedHandler::gated();
    // ONE declaring helm connection, which is what puts the two upcalls on
    // one link and one pending table.
    let (_helm, upstream_ids) = connect_helm_tapping_request_ids(&h.sup, handler.clone()).await;

    let mut peer_one = SessionPeer::connect(&h.sup, &first.id, &first_token).await;
    let mut peer_two = SessionPeer::connect(&h.sup, &second.id, &second_token).await;
    peer_one.send(&first.id, AgentVerb::Hosts {}).await;
    // Observe the first upcall before sending the second. Handler scheduling
    // must not reverse the request order we are about to reverse in replies.
    let first_arrival = tokio::time::timeout(Duration::from_secs(20), calls.recv())
        .await
        .expect("the first upcall never reached the handler")
        .expect("the handler's announcement channel is open");
    assert_eq!(first_arrival, first.id);
    peer_two.send(&second.id, AgentVerb::Hosts {}).await;

    // Both upcalls are now parked inside the handler, so both are in the
    // link's pending table at once — the state a shared namespace breaks.
    let second_arrival = tokio::time::timeout(Duration::from_secs(20), calls.recv())
        .await
        .expect("the second upcall never reached the handler")
        .expect("the handler's announcement channel is open");
    assert_eq!(second_arrival, second.id);

    let ids = upstream_ids.lock().unwrap().clone();
    assert_eq!(ids.len(), 2, "two upcalls travelled up: {ids:?}");
    assert_ne!(
        ids[0], ids[1],
        "the supervisor must mint its own request ids: {ids:?}"
    );

    // Observing the second arrival's correlated answer establishes reverse
    // delivery, rather than merely scheduling two runnable handlers together.
    handler.release(&second.id);
    let two = outcome_of(peer_two.answer().await);
    handler.release(&first.id);
    let one = outcome_of(peer_one.answer().await);
    for (expected_session, outcome) in [(&first.id, one), (&second.id, two)] {
        match outcome {
            AgentOutcome::Ok {
                reply: AgentReply::Hosts { hosts, .. },
            } => assert_eq!(
                hosts[0].name, *expected_session,
                "each peer must receive its OWN answer"
            ),
            other => panic!("expected the handler's reply, got {other:?}"),
        }
    }
}

/// Spec: a helm that accepts an upcall and then loses its connection ends
/// the request promptly with `Unavailable` and the relay's remedy — not
/// with the full upcall budget's silence.
///
/// This is the third ending the relay module describes and the one most
/// likely to actually happen: a helm restarts, an ssh channel dies, a
/// laptop closes. `HelmLink::fail_all` is what converts it from a
/// thirty-second wait for an answer that provably cannot arrive into an
/// immediate refusal, and nothing else in the suite would notice if that
/// call were removed or deferred behind the slower attachment teardown —
/// the request would still end, eventually, by timing out.
///
/// The KIND matters as much as the speed. `Unavailable` says nobody has the
/// request any more, which is safe to retry; `Timeout` would say the helm
/// may still be working on it.
#[farhelm_testtrace::test]
async fn a_helm_that_dies_mid_upcall_ends_the_request_at_once() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let token = credential_for(&h, &session.id).await;

    let (handler, mut calls) = ScriptedHandler::gated();
    let helm = connect_helm(&h.sup, handler.clone()).await;
    // Not for routing, which ignores attachments. The helm dies with a live
    // terminal stream on its connection, the shape the final-owner cleanup
    // below has to close.
    let (_channel, _replay, stream) = helm
        .attach_live(&session.id, 80, 24)
        .await
        .expect("the helm attaches");

    let mut peer = SessionPeer::connect(&h.sup, &session.id, &token).await;
    peer.send(&session.id, AgentVerb::Hosts {}).await;
    // The barrier: the helm has the request. Anything that ends it from
    // here is the mid-upcall case rather than a race with delivery.
    tokio::time::timeout(Duration::from_secs(20), calls.recv())
        .await
        .expect("the upcall never reached the handler")
        .expect("the handler's announcement channel is open");

    // Final-owner cleanup cancels the parked answer and closes the write
    // half even if terminal output goes quiet. Relying on writer senders
    // dropping here once left the answer owner keeping this connection alive.
    drop(stream);
    drop(helm);

    let started = std::time::Instant::now();
    match outcome_of(peer.answer().await) {
        AgentOutcome::Err { kind, message } => {
            assert_eq!(kind, ErrorKind::Unavailable);
            assert!(
                message.contains(farhelm_proto::AGENT_UNAVAILABLE_REMEDY),
                "a connection-loss refusal must carry the remedy, got: {message}"
            );
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "the refusal must be prompt rather than the upcall budget expiring; took {:?}",
        started.elapsed()
    );
}

/// Spec: a credential revoked AFTER the handshake stops working
/// immediately — the request is refused `Unauthorized` and never reaches
/// the helm.
///
/// The restricted arm re-checks the credential on every agent request
/// rather than trusting the socket's own admission, and that is the whole
/// point: a session can be deleted while its agent's connection is still
/// open, and a socket that retained authority from its handshake would let
/// a deleted session go on reading the fleet. Existing tests pin this
/// re-check for restricted creation and conversation reporting; this verb
/// was newly admitted to the same arm and had none.
///
/// "No request reached the helm" is asserted separately because a refusal
/// AFTER the relay would still exit non-zero while having already leaked
/// the fleet listing to whatever forwarded it.
#[farhelm_testtrace::test]
async fn a_deleted_session_cannot_ask_on_a_connection_it_already_opened() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let token = credential_for(&h, &session.id).await;

    let handler = ScriptedHandler::answering(AgentReply::Hosts {
        caller_host_id: "host-local".to_string(),
        hosts: Vec::new(),
        complete: true,
    });
    let _helm = connect_helm(&h.sup, handler.clone()).await;

    // Authenticated while the session still exists.
    let mut peer = SessionPeer::connect(&h.sup, &session.id, &token).await;

    let store = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .expect("open the supervisor's store");
    store
        .delete_session_settling_reservations(&session.id)
        .await
        .expect("delete the session row");

    match outcome_of(peer.ask(&session.id, AgentVerb::Hosts {}).await) {
        AgentOutcome::Err { kind, message } => {
            assert_eq!(kind, ErrorKind::Unauthorized);
            assert!(
                message.contains("no longer exists") || message.contains("invalid"),
                "the refusal must say why, got: {message}"
            );
        }
        other => panic!("a revoked credential must be refused, got {other:?}"),
    }
    assert!(
        handler.asked.lock().unwrap().is_empty(),
        "no request may reach the helm after the credential is gone"
    );
}
