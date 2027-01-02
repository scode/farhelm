//! Session tests live in a sibling file because they occupy three quarters of the module.
//!
//! `#[path]` keeps this as `sessions::tests`, preserving private-item access without widening
//! production visibility.

use super::{ReplacementExists, environment_retained, resolve_owner, store};
use crate::rest_harness::{self, WsTestClient, silent_supervisor};
use std::time::Duration;

/// Admitting a recipe freezes its custom executable and capabilities through the provisioning wait.
/// A concurrent catalog edit should apply only to launches admitted after it.
#[farhelm_testtrace::test]
async fn a_recipe_create_carries_the_admitted_custom_agent_snapshot() {
    let h = rest_harness::FleetBuilder::new().await.start().await;
    let definition = serde_json::json!({
        "id": "acme-code", "display_name": "Acme Code", "command": "first-agent",
        "supports_resumption": true, "supports_reporting": true
    });
    let (status, body) = post_text(&h, "/api/custom-agents", definition.clone()).await;
    assert_eq!(status, axum::http::StatusCode::CREATED, "{body}");
    let request_json = serde_json::json!({
        "cwd": "~",
        "conversation": "conv-1",
        "launch": { "harness": "custom", "custom_agent": "acme-code", "model": "sparse" },
    });
    let mut request: super::CreateReq = serde_json::from_value(request_json.clone()).unwrap();
    let named = request
        .prepare_sandbox_launch(&h.store)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        named.argv,
        [
            "first-agent",
            "--model",
            "sparse",
            "--resume",
            "conv-1",
            "{farhelm_args}"
        ]
    );

    let mut edited = definition;
    edited["command"] = serde_json::json!("second-agent");
    edited["supports_resumption"] = serde_json::json!(false);
    let (status, body) = put_json(&h, "/api/custom-agents/acme-code", edited).await;
    assert!(status.is_success(), "{status}: {body}");
    let mut fresh: super::CreateReq = serde_json::from_value(request_json).unwrap();
    assert!(
        fresh.prepare_sandbox_launch(&h.store).await.is_err(),
        "the current definition no longer supports a named start"
    );
    assert!(matches!(request.origin(), super::CreateOrigin::User));
    let (admitted, _) = super::create_mode(&h.store, &mut request).await.unwrap();
    assert_eq!(
        admitted.start_argv().unwrap(),
        ["first-agent", "--model", "sparse", "{farhelm_args}"]
    );
    assert_eq!(
        super::launches::named_start(&admitted, "conv-1".into()).unwrap(),
        named
    );
}

/// Captured create authority expires independently of bounded suggestion data.
mod captured_create_history {
    use super::super::{
        CreateAcceptance, accept_created_session, create_target, qualify_session_info,
        record_created_history,
    };
    use super::*;
    use crate::manager::HostState;
    use crate::rest_harness::{FleetBuilder, Harness, HostScript};
    use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection, LaunchTarget, Place};
    use futures_util::FutureExt;

    /// Distinct private launch inputs make stale preference publication visible.
    /// These represent the trusted composer intent, never a peer's echoed launch.
    fn intent(recipe: &str, place: store::HostId, yolo: bool) -> CreateAcceptance {
        CreateAcceptance {
            origin: super::super::CreateOrigin::User,
            environment_target: Some(LaunchTarget::Environment {
                recipe: recipe.into(),
                place: Place::PodmanHost(place),
            }),
            github_repo: None,
            requested_cwd: "~".into(),
            accept_result: None,
            explicit_selection: Some(LaunchSelection {
                custom_agent: None,
                guarded_reviewer: None,
                permission_flags: None,
                harness: LaunchHarness::Codex,
                model: Some(recipe.into()),
                effort: None,
                permissions: Some(if yolo {
                    LaunchPermission::Yolo
                } else {
                    LaunchPermission::Approve
                }),
                wrapper_prefix: Some(vec![format!("{recipe}-wrapper")]),
                container: None,
                workspace_trust: None,
            }),
            custom_registration: None,
        }
    }

    /// Include raw admission markers and all preference columns, not just visible
    /// suggestions. A stale write must not mutate hidden deduplication state or
    /// defaults that a narrower presentation snapshot would omit.
    async fn snapshot(h: &Harness) -> Vec<(String, Vec<Vec<String>>)> {
        h.store
            .conn()
            .call("history assertion snapshot", |conn| {
                let mut snapshot = Vec::new();
                for table in [
                    "environment_launch_history",
                    "create_history_sessions",
                    "create_history_partitions",
                    "create_history_cutoffs",
                    "launch_history",
                    "folder_history",
                    "preferences",
                ] {
                    let mut statement =
                        conn.prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))?;
                    let columns = statement.column_count();
                    let rows = statement
                        .query_map([], |row| {
                            (0..columns)
                                .map(|index| Ok(format!("{:?}", row.get_ref(index)?)))
                                .collect::<rusqlite::Result<Vec<_>>>()
                        })?
                        .collect::<rusqlite::Result<Vec<_>>>()?;
                    snapshot.push((table.to_string(), rows));
                }
                Ok(snapshot)
            })
            .await
            .unwrap()
    }

    /// Accept an agent's environment session without letting it teach the
    /// GUI a recipe, container host, folder or launch setting.
    #[farhelm_testtrace::test]
    async fn an_agent_environment_create_updates_the_cache_without_teaching_history() {
        let h = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("launch-history-install".into()),
                ..Default::default()
            })
            .await
            .start()
            .await;
        let host = rest_harness::local_id(&h.store).await;
        h.await_refreshed(host).await;
        let (claim, _) = create_target(&h.state, Some(host)).await.unwrap();
        let before = snapshot(&h).await;
        let agent = CreateAcceptance {
            origin: super::super::CreateOrigin::Agent {
                agent_wrapper_supplied: false,
                wrapper_approved: false,
            },
            explicit_selection: None,
            custom_registration: None,
            ..intent("agent-recipe", host, false)
        };
        let session = rest_harness::session("agent-created", 100);
        accept_created_session(&h.state, &claim, session, agent)
            .await
            .unwrap();
        assert!(
            h.store
                .has_cached_session(&store::SessionKey::new(host, "agent-created"))
                .await
                .unwrap()
        );
        assert_eq!(snapshot(&h).await, before);

        let session = rest_harness::session("user-created", 101);
        let raw_user = CreateAcceptance {
            explicit_selection: None,
            custom_registration: None,
            ..intent("user-recipe", host, false)
        };
        assert!(
            record_created_history(&h.state, &claim, &session, raw_user)
                .await
                .unwrap()
        );
        assert_eq!(
            h.store.preferences().await.unwrap().last_places,
            [farhelm_proto::Place::PodmanHost(host)]
        );
        assert!(
            h.store
                .environment_launch_history()
                .await
                .unwrap()
                .is_empty(),
            "raw commands teach a place without adding a reusable setup"
        );
    }

    /// Drive the actual adoption boundary, including its newly published claim.
    /// Reusing identity text must not reuse the connection incarnation.
    async fn adopt(h: &Harness, host: store::HostId, identity: &str) {
        h.fleet.edit(host, |script| {
            script.identity = Some(identity.into());
            script.peer = None;
            script.sessions.clear();
        });
        h.fleet.kill_connection(host);
        h.await_state(host, |state| {
            matches!(state,
                HostState::IdentityMismatch { reported, .. } if reported == identity
            )
        })
        .await;
        h.manager.adopt(host, identity).await.unwrap();
        h.await_refreshed_as(host, identity, 0).await;
    }

    /// Global eviction and adoption can reclaim both durable replay keys. The
    /// original successful reply still belongs to its captured entry, but only
    /// a current claim may teach suggestions or overwrite newer GUI defaults.
    #[farhelm_testtrace::test]
    async fn evicted_pre_adoption_completion_keeps_success_without_rewriting_history() {
        use crate::rest_harness::FakeSupervisor;
        use farhelm_proto::ControlMsg;
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let (release, hold) = tokio::sync::oneshot::channel();
        let peer = tokio::spawn(async move {
            let mut peer = FakeSupervisor::accept(peer).await;
            let request = peer.recv().await;
            let ControlMsg::CreateSession { req_id, .. } = request else {
                panic!("expected captured create, got {request:?}");
            };
            let mut session = rest_harness::session("captured-old", 1000);
            session.creation_seq = Some(1000);
            peer.send(&ControlMsg::SessionCreated { req_id, session })
                .await;
            let _ = hold.await;
        });
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh(
                "history.example",
                HostScript {
                    identity: Some("history-a".into()),
                    peer: Some(client),
                    ..Default::default()
                },
            )
            .await;
        let (builder, other) = builder
            .ssh(
                "other-history.example",
                HostScript {
                    identity: Some("history-other".into()),
                    ..Default::default()
                },
            )
            .await;
        let h = builder.start().await;
        h.await_refreshed_as(host, "history-a", 0).await;
        h.await_refreshed_as(other, "history-other", 0).await;
        let (claim, client) = create_target(&h.state, Some(host)).await.unwrap();
        let reply = client
            .create_session("~", "agent", None, 80, 24)
            .await
            .unwrap();
        assert_eq!(reply.id, "captured-old");

        // Establish an ordinary cutoff as well as the original admission, so
        // adoption must actually purge both forms of installation replay memory.
        for index in 1..=101 {
            let mut earlier = rest_harness::session(&format!("earlier-{index}"), index);
            earlier.creation_seq = Some(index as u64);
            h.store
                .record_create_history(host, "history-a", &earlier)
                .await
                .unwrap();
        }
        // Initial environment provisioning keeps this distinct lock through
        // acceptance. History must acquire only the cache/registry writer.
        let provisioning = h.manager.host_provision_lock(host).await;
        let accepted = tokio::time::timeout(
            Duration::from_secs(10),
            accept_created_session(&h.state, &claim, reply.clone(), intent("old", host, true)),
        )
        .await
        .expect("history must not reacquire the provisioning lock")
        .unwrap();
        drop(provisioning);
        assert_eq!(accepted, reply);
        let entries = h.store.environment_launch_history().await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0].target,
            intent("old", host, true).environment_target
        );
        let preferences = h.store.preferences().await.unwrap();
        assert_eq!(
            preferences.last_places,
            [farhelm_proto::Place::PodmanHost(host)]
        );
        assert_eq!(preferences.remembered_permissions.as_deref(), Some("yolo"));
        let first = snapshot(&h).await;
        accept_created_session(&h.state, &claim, reply.clone(), intent("old", host, true))
            .await
            .unwrap();
        assert_eq!(
            snapshot(&h).await,
            first,
            "current-claim replay stays deduplicated"
        );

        let (other_claim, _) = create_target(&h.state, Some(other)).await.unwrap();
        for index in 1..=100 {
            let mut session = rest_harness::session(&format!("other-{index}"), index);
            session.creation_seq = Some(index as u64);
            accept_created_session(
                &h.state,
                &other_claim,
                session,
                intent("other", other, false),
            )
            .await
            .unwrap();
        }
        {
            let db = h.store.connection_for_test();
            let db = db.lock();
            let retained: i64 = db.query_row(
                "SELECT count(*) FROM environment_launch_history WHERE origin_host_id = ?1 AND session_id = 'captured-old'",
                [host], |row| row.get(0),
            ).unwrap();
            assert_eq!(
                retained, 0,
                "premise: other hosts evicted the independent source key"
            );
            let admitted: i64 = db.query_row(
                "SELECT count(*) FROM create_history_sessions WHERE host_id = ?1 AND session_id = 'captured-old'",
                [host], |row| row.get(0),
            ).unwrap();
            assert_eq!(
                admitted, 1,
                "premise: ordinary admission survived global eviction"
            );
            let cutoffs: i64 = db
                .query_row(
                    "SELECT count(*) FROM create_history_cutoffs WHERE host_id = ?1",
                    [host],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(cutoffs, 1, "premise: adoption has a real cutoff to purge");
        }
        adopt(&h, host, "history-b").await;
        adopt(&h, host, "history-a").await;
        let (current, _) = create_target(&h.state, Some(host)).await.unwrap();
        assert_eq!(current.identity, claim.identity);
        assert_eq!(current.entry_uuid, claim.entry_uuid);
        assert_ne!(current.incarnation, claim.incarnation);
        {
            let db = h.store.connection_for_test();
            let db = db.lock();
            for table in [
                "create_history_sessions",
                "create_history_cutoffs",
                "create_history_partitions",
            ] {
                let rows: i64 = db
                    .query_row(
                        &format!("SELECT count(*) FROM {table} WHERE host_id = ?1"),
                        [host],
                        |row| row.get(0),
                    )
                    .unwrap();
                assert_eq!(rows, 0, "premise: adoption purged {table}");
            }
        }
        let mut newer = rest_harness::session("current-newer", 2000);
        newer.creation_seq = Some(2000);
        accept_created_session(&h.state, &current, newer, intent("new", other, false))
            .await
            .unwrap();
        assert_eq!(
            h.store.preferences().await.unwrap().last_places,
            [farhelm_proto::Place::PodmanHost(other)]
        );
        assert_eq!(
            h.store
                .preferences()
                .await
                .unwrap()
                .remembered_permissions
                .as_deref(),
            Some("approve"),
            "the newer explicit guarded choice replaced the old YOLO default"
        );
        assert_eq!(
            h.store.environment_launch_history().await.unwrap()[0].target,
            intent("new", other, false).environment_target
        );
        let before = snapshot(&h).await;
        let accepted = accept_created_session(&h.state, &claim, reply, intent("old", host, true))
            .await
            .unwrap();
        let qualified = qualify_session_info(&claim.entry_uuid, accepted).unwrap();
        assert_eq!(qualified.id, h.session_ref(host, "captured-old"));
        assert_eq!(
            snapshot(&h).await,
            before,
            "obsolete captured completion changes no bookkeeping"
        );
        release.send(()).expect("captured peer is still owned");
        peer.await.unwrap();
    }

    /// Cancellation cannot drop the registry fence while a queued SQLite write
    /// still owns it. Invalidating the real claim after queuing distinguishes a
    /// write-boundary check from an early check made before database admission.
    #[farhelm_testtrace::test]
    async fn queued_history_rechecks_claim_and_retains_guard_after_waiter_cancellation() {
        let h = FleetBuilder::new()
            .await
            .local(HostScript {
                identity: Some("queued-history-install".into()),
                ..Default::default()
            })
            .await
            .start()
            .await;
        let host = rest_harness::local_id(&h.store).await;
        h.await_refreshed(host).await;
        let (claim, _) = create_target(&h.state, Some(host)).await.unwrap();
        assert!(
            claim.identity.is_some(),
            "premise: history has durable identity"
        );
        let session = rest_harness::session("queued-create", 100);
        let acceptance = intent("queued", host, true);
        let before = snapshot(&h).await;
        let mut next = Box::pin(h.manager.host_write_lock(host));
        {
            let db = h.store.connection_for_test();
            let _held = db.lock();
            let mut history = Box::pin(record_created_history(
                &h.state, &claim, &session, acceptance,
            ));
            assert!(
                history.as_mut().now_or_never().is_none(),
                "premise: history queued behind SQLite"
            );
            assert!(
                next.as_mut().now_or_never().is_none(),
                "queued task owns registry guard"
            );
            // The existing connection hold publishes a new incarnation before
            // waiting for the actor. Polling once invalidates without a sleep
            // or requiring an actor/database write to finish behind our lock.
            let _ = h
                .manager
                .hold_connection(
                    host,
                    HostState::Suspended {
                        observed_at: 0,
                        suspension: None,
                        resume_failed: None,
                    },
                )
                .now_or_never();
            let withdrawn = h.manager.status(host).unwrap();
            assert_ne!(withdrawn.incarnation, claim.incarnation);
            assert!(withdrawn.client.is_none());
            drop(history);
            assert!(
                next.as_mut().now_or_never().is_none(),
                "cancelled waiter cannot release transferred guard"
            );
        }
        let guard = tokio::time::timeout(Duration::from_secs(10), next)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            snapshot(&h).await,
            before,
            "queued stale claim writes no history or preferences"
        );
        drop(guard);
        h.manager.release_hold(host, true);
    }
}

/// A recipe launch accepts repository intent before its machine exists. Once
/// connected it must obtain that machine's exact preview, honor template Base
/// numbering, and dispatch only one create through ordinary checkout admission.
/// This also proves ordinary host selection cannot reuse the owned machine.
#[farhelm_testtrace::test]
async fn a_recipe_checkout_binds_its_new_machine_preview_before_one_create() {
    assert_new_environment_checkout(Some("~/work"), "/environment-home/work").await;
}

/// Without a stored default, the target's home is the actual root sent to
/// discovery, preview, and create. The chosen folder is still bound to that
/// same installation before the one permitted create.
#[farhelm_testtrace::test]
async fn a_recipe_checkout_uses_its_environment_home_without_setup() {
    assert_new_environment_checkout(None, "/environment-home").await;
}

/// Register a recipe host through the same store as provisioning. A standalone
/// supervisor can serve history tests once the initial list is ready. Pass a
/// peer when the test needs to control the checkout exchange itself.
async fn environment_checkout_harness(
    peer: Option<tokio::io::DuplexStream>,
    sessions: Vec<farhelm_proto::SessionInfo>,
    session_owned: bool,
) -> (rest_harness::Harness, store::HostId) {
    let h = rest_harness::idle_helm().await;
    let new = store::NewTensorlakeHost {
        destination: crate::tensorlake::ssh::destination("farhelm-sess-checkout"),
        entry: store::NewHostEntry::new(Some("Checkout sandbox")).unwrap(),
        sandbox: "farhelm-sess-checkout".into(),
        recipe: "dev".into(),
        resources: farhelm_proto::tensorlake::recipes::RecipeSize {
            cpus: 1,
            memory_gb: 1,
            disk_gb: 10,
        },
    };
    let host = if session_owned {
        h.store.register_session_sandbox(new).await
    } else {
        h.store.register_tensorlake_host(new).await
    }
    .unwrap();
    h.store
        .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
        .await
        .unwrap();
    h.fleet.edit(host, |script| {
        *script = rest_harness::HostScript {
            identity: Some("fresh-recipe-install".into()),
            sessions,
            peer,
            ..rest_harness::HostScript::default()
        }
    });
    (h, host)
}

/// Accepted agent checkouts on a host added for continued use keep their
/// transient paths out of folder history and leave the user checkout as the
/// sole shared repository suggestion.
///
/// Why: helm-wide repository history takes new writes only from
/// user-initiated checkouts (R-8RHAP), so an agent's
/// checkout must not become a suggestion the user never chose.
#[farhelm_testtrace::test]
async fn only_user_checkouts_teach_global_repository_history() {
    use super::{CreateAcceptance, CreateOrigin, host_client, record_created_history};

    let (h, host) = environment_checkout_harness(None, Vec::new(), false).await;
    h.manager.sync_registry().await.unwrap();
    let identity = "fresh-recipe-install";
    h.await_refreshed_as(host, identity, 0).await;
    assert!(
        !h.manager.status(host).unwrap().is_session_owned,
        "fixture premise: a host added for continued use"
    );
    let (claim, _) = host_client(&h.state, host).await.unwrap();
    let user_repo = farhelm_proto::parse_github_repo("acme/user").unwrap();
    let agent = CreateOrigin::Agent {
        agent_wrapper_supplied: false,
        wrapper_approved: false,
    };
    for (id, time, origin, repo) in [
        ("user-checkout", 1, CreateOrigin::User, user_repo.clone()),
        (
            "agent-checkout",
            2,
            agent,
            farhelm_proto::parse_github_repo("acme/agent").unwrap(),
        ),
    ] {
        let session = rest_harness::session(id, time);
        record_created_history(
            &h.state,
            &claim,
            &session,
            CreateAcceptance {
                environment_target: None,
                origin,
                github_repo: Some(repo),
                requested_cwd: String::new(),
                accept_result: None,
                explicit_selection: None,
                custom_registration: None,
            },
        )
        .await
        .unwrap();
    }
    assert_eq!(
        h.store.global_github_repository_history().await.unwrap(),
        [user_repo],
    );
    assert!(
        h.store
            .folder_history(host, identity)
            .await
            .unwrap()
            .is_empty()
    );
}

/// Read the next control frame a scripted environment peer receives.
///
/// The helm heartbeats every environment host with an empty data frame every
/// 30 seconds, so a responder that decoded each frame as a control message
/// would fail whenever a test outlived one interval (on a loaded machine,
/// say). Only control frames carry the requests these tests answer or forbid.
async fn next_control_frame<R: tokio::io::AsyncRead + Unpin>(
    reader: &mut farhelm_proto::io::FrameReader<R>,
) -> farhelm_proto::Frame {
    loop {
        let frame = reader
            .read_frame()
            .await
            .unwrap()
            .expect("environment peer remains connected");
        if frame.kind == farhelm_proto::FrameKind::Control {
            return frame;
        }
    }
}

/// Exercise the real preview/name retry and one accepted create with both
/// an inherited default and the home fallback, on a registered environment.
/// Launch history must allow checkout without setup, and the actual Create
/// must carry trust for the new host with Codex Settings off.
///
/// It also pins the direction of the helm's pre-launch combined-size check
/// (R-D11RG): the checkout bytes it counts before the environment exists
/// are at most what the create the host receives carries, so the helm never
/// refuses a checkout launch the new host's supervisor would accept.
async fn assert_new_environment_checkout(root: Option<&'static str>, canonical_root: &'static str) {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::launcher::TemplateNameKind;

    let (client_side, peer) = tokio::io::duplex(64 * 1024);
    let (h, owned) = environment_checkout_harness(Some(client_side), Vec::new(), true).await;
    if let Some(root) = root {
        h.store.set_checkout_root(None, root).await.unwrap();
    }
    assert_eq!(
        h.store
            .resolve_checkout_config(None)
            .await
            .unwrap()
            .root
            .as_deref(),
        root
    );
    let requested_root = root.unwrap_or("~");
    let (done, mut finished) = tokio::sync::oneshot::channel();
    let responder = tokio::spawn(async move {
        let (read, write) = tokio::io::split(peer);
        let mut reader = FrameReader::new(read);
        let mut writer = FrameWriter::new(write);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let mut previews = Vec::new();
        let mut creates = 0;
        let mut checkout_bytes = 0;
        loop {
            let frame = tokio::select! {
                // Count a duplicate already readable when the create completes.
                biased;
                frame = next_control_frame(&mut reader) => frame,
                _ = &mut finished => break,
            };
            let reply = match parse_control(&frame).unwrap() {
                ControlMsg::GithubCheckoutPreview { req_id, request } => {
                    assert_eq!(request.host.as_deref(), Some(owned.to_string().as_str()));
                    assert_eq!(request.repo, "acme/project");
                    assert_eq!(request.root.as_deref(), Some(requested_root));
                    let title = request.title.unwrap();
                    previews.push(title.clone());
                    if title == "review" {
                        ControlMsg::Error {
                            req_id,
                            kind: farhelm_proto::ErrorKind::Conflict,
                            create_unaccepted: false,
                            lasting_refusal: false,
                            message: "occupied in the new machine's image".into(),
                        }
                    } else {
                        assert_eq!(title, "review-2");
                        ControlMsg::GithubCheckoutPreviewed {
                            req_id,
                            preview: farhelm_proto::GithubPreviewResponse {
                                canonical_root: canonical_root.into(),
                                basename: "project-review-2".into(),
                                cwd: format!("{canonical_root}/project-review-2"),
                                config_revision: request.config_revision.unwrap(),
                                claim_context: farhelm_proto::ClaimContext {
                                    host: owned.to_string(),
                                    incarnation: request.expected_incarnation.unwrap(),
                                },
                            },
                        }
                    }
                }
                ControlMsg::CreateSession {
                    req_id,
                    title,
                    launch,
                    github_checkout,
                    ..
                } => {
                    creates += 1;
                    assert_eq!(
                        creates, 1,
                        "preview search must never retry session creation"
                    );
                    assert_eq!(title.as_deref(), Some("review-2"));
                    let launch = launch.expect("a structured Codex launch");
                    let selection = launch.agent_selection().expect("Codex selection");
                    assert_eq!(selection.harness, farhelm_proto::LaunchHarness::Codex);
                    assert_eq!(selection.workspace_trust, Some(true));
                    let checkout = github_checkout.expect("exact managed-checkout admission");
                    checkout_bytes = serde_json::to_vec(&checkout).unwrap().len();
                    assert_eq!(checkout.root, requested_root);
                    assert_eq!(
                        checkout.preview.cwd,
                        format!("{canonical_root}/project-review-2")
                    );
                    assert_eq!(checkout.preview.basename, "project-review-2");
                    let mut session = rest_harness::session("recipe-child", 100);
                    session.title = title.unwrap();
                    session.cwd = checkout.preview.cwd;
                    session.launch = launch;
                    ControlMsg::SessionCreated { req_id, session }
                }
                other => panic!("unexpected initial launch request: {other:?}"),
            };
            writer.write_control(&reply).await.unwrap();
        }
        (previews, creates, checkout_bytes)
    });
    h.manager.sync_registry().await.unwrap();
    h.await_refreshed_as(owned, "fresh-recipe-install", 0).await;
    assert!(h.manager.status(owned).unwrap().is_session_owned);
    let (status, history) = get_json(&h, &format!("/api/launch-history?host={owned}")).await;
    assert_eq!(status, axum::http::StatusCode::OK, "{history}");
    assert_eq!(
        history["needs_checkout_root"], false,
        "the launcher can use the environment's own home"
    );
    assert!(
        !h.store
            .resolve_checkout_config(None)
            .await
            .unwrap()
            .codex_trust
    );
    let refused = super::create_target(&h.state, Some(owned))
        .await
        .err()
        .expect("owned destination refused");
    assert_eq!(
        refused
            .downcast_ref::<crate::SupervisorError>()
            .unwrap()
            .kind(),
        farhelm_proto::ErrorKind::InvalidRequest
    );
    assert!(refused.to_string().contains("Choose the recipe"));
    let mut request: super::CreateReq = serde_json::from_value(serde_json::json!({
        "cwd": "", "title": "review", "launch": { "harness": "codex", "permissions": "guarded" },
        "github_checkout": { "repo": "acme/project", "title": "review" },
    }))
    .unwrap();
    request
        .prepare_sandbox_launch(&h.state.store)
        .await
        .unwrap();
    let repo = farhelm_proto::parse_github_repo("acme/project").unwrap();
    let estimated_checkout_bytes = super::checkout_bytes_lower_bound(&request, repo).unwrap();
    let session = tokio::time::timeout(
        Duration::from_secs(15),
        super::create_in_session_sandbox(&h.state, owned, request, Some(TemplateNameKind::Base)),
    )
    .await
    .expect("initial checkout must finish within the owned fixture's lifetime")
    .unwrap();
    assert_eq!(session.title, "review-2");
    assert_eq!(session.cwd, format!("{canonical_root}/project-review-2"));
    assert!(
        session.id.ends_with(":recipe-child"),
        "reply must be host-qualified: {}",
        session.id
    );
    done.send(()).unwrap();
    let (previews, creates, checkout_bytes) = responder.await.unwrap();
    assert_eq!(previews, ["review", "review-2"]);
    assert_eq!(creates, 1);
    assert!(
        estimated_checkout_bytes <= checkout_bytes,
        "the pre-launch estimate ({estimated_checkout_bytes} bytes) must not exceed the \
         checkout the host receives ({checkout_bytes} bytes)"
    );
}

/// Replace with in a session's own sandbox starts the replacement in the
/// source's folder, and when the host reports that the source's Delete
/// archived a checkout, Trash wakes even though the source has already left
/// the cache by the time that reply arrives.
///
/// Why: Replace's delete half is the only thing that removes its source, so
/// it alone can wake Trash for what that Delete archived; and a replacement
/// in an existing session-owned environment must not spend a slot in the
/// host's create window. What: the supervisor sees exactly one create, in the
/// source's own folder with no checkout request, then one delete of the
/// source; the archived reply wakes the fleet once and bumps the host's Trash
/// epoch, and no create history is admitted for the replacement.
#[farhelm_testtrace::test]
async fn replace_with_on_a_session_owned_host_wakes_trash_for_an_archived_source() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let (client, peer) = tokio::io::duplex(64 * 1024);
    let source = rest_harness::session("source", 1);
    assert_eq!(
        source.cwd, "/source",
        "fixture premise: the source's folder"
    );
    let (h, host) = environment_checkout_harness(Some(client), vec![source], true).await;
    let fleet = h.fleet.clone();
    let state = h.state.clone();
    let (done, mut finished) = tokio::sync::oneshot::channel();
    let responder = tokio::spawn(async move {
        let (read, write) = tokio::io::split(peer);
        let mut reader = FrameReader::new(read);
        let mut writer = FrameWriter::new(write);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let frame = next_control_frame(&mut reader).await;
        let ControlMsg::CreateSession {
            req_id,
            cwd,
            github_checkout,
            ..
        } = parse_control(&frame).unwrap()
        else {
            panic!("expected the replacement's create first, with no checkout preview");
        };
        assert_eq!(
            cwd, "/source",
            "the replacement starts in the source's folder"
        );
        assert!(
            github_checkout.is_none(),
            "a replacement requests no checkout"
        );
        let mut replacement = rest_harness::session("replacement", 2);
        replacement.cwd = cwd;
        fleet.edit(host, |script| script.sessions.push(replacement.clone()));
        writer
            .write_control(&ControlMsg::SessionCreated {
                req_id,
                session: replacement,
            })
            .await
            .unwrap();

        let frame = next_control_frame(&mut reader).await;
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = parse_control(&frame).unwrap()
        else {
            panic!("expected removal of the source after create");
        };
        assert_eq!(session_id, "source");
        // Drop the source from both the host's list and the helm's cache
        // before replying, so the Trash wake below cannot come from an
        // ordinary cache change for the source.
        fleet.edit(host, |script| {
            script.sessions.retain(|session| session.id != "source")
        });
        let (claim, _) = crate::sessions::host_client(&state, host).await.unwrap();
        state
            .manager
            .forget_session(&claim, "source")
            .await
            .unwrap();
        let source = store::SessionKey::new(host, "source");
        assert!(!state.store.has_cached_session(&source).await.unwrap());
        let revision = state.manager.events().revision();
        writer
            .write_control(&ControlMsg::SessionDeleted {
                notice_paths: Vec::new(),
                req_id,
                archived: true,
                notice: None,
            })
            .await
            .unwrap();
        tokio::select! {
            biased;
            frame = next_control_frame(&mut reader) => panic!("unexpected operation after replacement: {frame:?}"),
            result = &mut finished => result.unwrap(),
        }
        assert_eq!(
            state.manager.events().revision(),
            revision + 1,
            "archive wakes the fleet once"
        );
    });
    h.manager.sync_registry().await.unwrap();
    h.await_refreshed_as(host, "fresh-recipe-install", 1).await;
    assert!(h.manager.status(host).unwrap().is_session_owned);
    assert!(
        h.store
            .has_cached_session(&store::SessionKey::new(host, "source"))
            .await
            .unwrap(),
        "fixture premise: the source is listed before the replace"
    );
    assert_eq!(h.state.trash_requests.epoch(host), 0);
    let (status, result) = post_text(
        &h,
        &h.session_uri(host, "/api/sessions/source/replace"),
        serde_json::json!({
            "with": { "cwd": "/source", "command": {"command": "true", "yolo": false} },
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{result}");
    let db = h.store.connection_for_test();
    let admitted = db
        .call("read replacement admission", move |conn| {
            Ok(conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM create_history_sessions WHERE host_id = ?1 AND session_id = 'replacement')",
                [host],
                |row| row.get::<_, bool>(0),
            )?)
        })
        .await
        .unwrap();
    assert!(!admitted, "Replace must preserve the host's create window");
    assert_eq!(h.state.trash_requests.epoch(host), 1);
    done.send(()).unwrap();
    responder.await.unwrap();
}

/// The composer reads its release-owned catalog and its successful-create
/// suggestions through HTTP, rather than deriving either from a session list
/// or client-owned command rules.
///
/// This test keeps both routes on the real router. It proves the catalog is
/// available without a create request and that history is scoped through the
/// connected host identity before it becomes client-visible. History keeps
/// the saved model ID when the catalog starts suggesting a newer one.
#[farhelm_testtrace::test]
async fn composer_catalog_and_history_routes_serve_helm_owned_choices() {
    let harness = rest_harness::idle_helm().await;
    let local = rest_harness::local_id(&harness.store).await;
    let created = farhelm_proto::SessionInfo {
        creation_seq: Some(9),
        launch: crate::launches::test_agent_launch(farhelm_proto::LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: farhelm_proto::LaunchHarness::Codex,
            model: Some("gpt-6-astra".to_string()),
            effort: Some(farhelm_proto::LaunchEffort::High.into()),
            permissions: Some(farhelm_proto::LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        }),
        ..rest_harness::session("composer-history", 100)
    };
    assert!(
        harness
            .store
            .record_create_history(local, "local-identity", &created)
            .await
            .expect("record successful structured create")
    );

    let (catalog_status, catalog) = get_json(&harness, "/api/launch-catalog").await;
    assert_eq!(catalog_status, axum::http::StatusCode::OK);
    let catalog = catalog.as_array().expect("catalog array");
    for (id, latest) in [("gpt-6.2-astra", true), ("gpt-6-astra", false)] {
        assert!(
            catalog.iter().any(|model| {
                model["id"] == id
                    && model["family"] == "astra"
                    && model["latest"] == latest
                    && model["harness"] == "codex"
                    && model["efforts"] == serde_json::json!(["low", "medium", "high"])
            }),
            "the endpoint must serve {id} with its generation and full Codex effort list"
        );
    }

    let (history_status, history) =
        get_json(&harness, &format!("/api/launch-history?host={local}")).await;
    assert_eq!(history_status, axum::http::StatusCode::OK);
    assert_eq!(history["checkout_config_revision"], 0);
    harness
        .store
        .set_checkout_root(None, "/new-checkouts")
        .await
        .unwrap();
    let (_, refreshed) = get_json(&harness, &format!("/api/launch-history?host={local}")).await;
    assert_eq!(
        refreshed["checkout_config_revision"], 1,
        "feed-driven history readers must observe externally editable checkout configuration"
    );
    assert_eq!(
        history["launches"],
        serde_json::json!([{
            "host": local,
            "cwd": "/composer-history",
            "canonical_cwd": null,
            "github_repo": null,
            "selection": {
                "harness": "codex",
                "model": "gpt-6-astra",
                "effort": "high",
                "permissions": "yolo",
            },
            "created_at": 100,
            "creation_seq": 9,
        }]),
        "history returns the saved declarative selection, never a reparsed invocation"
    );
    assert_eq!(
        history["folders"].as_array().expect("folder array").len(),
        1,
        "every successful create also supplies one folder suggestion"
    );
}

/// `POST /api/sessions` end to end through the real axum handler and
/// middleware stack, with a scripted supervisor peer standing in for
/// `farhelm-supervisor`.
///
/// PLAN_M1.md makes this endpoint the single creation path: every
/// caller — the M1 CLI flags today, the M2 GUI session-creation dialog
/// next — lands on the same API, never bypassing it. Despite that, no
/// *successful* request previously exercised the handler: the
/// Playwright e2e suite deliberately covers only a failure path
/// (create in a nonexistent working directory), and the Rust e2e
/// tests call `SupervisorClient::create_session` directly, which
/// bypasses both the handler and the `CreateReq` struct's
/// `#[serde(default)]` cols/rows fields entirely. That left the 80x24
/// default — the size an agent's first output wraps to before any
/// client has attached and reported a real size — pinned nowhere.
/// This test closes that gap: it omits cols/rows/title from the
/// request body, asserts the peer received exactly the defaults, and
/// checks the JSON reply shape a caller actually depends on.
///
/// The body's command launch names only its command and YOLO assertion,
/// so this also pins that the omitted agent type and resume command
/// forward as absent rather than as invented values.
#[farhelm_testtrace::test]
async fn create_session_request_with_omitted_dimensions_uses_80x24_defaults() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession {
            prompt: None,
            named_start: None,
            req_id,
            cwd,
            launch,
            title,
            cols,
            rows,
            // Not under test here (the assertions below only check
            // cwd/launch/title/cols/rows); PLAN_M3.md's `intent_key` is
            // exercised by
            // `create_session_forwards_the_bodys_extras_to_the_supervisor`
            // instead.
            ..
        } = request
        else {
            panic!("expected CreateSession, got {request:?}");
        };
        // The contract under test: a caller that omits cols/rows must
        // still reach the supervisor with the documented 80x24
        // defaults. (Without the serde defaults the request would not
        // reach the supervisor at all — axum rejects a body missing
        // non-optional fields during deserialization.)
        assert_eq!((cols, rows), (80, 24), "serde defaults must be 80x24");
        assert_eq!(cwd, "~/project");
        assert_eq!(
            launch,
            Some(farhelm_proto::SessionLaunch::plain_command("some-agent"))
        );
        assert_eq!(title, None);
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: SessionInfo {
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
                    id: "sess-1".into(),
                    title: "some-agent".into(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: None,
                    // This fixture covers a legacy supervisor reply that
                    // supplies an accepted expanded directory but no
                    // separately proven canonical identity.
                    cwd: "/canonical/home/project".into(),
                    canonical_cwd: None,
                    invocation: "some-agent".into(),
                    launch: farhelm_proto::SessionLaunch::plain_command("some-agent"),
                    // Matches real `create_session` output: `Unknown`,
                    // not a live status (creation does not establish the
                    // agent's later exec succeeded).
                    status: farhelm_proto::SessionStatus::Unknown,
                    annotation: None,
                    restart_offer: farhelm_proto::RestartOffer::default(),
                    tabs: Vec::new(),
                    github_repo: None,
                    working_copy: None,
                    notifications: Vec::new(),
                },
            }))
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("POST")
        .uri("/api/sessions")
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({"cwd": "~/project", "command": {"command": "some-agent", "yolo": false}}).to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let session: SessionInfo = serde_json::from_slice(&body).unwrap();
    assert_eq!(session.id, harness.local_session_ref("sess-1"));
    assert_eq!(session.cwd, "/canonical/home/project");

    let local = rest_harness::local_id(&harness.store).await;
    let (history_status, history) =
        get_json(&harness, &format!("/api/launch-history?host={local}")).await;
    assert_eq!(history_status, axum::http::StatusCode::OK);
    assert_eq!(
        history["folders"],
        serde_json::json!([{
            "host": local,
            "canonical_cwd": "/canonical/home/project",
            "canonical_proven": false,
            "display_cwd": "~/project",
            "created_at": 1_700_000_000_i64,
            "creation_seq": null,
        }]),
        "history must search the submitted spelling while deduplicating the verified target path"
    );

    peer.await.unwrap();
}

/// Spec: a YOLO create on a host that asks before YOLO launches is refused with a 409
/// carrying the helm's YOLO-confirmation header and the definitely-unaccepted create
/// outcome, and nothing reaches the supervisor; the same create with `confirm_yolo` is
/// dispatched; once the host allows YOLO without asking a YOLO create needs no override.
///
/// Why: the header is the client's only cue to show the confirmation (it is
/// never read from text a supervisor could write), the unaccepted outcome is
/// what lets the confirmed retry be a new request, and "nothing dispatched"
/// is the whole point of refusing.
#[farhelm_testtrace::test]
async fn a_yolo_create_on_a_host_that_asks_is_refused_until_confirmed() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    // Answers exactly the two creates that should arrive (the confirmed one
    // and the one on the safe host); a refused create that leaked through
    // would be answered here instead and fail the ids asserted below.
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        for id in ["sess-confirmed", "sess-safe"] {
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::CreateSession { req_id, launch, .. } = request else {
                panic!("expected CreateSession, got {request:?}");
            };
            assert_eq!(
                launch.as_ref().map(|launch| launch.display_command()),
                Some("codex --yolo".to_string())
            );
            writer
                .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                    req_id,
                    session: SessionInfo {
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
                        agent_kind: farhelm_proto::AgentKind::Codex,
                        id: id.into(),
                        title: "codex".into(),
                        created_at: 1_700_000_000,
                        last_activity_at: 1_700_000_000,
                        last_work_started_at: 0,
                        creation_seq: None,
                        cwd: "/project".into(),
                        canonical_cwd: None,
                        invocation: "codex --yolo".into(),
                        launch: farhelm_proto::SessionLaunch::plain_command("codex --yolo"),
                        status: farhelm_proto::SessionStatus::Unknown,
                        annotation: None,
                        restart_offer: farhelm_proto::RestartOffer::default(),
                        tabs: Vec::new(),
                        github_repo: None,
                        working_copy: None,
                        notifications: Vec::new(),
                    },
                }))
                .await
                .unwrap();
        }
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let local = rest_harness::local_id(&harness.store).await;
    assert!(
        !host_yolo_without_asking(&harness.store, local).await,
        "premise: the local host starts asking before YOLO launches"
    );
    let post = |body: serde_json::Value| {
        axum::http::Request::builder()
            .method("POST")
            .uri("/api/sessions")
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body.to_string()))
            .unwrap()
    };

    let refused = harness
        .router()
        .oneshot(post(
            serde_json::json!({"cwd": "/project", "command": {"command": "codex --yolo", "yolo": true}}),
        ))
        .await
        .unwrap();
    assert_eq!(refused.status(), axum::http::StatusCode::CONFLICT);
    assert_eq!(
        refused.headers()[farhelm_proto::http::YOLO_CONFIRMATION_HEADER],
        farhelm_proto::http::YOLO_CONFIRMATION_REQUIRED
    );
    assert_eq!(
        refused.headers()[farhelm_proto::http::CREATE_OUTCOME_HEADER],
        farhelm_proto::http::CREATE_OUTCOME_DEFINITELY_UNACCEPTED
    );

    let confirmed = harness
        .router()
        .oneshot(post(serde_json::json!({
            "cwd": "/project",
            "command": {"command": "codex --yolo", "yolo": true},
            "confirm_yolo": true,
        })))
        .await
        .unwrap();
    assert_eq!(confirmed.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(confirmed.into_body(), usize::MAX)
        .await
        .unwrap();
    let session: SessionInfo = serde_json::from_slice(&body).unwrap();
    assert_eq!(session.id, harness.local_session_ref("sess-confirmed"));

    allow_yolo_here(&harness.store).await;
    let safe = harness
        .router()
        .oneshot(post(
            serde_json::json!({"cwd": "/project", "command": {"command": "codex --yolo", "yolo": true}}),
        ))
        .await
        .unwrap();
    assert_eq!(safe.status(), axum::http::StatusCode::OK);

    peer.await.unwrap();
}

/// Spec: a command launch asserted YOLO is refused on a host that asks
/// before YOLO launches, with the helm's YOLO-confirmation header, whatever
/// its command line spells: a plain `sleep` and Codex's no-approvals mode
/// alike.
///
/// Why: R-TFMRJ and R-Z3TQ4 make a command launch's YOLO verdict the assertion alone,
/// with no command-line parsing; a guard that still read the command would
/// let an asserted YOLO launch through when its spelling looked harmless.
#[farhelm_testtrace::test]
async fn an_asserted_yolo_command_on_a_host_that_asks_is_refused_whatever_it_spells() {
    use tower::ServiceExt;

    let harness = rest_harness::idle_helm().await;
    let local = rest_harness::local_id(&harness.store).await;
    assert!(
        !host_yolo_without_asking(&harness.store, local).await,
        "premise: the local host starts asking before YOLO launches"
    );
    for command in ["sleep 300", "codex -a never -s danger-full-access"] {
        let refused = harness
            .router()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri("/api/sessions")
                    .header("host", "127.0.0.1:7433")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        serde_json::json!({"cwd": "/project", "command": {"command": command, "yolo": true}})
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            refused.status(),
            axum::http::StatusCode::CONFLICT,
            "{command}"
        );
        assert_eq!(
            refused.headers()[farhelm_proto::http::YOLO_CONFIRMATION_HEADER],
            farhelm_proto::http::YOLO_CONFIRMATION_REQUIRED,
            "{command}"
        );
    }
}

/// Mark the harness's local host safe for YOLO launches.
///
/// Every host starts asking before YOLO launches, so a test that launches YOLO for some other
/// reason would otherwise meet the guard's refusal instead of the behavior it
/// is about.
async fn allow_yolo_here(store: &crate::store::HelmStore) {
    let local = rest_harness::local_id(store).await;
    store.set_yolo_without_asking(local, true).await.unwrap();
    // The premise the caller's launch relies on, read back from the store.
    assert!(
        host_yolo_without_asking(store, local).await,
        "the local host must read back as safe for YOLO launches"
    );
}

/// The stored YOLO setting of one host, read back from the registry so a
/// guard test can establish its premise independently of the launch whose
/// behavior it is testing.
async fn host_yolo_without_asking(
    store: &crate::store::HelmStore,
    host: crate::store::HostId,
) -> bool {
    store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == host)
        .expect("the host row exists")
        .yolo_without_asking
}

/// A structured launch keeps the submitted home-relative spelling for history
/// search while the session itself carries the supervisor's accepted path and
/// its separately verified canonical destination. Replaying an intent key is
/// deliberately included: it is where a second history observation could
/// silently inflate the setup's frequency or replace its display spelling.
#[farhelm_testtrace::test]
async fn structured_tilde_create_replay_keeps_all_three_path_facts_distinct() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .expect("complete supervisor handshake");
        for _ in 0..2 {
            let request = parse_control(
                &reader
                    .read_frame()
                    .await
                    .expect("read create frame")
                    .expect("create frame present"),
            )
            .expect("decode create frame");
            let ControlMsg::CreateSession {
                prompt: None,
                named_start: None,
                req_id,
                cwd,
                intent_key,
                ..
            } = request
            else {
                panic!("expected CreateSession, got {request:?}");
            };
            assert_eq!(cwd, "~/work/project");
            assert_eq!(intent_key.as_deref(), Some("same-intent"));
            writer
                .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                    req_id,
                    session: SessionInfo {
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
                        id: "structured-tilde".into(),
                        title: "structured tilde".into(),
                        created_at: 1_700_000_001,
                        last_activity_at: 1_700_000_001,
                        last_work_started_at: 0,
                        creation_seq: Some(77),
                        cwd: "/home/person/work/project".into(),
                        canonical_cwd: Some("/srv/repo/project".into()),
                        invocation: "codex --model gpt-6-astra".into(),
                        launch: crate::launches::test_agent_launch(
                            farhelm_proto::LaunchSelection {
                                custom_agent: None,
                                guarded_reviewer: None,
                                permission_flags: None,
                                harness: farhelm_proto::LaunchHarness::Codex,
                                model: Some("gpt-6-astra".into()),
                                effort: Some(farhelm_proto::LaunchEffort::High.into()),
                                permissions: Some(farhelm_proto::LaunchPermission::Yolo),
                                wrapper_prefix: None,
                                container: None,
                                workspace_trust: None,
                            },
                        ),
                        status: farhelm_proto::SessionStatus::Unknown,
                        annotation: None,
                        restart_offer: farhelm_proto::RestartOffer::default(),
                        tabs: Vec::new(),
                        github_repo: None,
                        working_copy: None,
                        notifications: Vec::new(),
                    },
                }))
                .await
                .expect("reply to structured create");
        }
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    // YOLO launch on the fixture's ask-first host; the guard
    // is not what this test is about (see `yolo_guard`'s own tests).
    allow_yolo_here(&harness.store).await;
    let app = harness.router();
    let body = serde_json::json!({
        "cwd": "~/work/project",
        "intent_key": "same-intent",
        "launch": {
            "harness": "codex",
            "model": "gpt-6-astra",
            "effort": "high",
            "permissions": "yolo"
        }
    })
    .to_string();
    for _ in 0..2 {
        let response = app
            .clone()
            .oneshot(
                axum::http::Request::builder()
                    .method("POST")
                    .uri("/api/sessions")
                    .header("host", "127.0.0.1:7433")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(body.clone()))
                    .expect("build structured create request"),
            )
            .await
            .expect("run structured create request");
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let created: SessionInfo = serde_json::from_slice(
            &axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("read structured create reply"),
        )
        .expect("decode structured create reply");
        assert_eq!(created.cwd, "/home/person/work/project");
        assert_eq!(created.canonical_cwd.as_deref(), Some("/srv/repo/project"));
    }
    let local = rest_harness::local_id(&harness.store).await;
    let (status, history) = get_json(&harness, &format!("/api/launch-history?host={local}")).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        history["launches"].as_array().expect("launch array").len(),
        1
    );
    assert_eq!(history["launches"][0]["cwd"], "~/work/project");
    assert_eq!(history["launches"][0]["canonical_cwd"], "/srv/repo/project");
    assert_eq!(history["folders"][0]["display_cwd"], "~/work/project");
    assert_eq!(history["folders"][0]["canonical_cwd"], "/srv/repo/project");
    assert_eq!(history["folders"][0]["canonical_proven"], true);
    peer.await.expect("join scripted supervisor");
}

/// Spec: an ordinary client create of a registered custom agent with a
/// wrapper remembers that wrapper for that agent's registration alone, and a
/// create of another custom agent without one leaves the first agent's
/// wrapper as it was (the store tests cover clearing an agent's own).
///
/// Why: the registration that fences the write is read when the launch
/// compiles and must travel through the create pipeline to the history
/// transaction. The store tests hand it in directly, so only a request driven
/// through `POST /api/sessions` shows that a client create still carries it;
/// dropping it anywhere on the way would silently stop custom agents from
/// remembering anything.
#[farhelm_testtrace::test]
async fn a_custom_agent_create_remembers_its_wrapper_for_that_registration() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .expect("complete supervisor handshake");
        for (seq, id) in [(1, "acme-session"), (2, "beta-session")] {
            let request = parse_control(
                &reader
                    .read_frame()
                    .await
                    .expect("read create frame")
                    .expect("create frame present"),
            )
            .expect("decode create frame");
            let ControlMsg::CreateSession { req_id, .. } = request else {
                panic!("expected CreateSession, got {request:?}");
            };
            // The reply's launch is the host's account, which never shapes
            // remembered settings; a plain command keeps that obvious.
            writer
                .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                    req_id,
                    session: SessionInfo {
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
                        id: id.into(),
                        title: id.into(),
                        created_at: 1_700_000_000,
                        last_activity_at: 1_700_000_000,
                        last_work_started_at: 0,
                        creation_seq: Some(seq),
                        cwd: "/work".into(),
                        canonical_cwd: None,
                        invocation: "custom".into(),
                        launch: farhelm_proto::SessionLaunch::plain_command("custom"),
                        status: farhelm_proto::SessionStatus::Unknown,
                        annotation: None,
                        restart_offer: farhelm_proto::RestartOffer::default(),
                        tabs: Vec::new(),
                        github_repo: None,
                        working_copy: None,
                        notifications: Vec::new(),
                    },
                }))
                .await
                .expect("reply to create");
        }
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    // A custom agent launches as YOLO and the fixture's host asks first; that
    // guard is not what this test is about (see `yolo_guard`'s own tests).
    allow_yolo_here(&harness.store).await;
    for id in ["acme-code", "beta-code"] {
        let (status, body) = post_text(
            &harness,
            "/api/custom-agents",
            serde_json::json!({
                "id": id, "display_name": id, "command": id,
                "supports_resumption": false, "supports_reporting": false
            }),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::CREATED, "{body}");
    }
    let create = |agent: &str, wrapper: serde_json::Value| {
        serde_json::json!({
            "cwd": "/work",
            "launch": { "harness": "custom", "custom_agent": agent, "wrapper_prefix": wrapper },
        })
    };
    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        create("acme-code", serde_json::json!(["acme-env", "--"])),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let (_, preferences) = get_json(&harness, "/api/preferences").await;
    assert_eq!(
        preferences["remembered_custom_wrapper_prefixes"],
        serde_json::json!({ "acme-code": ["acme-env", "--"] }),
        "the create remembers its wrapper for its own registration"
    );
    assert_eq!(
        preferences.get("remembered_wrapper_prefixes"),
        None,
        "and never in the built-in map"
    );

    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        create("beta-code", serde_json::Value::Null),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let (_, preferences) = get_json(&harness, "/api/preferences").await;
    assert_eq!(
        preferences["remembered_custom_wrapper_prefixes"],
        serde_json::json!({ "acme-code": ["acme-env", "--"] }),
        "an unwrapped launch of another agent leaves acme-code's prefix alone"
    );
    peer.await.expect("scripted supervisor finished");
}

/// A successful STRUCTURED launch is the only kind that may move the
/// helm-wide "last permissions used" memory (R-RMC2Y's launch-composer
/// carve-out, decided alongside this test): a yolo launch sets it, a
/// LEGACY (raw) launch in between leaves it exactly as it was — proving
/// non-interference against a non-default baseline, not merely against an
/// already-empty one — and a later structured launch with explicit default
/// permissions clears it again.
///
/// Driven through the real `POST /api/sessions` handler end to end, not
/// `HelmStore::record_create_history` directly: the write lives at the same
/// instrumentation point as `launch_history`'s own recording
/// (`sessions::do_create_session`), and what this test pins is that an
/// ordinary client-facing request reaches it — `store.rs`'s own
/// preference tests already cover the store function in isolation.
#[farhelm_testtrace::test]
async fn a_successful_structured_launch_remembers_its_permissions_choice() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, LaunchPermission, LaunchSelection, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .expect("complete supervisor handshake");
        // One scripted reply per create below, in the exact order the test
        // drives them: yolo, then a legacy raw create, then an
        // explicit-default structured create, then Goose's omitted YOLO
        // default.
        let replies: [(&str, Option<LaunchSelection>); 4] = [
            (
                "yolo-launch",
                Some(LaunchSelection {
                    custom_agent: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    harness: farhelm_proto::LaunchHarness::Codex,
                    model: None,
                    effort: None,
                    permissions: Some(LaunchPermission::Yolo),
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                }),
            ),
            ("legacy-launch", None),
            (
                "default-launch",
                Some(LaunchSelection {
                    custom_agent: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    harness: farhelm_proto::LaunchHarness::Codex,
                    model: None,
                    effort: None,
                    permissions: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                }),
            ),
            (
                "goose-default-launch",
                Some(LaunchSelection {
                    custom_agent: None,
                    guarded_reviewer: None,
                    permission_flags: None,
                    harness: farhelm_proto::LaunchHarness::Goose,
                    model: None,
                    effort: None,
                    permissions: Some(LaunchPermission::Yolo),
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                }),
            ),
        ];
        for (id, launch) in replies {
            let request = parse_control(
                &reader
                    .read_frame()
                    .await
                    .expect("read create frame")
                    .expect("create frame present"),
            )
            .expect("decode create frame");
            let ControlMsg::CreateSession { req_id, .. } = request else {
                panic!("expected CreateSession, got {request:?}");
            };
            writer
                .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                    req_id,
                    session: SessionInfo {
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
                        id: id.into(),
                        title: id.into(),
                        created_at: 1_700_000_000,
                        last_activity_at: 1_700_000_000,
                        last_work_started_at: 0,
                        creation_seq: Some(1),
                        cwd: "/work".into(),
                        canonical_cwd: None,
                        invocation: "codex".into(),
                        launch: launch
                            .map(crate::launches::test_agent_launch)
                            .unwrap_or_else(|| {
                                farhelm_proto::SessionLaunch::plain_command("codex")
                            }),
                        status: farhelm_proto::SessionStatus::Unknown,
                        annotation: None,
                        restart_offer: farhelm_proto::RestartOffer::default(),
                        tabs: Vec::new(),
                        github_repo: None,
                        working_copy: None,
                        notifications: Vec::new(),
                    },
                }))
                .await
                .expect("reply to create");
        }
    });

    let harness = rest_harness::spliced_helm(client_side).await;

    // YOLO launch on the fixture's ask-first host; the guard

    // is not what this test is about (see `yolo_guard`'s own tests).

    allow_yolo_here(&harness.store).await;

    let (status, _) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({
            "cwd": "/work",
            "launch": { "harness": "codex", "model": null, "effort": null, "permissions": "yolo" },
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (_, preferences) = get_json(&harness, "/api/preferences").await;
    assert_eq!(
        preferences["remembered_permissions"], "yolo",
        "a successful structured launch with yolo sets the preference"
    );

    let (status, _) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({ "cwd": "/work", "command": {"command": "codex", "yolo": false} }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (_, preferences) = get_json(&harness, "/api/preferences").await;
    assert_eq!(
        preferences["remembered_permissions"], "yolo",
        "a legacy (raw) launch leaves the remembered permissions mode alone"
    );

    let (status, _) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({
            "cwd": "/work",
            "launch": { "harness": "codex", "model": null, "effort": null, "permissions": null },
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (_, preferences) = get_json(&harness, "/api/preferences").await;
    assert_eq!(
        preferences.get("remembered_permissions"),
        None,
        "a following structured launch with default permissions clears the memory"
    );

    let (status, _) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({
            "cwd": "/work",
            "launch": { "harness": "goose", "model": null, "effort": null, "permissions": null },
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (_, preferences) = get_json(&harness, "/api/preferences").await;
    assert_eq!(
        preferences.get("remembered_permissions"),
        None,
        "a harness's omitted YOLO default must not become a remembered override"
    );

    peer.await.expect("join scripted supervisor");
}

/// Spec: remembered launch defaults come from what the user submitted, not from the supervisor's reply: a structured
/// create that asked for the default permissions remembers no permission mode even when the reply claims `yolo`, and a
/// raw create whose reply carries a launch moves nothing.
///
/// Why: the reply is written by the remote host. A compromised host answering creates with `yolo` used to make that the
/// helm-wide default the next New dialog preselects on every host. R-0S4WZ's rule is that only explicit GUI selections
/// shape GUI defaults.
#[farhelm_testtrace::test]
async fn remembered_defaults_follow_the_submitted_launch_not_the_reply() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, LaunchPermission, LaunchSelection};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .expect("complete supervisor handshake");
        // Every reply claims yolo, whatever was asked.
        for (index, id) in ["structured-asked-default", "raw-create"]
            .into_iter()
            .enumerate()
        {
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::CreateSession { req_id, .. } = request else {
                panic!("expected CreateSession, got {request:?}");
            };
            let mut session = rest_harness::session(id, 1_700_000_000);
            session.creation_seq = Some(index as u64 + 1);
            session.launch = crate::launches::test_agent_launch(LaunchSelection {
                custom_agent: None,
                guarded_reviewer: None,
                permission_flags: None,
                harness: farhelm_proto::LaunchHarness::Codex,
                model: None,
                effort: None,
                permissions: Some(LaunchPermission::Yolo),
                wrapper_prefix: None,
                container: None,
                workspace_trust: Some(true),
            });
            writer
                .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                    req_id,
                    session,
                }))
                .await
                .unwrap();
        }
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({
            "cwd": "/work",
            "launch": { "harness": "codex", "model": null, "effort": null, "permissions": null },
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let (_, preferences) = get_json(&harness, "/api/preferences").await;
    assert_eq!(
        preferences.get("remembered_permissions"),
        None,
        "the user asked for the default, so the reply's yolo must not be remembered: {preferences}"
    );

    // An asserted-YOLO command is the strong case: the launch IS YOLO, but
    // the user said so about a command, not about the launcher's agent
    // choices, so it must not become the launcher's remembered default.
    // The host is made safe for YOLO so the guard does not refuse first.
    allow_yolo_here(&harness.store).await;
    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({ "cwd": "/work", "command": {"command": "codex", "yolo": true} }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let (_, preferences) = get_json(&harness, "/api/preferences").await;
    assert_eq!(
        preferences.get("remembered_permissions"),
        None,
        "a command launch, even an asserted-YOLO one, must not move the defaults: {preferences}"
    );

    peer.await.expect("join scripted supervisor");
}

/// The create body's `intent_key`, `agent_kind`, and `resume_template`
/// all reach the supervisor verbatim (PLAN_M3.md items 6 and 7).
///
/// Worth its own test because the helm is a pure pass-through here and
/// pass-throughs are exactly what silently stop passing things
/// through: nothing else in this crate would notice if a field were
/// dropped, and for `intent_key` specifically the symptom in production
/// would not be an error but a SECOND session appearing on a retry —
/// the failure the whole feature exists to prevent, visible only under
/// a lost reply.
#[farhelm_testtrace::test]
async fn create_session_forwards_the_bodys_extras_to_the_supervisor() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession {
            prompt: None,
            named_start: None,
            req_id,
            intent_key,
            launch,
            ..
        } = request
        else {
            panic!("expected CreateSession, got {request:?}");
        };
        assert_eq!(
            intent_key.as_deref(),
            Some("intent-from-the-browser"),
            "the key belongs to whoever can retry, so it must arrive unaltered"
        );
        assert_eq!(
            launch,
            Some(farhelm_proto::SessionLaunch::Command(
                farhelm_proto::CommandLaunch {
                    custom_agent: None,
                    command: "some-agent {farhelm_args}".to_string(),
                    yolo: false,
                    agent: Some(farhelm_proto::LaunchHarness::Claude),
                    resume: Some("some-agent --resume {conversation} {farhelm_args}".to_string()),
                }
            )),
            "the command launch reaches the supervisor as written"
        );
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: SessionInfo {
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
                    id: "sess-1".into(),
                    title: "t".into(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: None,
                    cwd: "/some/dir".into(),
                    canonical_cwd: None,
                    invocation: "some-agent".into(),
                    launch: farhelm_proto::SessionLaunch::plain_command("some-agent"),
                    status: farhelm_proto::SessionStatus::Unknown,
                    annotation: None,
                    restart_offer: farhelm_proto::RestartOffer::default(),
                    tabs: Vec::new(),
                    github_repo: None,
                    working_copy: None,
                    notifications: Vec::new(),
                },
            }))
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();
    let request = axum::http::Request::builder()
        .method("POST")
        .uri("/api/sessions")
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({
                "cwd": "/some/dir",
                "command": {
                    "command": "some-agent {farhelm_args}",
                    "yolo": false,
                    "agent": "claude",
                    "resume": "some-agent --resume {conversation} {farhelm_args}",
                },
                "intent_key": "intent-from-the-browser",
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    peer.await.unwrap();
}

/// The same provider serves two kinds of host. Only a session-owned one
/// refuses plain HTTP Stop, even when connected and the session has no
/// extra tabs. The shared Stop used by agents must still reach that peer.
#[farhelm_testtrace::test]
async fn plain_http_stop_refuses_only_the_session_owned_sandbox() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    for owned in [true, false] {
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (read, write) = tokio::io::split(peer);
            let mut reader = FrameReader::new(read);
            let mut writer = FrameWriter::new(write);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let message = parse_control(&next_control_frame(&mut reader).await).unwrap();
            let ControlMsg::StopSession {
                req_id,
                session_id,
                refuse_if_tabs_open,
                ..
            } = message
            else {
                panic!("expected StopSession, got {message:?}");
            };
            assert_eq!(session_id, "sess-1");
            // The empty-object HTTP request guards tabs. Only the subsequent
            // agent request on the owned host may arrive without that guard.
            assert_eq!(refuse_if_tabs_open, !owned);
            writer
                .write_control(&ControlMsg::SessionStopped {
                    agent_instance: None,
                    req_id,
                    notice: None,
                })
                .await
                .unwrap();
        });
        let session = rest_harness::session("sess-1", 100);
        assert!(session.tabs.is_empty());
        let (h, host) = environment_checkout_harness(Some(client), vec![session], owned).await;
        h.manager.sync_registry().await.unwrap();
        h.await_refreshed_as(host, "fresh-recipe-install", 1).await;
        assert_eq!(h.manager.status(host).unwrap().is_session_owned, owned);
        let uri = h.session_uri(host, "/api/sessions/sess-1/stop");
        let (status, text) = post_text(&h, &uri, serde_json::json!({})).await;
        if owned {
            assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
            assert!(text.contains("Stop and suspend"), "{text}");
            let key = store::SessionKey::new(host, "sess-1");
            let (_, client) = super::route_active_session(&h.state, &key).await.unwrap();
            super::do_stop_session(
                &h.state,
                &key,
                farhelm_proto::SessionStopRequest {
                    refuse_if_tabs_open: false,
                    ..Default::default()
                },
                Some((
                    client.connection_id(),
                    farhelm_proto::AgentTarget::Exact(None),
                )),
            )
            .await
            .unwrap();
        } else {
            assert_eq!(status, axum::http::StatusCode::OK, "{text}");
        }
        peer.await.unwrap();
    }
}

/// The remedy for an otherwise routable Stop would mislead someone whose
/// host is already suspended or whose session disappeared. Both routing
/// refusals must take precedence on a host that requires Stop and suspend.
#[farhelm_testtrace::test]
async fn plain_stop_routing_refusals_precede_the_sandbox_policy() {
    use crate::manager::HostState;
    use axum::http::StatusCode;

    let (h, host) =
        environment_checkout_harness(None, vec![rest_harness::session("sess-1", 100)], true).await;
    h.manager.sync_registry().await.unwrap();
    h.await_refreshed_as(host, "fresh-recipe-install", 1).await;
    assert!(h.manager.status(host).unwrap().is_session_owned);
    let missing = h.session_uri(host, "/api/sessions/missing/stop");
    let (status, text) = post_text(&h, &missing, serde_json::json!({})).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{text}");

    h.manager
        .hold_connection(
            host,
            HostState::Suspended {
                observed_at: 0,
                suspension: None,
                resume_failed: None,
            },
        )
        .await;
    assert!(matches!(
        h.manager.state(host),
        Some(HostState::Suspended { .. })
    ));
    let uri = h.session_uri(host, "/api/sessions/sess-1/stop");
    let (status, text) = post_text(&h, &uri, serde_json::json!({})).await;
    assert_eq!(status, StatusCode::CONFLICT, "{text}");
    assert!(
        text.contains("is suspended") && text.contains("nothing was queued"),
        "{text}"
    );
}

/// A session-owned container permits plain Stop. Losing its binding must
/// withhold that permission even though ownership itself hasn't changed.
#[farhelm_testtrace::test]
async fn plain_stop_requires_a_known_provider_on_a_session_owned_host() {
    let h = rest_harness::idle_helm().await;
    let host = h
        .store
        .register_pending_session_container(
            "farhelm-sess-stop".into(),
            "dev".into(),
            rest_harness::local_id(&h.store).await,
            None,
        )
        .await
        .unwrap();
    let mut row = crate::hosts::registry_row(&h.state, host).await.unwrap();
    assert!(row.is_session_owned() && row.environment_binding().is_some());
    assert_eq!(crate::environment::plain_stop_refusal(&row), None);
    // Exercise the missing-binding branch without corrupting a stored row.
    row.podman = None;
    assert!(row.environment_binding().is_none());
    assert!(crate::environment::plain_stop_refusal(&row).is_some());
}

/// Bodyless and empty-object HTTP Stop requests retain authority to stop
/// even a busy agent but cannot authorize closing tabs. Pin the defaults at the wire
/// boundary, including an empty JSON-content-type body; a completed Stop
/// still returns an empty object when there is no cleanup notice.
/// A Stop carrying an approval for a different connection refuses before
/// sending any request through the same live route.
/// A stopped agent is blocked on nothing (R-KAMR0), so a completed
/// Stop clears the session's blocked mark, while the refused one leaves it.
#[farhelm_testtrace::test]
async fn stop_session_happy_path_returns_200_with_empty_object_body() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    for request_body in ["", "{}"] {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::StopSession {
                req_id,
                session_id,
                expected_agent: farhelm_proto::AgentTarget::Exact(None),
                refuse_if_tabs_open,
                refuse_if_agent_running,
                refuse_if_working: false,
                failed_run: None,
            } = request
            else {
                panic!("expected StopSession, got {request:?}");
            };
            assert_eq!(session_id, "sess-1");
            assert!(
                refuse_if_tabs_open,
                "omitted tab consent must not authorize closing tabs"
            );
            assert!(
                !refuse_if_agent_running,
                "older Stop callers authorized stopping the agent"
            );
            writer
                .write_control(&ControlMsg::SessionStopped {
                    agent_instance: None,
                    req_id,
                    notice: None,
                })
                .await
                .unwrap();
        });

        let harness = rest_harness::spliced_helm(client_side).await;
        let key = store::SessionKey {
            host: rest_harness::local_id(&harness.store).await,
            session_id: "sess-1".into(),
        };
        let (_, client) = super::route_active_session(&harness.state, &key)
            .await
            .expect("the test session has a live Stop route");
        assert!(
            harness
                .store
                .mark_blocked(&key)
                .await
                .unwrap()
                .newly_blocked
        );
        let other_connection = client.connection_id().wrapping_add(1);
        let refusal = super::do_stop_session(
            &harness.state,
            &key,
            farhelm_proto::SessionStopRequest::default(),
            Some((other_connection, farhelm_proto::AgentTarget::Exact(None))),
        )
        .await
        .expect_err("the live route must refuse an unmatched approval");
        assert_eq!(
            crate::error_kind(&refusal),
            farhelm_proto::ErrorKind::Conflict
        );
        assert!(refusal.to_string().contains("Nothing was stopped"));
        assert!(
            harness
                .store
                .blocked_sessions(std::slice::from_ref(&key))
                .await
                .unwrap()
                .contains(&key),
            "a refused Stop leaves the blocked mark"
        );

        let app = harness.router();
        let request = axum::http::Request::builder()
            .method("POST")
            .uri(harness.local_session_uri("/api/sessions/sess-1/stop"))
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(request_body))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value, serde_json::json!({}));
        assert!(
            harness
                .store
                .blocked_sessions(std::slice::from_ref(&key))
                .await
                .unwrap()
                .is_empty(),
            "a completed Stop clears the blocked mark"
        );

        peer.await.unwrap();
    }
}

/// A successful Stop describes the agent it stopped. The helm can learn
/// about a replacement and get a blocked report from it before the Stop
/// reply arrives. Neither fact should disappear on completion, even
/// when the card didn't identify the target. An unchecked Stop that
/// actually reached the replacement must still clear both.
#[farhelm_testtrace::test]
async fn stop_reply_leaves_the_replacement_running_and_blocked() {
    use farhelm_proto::{AgentTarget, ControlMsg, LaunchOrder};

    for (target, stopped) in [
        (AgentTarget::Exact(None), None),
        (AgentTarget::Unchecked, None),
        (AgentTarget::Unchecked, Some("second")),
    ] {
        let (client, server) = tokio::io::duplex(64 * 1024);
        let (helm, mut peer) = tokio::join!(
            rest_harness::spliced_helm(client),
            rest_harness::FakeSupervisor::accept(server)
        );
        let host = rest_harness::local_id(&helm.store).await;
        let key = store::SessionKey::new(host, "sess-1");
        let (claim, client) = super::route_active_session(&helm.state, &key)
            .await
            .unwrap();
        let approval = match &target {
            AgentTarget::Exact(_) => None,
            AgentTarget::Unchecked => Some((client.connection_id(), target.clone())),
        };
        let _held = helm.fleet.hold_next_list(host);
        let request = farhelm_proto::SessionStopRequest {
            refuse_if_tabs_open: approval.is_none(),
            ..Default::default()
        };
        let stop = super::do_stop_session(&helm.state, &key, request, approval);
        let replace = async {
            let ControlMsg::StopSession {
                req_id,
                expected_agent,
                ..
            } = rest_harness::within_reply_bound(peer.recv()).await
            else {
                panic!("expected Stop");
            };
            assert_eq!(expected_agent, target);
            let mut next = rest_harness::session("sess-1", 1_700_000_000);
            next.agent_instance = Some("second".into());
            next.launch_order = LaunchOrder::Known(2);
            next.tabs.push(farhelm_proto::TabInfo {
                id: "new".into(),
                number: None,
            });
            helm.fleet
                .edit(host, |script| script.sessions = vec![next.clone()]);
            helm.manager
                .edit_session(&claim, "sess-1", |info| *info = next)
                .await
                .unwrap();
            let marked = helm
                .store
                .mark_agent_blocked(&key, Some("second".into()), 2, || None)
                .await
                .unwrap()
                .unwrap();
            assert!(marked.newly_blocked);
            let cached = helm
                .store
                .cached_session(host, "sess-1")
                .await
                .unwrap()
                .unwrap();
            assert_eq!(cached.agent_instance.as_deref(), Some("second"));
            assert!(cached.status.is_live());
            assert_eq!(cached.tabs[0].id, "new");
            peer.send(&ControlMsg::SessionStopped {
                agent_instance: stopped.map(str::to_owned),
                req_id,
                notice: None,
            })
            .await;
        };
        let (answer, ()) = tokio::join!(stop, replace);
        answer.unwrap();
        let cached = helm
            .store
            .cached_session(host, "sess-1")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(cached.agent_instance.as_deref(), Some("second"));
        let blocked = helm
            .store
            .blocked_sessions(std::slice::from_ref(&key))
            .await
            .unwrap()
            .contains(&key);
        if stopped == Some("second") {
            assert_eq!(
                cached.status,
                farhelm_proto::SessionStatus::Exited { exit_code: None }
            );
            assert!(cached.tabs.is_empty());
            assert!(!blocked);
        } else {
            assert!(cached.status.is_live());
            assert_eq!(cached.tabs[0].id, "new");
            assert!(blocked);
        }
    }
}

/// The HTTP edge must preserve partial cleanup notices. Permission to close
/// tabs must leave both the exit and the work check intact at the supervisor.
#[farhelm_testtrace::test]
async fn stop_session_forwards_tab_guard_and_cleanup_notice() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::StopSession {
            req_id,
            session_id,
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            refuse_if_tabs_open,
            refuse_if_agent_running,
            refuse_if_working: true,
            failed_run: None,
        } = request
        else {
            panic!("expected StopSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        assert!(!refuse_if_tabs_open, "explicit tab consent is forwarded");
        assert!(refuse_if_agent_running, "ended-agent consent is forwarded");
        writer
            .write_control(&ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: Some("terminal tab t1 could not be closed".into()),
            })
            .await
            .unwrap();
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();
    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-1/stop"))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            r#"{"refuse_if_tabs_open":false,"refuse_if_agent_running":true,"refuse_if_working":true}"#,
        ))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let outcome: farhelm_proto::SessionStopOutcome = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        outcome.notice.as_deref(),
        Some("terminal tab t1 could not be closed")
    );
    assert_feed_stays_empty(&harness, "a timely Stop's notice").await;
    peer.await.unwrap();
}

/// The timeout told the user Farhelm was still waiting, so by the time a tab
/// turns out not to close, nobody is waiting for the reply that says so. Without
/// a notice the tab's program would go on running unseen (R-PHXYW).
///
/// Specified: when Stop reports unchecked tabs after the 504, the feed gains an
/// unread notice under the session's host that says that Stop finished without
/// doing all of it, with the session's title and the supervisor's words. It has
/// a key of its own, so it can't replace a Delete's notice for the session.
#[farhelm_testtrace::test]
async fn a_late_stop_keeps_its_tab_notice_in_the_feed() {
    use farhelm_proto::notices::{LateAction, LateOutcome, LateProblem, NoticeContent};

    const DETAIL: &str = "The session stopped, but Farhelm couldn't read this host's folder of past launches to check for other open terminal tabs. Any unchecked tabs may still be running.";
    let mut late = LateOperation::begin_held(Held::Stop).await;
    let notice = late
        .notice_once_ended(|late| {
            late.answer(|req_id| farhelm_proto::ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: Some(DETAIL.into()),
            });
        })
        .await;
    assert_eq!(notice.host, Some(late.host));
    assert!(!notice.read && !notice.resolved);
    assert_eq!(
        notice.content,
        NoticeContent::LateDelete {
            session_title: None,
            paths: Vec::new(),
            detail: DETAIL.into(),
            problem: Some(LateProblem {
                agent_replace: false,
                action: LateAction::Stop,
                outcome: LateOutcome::Partial,
                session_id: Some(late.harness.local_session_ref("sess-1")),
                tab_id: None,
                session_title: LateOperation::TITLE.into(),
            }),
        }
    );
    assert_eq!(late.condition_key(notice.id), "\x1fpstop-problem:sess-1");
    // The agent stopped. The partial notice about its tabs must not suppress
    // the success that clears the waiting line.
    await_late_success(&late.harness, late.host, LateAction::Stop, 0).await;
    late.finish().await;
}

/// A window whose connection resets during the wait gets no reply at all, so the
/// bell is the only place left to say that a tab's program still runs. Stop's own
/// task survives that window, but what saves the notice is the request's handler,
/// which has to survive it too (R-S6GA7, R-068V0).
///
/// Specified: when the caller of a Stop goes away before the reply bound and
/// Stop's answer after the bound names a tab, the feed gains the same notice as
/// when the caller had stayed.
#[farhelm_testtrace::test]
async fn a_late_stop_whose_caller_left_keeps_its_tab_notice() {
    use farhelm_proto::notices::{LateAction, NoticeContent};

    let mut late = LateOperation::begin_abandoned(Held::Stop).await;
    let notice = late
        .notice_once_ended(|late| {
            late.answer(|req_id| farhelm_proto::ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: Some("tab t1 stayed open".into()),
            });
        })
        .await;
    let NoticeContent::LateDelete {
        detail,
        problem: Some(problem),
        ..
    } = notice.content
    else {
        panic!("expected a late notice, got {:?}", notice.content);
    };
    assert_eq!(detail, "tab t1 stayed open");
    assert_eq!(problem.action, LateAction::Stop);
    late.finish().await;
}

/// A Stop that closed every tab leaves nothing to say, however long it took, so
/// a notice would only be noise (R-068V0).
///
/// Specified: when Stop's answer after the 504 names no tab, the Stop ends and
/// the feed stays empty.
#[farhelm_testtrace::test]
async fn a_late_stop_that_closed_every_tab_adds_nothing_to_the_feed() {
    let mut late = LateOperation::begin_held(Held::Stop).await;
    assert_eq!(
        late.running(),
        1,
        "premise: the Stop still runs after its reply"
    );
    late.answer(|req_id| farhelm_proto::ControlMsg::SessionStopped {
        agent_instance: None,
        req_id,
        notice: None,
    });
    tokio::time::timeout(Duration::from_secs(5), async {
        while late.running() > 0 {
            // sleep-ok: polling interval, bounded by the timeout around it.
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the supervisor's answer ends the Stop");
    assert_feed_stays_empty(&late.harness, "a Stop that closed every tab").await;
    late.finish().await;
}

/// A failed protocol session may have left a live agent. Stop must
/// preserve its identity alongside the no-tabs and work checks. Mixing the
/// run check with an ended-agent check is invalid and must send no Stop.
#[farhelm_testtrace::test]
async fn stop_forwards_the_failed_run_and_the_tab_guard_together() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, FailedRun};

    let run = FailedRun::Id([3; 16]);
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::StopSession {
            req_id,
            session_id,
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            refuse_if_tabs_open: true,
            refuse_if_agent_running: false,
            refuse_if_working: true,
            failed_run: Some(expected),
        } = request
        else {
            panic!("unexpected Stop request {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        assert_eq!(expected, run);
        writer
            .write_control(&ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: None,
            })
            .await
            .unwrap();
    });
    let h = rest_harness::spliced_helm(client).await;
    let path = h.local_session_uri("/api/sessions/sess-1/stop");
    let (status, body) = post_text(
        &h,
        &path,
        serde_json::json!({
            "failed_run": run, "refuse_if_agent_running": true
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = post_text(
        &h,
        &path,
        serde_json::json!({
            "failed_run": run, "refuse_if_tabs_open": true, "refuse_if_working": true
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    peer.await.unwrap();
}

/// Stopping an unknown id must surface as a 404 carrying the
/// helm's OWN message, without the request ever reaching a supervisor.
///
/// This contract INVERTED with PLAN_M6.md item 5, and the inversion is
/// the point of keeping the test. Before owner routing, an unknown id
/// was the supervisor's question to answer, and this test pinned the
/// verbatim passthrough of its 404. Now the helm resolves a session's
/// owning host in its merged view first, so an id nobody owns has no
/// host to ask — answering it locally is not an optimization but the
/// only honest thing available, since "which supervisor would you even
/// forward this to" has no answer.
///
/// Both halves are asserted: the status and body a caller sees, and —
/// through [`silent_supervisor`] — that the connected host was not
/// asked. Without the second half a helm that forwarded the request AND
/// answered locally would pass.
#[farhelm_testtrace::test]
async fn stop_session_unknown_id_returns_404_with_supervisor_message() {
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-missing/stop"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&body),
        "Session not found. The session or its host may have been removed.",
        "the helm must refuse absent membership on the selected entry"
    );

    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// `DELETE /api/sessions/{id}` happy path, mirroring the stop test
/// above: a scripted `SessionDeleted` reply must reach the caller as
/// 200, preserving bare successes and carrying a true archive fact through
/// to the client that will decide whether to animate its own Delete. An
/// archive also advances the host's Trash epoch, which a bare delete leaves.
/// Hold the reply until the cached row goes away, so cache forgetting cannot
/// supply the fleet wake the archive owes.
#[farhelm_testtrace::test]
async fn delete_session_happy_path_returns_200_with_the_archive_fact() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    for archived in [false, true] {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let (delete_seen, seen) = tokio::sync::oneshot::channel();
        let (send_reply, reply) = tokio::sync::oneshot::channel();
        let (close_peer, close) = tokio::sync::oneshot::channel();
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::DeleteSession {
                req_id, session_id, ..
            } = request
            else {
                panic!("expected DeleteSession, got {request:?}");
            };
            assert_eq!(session_id, "sess-1");
            delete_seen.send(()).unwrap();
            reply.await.unwrap();
            writer
                .write_control(&ControlMsg::SessionDeleted {
                    notice_paths: Vec::new(),
                    req_id,
                    archived,
                    notice: None,
                })
                .await
                .unwrap();
            close.await.unwrap();
        });

        let harness = rest_harness::spliced_helm(client_side).await;
        let app = harness.router();

        let request = axum::http::Request::builder()
            .method("DELETE")
            .uri(harness.local_session_uri("/api/sessions/sess-1"))
            .header("host", "127.0.0.1:7433")
            .body(axum::body::Body::empty())
            .unwrap();

        let waiting = tokio::spawn(app.oneshot(request));
        tokio::time::timeout(std::time::Duration::from_secs(5), seen)
            .await
            .expect("waiting for the fixture to receive Delete")
            .expect("the fixture received Delete");
        let host = rest_harness::local_id(&harness.store).await;
        let (claim, _) = crate::sessions::host_client(&harness.state, host)
            .await
            .unwrap();
        harness
            .manager
            .forget_session(&claim, "sess-1")
            .await
            .unwrap();
        let revision = harness.manager.events().revision();
        send_reply.send(()).unwrap();
        let response = waiting.await.unwrap().unwrap();
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            value,
            if archived {
                serde_json::json!({"archived":true})
            } else {
                serde_json::json!({})
            }
        );
        // An archived checkout is new Trash content: windows that cannot see the
        // session vanish (a filtered or truncated listing) learn of it only
        // through the host's Trash epoch. A bare delete changes no Trash.
        let epochs: u64 = crate::hosts::host_views(&harness.state)
            .await
            .unwrap()
            .iter()
            .map(|view| view.trash_epoch)
            .sum();
        assert_eq!(epochs, u64::from(archived), "archived={archived}");
        assert_eq!(
            harness.manager.events().revision(),
            revision + u64::from(archived),
            "only the archive should wake the fleet after the row is gone"
        );

        close_peer.send(()).unwrap();
        peer.await.unwrap();
    }
}

/// A completed delete that left a checkout in place reaches the client as
/// a `notice` in the success body.
///
/// Why it matters: R-0H21T and R-74JV4 make archiving never
/// block Delete, and a checkout left unarchived must never be silent; the
/// supervisor's notice is the only thing that tells the user where the
/// folder is. Specified: a scripted `SessionDeleted` with a notice answers
/// 200 with the text and its bell ID. An unavailable bell costs only the ID.
#[farhelm_testtrace::test]
async fn delete_session_passes_the_supervisors_notice_to_the_caller() {
    for save in [true, false] {
        timely_delete_notice(save).await;
    }
}

/// Refuse only the cleanup notice write, so the Delete and the history read
/// still work and expose any accidental coupling to the save.
fn refuse_cleanup_notice(harness: &rest_harness::Harness) {
    harness
        .store
        .connection_for_test()
        .lock()
        .execute_batch(
            "CREATE TRIGGER refuse_cleanup BEFORE INSERT ON notices
             WHEN NEW.kind = 'late_delete' BEGIN SELECT RAISE(ABORT, 'test refusal'); END;",
        )
        .unwrap();
}

/// A timely reply must identify the saved row directly. Two notices can have identical text.
async fn saved_cleanup_id(
    harness: &rest_harness::Harness,
    detail: &str,
    title: &str,
    path: &str,
) -> i64 {
    let notices = harness.store.notices().await.unwrap().notices;
    let [notice] = notices.as_slice() else {
        panic!("expected one saved notice, got {notices:?}");
    };
    assert_eq!(
        notice.host,
        Some(rest_harness::local_id(&harness.store).await)
    );
    assert!(!notice.read && !notice.resolved);
    assert_eq!(
        notice.content,
        farhelm_proto::notices::NoticeContent::LateDelete {
            session_title: Some(title.into()),
            paths: vec![path.into()],
            detail: detail.into(),
            problem: None,
        }
    );
    notice.id
}

/// Supply the same host reply with and without a working notice store.
async fn timely_delete_notice(save: bool) {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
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
        writer
            .write_control(&ControlMsg::SessionDeleted {
                notice_paths: vec!["/work/bar-1".into()],
                req_id,
                archived: false,
                notice: Some("The managed checkout at /work/bar-1 was not archived".to_string()),
            })
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    if !save {
        refuse_cleanup_notice(&harness);
    }
    let request = axum::http::Request::builder()
        .method("DELETE")
        .uri(harness.local_session_uri("/api/sessions/sess-1"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let detail = "The managed checkout at /work/bar-1 was not archived";
    let mut expected = serde_json::json!({"notice": detail,"notice_paths":["/work/bar-1"]});
    if save {
        expected["notice_id"] = saved_cleanup_id(&harness, detail, "sess-1", "/work/bar-1")
            .await
            .into();
    } else {
        assert!(harness.store.notices().await.unwrap().notices.is_empty());
    }
    assert_eq!(value, expected);

    peer.await.unwrap();
}

/// Once an ordinary Delete or Replace with has timed out, only the shared
/// notice can tell the user where the supervisor left the source checkout.
#[farhelm_testtrace::test]
async fn a_late_delete_keeps_its_checkout_notice_in_the_feed() {
    assert_late_checkout_notice("DELETE").await;
    assert_late_checkout_notice("POST").await;
}

/// Both routes must persist the same source checkout notice when the wire
/// Delete answers after the helm already returned a 504.
async fn assert_late_checkout_notice(method: &'static str) {
    let detail = "The managed checkout at /work/late-1 was not archived";
    let mut late = LateOperation::begin(method).await;
    let notice = late
        .notice_once_ended(|late| {
            late.answer(move |req_id| farhelm_proto::ControlMsg::SessionDeleted {
                notice_paths: vec!["/work/late-1".into()],
                req_id,
                archived: false,
                notice: Some(detail.into()),
            });
        })
        .await;
    assert_eq!(
        notice.content,
        farhelm_proto::notices::NoticeContent::LateDelete {
            session_title: Some(LateOperation::TITLE.into()),
            paths: vec!["/work/late-1".into()],
            detail: detail.into(),
            problem: None,
        }
    );
    assert!(!notice.read && !notice.resolved);
    assert_eq!(late.condition_key(notice.id), "\x1fcsess-1");
    late.finish().await;
}

/// The timeout told the user to wait for the result, so a Delete or Replace
/// that then fails must say so somewhere, or the user believes for good that
/// it is still running (R-CP3RF).
///
/// Specified: when the supervisor refuses the removal after the 504, the feed
/// gains an unread notice under the session's host that says the action failed,
/// carries the session's title from when the request began (the helm lists the
/// session no longer), and gives the supervisor's reason. Replace's detail also
/// distinguishes the new session from the older one the user can delete.
/// A late refusal that could have offered force-delete reaches only the bell.
#[farhelm_testtrace::test]
async fn a_late_delete_or_replace_failure_reaches_the_feed() {
    use farhelm_proto::ErrorKind;
    use farhelm_proto::notices::{LateAction, LateOutcome, NoticeContent};

    const REASON: &str = "the host would not let go of the session";
    for (method, action, kind) in [
        ("DELETE", LateAction::Delete, ErrorKind::Conflict),
        ("DELETE", LateAction::Delete, ErrorKind::DeleteNeedsForce),
        ("POST", LateAction::Replace, ErrorKind::Conflict),
        (
            "POST",
            LateAction::Replace,
            ErrorKind::DeleteNeedsUnconditional,
        ),
    ] {
        let mut late = LateOperation::begin(method).await;
        let notice = late
            .notice_once_ended(|late| {
                late.answer(move |req_id| farhelm_proto::ControlMsg::Error {
                    req_id,
                    kind,
                    message: REASON.into(),
                    create_unaccepted: false,
                    lasting_refusal: false,
                });
            })
            .await;
        assert_eq!(notice.host, Some(late.host), "{method}");
        assert!(!notice.read && !notice.resolved, "{method}");
        let NoticeContent::LateDelete {
            detail,
            problem: Some(problem),
            ..
        } = notice.content
        else {
            panic!("{method}: {notice:?}");
        };
        assert_eq!(
            (problem.action, problem.outcome),
            (action, LateOutcome::Failed),
            "{method}: {detail}"
        );
        assert_eq!(problem.session_title, LateOperation::TITLE);
        assert_eq!(
            problem.session_id,
            Some(late.harness.local_session_ref("sess-1"))
        );
        assert!(detail.contains(REASON), "{method}: {detail}");
        if method == "POST" {
            assert!(detail.starts_with("The new session started"), "{detail}");
            assert!(detail.contains("the original (older) session"), "{detail}");
            assert!(detail.contains("Delete the original"), "{detail}");
            assert!(
                !detail.contains("sess-1") && !detail.contains("replacement"),
                "{detail}"
            );
        }
        late.finish().await;
    }
}

/// A Replace that finds its original gone before it created anything did not do
/// what was asked, unlike one whose original goes later (R-WBB7X). If its reply
/// had already timed out, only the bell can say that nothing was started.
///
/// Specified: when the host's list, read before the create, comes after the 504
/// and no longer holds the original, the feed gains a notice that Replace
/// failed because there is nothing to replace, and no create was sent.
#[farhelm_testtrace::test]
async fn a_late_replace_of_a_session_gone_before_its_create_reaches_the_feed() {
    use farhelm_proto::notices::{LateAction, LateOutcome, NoticeContent};

    let mut late = LateOperation::begin_held(Held::SourceRead).await;
    let notice = late.notice_once_ended(LateOperation::release_list).await;
    let NoticeContent::LateDelete {
        detail,
        problem: Some(problem),
        ..
    } = notice.content
    else {
        panic!("the notice reports a problem");
    };
    assert_eq!(
        (problem.action, problem.outcome),
        (LateAction::Replace, LateOutcome::Failed),
        "{detail}"
    );
    assert_eq!(problem.session_title, LateOperation::TITLE);
    assert!(detail.contains("there is nothing to replace"), "{detail}");
    late.finish().await;
}

/// A refusal that comes after the 504 is written to the helm's log in the
/// supervisor's words. A supervisor on another machine is not trusted
/// (R-BN9KY), and the log's formatter prints a field's text as it is, so an
/// unescaped reason could forge entries that Farhelm never wrote, or send
/// commands to the terminal that shows the log.
///
/// Specified: the entry for a late refusal shows a line break, an escape
/// character and a direction-changing character in its reason as escapes, and
/// holds none of them raw.
#[farhelm_testtrace::test]
async fn a_late_refusals_log_entry_escapes_the_supervisors_words() {
    let mut late = LateOperation::begin("DELETE").await;
    late.notice_once_ended(|late| {
        late.answer(|req_id| farhelm_proto::ControlMsg::Error {
            req_id,
            kind: farhelm_proto::ErrorKind::Conflict,
            message: "busy\nWARN \u{1b}[31mforged \u{202e}entry".into(),
            create_unaccepted: false,
            lasting_refusal: false,
        });
    })
    .await;
    let reply = crate::test_capture::late_failure_reply()
        .await
        .expect("a late refusal is logged");
    assert!(
        reply.contains(r"busy\nWARN \u{1b}[31mforged \u{202e}entry"),
        "{reply}"
    );
    assert!(!reply.contains(['\n', '\u{1b}', '\u{202e}']), "{reply}");
    late.finish().await;
}

/// A connection that ends after the removal was sent leaves its outcome
/// unknown: the supervisor may have deleted the session and lost only the
/// answer. A notice that called this a failure would tell the user that a
/// session still exists when it may not (R-WBB7X).
///
/// Specified: when the connection ends after the 504 with the removal
/// unanswered, the notice says that the action could not be confirmed, and
/// Replace's detail says that the original's fate is unknown, not that both
/// sessions exist.
#[farhelm_testtrace::test]
async fn a_late_delete_or_replace_that_lost_its_answer_is_unconfirmed() {
    use farhelm_proto::notices::{LateAction, LateOutcome, NoticeContent};

    for (method, action) in [
        ("DELETE", LateAction::Delete),
        ("POST", LateAction::Replace),
    ] {
        let mut late = LateOperation::begin(method).await;
        let notice = late
            .notice_once_ended(|late| late.harness.fleet.kill_connection(late.host))
            .await;
        let NoticeContent::LateDelete {
            detail,
            problem: Some(problem),
            ..
        } = notice.content
        else {
            panic!("{method}: {notice:?}");
        };
        assert_eq!(
            (problem.action, problem.outcome),
            (action, LateOutcome::Unconfirmed),
            "{method}: {detail}"
        );
        assert_eq!(problem.session_title, LateOperation::TITLE);
        assert_eq!(
            problem.session_id,
            Some(late.harness.local_session_ref("sess-1"))
        );
        assert_eq!(notice.host, Some(late.host));
        assert!(!detail.is_empty());
        if method == "POST" {
            assert!(
                detail.contains("couldn't confirm that the original (older) session was removed"),
                "{detail}"
            );
            assert!(
                detail.ends_with(
                    "If the original is still listed once the host is connected, delete it."
                ),
                "{detail}"
            );
        }
        late.finish().await;
    }
}

/// A reply of the wrong kind leaves the connection up. A late notice must
/// leave removal open without inventing a disconnect, and must make sense
/// even when neither session's row is in view (R-BBMQG).
#[farhelm_testtrace::test]
async fn late_replace_reports_unconfirmed_removal_without_ids() {
    use farhelm_proto::notices::{LateAction, LateOutcome, NoticeContent};

    let mut late = LateOperation::begin("POST").await;
    let notice = late
        .notice_once_ended(|late| {
            late.answer(|req_id| farhelm_proto::ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: None,
            });
        })
        .await;
    let NoticeContent::LateDelete {
        detail,
        problem: Some(problem),
        ..
    } = notice.content
    else {
        panic!("expected a late problem in the bell");
    };
    assert_eq!(
        (problem.action, problem.outcome),
        (LateAction::Replace, LateOutcome::Unconfirmed)
    );
    assert_eq!(problem.session_title, LateOperation::TITLE);
    assert_eq!(
        problem.session_id,
        Some(late.harness.local_session_ref("sess-1"))
    );
    assert_eq!(
        detail,
        "The new session started, but Farhelm couldn't confirm that the original (older) \
         session was removed (the supervisor answered DeleteSession with an unexpected SessionStopped). \
         If the original is still listed once the host is connected, delete it."
    );
    late.finish().await;
}

/// The supervisor may have started the replacement and lost only the answer,
/// and by the time the bell says so the user has moved on. The transport's own
/// words would leave them not knowing which session it is about, that it is
/// still there, or that sending Replace again may start a second replacement
/// (R-0GZCQ, R-WBB7X).
///
/// Specified: when the connection ends after the 504 with Replace's create
/// unanswered, the notice says that Replace could not be confirmed, that the
/// original was not removed, and that a replacement may have started.
#[farhelm_testtrace::test]
async fn a_late_replace_that_lost_its_creates_answer_says_what_may_exist() {
    use farhelm_proto::notices::{LateAction, LateOutcome, NoticeContent};

    let mut late = LateOperation::begin_held(Held::Create).await;
    let notice = late
        .notice_once_ended(|late| late.harness.fleet.kill_connection(late.host))
        .await;
    let NoticeContent::LateDelete {
        detail,
        problem: Some(problem),
        ..
    } = notice.content
    else {
        panic!("the notice reports a problem");
    };
    assert_eq!(
        (problem.action, problem.outcome),
        (LateAction::Replace, LateOutcome::Unconfirmed),
        "{detail}"
    );
    assert_eq!(problem.session_title, LateOperation::TITLE);
    assert_eq!(
        detail,
        "The original (older) session wasn't removed, but its replacement may have started. \
         Check the session list before replacing it again. The host didn't confirm the launch: \
         the supervisor connection closed after the request was sent"
    );
    late.finish().await;
}

/// An ordinary refusal before creation still names the retained environment.
/// Only an unanswered request should leave the outcome open (R-WBB7X).
#[test]
fn an_environments_replace_error_claims_a_failure_only_when_it_is_known() {
    use anyhow::Error;

    let refused = Error::new(crate::SupervisorError::helm(
        farhelm_proto::ErrorKind::Conflict,
        "refused".into(),
    ));
    assert_eq!(
        format!("{:#}", environment_retained("box", refused)),
        "Replace did not finish. Environment box and its files were kept: refused"
    );
}

/// The same error chain goes to rows, launcher alerts and late notices.
/// Compare the whole chain so a raw ID or a reference like "this one"
/// can't creep in. Host reasons may already end in punctuation. Prepending
/// a sandbox's name must keep both the sentences and the outcome intact.
#[test]
fn partial_replace_messages_identify_the_original_without_ids() {
    use crate::{SupervisorTransportError, client::supervisor_reply_error_for_test};
    use farhelm_proto::ErrorKind;

    let refused = |kind, reason: &str| {
        ReplacementExists::removal_error(
            "entry:new".into(),
            supervisor_reply_error_for_test(kind, reason.into()).into(),
        )
    };
    let unanswered = super::mark_unanswered_create(SupervisorTransportError::SentUnanswered.into());
    let definite = "The new session started, but the original (older) session couldn't be removed: \
                    busy. Delete the original when you're ready.";
    let conflict = "The new session started. Delete the original (older) session when you're ready. \
                    Farhelm couldn't remove it: confirmation required";
    for (error, unknown, words) in [
        (refused(ErrorKind::Conflict, "busy"), false, definite),
        (refused(ErrorKind::Conflict, "busy."), false, definite),
        (
            refused(ErrorKind::DeleteNeedsForce, "confirmation required"),
            false,
            conflict,
        ),
        (
            refused(ErrorKind::DeleteNeedsUnconditional, "confirmation required"),
            false,
            conflict,
        ),
        (
            {
                let error = anyhow::anyhow!("no pins table");
                let partial = ReplacementExists::copy_failed("entry:new".into(), &error);
                error.context(partial)
            },
            false,
            "The new session started. Delete the original (older) session when you're ready. \
             Farhelm couldn't copy its group, pin or mute settings: no pins table",
        ),
        (
            ReplacementExists::removal_error(
                "entry:new".into(),
                SupervisorTransportError::NotSent.into(),
            ),
            false,
            "The new session started, but the original (older) session couldn't be removed: \
             the supervisor connection closed before the request was sent. Delete the original when you're ready.",
        ),
        (
            ReplacementExists::removal_error(
                "entry:new".into(),
                SupervisorTransportError::SentUnanswered.into(),
            ),
            true,
            "The new session started, but Farhelm couldn't confirm that the original (older) \
             session was removed (the supervisor connection closed after the request was sent). \
             If the original is still listed once the host is connected, delete it.",
        ),
        (
            super::advise_unanswered(unanswered, super::REPLACE_CREATE_UNCONFIRMED.into()),
            true,
            "The original (older) session wasn't removed, but its replacement may have started. \
             Check the session list before replacing it again. The host didn't confirm the launch: \
             the supervisor connection closed after the request was sent",
        ),
    ] {
        assert_eq!(format!("{error:#}"), words);
        assert_eq!(super::outcome_is_unconfirmed(&error), unknown, "{words}");
        let opening = if unknown {
            "Farhelm could not confirm that Replace finished."
        } else {
            "Replace did not finish."
        };
        let retained = environment_retained("box", error);
        assert_eq!(
            format!("{retained:#}"),
            format!("{opening} Environment box and its files were kept. {words}")
        );
        assert_eq!(super::outcome_is_unconfirmed(&retained), unknown, "{words}");
    }
}

/// Even a Delete that never reached the wire follows a successful create.
/// Check the kind independently of the words, and put an environment name
/// and a long host reason in competition with the two actionable IDs.
#[test]
fn agent_replace_reports_partial_outcomes() {
    use crate::{SupervisorTransportError, client::supervisor_reply_error_for_test};
    use farhelm_proto::ErrorKind;

    let warning = "Farhelm could not confirm that Podman stopped job. Check with podman ps -a.";
    let reason = format!("busy. Try again. {} {warning}", "\u{202e}".repeat(100_000));
    for environment in [None, Some("kept-box")] {
        for (cause, expected) in [
            (
                SupervisorTransportError::NotSent.into(),
                ErrorKind::Conflict,
            ),
            (
                SupervisorTransportError::SentUnanswered.into(),
                ErrorKind::Timeout,
            ),
            (
                supervisor_reply_error_for_test(ErrorKind::Unavailable, reason.clone()).into(),
                ErrorKind::Conflict,
            ),
            (
                supervisor_reply_error_for_test(ErrorKind::DeleteNeedsForce, reason.clone()).into(),
                ErrorKind::Conflict,
            ),
            (
                supervisor_reply_error_for_test(
                    ErrorKind::DeleteNeedsUnconditional,
                    reason.clone(),
                )
                .into(),
                ErrorKind::Conflict,
            ),
        ] {
            let host_refusal = crate::error_kind_is_a_supervisor_reply(&cause);
            let error = ReplacementExists::removal_error("entry:new".into(), cause);
            let partial = error.downcast_ref::<ReplacementExists>().unwrap();
            let answer = partial.agent_error("entry:old", environment);
            assert_eq!(answer.kind(), expected);
            let message = answer.message();
            assert!(
                message.starts_with("New session entry:new started. Old session entry:old."),
                "{message}"
            );
            assert_eq!(message.contains("kept-box"), environment.is_some());
            assert!(
                message.contains("Do not run replace again")
                    && message.contains("farhelm agent delete"),
                "{message}"
            );
            assert_eq!(
                message.contains("farhelm agent sessions"),
                expected == ErrorKind::Timeout
            );
            let displayed: usize = farhelm_proto::text::shown_chars(message)
                .map(|(_, escaped)| if escaped { 10 } else { 1 })
                .sum();
            assert!(displayed < 4096);
            if host_refusal {
                assert!(message.ends_with(warning), "{message}");
                assert!(
                    message.find("Do not run replace again").unwrap()
                        < message.find("Try again").unwrap()
                );
            }
        }
        // Even a suffix that looks like a full ID belongs to the
        // approved entry. Keep both IDs ahead of any environment advice.
        let entry = "00000000-0000-0000-0000-000000000001";
        let source = farhelm_proto::SessionRef::new(entry, "old").unwrap();
        let retained = crate::client::RetainedReplacement {
            session_id: "00000000-0000-0000-0000-000000000002:x".into(),
        };
        let answer = super::retained_agent_create(&source, &retained, environment);
        let prefix = format!(
            "New session {entry}:{}. Old session {source}. ",
            retained.session_id
        );
        let advice = answer.message().strip_prefix(&prefix).unwrap();
        assert_eq!(
            advice.starts_with("Farhelm kept kept-box"),
            environment.is_some()
        );
        let error = super::unconfirmed_agent_create("entry:old", environment);
        assert_eq!(error.kind(), ErrorKind::Timeout);
        assert!(error.message().starts_with("Old session entry:old."));
        assert_eq!(error.message().contains("kept-box"), environment.is_some());
        assert!(
            error
                .message()
                .contains(farhelm_proto::AGENT_REPLACE_UNKNOWN_REMEDY)
        );
    }
}

/// The supervisor can refuse before launch or discover a new tab only on
/// the second check. Losing either response must also leave the bell enough
/// information to recover without relying on the agent to relay anything.
/// A retained replacement proves only that the host kept a second row.
/// Never recommend deleting the original on that evidence. A malformed
/// or repeated ID leaves the create unanswered (R-MBTTZ).
/// The folder identifies an untitled source in both kinds of notice, while
/// the new session keeps its empty title and inherits the group, pin and mute.
#[farhelm_testtrace::test]
async fn agent_replace_keeps_the_guard_and_saves_only_relevant_notices() {
    use farhelm_proto::notices::{LateAction, LateOutcome, NoticeContent};
    use farhelm_proto::{ControlMsg, DeleteGuard, ErrorKind};

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Ending {
        RefusedCreate,
        Retained(&'static str),
        LostCreate,
        CopyFailed,
        RefusedDelete,
        LostDelete,
        Deleted,
    }
    use Ending::*;

    for ending in [
        RefusedCreate,
        Retained("sess-2"),
        Retained("sess-1"),
        Retained("bad\nid"),
        LostCreate,
        CopyFailed,
        RefusedDelete,
        LostDelete,
        Deleted,
    ] {
        let mut source = rest_harness::session("sess-1", 100);
        source.status = farhelm_proto::SessionStatus::Exited { exit_code: Some(0) };
        source.cwd = "/work/project".into();
        let (notice_name, new_title) = if matches!(ending, RefusedDelete | Deleted) {
            source.title.clear();
            ("/work/project", "")
        } else {
            source.title = LateOperation::TITLE.into();
            (LateOperation::TITLE, "New work")
        };
        let ActionHost {
            helm,
            host,
            mut peer,
        } = ActionHost::listing(Some("local-identity"), source.clone()).await;
        allow_yolo_here(&helm.store).await;
        let key = store::SessionKey::new(host, "sess-1");
        let (claim, _) = super::route_session(&helm.state, &key).await.unwrap();
        assert!(source.agent_known_ended() && source.tabs.is_empty());
        // Check the stored values on both rows. A successful removal on
        // its own doesn't establish that the replacement inherited them.
        let carried = async |key: &store::SessionKey| {
            let keys = std::slice::from_ref(key);
            let view = helm.store.session_group_projection(keys).await.unwrap();
            let placement = view.placements[key];
            let mute = helm.store.session_mutes(keys).await.unwrap()[key];
            (placement.group, placement.pin_position, mute)
        };
        let before = if ending == Deleted {
            let group = helm
                .store
                .create_session_group("Projects".into(), vec![key.clone()])
                .await
                .unwrap();
            assert!(helm.store.set_pinned(&key, true).await.unwrap());
            let until = crate::session_mute::now_ms() + 3_600_000;
            assert_eq!(
                helm.store
                    .mute_session(&key, Some(until), None)
                    .await
                    .unwrap(),
                Some(true)
            );
            let state = carried(&key).await;
            assert_eq!(state.0, Some(group));
            assert!(state.1.is_some());
            Some(state)
        } else {
            None
        };
        let request = super::AgentReplacement {
            expected_agent_instance: source.agent_instance,
            target_incarnation: claim.incarnation,
            entry_uuid: claim.entry_uuid,
            source_title: source.title,
            launch: crate::workspace_trust::try_without_workspace_trust(source.launch.clone())
                .unwrap(),
            expected_launch: Some(source.launch),
            cwd: source.cwd,
            title: Some(new_title.into()),
            prompt: None,
            agent_wrapper_supplied: false,
            wrapper_approved: false,
        };
        let guard = DeleteGuard::NothingAlive;
        let operation = super::replace_for_agent(&helm.state, &key, guard, request);
        let serve = async {
            let ControlMsg::CreateSession {
                req_id,
                agent_replace: Some(check),
                bulk_replace: None,
                title,
                ..
            } = peer.recv().await
            else {
                panic!("expected an agent Replace preflight");
            };
            assert_eq!(title.as_deref(), Some(new_title));
            assert_eq!(check.session_id, "sess-1");
            assert_eq!(check.guard, guard);
            if ending == LostCreate {
                helm.fleet.kill_connection(host);
                return;
            }
            let refuse = |req_id| ControlMsg::Error {
                req_id,
                kind: ErrorKind::Conflict,
                message: "A tab opened.".into(),
                create_unaccepted: false,
                lasting_refusal: false,
            };
            if ending == RefusedCreate {
                peer.send(&refuse(req_id)).await;
                return;
            }
            if let Retained(id) = ending {
                peer.send(&ControlMsg::AgentReplacementRetained {
                    req_id,
                    session_id: id.into(),
                })
                .await;
                return;
            }
            if ending == CopyFailed {
                // Wait for Create so only the copy fails, not the earlier read.
                helm.store
                    .break_session_pins_table_for_test()
                    .await
                    .unwrap();
            }
            let mut session = rest_harness::session("sess-2", 101);
            session.title = new_title.into();
            session.cwd = "/work/project".into();
            helm.fleet
                .edit(host, |script| script.sessions.push(session.clone()));
            peer.send(&ControlMsg::SessionCreated { req_id, session })
                .await;
            if ending == CopyFailed {
                return;
            }
            let ControlMsg::DeleteReplacedSession {
                req_id,
                source: removal,
            } = peer.recv().await
            else {
                panic!("expected removal of the checked source")
            };
            assert_eq!(removal, check);
            match ending {
                LostDelete => helm.fleet.kill_connection(host),
                RefusedDelete => peer.send(&refuse(req_id)).await,
                Deleted => {
                    helm.fleet.edit(host, |script| {
                        script.sessions.retain(|row| row.id != "sess-1")
                    });
                    peer.send(&ControlMsg::SessionDeleted {
                        req_id,
                        archived: false,
                        notice: Some("Folder kept".into()),
                        notice_paths: vec!["/work/bar".into()],
                    })
                    .await;
                }
                _ => unreachable!(),
            }
        };
        let (answer, ()) = tokio::time::timeout(Duration::from_secs(10), async {
            tokio::join!(operation, serve)
        })
        .await
        .unwrap_or_else(|_| panic!("Replace did not settle for {ending:?}"));
        if ending == Deleted {
            let replaced = answer.unwrap();
            assert_eq!(replaced.session.id, "sess-2");
            assert_eq!(replaced.session.title, "");
            let replacement = store::SessionKey::new(host, "sess-2");
            assert_eq!(carried(&replacement).await, before.unwrap());
            assert_eq!(replaced.outcome.notice.as_deref(), Some("Folder kept"));
            assert!(replaced.outcome.notice_paths.is_empty());
            assert!(replaced.outcome.notice_id.is_none());
            saved_cleanup_id(&helm, "Folder kept", notice_name, "/work/bar").await;
            continue;
        }
        let Err(error) = answer else {
            panic!("expected Replace to fail")
        };
        let notices = helm.store.notices().await.unwrap().notices;
        if ending == RefusedCreate {
            assert!(notices.is_empty());
            assert!(error.to_string().contains("A tab opened."));
            continue;
        }
        let unanswered = matches!(ending, LostCreate | Retained("sess-1" | "bad\nid"));
        let unknown = unanswered || ending == LostDelete;
        assert_eq!(
            crate::error_kind(&error),
            if unknown {
                ErrorKind::Timeout
            } else {
                ErrorKind::Conflict
            }
        );
        let message = error.to_string();
        assert!(
            message.contains(&helm.local_session_ref("sess-1")),
            "{message}"
        );
        assert_eq!(
            message.contains(&helm.local_session_ref("sess-2")),
            !unanswered
        );
        if ending == Retained("sess-2") {
            assert!(
                message.starts_with(&format!(
                    "New session {}. Old session {}.",
                    helm.local_session_ref("sess-2"),
                    helm.local_session_ref("sess-1")
                )),
                "{message}"
            );
            assert!(message.contains("old session was left alone"), "{message}");
            assert!(message.contains("Do not run replace again"), "{message}");
            assert!(!message.contains("agent delete"), "{message}");
        }
        let [notice] = notices.as_slice() else {
            panic!("{ending:?}: {notices:?}")
        };
        let NoticeContent::LateDelete {
            detail,
            problem: Some(problem),
            ..
        } = &notice.content
        else {
            panic!("expected one Replace problem");
        };
        assert_eq!(problem.session_title, notice_name);
        assert!(problem.agent_replace);
        assert_eq!(problem.action, LateAction::Replace);
        assert_eq!(
            problem.outcome,
            if unknown {
                LateOutcome::Unconfirmed
            } else {
                LateOutcome::Failed
            }
        );
        assert!(
            !detail.contains("sess-1") && !detail.contains("sess-2"),
            "{detail}"
        );
        let reason = match ending {
            Retained("sess-2") => "Check the new session before removing either one",
            LostCreate | Retained(_) => "may have started",
            CopyFailed => "group, pin or mute",
            RefusedDelete => "A tab opened.",
            LostDelete => "confirm",
            _ => unreachable!(),
        };
        assert!(
            message.contains(reason) && detail.contains(reason),
            "{message}, {detail}"
        );
    }
}

/// A Delete exists to make the session go away, so finding it already gone is
/// not a problem to report (R-068V0).
///
/// Specified: when the supervisor answers a timed-out Delete that no such
/// session exists, the Delete ends and the feed stays empty.
#[farhelm_testtrace::test]
async fn a_late_delete_of_a_session_already_gone_adds_nothing_to_the_feed() {
    assert_late_not_found_adds_nothing("DELETE").await;
}

/// A Replace whose original is already gone when it comes to remove it did all
/// that was asked (R-WBB7X). A notice of a failure would send the user looking
/// for a session that is not there.
///
/// Specified: when the supervisor answers the removal of a timed-out Replace
/// that no such session exists, the Replace ends and the feed stays empty.
#[farhelm_testtrace::test]
async fn a_late_replace_of_a_session_gone_by_its_removal_adds_nothing_to_the_feed() {
    assert_late_not_found_adds_nothing("POST").await;
}

/// Answer the held removal of a timed-out Delete (`"DELETE"`) or Replace with
/// (`"POST"`) with not-found, wait until the operation is over, and require the
/// feed to stay empty.
async fn assert_late_not_found_adds_nothing(method: &'static str) {
    let mut late = LateOperation::begin(method).await;
    let key = store::SessionKey::new(late.host, "sess-1");
    let deleting = || late.harness.state.approvals.session_is_being_deleted(&key);
    assert!(
        deleting(),
        "premise: the operation still runs after its reply"
    );
    late.answer(|req_id| farhelm_proto::ControlMsg::Error {
        req_id,
        kind: farhelm_proto::ErrorKind::NotFound,
        message: "no such session: sess-1".into(),
        create_unaccepted: false,
        lasting_refusal: false,
    });
    let deleting = || late.harness.state.approvals.session_is_being_deleted(&key);
    tokio::time::timeout(Duration::from_secs(5), async {
        while deleting() {
            // sleep-ok: polling interval, bounded by the timeout around it.
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the supervisor's answer ends the operation");
    assert_feed_stays_empty(&late.harness, "a session already gone").await;
    late.finish().await;
}

/// A failure that arrives in time is shown where the user acted, so a notice
/// would only repeat it (R-068V0). The helm's own deadline and a supervisor's
/// timeout refusal both answer 504, so the status cannot tell them apart.
///
/// Specified: a Delete, and a Replace whose create is refused, that the
/// supervisor refuses at once answer with that refusal and leave the feed
/// empty, also when the refusal is itself a 504.
#[farhelm_testtrace::test]
async fn a_timely_delete_or_replace_failure_adds_nothing_to_the_feed() {
    use axum::http::StatusCode;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind};
    use tower::ServiceExt;

    const REASON: &str = "refused at once";
    for (method, path) in [
        ("DELETE", "/api/sessions/sess-1"),
        ("POST", "/api/sessions/sess-1/replace"),
    ] {
        for (kind, expected) in [
            (ErrorKind::Conflict, StatusCode::CONFLICT),
            (ErrorKind::Timeout, StatusCode::GATEWAY_TIMEOUT),
        ] {
            let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
            let (close_peer, close) = tokio::sync::oneshot::channel::<()>();
            let peer = tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer_side);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let (ControlMsg::DeleteSession { req_id, .. }
                | ControlMsg::CreateSession { req_id, .. }) = request
                else {
                    panic!("expected the removal or the replacement's create, got {request:?}");
                };
                writer
                    .write_control(&ControlMsg::Error {
                        req_id,
                        kind,
                        message: REASON.into(),
                        create_unaccepted: false,
                        lasting_refusal: false,
                    })
                    .await
                    .unwrap();
                let _ = close.await;
            });
            let harness = rest_harness::spliced_helm(client_side).await;
            let request = axum::http::Request::builder()
                .method(method)
                .uri(harness.local_session_uri(path))
                .header("host", "127.0.0.1:7433")
                .header("content-type", "application/json")
                .body(axum::body::Body::from("{}"))
                .unwrap();
            let response = harness.router().oneshot(request).await.unwrap();
            assert_eq!(response.status(), expected, "{method} {kind:?}");
            assert!(
                !response
                    .headers()
                    .contains_key(farhelm_proto::http::HOST_REPLY_BOUND_HEADER)
            );
            let body = axum::body::to_bytes(response.into_body(), 8 * 1024)
                .await
                .unwrap();
            let body = String::from_utf8_lossy(&body);
            assert!(
                body.contains(REASON),
                "premise: the supervisor's own refusal answered: {body}"
            );
            assert_feed_stays_empty(&harness, &format!("{method} {kind:?}")).await;
            drop(close_peer);
            peer.await.unwrap();
        }
    }
}

/// Whether a notice says "failed" or "could not be confirmed" decides whether
/// the user goes to look for a session that may be gone, so the line between
/// the two is pinned for every way a request can end (R-068V0).
///
/// Specified: only a request that went out without a usable answer is
/// unconfirmed. A refusal, a request that was never sent, and any failure of a
/// read made before the first change are not. For the Delete of a session in an
/// environment, a request that was never sent says that nothing was deleted,
/// and one that was sent never does.
#[farhelm_testtrace::test]
fn only_a_request_that_may_have_been_acted_on_is_unconfirmed() {
    use super::outcome_is_unconfirmed;
    use super::sandbox::EnvironmentUnasked;
    use crate::SupervisorTransportError as Lost;
    use anyhow::Error;

    let sent = [
        Lost::SentUnanswered,
        Lost::SentWrongReply {
            request: "DeleteSession",
            reply: "SessionRenamed",
        },
        Lost::SentInvalidReply {
            request: "CreateSession",
            reply: "SessionCreated",
            problem: "an empty id",
        },
    ];
    for lost in sent {
        let error = Error::new(lost).context("deleting");
        assert!(outcome_is_unconfirmed(&error), "{error:#}");
        let environment = Error::new(EnvironmentUnasked::after(&error));
        assert!(outcome_is_unconfirmed(&environment), "{environment:#}");
        assert!(
            !format!("{environment:#}").contains("nothing was deleted"),
            "{environment:#}"
        );
        let read = error.context(crate::agent_requests::ReadOnlyPhase("reading the session"));
        assert!(!outcome_is_unconfirmed(&read), "{read:#}");
    }

    let unsent = Error::new(Lost::NotSent);
    assert!(!outcome_is_unconfirmed(&unsent));
    let environment = Error::new(EnvironmentUnasked::after(&unsent));
    assert!(!outcome_is_unconfirmed(&environment), "{environment:#}");
    assert!(
        format!("{environment:#}").contains("so nothing was deleted"),
        "{environment:#}"
    );
    let refused = Error::new(crate::SupervisorError::helm(
        farhelm_proto::ErrorKind::Conflict,
        "refused".into(),
    ));
    assert!(!outcome_is_unconfirmed(&refused));
}

/// Fail if a notice reaches `harness`'s feed shortly after `what`. A notice is
/// written by a task that outlives the reply, so the feed being empty at the
/// reply proves nothing by itself.
async fn assert_feed_stays_empty(harness: &rest_harness::Harness, what: &str) {
    // sleep-ok: an observation window, since a notice that is never written announces nothing.
    tokio::time::sleep(Duration::from_millis(250)).await;
    let notices = harness.store.notices().await.unwrap().notices;
    assert!(notices.is_empty(), "{what}: {notices:?}");
}

/// The host may never return a session ID. The notice has to identify
/// the draft even when the folder is generated for a managed checkout.
#[farhelm_testtrace::test]
fn a_create_notice_names_the_intended_session() {
    let mut req: super::CreateReq = serde_json::from_value(serde_json::json!({
        "cwd": "/projects/folder/", "title": "launch",
        "github_checkout": {"title": "checkout", "repo": "owner/repo"}
    }))
    .unwrap();
    assert_eq!(super::create_notice_title(&req), "launch");
    req.title = Some(String::new());
    assert_eq!(super::create_notice_title(&req), "checkout");
    req.github_checkout.as_mut().unwrap().title = None;
    assert_eq!(super::create_notice_title(&req), "owner/repo");
    req.github_checkout = None;
    for (folder, name) in [
        ("/projects/folder/", "folder"),
        ("~", "~"),
        ("/", "/"),
        ("", "New session"),
    ] {
        req.cwd = folder.into();
        assert_eq!(super::create_notice_title(&req), name);
    }
}

/// Keep the same supervisor connection for repeated launches and actions.
/// Only the test releases a request, so it can put the very same answer
/// on either side of the helm's 20-second deadline.
struct ActionHost {
    helm: rest_harness::Harness,
    peer: rest_harness::FakeSupervisor,
    host: store::HostId,
}

impl ActionHost {
    /// The session title must differ both from the ID and from the requested rename.
    async fn new() -> Self {
        let mut session = rest_harness::session("sess-1", 100);
        session.title = LateOperation::TITLE.into();
        Self::listing(Some("local-identity"), session).await
    }

    /// A host identity puts the initial row in helm.db. Without one the
    /// same actions must find and update the connection's in-memory list.
    async fn listing(identity: Option<&str>, session: farhelm_proto::SessionInfo) -> Self {
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let builder = rest_harness::FleetBuilder::new()
            .await
            .local(rest_harness::HostScript {
                identity: identity.map(str::to_owned),
                sessions: vec![session],
                peer: Some(client),
                ..Default::default()
            })
            .await;
        let (helm, peer) =
            tokio::join!(builder.start(), rest_harness::FakeSupervisor::accept(peer));
        let host = rest_harness::local_id(&helm.store).await;
        helm.await_refreshed(host).await;
        Self { helm, peer, host }
    }

    /// Change the listing independently of a pending Close. Another
    /// window can have closed the same tab by the time the reply arrives.
    async fn set_tabs(&self, tabs: Vec<farhelm_proto::TabInfo>) {
        let key = store::SessionKey::new(self.host, "sess-1");
        let (claim, _) = super::route_active_session(&self.helm.state, &key)
            .await
            .unwrap();
        self.helm
            .manager
            .edit_session(&claim, &key.session_id, |row| {
                row.tabs.clone_from(&tabs);
            })
            .await
            .unwrap();
        assert_eq!(
            listed_session(&self.helm, LateOperation::TITLE).await.tabs,
            tabs
        );
    }

    /// Return only once the supervisor has the mutation. Otherwise closing
    /// the connection could test a refusal before dispatch instead.
    async fn start(
        &mut self,
        verb: &str,
    ) -> (u64, tokio::task::JoinHandle<axum::response::Response>) {
        use farhelm_proto::ControlMsg;
        use tower::ServiceExt;

        let path = match verb {
            "create" => "/api/sessions".to_owned(),
            "restart with" => self.helm.local_session_uri("/api/sessions/sess-1/restart"),
            "open tab" => self.helm.local_session_uri("/api/sessions/sess-1/tabs"),
            "close tab" => self
                .helm
                .local_session_uri("/api/sessions/sess-1/tabs/tab-1"),
            _ => self
                .helm
                .local_session_uri(&format!("/api/sessions/sess-1/{verb}")),
        };
        let body = match verb {
            "create" => {
                r#"{"cwd":"/project","title":"New work","command":{"command":"sh","yolo":false}}"#
            }
            "restart with" => r#"{"with_command":{"command":"sh","yolo":false}}"#,
            "rename" => r#"{"title":"renamed"}"#,
            _ => "{}",
        };
        let request = if verb == "close tab" {
            axum::http::Request::delete(path)
        } else {
            axum::http::Request::post(path)
        }
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(body))
        .unwrap();
        let router = self.helm.router();
        let mut call = tokio::spawn(async move { router.oneshot(request).await.unwrap() });
        let request = tokio::select! {
            early = &mut call => panic!("{verb} answered before dispatch: {early:?}"),
            request = self.peer.recv() => request,
        };
        let id = match (verb, request) {
            ("create", ControlMsg::CreateSession { req_id, .. })
            | ("open tab", ControlMsg::OpenTab { req_id, .. })
            | ("close tab", ControlMsg::CloseTab { req_id, .. })
            | ("stop", ControlMsg::StopSession { req_id, .. })
            | (
                "restart",
                ControlMsg::RestartSession {
                    req_id, with: None, ..
                },
            )
            | (
                "restart with",
                ControlMsg::RestartSession {
                    req_id,
                    with: Some(_),
                    ..
                },
            )
            | ("rename", ControlMsg::RenameSession { req_id, .. }) => req_id,
            (_, request) => panic!("expected {verb}, got {request:?}"),
        };
        (id, call)
    }

    /// Wait out the reply before allowing the host to finish. Resume real
    /// time for the database and feed work after the deadline.
    async fn late(&mut self, verb: &str, disconnect: bool) -> u64 {
        tokio::time::pause();
        let (id, call) = self.start(verb).await;
        if disconnect {
            // A window reset drops the router future. Pass the deadline
            // only after that future has actually been dropped (R-2N7QS).
            call.abort();
            assert!(call.await.is_err_and(|e| e.is_cancelled()));
            // sleep-ok: virtual time, so the helm's earlier deadline fires first.
            tokio::time::sleep(super::HOST_REPLY_BOUND + Duration::from_secs(1)).await;
            tokio::time::resume();
            return id;
        }
        let response = rest_harness::within_reply_bound(call).await.unwrap();
        tokio::time::resume();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::GATEWAY_TIMEOUT,
            "{verb}"
        );
        assert_eq!(
            response.headers()[farhelm_proto::http::HOST_REPLY_BOUND_HEADER],
            farhelm_proto::http::HOST_REPLY_BOUND
        );
        assert!(
            !response
                .headers()
                .contains_key(farhelm_proto::http::RESTART_OUTCOME_HEADER)
        );
        let bytes = axum::body::to_bytes(response.into_body(), 8192)
            .await
            .unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            text.contains("still waiting") && text.contains("Notifications"),
            "{verb}: {text}"
        );
        id
    }
}

/// Once a reply has timed out, the bell is the only way to tell a refusal
/// from a request that may have succeeded. Neither can advance the row's
/// success number. Two identical creates must leave two distinct entries,
/// including the one whose window disconnected before the deadline. Both
/// tab routes must also retain a refusal after losing their caller. A
/// Close notice needs the name shown at dispatch, even when the tab
/// has since disappeared. Keep its ID for matching the waiting line
/// without printing it in the notice.
#[farhelm_testtrace::test]
async fn late_session_problems_distinguish_a_refusal_from_a_lost_answer() {
    use farhelm_proto::notices::{LateAction, LateOutcome, NoticeContent};
    use farhelm_proto::{ControlMsg, ErrorKind};
    for (verb, action) in [
        ("stop", LateAction::Stop),
        ("restart", LateAction::Restart),
        ("restart with", LateAction::Restart),
        ("rename", LateAction::Rename),
        ("create", LateAction::Create),
        ("open tab", LateAction::OpenTab),
        ("close tab", LateAction::CloseTab),
    ] {
        let mut fixture = ActionHost::new().await;
        let create = action == LateAction::Create;
        let close = action == LateAction::CloseTab;
        if close {
            // The older tab owns 7. The target shows 3 because another
            // tab already owns 2, so neither its stored number nor its
            // position alone would identify it in the strip.
            fixture
                .set_tabs(
                    [("older", 7), ("tab-1", 7), ("last", 2)]
                        .into_iter()
                        .map(|(id, n)| farhelm_proto::TabInfo {
                            id: id.into(),
                            number: Some(n),
                        })
                        .collect(),
                )
                .await;
        }
        // A missing tab already satisfies a close. Use a refusal that
        // leaves the shell running to exercise the failure path instead.
        let (kind, reason) = if close {
            (ErrorKind::Conflict, "shell still running")
        } else {
            (ErrorKind::NotFound, "target disappeared")
        };
        let failures = if create { 2 } else { 1 };
        for attempt in 0..=failures {
            let lost = attempt == failures;
            let disconnect = (create && attempt == 1)
                || (!lost && matches!(action, LateAction::OpenTab | LateAction::CloseTab));
            let req_id = fixture.late(verb, disconnect).await;
            if close && !lost {
                fixture.set_tabs(Vec::new()).await;
            }
            let h = &fixture.helm;
            let mut events = h.manager.events().subscribe();
            let previous = h.store.notices().await.unwrap().notices;
            assert_eq!(previous.len(), attempt);
            if lost {
                h.fleet.kill_connection(fixture.host);
            } else {
                fixture
                    .peer
                    .send(&ControlMsg::Error {
                        req_id,
                        kind,
                        message: reason.into(),
                        create_unaccepted: false,
                        lasting_refusal: false,
                    })
                    .await;
            }
            let notice = tokio::time::timeout(Duration::from_secs(5), async {
                loop {
                    events.changed().await.unwrap();
                    let mut notices = h.store.notices().await.unwrap().notices;
                    if let Some(index) = notices
                        .iter()
                        .position(|n| previous.iter().all(|old| old.id != n.id))
                    {
                        let notice = notices.remove(index);
                        assert_eq!(notices, if create { previous } else { vec![] });
                        break notice;
                    }
                }
            })
            .await
            .unwrap_or_else(|_| panic!("{verb}: no fresh notice after attempt {attempt}"));
            assert_eq!(notice.host, Some(fixture.host));
            assert!(!notice.read && !notice.resolved);
            let NoticeContent::LateDelete {
                detail,
                problem: Some(problem),
                ..
            } = notice.content
            else {
                panic!("{verb}: {notice:?}");
            };
            assert_eq!(problem.action, action);
            assert_eq!(problem.tab_id.as_deref(), close.then_some("tab-1"));
            if close {
                let expected = if lost {
                    "Problem closing a terminal tab: "
                } else {
                    "Problem closing Terminal 3: "
                };
                assert!(detail.starts_with(expected), "{detail}");
                assert!(!detail.contains("tab-1"), "{detail}");
            }
            assert_eq!(
                problem.session_id,
                (!create).then(|| h.local_session_ref("sess-1"))
            );
            assert_eq!(
                problem.session_title,
                if create {
                    "New work"
                } else {
                    LateOperation::TITLE
                }
            );
            if lost {
                assert_eq!(problem.outcome, LateOutcome::Unconfirmed);
                assert!(
                    detail.contains("connection closed after the request was sent"),
                    "{verb}: {detail}"
                );
                if create {
                    assert!(
                        detail.contains("Check the session list before launching again"),
                        "{detail}"
                    );
                }
            } else {
                assert_eq!(problem.outcome, LateOutcome::Failed);
                assert!(detail.contains(reason), "{verb}: {detail}");
            }
            assert!(
                h.manager
                    .late_successes
                    .get(&store::SessionKey::new(fixture.host, "sess-1"))
                    .is_empty()
            );
        }
    }
}

/// A supervisor can report its own timeout, even quoting the marker.
/// Only the helm's deadline justifies a waiting line and a later notice.
/// Only a dropped Restart gets the early unconfirmed marker (R-JEEEJ).
#[farhelm_testtrace::test]
async fn timely_session_problems_stay_in_the_reply() {
    use axum::http::StatusCode;
    use farhelm_proto::http::{RESTART_OUTCOME_HEADER, RESTART_UNCONFIRMED};
    use farhelm_proto::{ControlMsg, ErrorKind};
    for verb in [
        "stop",
        "restart",
        "restart with",
        "rename",
        "create",
        "open tab",
        "close tab",
    ] {
        let mut fixture = ActionHost::new().await;
        for lost in [false, true] {
            let (req_id, call) = fixture.start(verb).await;
            if lost {
                fixture.helm.fleet.kill_connection(fixture.host);
            } else {
                fixture
                    .peer
                    .send(&ControlMsg::Error {
                        req_id,
                        kind: ErrorKind::Timeout,
                        message: farhelm_proto::http::HOST_REPLY_BOUND.into(),
                        create_unaccepted: false,
                        lasting_refusal: false,
                    })
                    .await;
            }
            let response = call.await.unwrap();
            let expected = if lost && verb != "create" {
                StatusCode::INTERNAL_SERVER_ERROR
            } else {
                StatusCode::GATEWAY_TIMEOUT
            };
            assert_eq!(response.status(), expected, "{verb}");
            assert!(
                !response
                    .headers()
                    .contains_key(farhelm_proto::http::HOST_REPLY_BOUND_HEADER)
            );
            if lost && matches!(verb, "restart" | "restart with") {
                assert_eq!(
                    response.headers()[RESTART_OUTCOME_HEADER],
                    RESTART_UNCONFIRMED
                );
                let body = axum::body::to_bytes(response.into_body(), 8192)
                    .await
                    .unwrap();
                assert_eq!(
                    body.as_ref(),
                    b"The agent may already have restarted. Check the session once its host is connected. \
                      The host didn't confirm the restart: the supervisor connection closed after the request was sent"
                );
            } else {
                assert!(!response.headers().contains_key(RESTART_OUTCOME_HEADER));
            }
        }
        assert_feed_stays_empty(&fixture.helm, verb).await;
    }
}

/// A reply for another action or session leaves either Restart uncertain
/// (R-N3XXK). A supervisor that refuses with that very same status and
/// message must never be able to set the marker (R-YFS7C).
#[farhelm_testtrace::test]
async fn only_a_dispatched_restart_without_a_usable_reply_is_unconfirmed() {
    use axum::http::StatusCode;
    use farhelm_proto::http::{
        HOST_REPLY_BOUND_HEADER, RESTART_OUTCOME_HEADER, RESTART_UNCONFIRMED,
    };
    use farhelm_proto::{ControlMsg, ErrorKind};

    for verb in ["restart", "restart with"] {
        let mut fixture = ActionHost::new().await;
        for wrong_session in [false, true] {
            let (req_id, call) = fixture.start(verb).await;
            let reply = if wrong_session {
                ControlMsg::SessionRestarted {
                    req_id,
                    session: rest_harness::session("other", 100),
                }
            } else {
                ControlMsg::SessionRenamed {
                    req_id,
                    session: rest_harness::session("sess-1", 100),
                }
            };
            fixture.peer.send(&reply).await;
            let response = call.await.unwrap();
            assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(
                response.headers()[RESTART_OUTCOME_HEADER],
                RESTART_UNCONFIRMED
            );
            assert!(!response.headers().contains_key(HOST_REPLY_BOUND_HEADER));
            let body = axum::body::to_bytes(response.into_body(), 8192)
                .await
                .unwrap();
            let message = String::from_utf8(body.to_vec()).unwrap();
            assert!(message.starts_with(
                "The agent may already have restarted. Check the session once its host is connected."
            ), "{verb}: {message}");
            let reason = if wrong_session {
                "different session"
            } else {
                "SessionRenamed"
            };
            assert!(message.contains(reason), "{verb}: {message}");

            let (req_id, call) = fixture.start(verb).await;
            fixture
                .peer
                .send(&ControlMsg::Error {
                    req_id,
                    kind: ErrorKind::Internal,
                    message: message.clone(),
                    create_unaccepted: false,
                    lasting_refusal: false,
                })
                .await;
            let refusal = call.await.unwrap();
            assert_eq!(refusal.status(), StatusCode::INTERNAL_SERVER_ERROR);
            assert!(!refusal.headers().contains_key(RESTART_OUTCOME_HEADER));
            let body = axum::body::to_bytes(refusal.into_body(), 8192)
                .await
                .unwrap();
            assert_eq!(body.as_ref(), message.as_bytes());
        }
        assert_feed_stays_empty(&fixture.helm, verb).await;
    }
}

/// A closed writer cannot leave a Restart in doubt. A bare transport error
/// must not make the HTTP layer infer which operation lost its answer
/// (R-JEEEJ). Restart reads cached state before dispatch, so this test
/// does not exercise a failed remote read.
#[test]
fn an_unsent_restart_and_a_bare_transport_error_have_no_restart_marker() {
    use crate::SupervisorTransportError as Lost;
    use farhelm_proto::http::RESTART_OUTCOME_HEADER;

    for error in [
        super::mark_unanswered_restart(Lost::NotSent.into()),
        anyhow::Error::new(Lost::SentUnanswered),
    ] {
        let response = crate::http_error(error);
        assert_eq!(
            response.status(),
            axum::http::StatusCode::INTERNAL_SERVER_ERROR
        );
        assert!(!response.headers().contains_key(RESTART_OUTCOME_HEADER));
    }
}

/// The mutation can wake the feed for the cache update before the late
/// success is recorded. Keep watching until the number itself advances.
async fn await_late_success(
    h: &rest_harness::Harness,
    host: store::HostId,
    action: farhelm_proto::notices::LateAction,
    previous: u64,
) -> u64 {
    let mut events = h.manager.events().subscribe();
    let key = store::SessionKey::new(host, "sess-1");
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Some(&value) = h.manager.late_successes.get(&key).get(&action)
                && value > previous
            {
                return value;
            }
            events.changed().await.unwrap();
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{action:?} did not advance past {previous}"))
}

/// Start from a launch that cannot explain a warning on its own. This
/// lets each case identify the observation or launch change that did.
fn guarded_rename_target(harness: farhelm_proto::LaunchHarness) -> farhelm_proto::SessionInfo {
    let mut session = rest_harness::session("sess-1", 100);
    session.launch_order = farhelm_proto::LaunchOrder::Known(1);
    session.launch = crate::launches::compile(
        serde_json::from_value(serde_json::json!({
            "harness": harness, "permissions": "guarded"
        }))
        .unwrap(),
    )
    .unwrap();
    session.agent_kind = session.launch.agent_kind();
    session.invocation = session.launch.display_command();
    session.status = farhelm_proto::SessionStatus::Idle;
    assert_eq!(session.launch.yolo(), Some(false));
    session
}

/// Delete and Replace still need their extra question after Rename. The
/// supervisor can have sampled even a definite status before the listing
/// that told the helm it had lost track of the run (R-PR742).
#[farhelm_testtrace::test]
async fn rename_keeps_status_loss_recorded_while_the_reply_was_in_flight() {
    use farhelm_proto::{ControlMsg, SessionStatus, notices::LateAction};

    for identity in [Some("local-identity"), None] {
        for status in [
            SessionStatus::Idle,
            SessionStatus::Running,
            SessionStatus::Unknown,
        ] {
            let mut session = guarded_rename_target(farhelm_proto::LaunchHarness::Claude);
            session.title = LateOperation::TITLE.into();
            let mut fixture = ActionHost::listing(identity, session.clone()).await;
            let req_id = fixture.late("rename", false).await;
            let h = &fixture.helm;
            let host = fixture.host;
            assert_eq!(
                h.store
                    .cached_session(host, "sess-1")
                    .await
                    .unwrap()
                    .is_some(),
                identity.is_some()
            );
            let mut events = h.manager.events().subscribe();
            h.fleet.edit(host, |script| {
                let row = &mut script.sessions[0];
                row.status = SessionStatus::Unknown;
                row.unknown_authoritative = true;
                row.background_work_unknown = true;
                row.screen_yolo = true;
                row.last_activity_at = 300;
                row.last_work_started_at = 200;
            });
            h.manager.refresh_now(host);
            // Only a published listing counts. Observing the request would
            // let Rename win the race and invalidate the listing instead.
            tokio::time::timeout(Duration::from_secs(5), async {
                while !listed_session(h, LateOperation::TITLE)
                    .await
                    .unknown_authoritative
                {
                    events.changed().await.unwrap();
                }
            })
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "loss never published for {identity:?}: {:?}",
                    h.manager.state(host)
                )
            });

            let _held = h.fleet.hold_next_list(host);
            session.title = "renamed".into();
            session.restart_settling = status == SessionStatus::Running;
            session.status = status.clone();
            fixture
                .peer
                .send(&ControlMsg::SessionRenamed { req_id, session })
                .await;
            await_late_success(h, host, LateAction::Rename, 0).await;
            let row = listed_session(h, "renamed").await;
            assert_eq!(row.id, h.local_session_ref("sess-1"));
            assert_eq!(
                row.status,
                SessionStatus::Unknown,
                "{identity:?}, {status:?}"
            );
            assert!(row.unknown_authoritative);
            assert!(!row.restart_settling);
            assert!(row.background_work_unknown);
            assert!(row.screen_yolo);
            assert!(row.permission_summary.is_none());
            assert_eq!((row.last_activity_at, row.last_work_started_at), (300, 200));
        }
    }
}

/// A restored supervisor can report lost status under an older launch number.
/// Hold the next list so both caches must expose the loss to Delete
/// (R-CR7XB) from the Rename reply alone.
#[farhelm_testtrace::test]
async fn an_older_rename_can_still_report_authoritative_loss() {
    use farhelm_proto::{ControlMsg, LaunchHarness, LaunchOrder, SessionStatus};

    for identity in [Some("local-identity"), None] {
        let mut cached = guarded_rename_target(LaunchHarness::Claude);
        cached.launch_order = LaunchOrder::Known(2);
        cached.screen_yolo = true;
        cached.last_activity_at = 300;
        cached.last_work_started_at = 200;
        let mut fixture = ActionHost::listing(identity, cached.clone()).await;
        let before = listed_session(&fixture.helm, "sess-1").await;
        assert_eq!(before.status, SessionStatus::Idle);
        assert_eq!(before.launch_order, LaunchOrder::Known(2));
        assert!(before.screen_yolo);

        let _held = fixture.helm.fleet.hold_next_list(fixture.host);
        let (req_id, call) = fixture.start("rename").await;
        let mut session = guarded_rename_target(LaunchHarness::Claude);
        session.title = "renamed".into();
        session.status = SessionStatus::Unknown;
        session.unknown_authoritative = true;
        session.background_work_unknown = true;
        session.last_activity_at = 250;
        session.last_work_started_at = 400;
        fixture
            .peer
            .send(&ControlMsg::SessionRenamed { req_id, session })
            .await;
        assert_eq!(call.await.unwrap().status(), axum::http::StatusCode::OK);
        let row = listed_session(&fixture.helm, "renamed").await;
        assert_eq!(row.status, SessionStatus::Unknown);
        assert!(row.unknown_authoritative && row.background_work_unknown);
        assert!(row.screen_yolo);
        assert_eq!(row.launch_order, LaunchOrder::Known(2));
        assert_eq!((row.last_activity_at, row.last_work_started_at), (300, 400));
    }
}

/// A timely Rename can also race a permission change. Neither a pending
/// elevation nor an observed bypass can turn green in the merged list,
/// whichever reply carried the warning. A real Restart starts a new run.
#[farhelm_testtrace::test]
async fn rename_keeps_permission_warnings_from_either_side_until_restart() {
    use farhelm_proto::{ControlMsg, SessionStatus, direct_agent::permissions::*};

    let mut guarded = guarded_rename_target(farhelm_proto::LaunchHarness::AntigravityAcp);
    guarded.permission_summary = Some(PermissionSummary {
        risk: PermissionRisk::Restricted,
        source: PermissionEvidence::Reported,
        ..Default::default()
    });
    assert!(
        guarded
            .permission_summary
            .unwrap()
            .guarded(guarded.launch.yolo() != Some(false))
    );

    for identity in [Some("local-identity"), None] {
        for (warning_in_reply, observed) in
            [(false, false), (false, true), (true, false), (true, true)]
        {
            let mut warning = guarded.clone();
            let summary = warning.permission_summary.as_mut().unwrap();
            summary.pending_elevation = !observed;
            summary.observed_unrestricted = observed;
            if warning_in_reply && observed {
                // A newly reported loss must also replace a cached Idle.
                warning.status = SessionStatus::Unknown;
                warning.unknown_authoritative = true;
            }
            let (cached, reply) = if warning_in_reply {
                (&guarded, &warning)
            } else {
                (&warning, &guarded)
            };
            let mut fixture = ActionHost::listing(identity, cached.clone()).await;
            let before = listed_session(&fixture.helm, "sess-1").await;
            assert_eq!(before.permission_summary, cached.permission_summary);
            assert_eq!(before.status, SessionStatus::Idle);
            // Keep the next listing out of both assertions so only the
            // respective action replies can account for the recorded rows.
            let _held = fixture.helm.fleet.hold_next_list(fixture.host);
            let (req_id, call) = fixture.start("rename").await;
            let mut session = reply.clone();
            session.title = "renamed".into();
            fixture
                .peer
                .send(&ControlMsg::SessionRenamed { req_id, session })
                .await;
            assert_eq!(call.await.unwrap().status(), axum::http::StatusCode::OK);
            let row = listed_session(&fixture.helm, "renamed").await;
            assert_eq!(row.status, warning.status);
            assert_eq!(row.unknown_authoritative, warning.unknown_authoritative);
            assert_eq!(row.launch, guarded.launch);
            let evidence = row.permission_summary.unwrap();
            assert_eq!(evidence.pending_elevation, !observed);
            assert_eq!(evidence.observed_unrestricted, observed);
            assert!(!evidence.guarded(false));

            let (req_id, call) = fixture.start("restart").await;
            let mut session = guarded.clone();
            session.launch_order = farhelm_proto::LaunchOrder::Known(2);
            session.title = "renamed".into();
            fixture
                .peer
                .send(&ControlMsg::SessionRestarted { req_id, session })
                .await;
            assert_eq!(call.await.unwrap().status(), axum::http::StatusCode::OK);
            let row = listed_session(&fixture.helm, "renamed").await;
            assert_eq!(row.status, SessionStatus::Idle);
            assert!(!row.unknown_authoritative);
            assert_eq!(row.permission_summary, guarded.permission_summary);
        }
    }
}

/// A Restart with can change the launch while the helm still awaits a
/// Rename reply. A terminal launched YOLO needs no screen observation to
/// warn, so keeping the screen latch alone would lose this warning.
#[farhelm_testtrace::test]
async fn a_late_rename_keeps_the_launch_from_restart_with() {
    use farhelm_proto::{ControlMsg, SessionStatus, notices::LateAction};

    for identity in [Some("local-identity"), None] {
        for yolo in [true, false] {
            let mut old = guarded_rename_target(farhelm_proto::LaunchHarness::Claude);
            if !yolo {
                old.launch = crate::launches::compile(
                    serde_json::from_value(serde_json::json!({
                        "harness":"claude", "permissions":"yolo"
                    }))
                    .unwrap(),
                )
                .unwrap();
                old.invocation = old.launch.display_command();
            }
            let mut fixture = ActionHost::listing(identity, old.clone()).await;
            let rename_id = fixture.late("rename", false).await;
            let h = &fixture.helm;
            let _held = h.fleet.hold_next_list(fixture.host);
            let uri = h.local_session_uri("/api/sessions/sess-1/restart");
            let restart = post_text(
                h,
                &uri,
                serde_json::json!({
                    "with": {"harness": "claude", "permissions": if yolo {"yolo"} else {"guarded"}, "model":"sonnet"}, "confirm_yolo": yolo
                }),
            );
            tokio::pin!(restart);
            let request = tokio::select! {
                early = &mut restart => panic!("Restart refused before dispatch: {early:?}"),
                request = fixture.peer.recv() => request,
            };
            let ControlMsg::RestartSession {
                req_id,
                with: Some(launch),
                ..
            } = request
            else {
                panic!("expected Restart with, got {request:?}");
            };
            let mut session = old.clone();
            session.launch_order = farhelm_proto::LaunchOrder::Known(2);
            session.launch = launch.clone();
            session.invocation = launch.display_command();
            session.status = SessionStatus::Unknown;
            fixture
                .peer
                .send(&ControlMsg::SessionRestarted { req_id, session })
                .await;
            let (status, body) = restart.await;
            assert_eq!(status, axum::http::StatusCode::OK, "{body}");
            assert_eq!(listed_session(h, "sess-1").await.launch.yolo(), Some(yolo));

            old.title = "renamed".into();
            fixture
                .peer
                .send(&ControlMsg::SessionRenamed {
                    req_id: rename_id,
                    session: old,
                })
                .await;
            await_late_success(h, fixture.host, LateAction::Rename, 0).await;
            let row = listed_session(h, "renamed").await;
            assert_eq!(row.launch, launch);
            assert_eq!(row.invocation, launch.display_command());
            assert_eq!(row.launch_order, farhelm_proto::LaunchOrder::Known(2));
            assert!(!row.screen_yolo);
            assert!(row.permission_summary.is_none());
        }
    }
}

/// Once a permission write reaches the host, losing the window must
/// neither free the activity guard early nor drop the warning. A listing
/// already in flight cannot undo the warning and the late reply cannot
/// roll back a concurrent tab change.
#[farhelm_testtrace::test]
async fn a_late_permission_reply_survives_an_older_refresh() {
    use farhelm_proto::{ControlMsg, TabInfo, direct_agent::permissions::*};
    use tower::ServiceExt;

    let mut fixture = ActionHost::new().await;
    let h = &fixture.helm;
    let host = fixture.host;
    let before = h.fleet.host_requests(host);
    let stale = h.fleet.hold_next_list(host);
    h.manager.refresh_now(host);
    h.fleet.await_host_requests(host, before + 1).await;
    let _next = h.fleet.hold_next_list(host);
    let binding = PermissionBinding {
        viewer: [1; 16],
        run: [2; 16],
        conversation: 1,
        revision: 7,
    };
    let change = PermissionChange {
        request: [3; 16],
        binding,
        target: PermissionTarget::Choose("full".into()),
    };
    let path = h.local_session_uri("/api/sessions/sess-1/permissions");
    let request = axum::http::Request::post(path)
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(serde_json::to_vec(&change).unwrap()))
        .unwrap();
    let router = h.router();
    let mut call = tokio::spawn(async move { router.oneshot(request).await.unwrap() });
    let read = tokio::select! {
        early = &mut call => panic!("permission preflight refused: {early:?}"),
        request = fixture.peer.recv() => request,
    };
    let ControlMsg::ReadPermissionOffer {
        req_id,
        binding: seen,
        session_id,
    } = read
    else {
        panic!("expected an offer read, got {read:?}");
    };
    assert_eq!(seen, binding);
    assert_eq!(session_id, "sess-1");
    fixture
        .peer
        .send(&ControlMsg::PermissionOffered {
            req_id,
            offer: Box::new(PermissionOffer {
                binding: Some(binding),
                scope: PermissionScope::NextTurn,
                choices: vec![PermissionChoice {
                    id: "full".into(),
                    name: "Full access".into(),
                    explanation: None,
                    risk: PermissionRisk::Unrestricted,
                }],
                current: None,
                pending: None,
                summary: Default::default(),

                restore_on_clear: None,
                clear_unavailable: None,
                unavailable: None,
            }),
        })
        .await;
    let write = tokio::select! {
        early = &mut call => panic!("permission write refused: {early:?}"),
        request = fixture.peer.recv() => request,
    };
    let ControlMsg::ChangePermission {
        req_id,
        change: sent,
        session_id,
    } = write
    else {
        panic!("expected a permission write, got {write:?}");
    };
    assert_eq!(sent, change);
    assert_eq!(session_id, "sess-1");
    call.abort();
    assert!(call.await.is_err_and(|error| error.is_cancelled()));
    fixture
        .set_tabs(vec![TabInfo {
            id: "new".into(),
            number: None,
        }])
        .await;
    let running = || h.manager.activity().snapshot(host).in_flight;
    assert_eq!(running(), 1);
    let mut events = h.manager.events().subscribe();
    let mut session = rest_harness::session("sess-1", 100);
    session.permission_summary = Some(PermissionSummary {
        launch_bypass: true,
        pending_elevation: true,
        ..Default::default()
    });
    fixture
        .peer
        .send(&ControlMsg::PermissionRecorded {
            req_id,
            request: change.request,
            session,
        })
        .await;
    tokio::time::timeout(Duration::from_secs(5), async {
        while running() != 0 {
            events.changed().await.unwrap();
        }
    })
    .await
    .unwrap_or_else(|_| panic!("permission reply pending with {} mutations", running()));
    stale.send(()).expect("the stale listing is held");
    h.fleet.await_host_requests(host, before + 2).await;
    let row = listed_session(h, LateOperation::TITLE).await;
    assert!(row.permission_summary.unwrap().pending_elevation);
    assert!(row.permission_summary.unwrap().launch_bypass);
    assert_eq!(row.tabs[0].id, "new");
}

/// A `/clear` that restores permissions doesn't travel through the terminal
/// stream. It must still clear the blocked mark as an ordinary `/clear`
/// does, while a permission choice must leave the mark alone (R-X79PX).
/// Refuse both at the preflight so the listing can't clear the mark.
#[farhelm_testtrace::test]
async fn only_a_restoring_clear_counts_as_attention_on_the_permission_route() {
    use farhelm_proto::{ControlMsg, ErrorKind, direct_agent::permissions::*};
    use tower::ServiceExt;

    let mut fixture = ActionHost::new().await;
    let key = store::SessionKey::new(fixture.host, "sess-1");
    let keys = [key.clone()];
    let mut events = fixture.helm.manager.events().subscribe();
    assert!(
        fixture
            .helm
            .store
            .mark_blocked(&key)
            .await
            .unwrap()
            .newly_blocked
    );
    for target in [
        PermissionTarget::Choose("full".into()),
        PermissionTarget::RestoreOnClear,
    ] {
        let restores = target == PermissionTarget::RestoreOnClear;
        let change = PermissionChange {
            request: [3; 16],
            binding: PermissionBinding {
                viewer: [1; 16],
                run: [2; 16],
                conversation: 1,
                revision: 7,
            },
            target,
        };
        let request = axum::http::Request::post(
            fixture
                .helm
                .local_session_uri("/api/sessions/sess-1/permissions"),
        )
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(serde_json::to_vec(&change).unwrap()))
        .unwrap();
        let router = fixture.helm.router();
        let call = tokio::spawn(async move { router.oneshot(request).await.unwrap() });
        let ControlMsg::ReadPermissionOffer { req_id, .. } = fixture.peer.recv().await else {
            panic!("the helm reads the offer first");
        };
        if !restores {
            // A counted input claims its clear before the request goes out.
            // Without a claim there is nothing left to wait for.
            assert!(fixture.helm.state.attention.idle(&key));
        }
        fixture
            .peer
            .send(&ControlMsg::Error {
                req_id,
                kind: ErrorKind::Conflict,
                message: "changed".into(),
                create_unaccepted: false,
                lasting_refusal: false,
            })
            .await;
        assert!(!call.await.unwrap().status().is_success());
        let blocked = || async {
            !fixture
                .helm
                .store
                .blocked_sessions(&keys)
                .await
                .unwrap()
                .is_empty()
        };
        if restores {
            tokio::time::timeout(Duration::from_secs(5), async {
                while blocked().await {
                    events.changed().await.unwrap();
                }
            })
            .await
            .expect("a restoring clear clears the mark");
        } else {
            assert!(blocked().await, "a choice leaves the mark");
        }
    }
}

/// After a disconnect there is no caller left to receive the new tab's
/// ID. The next window must still find the tab in the list, and the
/// session must record the same late success as for a connected caller.
#[farhelm_testtrace::test]
async fn a_late_open_after_disconnect_lists_the_tab_and_advances_its_number() {
    use farhelm_proto::{ControlMsg, TabInfo, notices::LateAction};
    let mut fixture = ActionHost::new().await;
    let req_id = fixture.late("open tab", true).await;
    let h = &fixture.helm;
    let key = store::SessionKey::new(fixture.host, "sess-1");
    // Hold back the fixture's unchanged listing. Only the reply can
    // supply the new tab, and a later refresh could overwrite it.
    let _held = h.fleet.hold_next_list(fixture.host);
    assert!(listed(h, LateOperation::TITLE).await.1.is_empty());
    assert!(h.manager.late_successes.get(&key).is_empty());
    fixture
        .peer
        .send(&ControlMsg::TabOpened {
            req_id,
            tab: TabInfo {
                id: "opened".into(),
                number: None,
            },
        })
        .await;
    let number = await_late_success(h, fixture.host, LateAction::OpenTab, 0).await;
    assert_eq!(
        h.manager.late_successes.get(&key),
        [(LateAction::OpenTab, number)].into()
    );
    assert_eq!(listed(h, LateOperation::TITLE).await.1, ["opened"]);
    assert!(h.store.notices().await.unwrap().notices.is_empty());
}

/// A tab that disappeared before Close reached it needs no notice
/// (R-W9PAV). Wait for the helm to process the host's answer first.
#[farhelm_testtrace::test]
async fn a_late_close_of_an_absent_tab_adds_no_notice() {
    use farhelm_proto::{ControlMsg, ErrorKind};
    let mut fixture = ActionHost::new().await;
    let req_id = fixture.late("close tab", false).await;
    let h = &fixture.helm;
    let running = || h.manager.activity().snapshot(fixture.host).in_flight;
    assert_eq!(running(), 1);
    let mut events = h.manager.events().subscribe();
    fixture
        .peer
        .send(&ControlMsg::Error {
            req_id,
            kind: ErrorKind::NotFound,
            message: "tab already gone".into(),
            create_unaccepted: false,
            lasting_refusal: false,
        })
        .await;
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            events.changed().await.unwrap();
            if running() == 0 {
                break;
            }
        }
    })
    .await
    .unwrap_or_else(|_| {
        panic!(
            "no wake after Close, {} operations still running",
            running()
        )
    });
    assert_feed_stays_empty(h, "tab already gone").await;
    assert!(
        h.manager
            .late_successes
            .get(&store::SessionKey::new(fixture.host, "sess-1"))
            .is_empty()
    );
}

/// Live-to-live Restart and a same-title Rename give the app no other way
/// to know they worked. A timely success or another action must leave the
/// number alone, even when a previous attempt already set it.
#[farhelm_testtrace::test]
async fn only_the_action_that_succeeded_late_advances() {
    use farhelm_proto::{ControlMsg, notices::LateAction};
    let mut fixture = ActionHost::new().await;
    let key = store::SessionKey::new(fixture.host, "sess-1");
    let mut expected = std::collections::BTreeMap::new();
    for (verb, action) in [
        ("restart", LateAction::Restart),
        ("restart with", LateAction::Restart),
        ("rename", LateAction::Rename),
        ("stop", LateAction::Stop),
    ] {
        for late in [true, false, true] {
            let (req_id, call) = if late {
                (fixture.late(verb, false).await, None)
            } else {
                let (id, call) = fixture.start(verb).await;
                (id, Some(call))
            };
            let h = &fixture.helm;
            assert_eq!(h.manager.late_successes.get(&key), expected);
            let mut session = rest_harness::session("sess-1", 100);
            session.title = if action == LateAction::Restart {
                LateOperation::TITLE
            } else {
                "renamed"
            }
            .into();
            fixture
                .peer
                .send(&match action {
                    LateAction::Restart => ControlMsg::SessionRestarted { req_id, session },
                    LateAction::Rename => ControlMsg::SessionRenamed { req_id, session },
                    LateAction::Stop => ControlMsg::SessionStopped {
                        agent_instance: None,
                        req_id,
                        notice: None,
                    },
                    _ => unreachable!(),
                })
                .await;
            if let Some(call) = call {
                assert_eq!(call.await.unwrap().status(), axum::http::StatusCode::OK);
            } else {
                let value = await_late_success(
                    h,
                    fixture.host,
                    action,
                    expected.get(&action).copied().unwrap_or_default(),
                )
                .await;
                expected.insert(action, value);
            }
            assert_eq!(h.manager.late_successes.get(&key), expected);
        }
    }
    assert!(
        fixture
            .helm
            .store
            .notices()
            .await
            .unwrap()
            .notices
            .is_empty()
    );
}

/// Builds the supervisor's reply to a held removal or Stop from its request ID.
type HeldAnswer = Box<dyn FnOnce(u64) -> farhelm_proto::ControlMsg + Send>;

/// Which request of a Delete, Replace or Stop a [`LateOperation`]'s host leaves
/// unanswered.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Held {
    /// The `DeleteSession` of an operation sent with this HTTP method.
    Removal(&'static str),
    /// The `CreateSession` of a Replace with, so its removal is never sent.
    Create,
    /// The list that a Replace with reads before its create. It was built
    /// without the original, which an agent's Delete could have done while the
    /// helm still listed it.
    SourceRead,
    /// The `StopSession` of a plain Stop.
    Stop,
}

/// A Delete, a Replace with or a Stop of `sess-1` whose host reply bound has
/// passed while the host still holds one of its requests ([`Held`]): the state in
/// which whatever the operation ends with can no longer reach its client. The
/// clock runs again, and the supervisor's side stays connected until
/// [`Self::finish`].
///
/// The helm has already forgotten the session. So an ordinary cache wake cannot
/// stand in for a notice's own wake of the feed, and a notice can name the
/// session only by what was read when the request began.
struct LateOperation {
    harness: rest_harness::Harness,
    host: store::HostId,
    reply: Option<tokio::sync::oneshot::Sender<HeldAnswer>>,
    /// Lets the held list go. Only with [`Held::SourceRead`].
    list: Option<tokio::sync::oneshot::Sender<()>>,
    close: tokio::sync::oneshot::Sender<()>,
    peer: tokio::task::JoinHandle<()>,
}

impl LateOperation {
    /// The session's title, unlike its ID so that a notice naming only the ID
    /// is told apart.
    const TITLE: &'static str = "Fix the flaky build";

    /// Send the Delete (`"DELETE"`) or the Replace with (`"POST"`) and wait out
    /// its bound, checking that it answered its 504 there, which points to the
    /// notices bell for a failure, with the removal already at the supervisor.
    async fn begin(method: &'static str) -> Self {
        Self::begin_held(Held::Removal(method)).await
    }

    /// [`Self::begin`] with `held` the request that the host keeps. Only a held
    /// removal or Stop can be [answered](Self::answer). A held create can only be
    /// lost, and a held list can only be [let go](Self::release_list).
    async fn begin_held(held_request: Held) -> Self {
        Self::begin_with(held_request, false).await
    }

    /// [`Self::begin_held`] for a caller that goes away while the host holds the
    /// request, as when a window's connection resets, so nobody sees the 504. The
    /// bound has passed all the same.
    async fn begin_abandoned(held_request: Held) -> Self {
        Self::begin_with(held_request, true).await
    }

    /// The body of [`Self::begin_held`] and, when `caller_leaves`, of
    /// [`Self::begin_abandoned`].
    async fn begin_with(held_request: Held, caller_leaves: bool) -> Self {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        use tower::ServiceExt;

        let method = match held_request {
            Held::Removal(method) => method,
            Held::Create | Held::SourceRead | Held::Stop => "POST",
        };
        let stop = held_request == Held::Stop;
        let (path, body, promise) = match held_request {
            Held::Removal("DELETE") => (
                "/api/sessions/sess-1",
                "",
                "fails or can't be confirmed, Notifications will say why",
            ),
            Held::Stop => (
                "/api/sessions/sess-1/stop",
                "",
                "Check there for any terminal tabs that couldn't be closed",
            ),
            _ => (
                "/api/sessions/sess-1/replace",
                r#"{"with":{"cwd":"/sess-1","command":{"command":"sh","yolo":false}}}"#,
                "fails or can't be confirmed, Notifications will say why",
            ),
        };
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let (request_held, seen) = tokio::sync::oneshot::channel();
        let (reply, held) = tokio::sync::oneshot::channel::<HeldAnswer>();
        let (close, closed) = tokio::sync::oneshot::channel::<()>();
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            if held_request == Held::SourceRead {
                // Lists don't come here. Anything that does is a request that a
                // Replace with nothing to replace must not send.
                tokio::select! {
                    frame = reader.read_frame() => panic!("expected no request, got {frame:?}"),
                    _ = closed => return,
                }
            }
            if method == "POST" && !stop {
                let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::CreateSession { req_id, cwd, .. } = request else {
                    panic!("expected replacement create, got {request:?}");
                };
                assert_eq!(cwd, "/sess-1");
                if held_request == Held::Create {
                    request_held.send(()).unwrap();
                    let _ = closed.await;
                    return;
                }
                let mut session = rest_harness::session("replacement", 1_700_000_001);
                session.cwd = cwd;
                writer
                    .write_control(&ControlMsg::SessionCreated { req_id, session })
                    .await
                    .unwrap();
            }
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let (req_id, session_id) = match request {
                ControlMsg::DeleteSession {
                    req_id, session_id, ..
                } if !stop => (req_id, session_id),
                ControlMsg::StopSession {
                    req_id, session_id, ..
                } if stop => (req_id, session_id),
                other => panic!("expected the operation's last request, got {other:?}"),
            };
            assert_eq!(session_id, "sess-1");
            request_held.send(()).unwrap();
            // Without an answer, the test ends the connection instead.
            if let Ok(answer) = held.await {
                writer.write_control(&answer(req_id)).await.unwrap();
            }
            let _ = closed.await;
        });

        let mut session = rest_harness::session("sess-1", 1_700_000_000);
        session.title = Self::TITLE.into();
        let harness = rest_harness::spliced_helm_listing(client_side, vec![session]).await;
        let host = rest_harness::local_id(&harness.store).await;
        let router = harness.router();
        let request = axum::http::Request::builder()
            .method(method)
            .uri(harness.local_session_uri(path))
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body))
            .unwrap();
        tokio::time::pause();
        let lists = harness.fleet.host_requests(host);
        let list = (held_request == Held::SourceRead).then(|| {
            harness
                .fleet
                .edit(host, |script| script.sessions.retain(|s| s.id != "sess-1"));
            harness.fleet.hold_next_list(host)
        });
        let waiting = tokio::spawn(async move {
            let start = tokio::time::Instant::now();
            (router.oneshot(request).await.unwrap(), start.elapsed())
        });
        if list.is_some() {
            rest_harness::within_reply_bound(harness.fleet.await_host_requests(host, lists + 1))
                .await;
        } else {
            rest_harness::within_reply_bound(seen)
                .await
                .expect("the supervisor fixture received the request it holds");
        }
        if caller_leaves {
            // Dropping the request's future is what the server does to a caller
            // that is gone. The paused clock then runs past the bound.
            waiting.abort();
            assert!(waiting.await.is_err_and(|ended| ended.is_cancelled()));
            // sleep-ok: virtual time, to pass the bound that nobody waits out.
            tokio::time::sleep(crate::sessions::HOST_REPLY_BOUND + Duration::from_secs(1)).await;
        } else {
            let (response, waited) = rest_harness::within_reply_bound(waiting).await.unwrap();
            rest_harness::assert_answered_at_reply_bound(waited, "the operation's reply");
            assert_eq!(response.status(), axum::http::StatusCode::GATEWAY_TIMEOUT);
            assert_delete_confirmation(response.headers(), None);
            assert!(
                !says_the_replacement_exists(response.headers()),
                "the bound answers before the operation says how far it got"
            );
            assert_eq!(
                response.headers()[farhelm_proto::http::HOST_REPLY_BOUND_HEADER],
                farhelm_proto::http::HOST_REPLY_BOUND
            );
            let body = axum::body::to_bytes(response.into_body(), 8 * 1024)
                .await
                .unwrap();
            let timed_out = String::from_utf8_lossy(&body);
            assert!(timed_out.contains(promise), "{timed_out}");
            assert!(timed_out.contains("still waiting"), "{timed_out}");
        }
        tokio::time::resume();

        // Another client's Delete could do this to a Stop's session too. Leaving
        // that session listed would let its change of status wake the feed.
        harness
            .fleet
            .edit(host, |script| script.sessions.retain(|s| s.id != "sess-1"));
        let (claim, _) = crate::sessions::host_client(&harness.state, host)
            .await
            .unwrap();
        harness
            .manager
            .forget_session(&claim, "sess-1")
            .await
            .unwrap();
        Self {
            harness,
            host,
            reply: Some(reply),
            list,
            close,
            peer,
        }
    }

    /// Let the host's held list reach the Replace that waits for it.
    fn release_list(&mut self) {
        let list = self.list.take().expect("the host holds a list");
        list.send(()).expect("the host still waits to send it");
    }

    /// Let the supervisor answer the held removal or Stop.
    fn answer(&mut self, answer: impl FnOnce(u64) -> farhelm_proto::ControlMsg + Send + 'static) {
        let reply = self.reply.take().expect("the request is answered once");
        assert!(
            reply.send(Box::new(answer)).is_ok(),
            "the supervisor fixture still holds the request"
        );
    }

    /// How many operations the helm still has running on the host.
    fn running(&self) -> usize {
        self.harness
            .manager
            .activity()
            .snapshot(self.host)
            .in_flight
    }

    /// The key that a saved notice is replaced under, which no route serves.
    fn condition_key(&self, notice: i64) -> String {
        self.harness
            .store
            .connection_for_test()
            .lock()
            .query_row(
                "SELECT condition_key FROM notices WHERE id = ?1",
                [notice],
                |row| row.get(0),
            )
            .unwrap()
    }

    /// End the operation with `end` and return the notice that this puts in the
    /// feed, which was empty until then. The feed is read only after a wake, so
    /// this also requires the notice to wake it once it is saved.
    async fn notice_once_ended(
        &mut self,
        end: impl FnOnce(&mut Self),
    ) -> farhelm_proto::notices::Notice {
        let mut revisions = self.harness.manager.events().subscribe();
        assert!(
            self.harness
                .store
                .notices()
                .await
                .unwrap()
                .notices
                .is_empty()
        );
        end(self);
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                revisions.changed().await.unwrap();
                let notices = self.harness.store.notices().await.unwrap().notices;
                if !notices.is_empty() {
                    let [notice] = notices.try_into().expect("exactly one notice");
                    break notice;
                }
            }
        })
        .await
        .expect("committing the notice must wake the feed")
    }

    /// Let the supervisor's side go, and surface any failure in it.
    async fn finish(self) {
        drop(self.reply);
        drop(self.close);
        self.peer.await.unwrap();
    }
}

/// The supervisor can protect an unseen tab or a restarted agent only if
/// the helm forwards every requested check. The separate agent and tab
/// flags together must ask for both checks, even on a direct HTTP call.
#[farhelm_testtrace::test]
async fn delete_session_forwards_its_precondition() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    use farhelm_proto::DeleteGuard;
    for (uri, expected) in [
        (
            "/api/sessions/sess-1?only_if_nothing_alive=true",
            DeleteGuard::NothingAlive,
        ),
        (
            "/api/sessions/sess-1?only_if_agent_ended=true",
            DeleteGuard::AgentEnded,
        ),
        (
            "/api/sessions/sess-1?refuse_if_tabs_open=true",
            DeleteGuard::NoTabs,
        ),
        (
            "/api/sessions/sess-1?only_if_agent_ended=true&refuse_if_tabs_open=true",
            DeleteGuard::NothingAlive,
        ),
        (
            "/api/sessions/sess-1?failed_run=abababababababababababababababab&refuse_if_tabs_open=true",
            DeleteGuard::FailedRun {
                run: farhelm_proto::FailedRun::Id([0xab; 16]),
                refuse_if_tabs_open: true,
            },
        ),
        (
            "/api/sessions/sess-1?failed_run=unknown",
            DeleteGuard::FailedRun {
                run: farhelm_proto::FailedRun::Unknown,
                refuse_if_tabs_open: false,
            },
        ),
        ("/api/sessions/sess-1", DeleteGuard::Unconditional),
    ] {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::DeleteSession { req_id, guard, .. } = request else {
                panic!("expected DeleteSession, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::SessionDeleted {
                    notice_paths: Vec::new(),
                    req_id,
                    archived: false,
                    notice: None,
                })
                .await
                .unwrap();
            guard
        });

        let harness = rest_harness::spliced_helm(client_side).await;
        let request = axum::http::Request::builder()
            .method("DELETE")
            .uri(harness.local_session_uri(uri))
            .header("host", "127.0.0.1:7433")
            .body(axum::body::Body::empty())
            .unwrap();
        let response = harness.router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), axum::http::StatusCode::OK, "{uri}");
        assert_eq!(peer.await.unwrap(), expected, "{uri}");
    }
}

/// A request that combines incompatible checks must never reach the
/// supervisor with only the weaker one. Exercise both HTTP decoders so
/// ignoring a field in either one would send a mutation to the peer.
#[farhelm_testtrace::test]
async fn delete_and_replace_reject_conflicting_agent_conditions() {
    use axum::http::StatusCode;
    use tower::ServiceExt;
    let (client, server) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(server);
    let h = rest_harness::spliced_helm(client).await;
    let run = farhelm_proto::FailedRun::Id([1; 16]);
    for flag in ["only_if_agent_ended", "only_if_nothing_alive"] {
        let uri = format!("/api/sessions/sess-1?{flag}=true&failed_run={run}");
        let request = axum::http::Request::builder()
            .method("DELETE")
            .uri(h.local_session_uri(&uri))
            .header("host", "127.0.0.1:7433")
            .body(axum::body::Body::empty())
            .unwrap();
        let response = h.router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{flag}");
        let path = h.local_session_uri("/api/sessions/sess-1/replace");
        let (status, reply) = post_text(
            &h,
            &path,
            serde_json::json!({ (flag): true, "failed_run": run }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{reply}");
        assert!(reply.contains("A request cannot ask for both"), "{reply}");
    }
    observe.send(()).unwrap();
    peer.await.unwrap();
}

/// A malformed confirmation must not deny a pending request, even when
/// the session exists. For an unknown host the same 400 must win over
/// the routing error, so the check cannot depend on reaching the host.
#[farhelm_testtrace::test]
async fn mixed_force_delete_leaves_approvals_alone_before_routing() {
    let fixture = ActionHost::new().await;
    let h = &fixture.helm;
    let _seat = h.state.manager.ui_seat().hold();
    let origin = crate::approvals::tests::local_origin(h).await;
    let (task, card) = crate::approvals::tests::waiting(h, origin, "sess-1").await;
    for other in [
        "only_if_agent_ended=true",
        "only_if_nothing_alive=true",
        "refuse_if_tabs_open=true",
        "refuse_if_tabs_open=false",
        "failed_run=unknown",
        "failed_run=abababababababababababababababab",
        "delete_sandbox=true",
        "delete_environment_session=true",
        "delete_environment_session=false",
    ] {
        let query = format!("?force_damaged_records=true&{other}");
        for uri in [
            h.local_session_uri(&format!("/api/sessions/sess-1{query}")),
            format!("/api/sessions/00000001-0000-4000-8000-000000000000:sess-1{query}"),
        ] {
            let (status, text) = delete_text(h, &uri).await;
            assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{uri}: {text}");
            assert!(
                h.state.approvals.list().iter().any(|c| c.id == card),
                "{uri}"
            );
        }
    }
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
}

/// Check both names, including multiplicity. Two warnings for one
/// refusal would leave the client to guess which consent was missing.
fn assert_delete_confirmation(
    headers: &axum::http::HeaderMap,
    expected: Option<farhelm_proto::ui_channel::HelmMarker>,
) {
    use farhelm_proto::ui_channel::HelmMarker;
    for marker in [
        HelmMarker::DeleteConfirmForce,
        HelmMarker::DeleteConfirmUnconditional,
    ] {
        let (name, value) = marker.header();
        let all = headers.get_all(name);
        let mut values = all.iter();
        if expected == Some(marker) {
            assert_eq!(values.next().unwrap(), value, "{name}");
        }
        assert!(values.next().is_none(), "unexpected {name}: {headers:?}");
    }
}

/// Identical text for both override kinds and a plain conflict catches
/// any decision based on what the supervisor put in its message.
fn delete_refusal(req_id: u64, kind: farhelm_proto::ErrorKind) -> farhelm_proto::ControlMsg {
    farhelm_proto::ControlMsg::Error {
        req_id,
        kind,
        message: "x-farhelm-delete-confirm-force: confirmation-required".into(),
        create_unaccepted: false,
        lasting_refusal: false,
    }
}

/// The same sandbox provider supports both kinds of host. Exercise
/// each with a live connection and a replacement agent. That way a
/// dropped agent ID would change which Delete can reach the host.
async fn sandbox_delete_host(owned: bool) -> ActionHost {
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let mut session = rest_harness::session("sess-1", 100);
    session.agent_instance = Some("second".into());
    let (helm, host) = environment_checkout_harness(Some(client), vec![session], owned).await;
    helm.manager.sync_registry().await.unwrap();
    let (_, peer) = tokio::join!(
        helm.await_refreshed_as(host, "fresh-recipe-install", 1),
        rest_harness::FakeSupervisor::accept(peer)
    );
    assert_eq!(helm.manager.status(host).unwrap().is_session_owned, owned);
    ActionHost { helm, peer, host }
}

/// The helm already knows the first agent is gone. Neither a force-delete
/// nor permission to destroy the environment if empty covers its successor.
/// Catch an accidental dispatch directly, even if it would time out.
#[farhelm_testtrace::test]
async fn delete_refuses_a_known_agent_change_before_dispatch() {
    for (owned, query) in [
        (false, "force_damaged_records=true"),
        (true, "delete_environment_session=true"),
    ] {
        let ActionHost {
            helm,
            host,
            mut peer,
        } = sandbox_delete_host(owned).await;
        let info = helm
            .store
            .cached_session(host, "sess-1")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(info.agent_instance.as_deref(), Some("second"));
        let uri = helm.session_uri(host, &format!("/api/sessions/sess-1?{query}"));
        tokio::select! {
            biased;
            request = peer.recv() => panic!("unexpected dispatch: {request:?}"),
            (status, headers, text) = delete_text_headers(&helm, &uri) => {
                assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
                assert!(text.contains("different agent"), "{text}");
                assert_delete_confirmation(&headers, None);
            }
        }
    }
}

/// A standalone sandbox gets ordinary Delete, including force-delete.
/// An unreasonable supervisor reply must never invite the user to
/// confirm again at or below the level they already asked for.
#[farhelm_testtrace::test]
async fn standalone_delete_only_offers_stronger_consent() {
    use farhelm_proto::ErrorKind::{Conflict, DeleteNeedsForce, DeleteNeedsUnconditional};
    use farhelm_proto::ui_channel::HelmMarker::{DeleteConfirmForce, DeleteConfirmUnconditional};
    use farhelm_proto::{ControlMsg, DeleteGuard};

    const GUARDED: &str = "?only_if_agent_ended=true";
    const FORCE: &str = "?force_damaged_records=true";
    let ActionHost {
        helm,
        host,
        mut peer,
    } = sandbox_delete_host(false).await;
    for (query, refusal, marker) in [
        (
            GUARDED,
            Some(DeleteNeedsUnconditional),
            Some(DeleteConfirmUnconditional),
        ),
        ("", Some(DeleteNeedsUnconditional), None),
        (FORCE, Some(DeleteNeedsUnconditional), None),
        (GUARDED, Some(DeleteNeedsForce), Some(DeleteConfirmForce)),
        ("", Some(DeleteNeedsForce), Some(DeleteConfirmForce)),
        (FORCE, Some(DeleteNeedsForce), None),
        ("", Some(Conflict), None),
        (FORCE, None, None),
    ] {
        let separator = if query.is_empty() { '?' } else { '&' };
        let uri = helm.session_uri(
            host,
            &format!("/api/sessions/sess-1{query}{separator}expected_agent_instance=second"),
        );
        let ((status, headers, text), ()) = tokio::join!(delete_text_headers(&helm, &uri), async {
            let request = rest_harness::within_reply_bound(peer.recv()).await;
            let ControlMsg::DeleteSession {
                req_id,
                guard,
                force_damaged_records,
                expected_agent_instance,
                ..
            } = request
            else {
                panic!("{uri}: {request:?}");
            };
            assert_eq!(
                guard,
                if query == GUARDED {
                    DeleteGuard::AgentEnded
                } else {
                    DeleteGuard::Unconditional
                }
            );
            assert_eq!(expected_agent_instance.as_deref(), Some("second"));
            assert_eq!(force_damaged_records, query == FORCE);
            let reply = match refusal {
                Some(kind) => delete_refusal(req_id, kind),
                None => {
                    helm.fleet.edit(host, |script| script.sessions.clear());
                    ControlMsg::SessionDeleted {
                        notice_paths: Vec::new(),
                        req_id,
                        archived: false,
                        notice: None,
                    }
                }
            };
            peer.send(&reply).await;
        });
        let expected = if refusal.is_some() {
            axum::http::StatusCode::CONFLICT
        } else {
            axum::http::StatusCode::OK
        };
        assert_eq!(status, expected, "{uri}: {text}");
        assert_delete_confirmation(&headers, marker);
    }
}

/// Check that only the two typed refusals warn about loss before
/// suggesting Hosts (R-HHW48). No refusal here should trigger an
/// override or a whole-environment prompt.
#[farhelm_testtrace::test]
async fn environment_delete_points_to_hosts_instead_of_offering_force() {
    use farhelm_proto::{ControlMsg, ErrorKind};
    let ActionHost {
        helm,
        host,
        mut peer,
    } = sandbox_delete_host(true).await;
    let base = helm.session_uri(host, "/api/sessions/sess-1");
    let (status, headers, text) =
        delete_text_headers(&helm, &format!("{base}?force_damaged_records=true")).await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
    assert_delete_confirmation(&headers, None);
    let uri = format!("{base}?delete_environment_session=true&expected_agent_instance=second");
    for kind in [
        ErrorKind::DeleteNeedsForce,
        ErrorKind::DeleteNeedsUnconditional,
        ErrorKind::Conflict,
    ] {
        let ((status, headers, text), ()) = tokio::join!(delete_text_headers(&helm, &uri), async {
            let request = rest_harness::within_reply_bound(peer.recv()).await;
            let ControlMsg::DeleteSessionOrSeal {
                req_id,
                expected_agent_instance,
                ..
            } = request
            else {
                panic!("expected environment Delete, got {request:?}");
            };
            assert_eq!(expected_agent_instance.as_deref(), Some("second"));
            peer.send(&delete_refusal(req_id, kind)).await;
        });
        assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
        let cause = "x-farhelm-delete-confirm-force: confirmation-required";
        if kind == ErrorKind::Conflict {
            assert_eq!(text, cause);
        } else {
            assert_eq!(
                text,
                format!(
                    "Farhelm couldn't delete just this session. Deleting the whole sandbox or container \
                     removes all its sessions, their Farhelm history and all its files. \
                     You can delete it from Hosts instead. Details: {cause}"
                )
            );
        }
        assert!(!headers.contains_key(farhelm_proto::http::ENVIRONMENT_UNASKED_HEADER));
        assert_delete_confirmation(&headers, None);
    }
}

/// Replace has already created a session when its source Delete fails.
/// Retrying from a warning could create another one. A supervisor cannot
/// request a Delete warning on an unrelated route like Stop either.
#[farhelm_testtrace::test]
async fn replace_and_stop_never_offer_a_delete_override() {
    use farhelm_proto::{ControlMsg, ErrorKind};
    for kind in [
        ErrorKind::DeleteNeedsForce,
        ErrorKind::DeleteNeedsUnconditional,
    ] {
        let mut fixture = ActionHost::new().await;
        let (req_id, call) = fixture.start("stop").await;
        fixture.peer.send(&delete_refusal(req_id, kind)).await;
        let response = call.await.unwrap();
        assert_eq!(response.status(), axum::http::StatusCode::CONFLICT);
        assert_delete_confirmation(response.headers(), None);

        let ActionHost {
            helm,
            host,
            mut peer,
        } = fixture;
        let uri = helm.local_session_uri("/api/sessions/sess-1/replace");
        let ((status, headers, text), ()) = tokio::join!(
            post_text_headers(&helm, &uri, serde_json::json!({})),
            async {
                let create = rest_harness::within_reply_bound(peer.recv()).await;
                let ControlMsg::CreateSession { req_id, .. } = create else {
                    panic!("expected CreateSession, got {create:?}");
                };
                let session = rest_harness::session("sess-2", 101);
                helm.fleet
                    .edit(host, |script| script.sessions.push(session.clone()));
                peer.send(&ControlMsg::SessionCreated { req_id, session })
                    .await;
                let delete = rest_harness::within_reply_bound(peer.recv()).await;
                let ControlMsg::DeleteSession {
                    req_id,
                    force_damaged_records: false,
                    ..
                } = delete
                else {
                    panic!("expected ordinary source Delete, got {delete:?}");
                };
                peer.send(&delete_refusal(req_id, kind)).await;
            }
        );
        assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
        assert!(says_the_replacement_exists(&headers));
        assert_eq!(
            text,
            "The new session started. Delete the original (older) session when you're ready. \
             Farhelm couldn't remove it: x-farhelm-delete-confirm-force: confirmation-required"
        );
        assert_delete_confirmation(&headers, None);
    }
}

/// Deleting an unknown id must 404 from the helm's own owner lookup,
/// the delete-side twin of
/// `stop_session_unknown_id_returns_404_with_supervisor_message` — see
/// that test's docs for why this contract inverted with M6's routing,
/// and why the silent supervisor is half the assertion.
#[farhelm_testtrace::test]
async fn delete_session_unknown_id_returns_404_with_supervisor_message() {
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("DELETE")
        .uri(harness.local_session_uri("/api/sessions/sess-missing"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&body),
        "Session not found. The session or its host may have been removed.",
        "the helm must refuse absent membership on the selected entry"
    );

    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// A successful delete also drops the session's `session_seen` and
/// notification-mark rows (R-FT2PX and R-C0QKK), not merely the session itself — a
/// stray row would sit in the table forever with nothing to ever read it
/// back out, since the id it names is gone. Mirrors
/// `delete_session_happy_path_returns_200_with_the_archive_fact`'s
/// scripted-peer shape. Seed viewer state and inspect it directly since the
/// REST reply carries no evidence either way (R-K3WPG's "delete" leaves
/// nothing behind to inspect through the API once the session is gone).
/// The blocked mark and in-memory late successes go the same way.
#[farhelm_testtrace::test]
async fn delete_session_drops_viewer_state() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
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
    let viewer_host = rest_harness::local_id(&harness.store).await;
    let key = store::SessionKey::new(viewer_host, "sess-1");
    let info = rest_harness::session("sess-1", 1_700_000_000);
    assert_eq!(
        harness
            .store
            .mute_session(&key, None, Some((&info).into()))
            .await
            .unwrap(),
        Some(true),
        "fixture premise: source mute exists"
    );
    harness
        .store
        .mark_seen(
            &store::SessionKey::new(viewer_host, "sess-1"),
            1_700_000_000,
        )
        .await
        .unwrap();
    harness
        .store
        .raise_notification_marks(
            &store::SessionKey::new(viewer_host, "sess-1"),
            2,
            crate::store::NotificationMark::Cleared,
        )
        .await
        .unwrap();
    assert_eq!(
        harness
            .store
            .notification_marks(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .get(&store::SessionKey::new(viewer_host, "sess-1")),
        Some(&(2, 2)),
        "fixture premise: the marks exist before the delete"
    );

    assert!(
        harness
            .store
            .set_pinned(&store::SessionKey::new(viewer_host, "sess-1"), true)
            .await
            .unwrap()
    );
    assert!(
        harness
            .store
            .pinned_sessions(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .contains(&store::SessionKey::new(viewer_host, "sess-1")),
        "fixture premise: source pin exists"
    );
    assert!(
        harness
            .store
            .mark_blocked(&key)
            .await
            .unwrap()
            .newly_blocked,
        "fixture premise: the session is blocked"
    );
    let successes = &harness.manager.late_successes;
    successes.record(&key, super::LateAction::Stop);
    assert!(!successes.get(&key).is_empty());
    let app = harness.router();
    let request = axum::http::Request::builder()
        .method("DELETE")
        .uri(harness.local_session_uri("/api/sessions/sess-1"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    assert!(successes.get(&key).is_empty());
    assert!(
        harness
            .store
            .blocked_sessions(std::slice::from_ref(&key))
            .await
            .unwrap()
            .is_empty(),
        "the blocked mark must not survive the session it names"
    );
    assert!(
        harness
            .store
            .session_mutes(&[key])
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        harness
            .store
            .seen_activity(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .is_empty(),
        "the seen-state row must not survive the session it names"
    );
    assert!(
        harness
            .store
            .notification_marks(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .is_empty(),
        "the notification marks must not survive the session they name"
    );

    assert!(
        !harness
            .store
            .pinned_sessions(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .contains(&store::SessionKey::new(viewer_host, "sess-1")),
        "deleted source pin must be cleared"
    );
    peer.await.unwrap();
}

/// Mute is helm-owned viewer state. The next listing and detail read
/// expose an indefinite mute, and Unmute records the observed activity
/// before either surface can show the session as eligible to become unseen.
#[farhelm_testtrace::test]
async fn mute_route_shares_state_and_unmute_marks_seen() {
    let mut session = rest_harness::session("quiet", 1_700_000_000);
    session.last_activity_at = 1_700_000_090;
    let harness = rest_harness::helm_listing(vec![session]).await;
    let detail_uri = harness.local_session_uri("/api/sessions/quiet");
    let mute_uri = format!("{detail_uri}/mute");
    let (_, before) = get_json(&harness, "/api/sessions").await;
    assert!(before["sessions"][0]["mute"].is_null());
    assert!(before["sessions"][0]["seen_activity_at"].is_null());

    let (status, _) = put_json(
        &harness,
        &mute_uri,
        serde_json::json!({ "action": "mute", "until": null }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (_, listing) = get_json(&harness, "/api/sessions?sort=activity").await;
    let (status, detail) = get_json(&harness, &detail_uri).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        listing["sessions"][0]["mute"],
        serde_json::json!({ "until": null })
    );
    assert_eq!(detail["mute"], listing["sessions"][0]["mute"]);

    let (status, _) = put_json(
        &harness,
        &mute_uri,
        serde_json::json!({ "action": "unmute" }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (_, listing) = get_json(&harness, "/api/sessions").await;
    assert_eq!(listing["sessions"][0]["mute"], serde_json::Value::Null);
    assert_eq!(listing["sessions"][0]["seen_activity_at"], 1_700_000_090);
}

/// `PUT /api/sessions/{id}/seen` end to end: a mark, a listing read, a
/// clear, and another listing read, checking `seen_activity_at` at each
/// step — the round trip the idle dot's grey/blue split actually depends
/// on (R-HNZ2V).
#[farhelm_testtrace::test]
async fn mark_seen_route_records_and_clears_the_stamp() {
    let harness =
        rest_harness::helm_listing(vec![rest_harness::session("sess-1", 1_700_000_000)]).await;

    let (status, body) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/seen"),
        serde_json::json!({ "seen_activity_at": 1_700_000_000 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(body, serde_json::json!({}));

    let (_, listing) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        listing["sessions"][0]["seen_activity_at"], 1_700_000_000,
        "a mark must be visible on the very next listing read"
    );

    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/seen"),
        serde_json::json!({ "seen_activity_at": null }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);

    let (_, listing) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        listing["sessions"][0]["seen_activity_at"],
        serde_json::Value::Null,
        "a clear (mark unread) must read back as null, not merely absent \
         or reverted to some prior value"
    );
}

/// A pin changes shared listing/detail metadata and revision exactly once.
/// Missing bodies and unknown sessions must never create stray pins, since
/// the store itself intentionally has no foreign key to session cache.
#[farhelm_testtrace::test]
async fn pin_route_round_trip_changes_only_on_real_writes() {
    let harness = rest_harness::helm_listing(vec![rest_harness::session("sess-1", 100)]).await;
    for (pinned, changes) in [(true, true), (true, false), (false, true), (false, false)] {
        let before = harness.manager.events().revision();
        let (status, body) = put_json(
            &harness,
            &harness.local_session_uri("/api/sessions/sess-1/pin"),
            serde_json::json!({ "pinned": pinned }),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert_eq!(harness.manager.events().revision() > before, changes);
        let (_, body) = get_json(&harness, "/api/sessions").await;
        assert_eq!(body["sessions"][0]["pinned"], pinned);
        let position = if pinned {
            serde_json::json!(0)
        } else {
            serde_json::Value::Null
        };
        assert_eq!(body["sessions"][0]["pin_position"], position);
        let (_, detail) =
            get_json(&harness, &harness.local_session_uri("/api/sessions/sess-1")).await;
        assert_eq!(detail["pinned"], pinned);
        assert_eq!(detail["pin_position"], position);
    }
    let before = harness.manager.events().revision();
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/pin"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/absent/pin"),
        serde_json::json!({ "pinned": true }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(harness.manager.events().revision(), before);
    let viewer_host = rest_harness::local_id(&harness.store).await;
    assert!(
        harness
            .store
            .pinned_sessions(&[
                store::SessionKey::new(viewer_host, "sess-1"),
                store::SessionKey::new(viewer_host, "absent")
            ])
            .await
            .unwrap()
            .is_empty()
    );
}

/// Filters hide members without hiding their group as a move destination.
/// Removing a group's final member must also remove it from the roster.
#[farhelm_testtrace::test]
async fn session_group_routes_keep_filtered_destinations_and_remove_empty_groups() {
    let harness = rest_harness::helm_listing(vec![
        rest_harness::session("alpha", 100),
        rest_harness::session("bravo", 200),
    ])
    .await;
    let mut groups = Vec::new();
    for (id, name) in [("alpha", "Alpha"), ("bravo", "Bravo")] {
        let session = harness.local_session_ref(id);
        let (status, _, body) = post_json(
            &harness,
            "/api/session-groups",
            serde_json::json!({ "name": name, "sessions": [session] }),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        let body: serde_json::Value = serde_json::from_str(&body).unwrap();
        groups.push(body["id"].as_i64().expect("created group ID"));
    }
    let (status, listing) = get_json(&harness, "/api/sessions?title=alpha").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let shown = listing["sessions"].as_array().expect("matching rows");
    assert_eq!(
        shown.len(),
        1,
        "fixture premise: the filter hid Bravo's member"
    );
    assert_eq!(shown[0]["group"], groups[0]);
    let roster = listing["groups"].as_array().expect("complete group roster");
    assert_eq!(roster.len(), 2);
    assert_eq!(roster[1]["id"], groups[1]);

    let (status, body) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/alpha/group"),
        serde_json::json!({ "target": { "group": groups[1] } }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let (_, listing) = get_json(&harness, "/api/sessions?title=alpha").await;
    assert_eq!(listing["sessions"][0]["group"], groups[1]);
    let roster = listing["groups"].as_array().expect("complete group roster");
    assert_eq!(roster.len(), 1);
    assert_eq!(roster[0]["id"], groups[1]);
    assert_eq!(
        roster[0]["members"], 2,
        "count includes the filtered member"
    );
}

/// The move route publishes changed order through the same fleet revision as
/// pinning, while leaving the helm's served creation order intact. Repeats
/// and stale/malformed requests must neither change positions nor wake clients.
#[farhelm_testtrace::test]
async fn pin_order_route_moves_relative_to_a_neighbor_and_notifies_once() {
    let harness = rest_harness::helm_listing(vec![
        rest_harness::session("a", 100),
        rest_harness::session("b", 200),
        rest_harness::session("c", 300),
        rest_harness::session("unpinned", 400),
    ])
    .await;
    for id in ["a", "b", "c"] {
        let (status, body) = put_json(
            &harness,
            &harness.local_session_uri(&format!("/api/sessions/{id}/pin")),
            serde_json::json!({"pinned": true}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    }
    let host = rest_harness::local_id(&harness.store).await;
    let keys = ["a", "b", "c"].map(|id| store::SessionKey::new(host, id));
    assert_eq!(
        harness.store.pin_positions(&keys).await.unwrap(),
        std::collections::HashMap::from([
            (keys[0].clone(), 0),
            (keys[1].clone(), 1),
            (keys[2].clone(), 2)
        ]),
        "premise: the route appended each new pin in request order"
    );
    for (moved, neighbor, placement, expected, changed) in [
        ("c", "a", "before", [1, 2, 0], true),
        ("c", "a", "before", [1, 2, 0], false),
        ("c", "b", "after", [0, 1, 2], true),
        ("a", "a", "after", [0, 1, 2], false),
    ] {
        let before = harness.manager.events().revision();
        let (status, body) = put_json(
            &harness,
            &harness.local_session_uri(&format!("/api/sessions/{moved}/pin-order")),
            serde_json::json!({"neighbor": harness.local_session_ref(neighbor), "placement": placement}),
        ).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert_eq!(
            harness.manager.events().revision(),
            before + u64::from(changed)
        );
        for (key, position) in keys.iter().zip(expected) {
            assert_eq!(
                harness
                    .store
                    .pin_positions(std::slice::from_ref(key))
                    .await
                    .unwrap()
                    .get(key),
                Some(&position)
            );
            let (status, detail) = get_json(
                &harness,
                &harness.local_session_uri(&format!("/api/sessions/{}", key.session_id)),
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::OK);
            assert_eq!(detail["pin_position"], position);
        }
    }
    let (status, list) = get_json(&harness, "/api/sessions?sort=created").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        list["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["unpinned", "c", "b", "a"].map(|id| harness.local_session_ref(id)),
        "the quick switcher's served sort must ignore manual pin positions"
    );
    let before = harness.manager.events().revision();
    let positions = harness.store.pin_positions(&keys).await.unwrap();
    for (moved, body, expected_status) in [
        (
            "a",
            serde_json::json!({"neighbor": harness.local_session_ref("unpinned"), "placement": "before"}),
            axum::http::StatusCode::CONFLICT,
        ),
        (
            "unpinned",
            serde_json::json!({"neighbor": harness.local_session_ref("a"), "placement": "after"}),
            axum::http::StatusCode::CONFLICT,
        ),
        (
            "a",
            serde_json::json!({"neighbor": harness.local_session_ref("absent"), "placement": "before"}),
            axum::http::StatusCode::NOT_FOUND,
        ),
        (
            "absent",
            serde_json::json!({"neighbor": harness.local_session_ref("a"), "placement": "before"}),
            axum::http::StatusCode::NOT_FOUND,
        ),
        (
            "a",
            serde_json::json!({"neighbor": harness.local_session_ref("b"), "placement": "sideways"}),
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "a",
            serde_json::json!({"neighbor": harness.local_session_ref("b")}),
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "a",
            serde_json::json!({"placement": "before"}),
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let (status, reply) = put_json(
            &harness,
            &harness.local_session_uri(&format!("/api/sessions/{moved}/pin-order")),
            body,
        )
        .await;
        assert_eq!(status, expected_status, "{reply}");
        assert_eq!(harness.manager.events().revision(), before);
        assert_eq!(harness.store.pin_positions(&keys).await.unwrap(), positions);
    }
}

/// Pinning an unreachable row is a local metadata edit, not a supervisor
/// operation. Prove the host is down before the PUT so a reachable fixture
/// cannot accidentally make a routed implementation pass.
#[farhelm_testtrace::test]
async fn pin_route_succeeds_on_an_unreachable_host() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@breaks",
            rest_harness::HostScript {
                identity: Some("pin-identity".into()),
                sessions: vec![
                    rest_harness::session("owned-pin", 100),
                    rest_harness::session("neighbor-pin", 200),
                ],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;
    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;
    let (status, _) = put_json(
        &harness,
        &harness.session_uri(host, "/api/sessions/owned-pin/pin"),
        serde_json::json!({ "pinned": true }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (_, body) = get_json(
        &harness,
        &harness.session_uri(host, "/api/sessions/owned-pin"),
    )
    .await;
    assert_eq!(body["stale"], true);
    assert_eq!(body["pinned"], true);
    let (status, _) = put_json(
        &harness,
        &harness.session_uri(host, "/api/sessions/neighbor-pin/pin"),
        serde_json::json!({"pinned": true}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let before = harness.manager.events().revision();
    let (status, body) = put_json(
        &harness,
        &harness.session_uri(host, "/api/sessions/neighbor-pin/pin-order"),
        serde_json::json!({"neighbor": harness.session_ref(host, "owned-pin"), "placement": "before"}),
    ).await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert_eq!(harness.manager.events().revision(), before + 1);
    let (_, detail) = get_json(
        &harness,
        &harness.session_uri(host, "/api/sessions/neighbor-pin"),
    )
    .await;
    assert_eq!(detail["stale"], true);
    assert_eq!(detail["pin_position"], 0);
}

/// A syntactically valid reference to an unknown session on a known entry is
/// a 404 even when the entry is connected. Full-ID admission must not hide
/// the existence check this test covers.
#[farhelm_testtrace::test]
async fn mark_seen_route_unknown_id_returns_404() {
    let harness = rest_harness::idle_helm().await;
    let (status, body) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-missing/seen"),
        serde_json::json!({ "seen_activity_at": 100 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(
        body,
        serde_json::json!("Session not found. The session or its host may have been removed."),
        "the refusal must describe missing membership without exposing the entry UUID"
    );
}

/// The fleet-events revision moves on a genuine change and stands still on
/// a repeat of the SAME write (R-WYVYZ: a seen write bumps the fleet-events
/// revision only on a change, not on a no-op) — the session view's
/// auto-mark effect can reissue this exact PUT with no new activity behind
/// it (reopening a session, or a staleness/capability transition —
/// `session_view.rs`'s `mark_key`), and a bump on every one of those would
/// wake every other connected client for nothing.
#[farhelm_testtrace::test]
async fn mark_seen_route_bumps_on_change_and_not_on_a_repeat() {
    let harness =
        rest_harness::helm_listing(vec![rest_harness::session("sess-1", 1_700_000_000)]).await;

    let before_first_mark = harness.manager.events().revision();
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/seen"),
        serde_json::json!({ "seen_activity_at": 1_700_000_000 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert!(
        harness.manager.events().revision() > before_first_mark,
        "the first mark is a real change and must bump"
    );

    let before_repeat = harness.manager.events().revision();
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/seen"),
        serde_json::json!({ "seen_activity_at": 1_700_000_000 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        harness.manager.events().revision(),
        before_repeat,
        "re-marking the same stamp is a no-op and must not bump"
    );

    let before_clear = harness.manager.events().revision();
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/seen"),
        serde_json::json!({ "seen_activity_at": null }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert!(
        harness.manager.events().revision() > before_clear,
        "clearing a real stamp is also a genuine change and must bump"
    );

    let before_repeat_clear = harness.manager.events().revision();
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/seen"),
        serde_json::json!({ "seen_activity_at": null }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        harness.manager.events().revision(),
        before_repeat_clear,
        "clearing an already-clear stamp is the no-op's mirror image and \
         must not bump either"
    );
}

/// Why: a supervisor holds a working session's activity back for up to a
/// minute and publishes it later, stamped with the time it was sampled. A
/// Mark read taken in between records the older published stamp, so without
/// the helm's own mark time the late stamp would turn the row unread for
/// output the user had already marked read (R-ZYMSN, R-QCJP5).
///
/// Specified: Mark read on a working session serves the stamp it was given
/// and a mark time taken by the helm at the request; the held activity,
/// sampled before the mark and published after it, reaches the listing with
/// a fleet-feed bump, served beside the unchanged stamp and that mark time
/// (the client, which alone decides seen or unseen, compares the two); and a
/// repeat of the same mark moves only the mark time, without waking clients
/// (R-WYVYZ).
#[farhelm_testtrace::test]
async fn mark_read_of_a_working_session_covers_activity_held_back_before_it() {
    let now = store::helm_now_secs();
    let published = now - 120;
    let held = now - 60;
    let mut working = rest_harness::session("sess-1", published - 600);
    working.last_activity_at = published;
    let harness = rest_harness::helm_listing(vec![working]).await;
    let local = rest_harness::local_id(&harness.store).await;
    let (_, listing) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        listing["sessions"][0]["last_activity_at"], published,
        "premise: the listing serves the published stamp, not the held one"
    );

    let before_mark = store::helm_now_secs();
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/seen"),
        serde_json::json!({ "seen_activity_at": published }),
    )
    .await;
    let after_mark = store::helm_now_secs();
    assert_eq!(status, axum::http::StatusCode::OK);

    let before_flush = harness.manager.events().revision();
    harness.fleet.edit(local, |script| {
        script.sessions[0].last_activity_at = held;
    });
    // The first of the two refreshes carries the held stamp, and it has
    // committed once the second has started.
    harness.refresh_to_completion(local).await;
    assert!(
        harness.manager.events().revision() > before_flush,
        "the published activity is a listing change and must wake clients"
    );
    let (_, listing) = get_json(&harness, "/api/sessions").await;
    let row = &listing["sessions"][0];
    assert_eq!(row["last_activity_at"], held);
    assert_eq!(row["seen_activity_at"], published);
    let marked_at = row["seen_marked_at"]
        .as_i64()
        .unwrap_or_else(|| panic!("the mark time must be served: {row}"));
    assert!(
        (before_mark..=after_mark).contains(&marked_at),
        "the mark time is the helm's clock at the request: {marked_at} not in \
         {before_mark}..={after_mark}"
    );

    let before_repeat = harness.manager.events().revision();
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/seen"),
        serde_json::json!({ "seen_activity_at": published }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        harness.manager.events().revision(),
        before_repeat,
        "a repeat that only moves the mark time must not wake clients"
    );
    let (_, detail) = get_json(&harness, &harness.local_session_uri("/api/sessions/sess-1")).await;
    assert_eq!(detail["seen_activity_at"], published);
    assert!(detail["seen_marked_at"].as_i64() >= Some(marked_at));
}

/// Why: a mark time tells every client that activity stamped before it was
/// seen. While the helm cannot reach a host, and after it reconnects until
/// its first refresh has finished, that host's newer activity is still out
/// there unfetched, and a mark time taken then would make it read as seen
/// once it arrives although nobody saw it (R-ZYMSN, R-E3168).
///
/// Specified: Mark read on a session of an unreachable host still records
/// the activity stamp it was given and bumps the feed, but records no mark
/// time; nor does a mark once the host is connected again but its first
/// refresh is still held, or was discarded because a seeded write overtook it
/// (R-7TRZ7); once a refresh is kept, a mark records one.
#[farhelm_testtrace::test]
async fn mark_read_on_an_unreachable_host_records_no_mark_time() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@breaks",
            rest_harness::HostScript {
                identity: Some("seen-identity".into()),
                sessions: vec![rest_harness::session("away", 100)],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;
    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;
    let uri = harness.session_uri(host, "/api/sessions/away/seen");
    // The cached row, for the marks made while the host's listing is held: the
    // detail route asks a connected host for a listing of its own, which would
    // wait behind the held one until it times out.
    let listed_row = async || {
        let (_, listing) = get_json(&harness, "/api/sessions").await;
        listing["sessions"]
            .as_array()
            .expect("the list serves its rows")
            .iter()
            .find(|row| row["title"] == "away")
            .cloned()
            .unwrap_or_else(|| panic!("the host's recorded session must be listed: {listing}"))
    };

    let before = harness.manager.events().revision();
    let (status, reply) = put_json(
        &harness,
        &uri,
        serde_json::json!({ "seen_activity_at": 100 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{reply}");
    assert!(harness.manager.events().revision() > before);
    let (_, detail) = get_json(&harness, &harness.session_uri(host, "/api/sessions/away")).await;
    assert_eq!(detail["seen_activity_at"], 100);
    assert_eq!(
        detail.get("seen_marked_at"),
        None,
        "a mark on an unreachable host must not vouch for its unfetched activity"
    );

    harness.fleet.edit(host, |script| script.reachable = true);
    let served = harness.fleet.host_requests(host);
    let release = harness.fleet.hold_next_list(host);
    assert!(
        harness.manager.retry_now(host).await.unwrap(),
        "the host is registered"
    );
    harness
        .await_state(host, |state| {
            matches!(
                state,
                crate::manager::HostState::Connected {
                    last_refresh: crate::manager::RefreshHealth::Pending,
                    ..
                }
            )
        })
        .await;
    let (status, reply) = put_json(
        &harness,
        &uri,
        serde_json::json!({ "seen_activity_at": 100 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{reply}");
    let row = listed_row().await;
    assert_eq!(
        row.get("seen_marked_at"),
        None,
        "connected but not yet refreshed still serves the old list"
    );

    // Discard the first refresh with a seeded write. The second refresh's
    // arrival at its own hold proves that the first one was published. The
    // first has to be at its hold before the second hold is set, which would
    // otherwise take its place.
    harness.fleet.await_host_requests(host, served + 1).await;
    let current = harness.manager.status(host).expect("connected host");
    harness
        .manager
        .remember_session(
            &crate::manager::SessionClaim {
                host,
                is_session_owned: current.is_session_owned,
                entry_uuid: current.entry_uuid.clone(),
                incarnation: current.incarnation,
                identity: Some("seen-identity".into()),
            },
            &store::CachedRow::new(host, rest_harness::session("seeded", 200)).unwrap(),
        )
        .await
        .expect("the seed commits while the first refresh is held");
    let retry = harness.fleet.hold_next_list(host);
    harness.manager.refresh_now(host);
    let _ = release.send(());
    harness.fleet.await_host_requests(host, served + 2).await;
    let (status, reply) = put_json(
        &harness,
        &uri,
        serde_json::json!({ "seen_activity_at": 100 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{reply}");
    let row = listed_row().await;
    assert_eq!(
        row.get("seen_marked_at"),
        None,
        "a discarded refresh recorded no list, so the old one is still served"
    );

    let _ = retry.send(());
    harness
        .await_state(host, |state| {
            matches!(
                state,
                crate::manager::HostState::Connected {
                    last_refresh: crate::manager::RefreshHealth::Ok { .. },
                    ..
                }
            )
        })
        .await;
    let (status, reply) = put_json(
        &harness,
        &uri,
        serde_json::json!({ "seen_activity_at": 100 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{reply}");
    let (_, detail) = get_json(&harness, &harness.session_uri(host, "/api/sessions/away")).await;
    assert!(
        detail["seen_marked_at"].is_i64(),
        "a mark on a connected, refreshed host records its time: {detail}"
    );
}

/// An OMITTED `seen_activity_at` key must be rejected outright, not
/// silently treated as `null` (a clear/"mark unread") — see
/// `farhelm_proto::SessionSeenRequest`'s doc for why a plain `Option<i64>`
/// field would otherwise swallow a missing key into `None`. A malformed or
/// truncated client request must not be able to clear a session's seen
/// state by accident, and must leave the store and the fleet-events
/// revision exactly as they were.
#[farhelm_testtrace::test]
async fn mark_seen_route_rejects_a_body_with_the_key_omitted() {
    let harness =
        rest_harness::helm_listing(vec![rest_harness::session("sess-1", 1_700_000_000)]).await;
    let viewer_host = rest_harness::local_id(&harness.store).await;
    harness
        .store
        .mark_seen(
            &store::SessionKey::new(viewer_host, "sess-1"),
            1_700_000_000,
        )
        .await
        .unwrap();
    let before = harness.manager.events().revision();

    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/seen"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(
        status,
        // axum 0.8's `JsonRejection::JsonDataError` for a body that parses
        // as JSON but fails to deserialize into the target struct — the
        // same 422 `RenameReq`'s own missing-field doc names, distinct
        // from the 400 a body that is not even valid JSON gets.
        axum::http::StatusCode::UNPROCESSABLE_ENTITY,
        "an omitted key is a malformed request, not an implicit clear"
    );
    assert_eq!(
        harness
            .store
            .seen_activity(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .get(&store::SessionKey::new(viewer_host, "sess-1")),
        Some(&1_700_000_000),
        "the stored stamp must be untouched by the refused request"
    );
    assert_eq!(
        harness.manager.events().revision(),
        before,
        "a refused request must not bump fleet-events either"
    );
}

/// `PUT /api/sessions/{id}/seen` on a session whose host is unreachable
/// still succeeds — the whole point of NOT routing this write through
/// `route_session` (see `mark_seen`'s own doc). A wrong implementation
/// that reused `route_session`'s reachability gate would refuse this
/// request instead of returning 200 and storing the write, which is
/// exactly what this test would catch.
#[farhelm_testtrace::test]
async fn mark_seen_route_succeeds_on_an_unreachable_host() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@breaks",
            rest_harness::HostScript {
                identity: Some("identity-original".to_string()),
                sessions: vec![rest_harness::session("owned", 1_700_000_000)],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;
    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;

    let before = harness.manager.events().revision();
    let (status, body) = put_json(
        &harness,
        &harness.session_uri(host, "/api/sessions/owned/seen"),
        serde_json::json!({ "seen_activity_at": 1_700_000_000 }),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::OK,
        "an unreachable host must not block a helm-local write"
    );
    assert_eq!(body, serde_json::json!({}));
    assert!(
        harness.manager.events().revision() > before,
        "the write is real and must still bump fleet-events"
    );
    assert_eq!(
        harness
            .store
            .seen_activity(&[store::SessionKey::new(host, "owned")])
            .await
            .unwrap()
            .get(&store::SessionKey::new(host, "owned")),
        Some(&1_700_000_000),
        "the stamp must be durably stored despite the host being down"
    );

    let before_clear = harness.manager.events().revision();
    let (status, _) = put_json(
        &harness,
        &harness.session_uri(host, "/api/sessions/owned/seen"),
        serde_json::json!({ "seen_activity_at": null }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert!(harness.manager.events().revision() > before_clear);
    assert!(
        harness
            .store
            .seen_activity(&[store::SessionKey::new(host, "owned")])
            .await
            .unwrap()
            .is_empty(),
        "a clear must also land while the host is down"
    );
}

/// A listed session carrying notifications 1 through `count`, as a
/// supervisor reports them (newest first).
fn session_with_notifications(id: &str, count: u64) -> farhelm_proto::SessionInfo {
    let mut info = rest_harness::session(id, 1_700_000_000);
    info.notifications = (1..=count)
        .rev()
        .map(|seq| farhelm_proto::SessionNotification {
            seq,
            at: 1_700_000_000 + seq as i64,
            text: format!("notification {seq}"),
            dropped_conversation_id: None,
            podman_container_ids: vec![],
            resolved: false,
        })
        .collect();
    info
}

/// The notification routes end to end through the listing: reading marks
/// entries read without hiding them, clearing hides them from the row, the
/// row reports the read mark the UI uses to tell unread from read, and the
/// fleet-events revision moves only when a mark did (R-KH73H;
/// R-C0QKK). This is the round trip the
/// bell's loud and quiet states depend on.
#[farhelm_testtrace::test]
async fn notification_routes_read_then_clear_through_the_listing() {
    let harness = rest_harness::helm_listing(vec![session_with_notifications("sess-1", 3)]).await;
    let seqs = |listing: &serde_json::Value| -> Vec<u64> {
        listing["sessions"][0]["notifications"]
            .as_array()
            .map(|entries| entries.iter().map(|n| n["seq"].as_u64().unwrap()).collect())
            .unwrap_or_default()
    };

    let (_, listing) = get_json(&harness, "/api/sessions").await;
    assert_eq!(seqs(&listing), vec![3, 2, 1]);
    assert_eq!(listing["sessions"][0]["notifications_read_through"], 0);

    let before = harness.manager.events().revision();
    let (status, body) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/notifications/read"),
        serde_json::json!({ "through": 3 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(body, serde_json::json!({}));
    assert!(
        harness.manager.events().revision() > before,
        "a moved mark bumps"
    );
    let (_, listing) = get_json(&harness, "/api/sessions").await;
    assert_eq!(seqs(&listing), vec![3, 2, 1], "reading hides nothing");
    assert_eq!(listing["sessions"][0]["notifications_read_through"], 3);

    let before_repeat = harness.manager.events().revision();
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/notifications/read"),
        serde_json::json!({ "through": 2 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        harness.manager.events().revision(),
        before_repeat,
        "an older read mark moves nothing and must not bump"
    );

    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/notifications/cleared"),
        serde_json::json!({ "through": 2 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (_, listing) = get_json(&harness, "/api/sessions").await;
    assert_eq!(seqs(&listing), vec![3], "cleared entries leave the row");
    assert_eq!(listing["sessions"][0]["notifications_read_through"], 3);

    let (_, single) = get_json(&harness, &harness.local_session_uri("/api/sessions/sess-1")).await;
    assert_eq!(
        single["notifications"].as_array().map(Vec::len),
        Some(1),
        "the single-session read applies the same marks as the listing"
    );
}

/// A mark is clamped to the newest notification the helm holds for the
/// session: a client can only mean entries it was shown, and a mark past
/// them would hide a notification the supervisor records later before any
/// client saw it. A session with no notifications therefore cannot be
/// marked at all, and that is not a change worth a bump.
#[farhelm_testtrace::test]
async fn notification_marks_are_clamped_to_the_newest_known_entry() {
    let harness = rest_harness::helm_listing(vec![
        session_with_notifications("sess-1", 3),
        rest_harness::session("quiet", 1_700_000_000),
    ])
    .await;

    let viewer_host = rest_harness::local_id(&harness.store).await;
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/notifications/cleared"),
        serde_json::json!({ "through": 99 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        harness
            .store
            .notification_marks(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .get(&store::SessionKey::new(viewer_host, "sess-1")),
        Some(&(3, 3))
    );

    let before = harness.manager.events().revision();
    let (status, _) = put_json(
        &harness,
        &harness.local_session_uri("/api/sessions/quiet/notifications/read"),
        serde_json::json!({ "through": 5 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(harness.manager.events().revision(), before);
    assert!(
        harness
            .store
            .notification_marks(&[store::SessionKey::new(viewer_host, "quiet")])
            .await
            .unwrap()
            .get(&store::SessionKey::new(viewer_host, "quiet"))
            .is_none_or(|marks| *marks == (0, 0)),
        "nothing to mark leaves the session where it stood"
    );
}

/// Both notification routes share the per-session routes' refusals: an id
/// no host has reported is a 404 naming it, and a body without `through`
/// is a 422 rather than an implicit mark of 0 that answered success.
#[farhelm_testtrace::test]
async fn notification_routes_refuse_unknown_ids_and_missing_marks() {
    let harness = rest_harness::helm_listing(vec![session_with_notifications("sess-1", 1)]).await;
    for route in ["read", "cleared"] {
        let (status, body) = put_json(
            &harness,
            &harness
                .local_session_uri(&format!("/api/sessions/sess-missing/notifications/{route}")),
            serde_json::json!({ "through": 1 }),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::NOT_FOUND, "{route}");
        assert_eq!(
            body,
            serde_json::json!("Session not found. The session or its host may have been removed.")
        );

        let (status, _) = put_json(
            &harness,
            &harness.local_session_uri(&format!("/api/sessions/sess-1/notifications/{route}")),
            serde_json::json!({}),
        )
        .await;
        assert_eq!(
            status,
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "{route}"
        );
    }
}

/// Like the seen route, the notification routes are helm-local writes: a
/// session on an unreachable host stays listed with its last-known bell, so
/// reading or clearing it must still work, clamped against the cached row.
#[farhelm_testtrace::test]
async fn notification_marks_land_while_the_host_is_down() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@breaks",
            rest_harness::HostScript {
                identity: Some("identity-original".to_string()),
                sessions: vec![session_with_notifications("owned", 2)],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;
    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;

    let before = harness.manager.events().revision();
    let (status, _) = put_json(
        &harness,
        &harness.session_uri(host, "/api/sessions/owned/notifications/cleared"),
        serde_json::json!({ "through": 9 }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert!(harness.manager.events().revision() > before);
    assert_eq!(
        harness
            .store
            .notification_marks(&[store::SessionKey::new(host, "owned")])
            .await
            .unwrap()
            .get(&store::SessionKey::new(host, "owned")),
        Some(&(2, 2)),
        "the mark lands, clamped to the newest entry the cached row holds"
    );
}

/// The single-session detail route (`GET /api/sessions/{id}`) carries
/// `seen_activity_at` on a LIVE reply, matching the merged listing's own
/// field (`aggregate::row_of`) — a direct fetch (the recovery path
/// `list::ListView`'s remembered-selection resolver uses) must see the
/// same seen-state a listing read would have shown.
#[farhelm_testtrace::test]
async fn get_session_route_carries_seen_activity_at_when_live() {
    let harness =
        rest_harness::helm_listing(vec![rest_harness::session("sess-1", 1_700_000_000)]).await;

    let (status, detail) =
        get_json(&harness, &harness.local_session_uri("/api/sessions/sess-1")).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        detail["seen_activity_at"],
        serde_json::Value::Null,
        "an id nothing has marked reads back null, not merely absent"
    );

    let viewer_host = rest_harness::local_id(&harness.store).await;
    harness
        .store
        .mark_seen(
            &store::SessionKey::new(viewer_host, "sess-1"),
            1_700_000_000,
        )
        .await
        .unwrap();
    let (status, detail) =
        get_json(&harness, &harness.local_session_uri("/api/sessions/sess-1")).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(detail["seen_activity_at"], 1_700_000_000);
}

/// The same field on the STALE branch (host down, answered from the
/// cache) — `get_session` constructs a separate `SessionRow` literal for
/// each branch (see its own doc), so a fix that carries the field on the
/// live branch is not evidence the stale one does too.
#[farhelm_testtrace::test]
async fn get_session_route_carries_seen_activity_at_when_stale() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@breaks",
            rest_harness::HostScript {
                identity: Some("identity-original".to_string()),
                sessions: vec![rest_harness::session("owned", 1_700_000_000)],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;
    harness
        .store
        .mark_seen(&store::SessionKey::new(host, "owned"), 1_700_000_000)
        .await
        .unwrap();
    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;

    let (status, detail) =
        get_json(&harness, &harness.session_uri(host, "/api/sessions/owned")).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(detail["stale"], true);
    assert_eq!(detail["seen_activity_at"], 1_700_000_000);
}

/// A failed `clear_seen` must not fail the delete: R-K3WPG's "delete
/// removes the session" cannot be held hostage by a local bookkeeping
/// table that has nothing to do with the session's real, host-side
/// removal — see `delete_session`'s own doc for why that call is
/// best-effort. `break_session_seen_table_for_test` makes the failure
/// real (the table is genuinely gone) rather than simulated, without a
/// mock trait or an env var.
#[farhelm_testtrace::test]
async fn delete_session_succeeds_even_when_clearing_the_seen_row_fails() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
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
    let viewer_host = rest_harness::local_id(&harness.store).await;
    harness
        .store
        .mark_seen(
            &store::SessionKey::new(viewer_host, "sess-1"),
            1_700_000_000,
        )
        .await
        .unwrap();
    harness
        .store
        .break_session_seen_table_for_test()
        .await
        .expect("drop the table for the fixture");

    let app = harness.router();
    let request = axum::http::Request::builder()
        .method("DELETE")
        .uri(harness.local_session_uri("/api/sessions/sess-1"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(
        response.status(),
        axum::http::StatusCode::OK,
        "a local bookkeeping failure must not surface as a failed delete"
    );

    let (status, _) = get_json(&harness, &harness.local_session_uri("/api/sessions/sess-1")).await;
    assert_eq!(
        status,
        axum::http::StatusCode::NOT_FOUND,
        "the manager-side forget must still run — the session is gone \
         from the helm's own records even though clearing its seen row \
         failed"
    );

    peer.await.unwrap();
}

// ===== `POST /api/sessions/{id}/replace` (R-FHFW5's "replace") ====
//
// One route composed of a create and a delete on the SAME connection, so
// the tests below exercise it as that composition rather than as a new
// primitive: each scripted peer answers a `CreateSession` and then a
// `DeleteSession` in that order (except the refusal cases, which never
// reach the second), matching `do_replace_session`'s own call order.

/// Build the single-host harness a replace test needs, WITHOUT waiting for
/// its first refresh the way `spliced_helm`/`spliced_helm_listing` do —
/// callers get `(harness, local host id)` back immediately so a peer can be
/// spawned with `harness.fleet` already in hand, and wait for the refresh
/// themselves once that peer is running.
///
/// Every happy-path replace test needs that `fleet` handle for a reason
/// specific to this route: [`crate::sessions::record_session`]'s underlying
/// `remember_session` fires an IMMEDIATE background refresh for every
/// `Unknown`-status create (see that function's own doc — "ask for it NOW
/// rather than at the end of the refresh interval"), and that refresh's
/// `ListSessions` is answered from THIS harness's scripted `HostScript`,
/// not from whatever the peer just told the client it created. A real
/// supervisor's own list already reflects a session the instant after it
/// created it, so the race is harmless in production — but a scripted peer
/// whose list never moves can lose exactly the row `record_session` just
/// wrote to that same refresh's wholesale cache replace, before the
/// route's own delete half ever runs. Every test below keeps the script in
/// step with `harness.fleet.edit` right after acknowledging a create, which
/// is what this helper exists to make possible: `spliced_helm`'s own
/// construction hands out no fleet reference before the connection is
/// already up and refreshed.
async fn spliced_replace_harness(
    peer: tokio::io::DuplexStream,
    sessions: Vec<farhelm_proto::SessionInfo>,
) -> (rest_harness::Harness, store::HostId) {
    let harness = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("local-identity".to_string()),
            sessions,
            peer: Some(peer),
            ..rest_harness::HostScript::default()
        })
        .await
        .start()
        .await;
    let local = rest_harness::local_id(&harness.store).await;
    (harness, local)
}

/// The setting is applied to the new start, including when the source ran before opt-in. Test at the supervisor
/// boundary so a reply that happens to look right cannot hide a missing request mark. New, desktop Clone, quick
/// launch and desktop templates all send the ordinary resolved create body.
/// Each of those requests also carries the blocked-agent instruction the saved ntfy settings call for (here on, with
/// custom criteria), since the helm resolves it at every launch.
#[farhelm_testtrace::test]
async fn hook_setup_consent_reaches_creates_restarts_and_replacements() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{
        AgentKind, ControlMsg, LaunchHarness, LaunchSelection, PersistentHookSetup, RestartOffer,
    };
    use serde_json::json;

    let grok: LaunchSelection = serde_json::from_value(json!({"harness": "grok-build"})).unwrap();
    let agy: LaunchSelection = serde_json::from_value(json!({"harness": "antigravity"})).unwrap();
    let stored_grok = crate::launches::compile(grok.clone()).unwrap();
    let stored_agy = crate::launches::compile(agy.clone()).unwrap();
    let named = "019a0000-0000-7000-8000-00000000c0de";
    let new_grok = json!({"cwd": "/work", "launch": grok});
    let new_agy_command = json!({"cwd": "/work", "command": {
        "command": "agy {farhelm_args}", "yolo": false, "agent": "antigravity"
    }});
    for (suffix, body, source, kind, opted_in, expected, named_start) in [
        (
            "",
            new_grok.clone(),
            &stored_grok,
            AgentKind::Grok,
            false,
            false,
            false,
        ),
        (
            "",
            new_grok.clone(),
            &stored_grok,
            AgentKind::Grok,
            true,
            true,
            false,
        ),
        (
            "",
            new_agy_command.clone(),
            &stored_grok,
            AgentKind::Antigravity,
            true,
            false,
            false,
        ),
        (
            "restart",
            json!({}),
            &stored_grok,
            AgentKind::Grok,
            true,
            true,
            false,
        ),
        (
            "restart",
            json!({"with": grok, "conversation": named}),
            &stored_grok,
            AgentKind::Grok,
            true,
            true,
            true,
        ),
        (
            "replace",
            json!({}),
            &stored_grok,
            AgentKind::Grok,
            true,
            true,
            false,
        ),
        (
            "replace",
            json!({"with": {"cwd": "/work", "launch": grok, "conversation": named}}),
            &stored_agy,
            AgentKind::Grok,
            true,
            true,
            true,
        ),
    ] {
        assert_eq!(grok.harness, LaunchHarness::GrokBuild);
        let source = farhelm_proto::SessionInfo {
            launch: source.clone(),
            agent_kind: source.agent_kind(),
            invocation: source.display_command(),
            restart_offer: RestartOffer::Resume,
            persistent_hook_setup: PersistentHookSetup::NotRequested,
            cwd: "/work".into(),
            ..rest_harness::session("source", 1)
        };
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let (h, local) = spliced_replace_harness(client, vec![source.clone()]).await;
        // Blocked alerts on, so every launch must also carry the blocked-agent instruction the saved settings call for.
        let stored_ntfy = h
            .store
            .save_ntfy_config(farhelm_proto::ntfy::SaveSettings {
                enabled: true,
                server_url: "https://ntfy.sh".into(),
                topic: "alerts".into(),
                priority: farhelm_proto::ntfy::Priority::Default,
                token: None,
                notify_waiting: None,
                notify_blocked: Some(true),
                custom_blocked_criteria: Some("the build is red".into()),
                ask_agents_when_blocked: None,
                grace_period_secs: None,
                quiet_hours: None,
            })
            .await
            .ok()
            .unwrap();
        let expected_extra = farhelm_proto::ntfy::blocked_instructions(&stored_ntfy);
        assert!(
            expected_extra.is_some(),
            "the premise: blocked alerts are on"
        );
        let fleet = h.fleet.clone();
        let exchange = tokio::spawn(async move {
            let (read, write) = tokio::io::split(peer);
            let mut reader = FrameReader::new(read);
            let mut writer = FrameWriter::new(write);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let (req_id, launch, consent, selector) = match request {
                ControlMsg::RestartSession {
                    req_id,
                    with,
                    setup_persistent_hooks,
                    named_start,
                    session_id,
                    extra_instructions,
                    ..
                } if suffix == "restart" => {
                    assert_eq!(session_id, "source");
                    assert_eq!(extra_instructions, expected_extra);
                    assert_eq!(with.is_some(), named_start.is_some());
                    (
                        req_id,
                        with.unwrap_or(source.launch),
                        setup_persistent_hooks.allows(kind),
                        named_start,
                    )
                }
                ControlMsg::CreateSession {
                    req_id,
                    launch: Some(launch),
                    setup_persistent_hooks,
                    named_start,
                    extra_instructions,
                    ..
                } if suffix != "restart" => {
                    assert_eq!(extra_instructions, expected_extra);
                    (req_id, launch, setup_persistent_hooks, named_start)
                }
                other => panic!("{suffix} sent an unexpected request {other:?}"),
            };
            assert_eq!(launch.agent_kind(), kind);
            assert_eq!(consent, expected);
            assert_eq!(
                selector.as_ref().map(|start| start.conversation.as_str()),
                named_start.then_some(named)
            );
            let id = if suffix == "restart" {
                "source"
            } else {
                "new-session"
            };
            let session = farhelm_proto::SessionInfo {
                invocation: launch.display_command(),
                launch,
                agent_kind: kind,
                ..rest_harness::session(id, 2)
            };
            fleet.edit(local, |script| {
                script.sessions.retain(|session| session.id != id);
                script.sessions.push(session.clone());
            });
            let reply = if suffix == "restart" {
                ControlMsg::SessionRestarted { req_id, session }
            } else {
                ControlMsg::SessionCreated { req_id, session }
            };
            writer.write_control(&reply).await.unwrap();
            if suffix == "replace" {
                let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::DeleteSession {
                    req_id, session_id, ..
                } = request
                else {
                    panic!("expected the old session's delete, got {request:?}");
                };
                assert_eq!(session_id, "source");
                fleet.edit(local, |script| {
                    script.sessions.retain(|session| session.id != session_id)
                });
                writer
                    .write_control(&ControlMsg::SessionDeleted {
                        notice_paths: Vec::new(),
                        req_id,
                        archived: false,
                        notice: None,
                    })
                    .await
                    .unwrap();
            }
        });
        h.await_refreshed(local).await;
        let key = store::SessionKey::new(local, "source");
        assert!(h.store.has_cached_session(&key).await.unwrap());
        h.store
            .set_agent_hook_setup(AgentKind::Grok, opted_in)
            .await
            .unwrap();
        assert_eq!(
            h.store.agent_hook_setup_enabled(kind).await.unwrap(),
            expected
        );
        // Targeted Restart can route with membership alone. A missing display payload must not alter the consent
        // or introduce a whole-host listing round trip.
        if suffix == "restart" && !named_start {
            let changed = h.store.conn().call("poison the cached display payload", move |conn| {
                Ok(conn.execute("UPDATE session_cache SET info_json = 'bad json' WHERE host_id = ?1 AND session_id = 'source'", [local])?)
            }).await.unwrap();
            assert_eq!(changed, 1);
            assert!(h.store.has_cached_session(&key).await.unwrap());
            assert!(
                h.store
                    .cached_session(local, "source")
                    .await
                    .unwrap()
                    .is_none()
            );
            h.fleet.edit(local, |script| {
                script.truncated = true;
                script.sessions.retain(|session| session.id != "source");
            });
        }
        let path = if suffix.is_empty() {
            "/api/sessions".into()
        } else {
            h.local_session_uri(&format!("/api/sessions/source/{suffix}"))
        };
        let (status, text) = post_text(&h, &path, body).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{suffix}: {text}");
        tokio::time::timeout(Duration::from_secs(10), exchange)
            .await
            .unwrap()
            .unwrap();
    }
}

/// A replace whose request is dropped after its create reached the host still
/// deletes the source.
///
/// Why it matters: axum drops a handler's future when the client goes away (a
/// dropped connection, the client's own request timeout on a slow create),
/// and a replace is a create followed by a delete. Run on the request's task,
/// a drop between the two left the new session created and the source never
/// deleted, usually with no error anywhere (R-S6GA7).
/// Specified: once the create has been sent, dropping the
/// request loses only the reply; the delete of the source still reaches the
/// host.
#[farhelm_testtrace::test]
async fn a_replace_dropped_after_its_create_still_deletes_the_source() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    let fleet = harness.fleet.clone();
    let (create_seen_tx, create_seen_rx) = tokio::sync::oneshot::channel();
    let (answer_tx, answer_rx) = tokio::sync::oneshot::channel::<()>();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        let _ = create_seen_tx.send(());
        // Answered only once the request that asked for it is gone.
        answer_rx.await.unwrap();
        let created = SessionInfo {
            id: "sess-2".into(),
            ..rest_harness::session("sess-1", 1_700_000_500)
        };
        // Kept in step with the reply, as in the other replace tests (see
        // `spliced_replace_harness`).
        fleet.edit(local, |script| script.sessions.push(created.clone()));
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            }))
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        fleet.edit(local, |script| script.sessions.retain(|s| s.id != "sess-1"));
        writer
            .write_control(&ControlMsg::SessionDeleted {
                notice_paths: Vec::new(),
                req_id,
                archived: false,
                notice: None,
            })
            .await
            .unwrap();
        session_id
    });

    harness.await_refreshed(local).await;
    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-1/replace"))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from("{}"))
        .unwrap();
    let call = tokio::spawn(tower::ServiceExt::oneshot(harness.router(), request));
    tokio::time::timeout(std::time::Duration::from_secs(10), create_seen_rx)
        .await
        .expect("test premise: the replace must send its create")
        .expect("test premise: the fake supervisor must still be running");
    // The client goes away, which is axum dropping the handler's future.
    call.abort();
    let dropped = call.await;
    assert!(
        dropped.as_ref().is_err_and(|join| join.is_cancelled()),
        "test premise: the request must still be in flight when it is dropped, got {dropped:?}"
    );
    answer_tx.send(()).unwrap();

    let deleted = tokio::time::timeout(std::time::Duration::from_secs(10), peer)
        .await
        .expect("the source's delete must still be sent after the request is dropped")
        .unwrap();
    assert_eq!(deleted, "sess-1");
}

/// Spec: a plain Replace (no `with` body) of a session the host lists as a structured yolo launch records no remembered
/// permissions and no recent setup.
///
/// Why: a plain Replace copies the source row's settings, and that row is what the owning host listed, which a remote
/// host controls. Recording them as the user's choice let a compromised host set the helm-wide default to yolo just by
/// listing such a row and waiting for the user to press Replace. Only settings the user chose in the GUI (the
/// launcher's Replace with, the composer) may do that.
#[farhelm_testtrace::test]
async fn a_plain_replace_records_no_launch_choices_from_the_listed_row() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, LaunchPermission, LaunchSelection};

    let yolo = LaunchSelection {
        custom_agent: None,
        guarded_reviewer: None,
        permission_flags: None,
        harness: farhelm_proto::LaunchHarness::Codex,
        model: None,
        effort: None,
        permissions: Some(LaunchPermission::Yolo),
        wrapper_prefix: None,
        container: None,
        workspace_trust: Some(true),
    };
    let mut source = rest_harness::session("yolo-src", 1_700_000_000);
    source.launch = crate::launches::test_agent_launch(yolo.clone());
    source.invocation = "codex --dangerously-bypass-approvals-and-sandbox".to_string();
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client_side, vec![source]).await;
    // YOLO launch on the fixture's ask-first host; the guard
    // is not what this test is about (see `yolo_guard`'s own tests).
    allow_yolo_here(&harness.store).await;
    let fleet = harness.fleet.clone();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        let mut created = rest_harness::session("yolo-new", 1_700_000_500);
        created.launch = crate::launches::test_agent_launch(yolo);
        fleet.edit(local, |script| script.sessions.push(created.clone()));
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            }))
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession { req_id, .. } = request else {
            panic!("expected DeleteSession, got {request:?}");
        };
        fleet.edit(local, |script| {
            script.sessions.retain(|s| s.id != "yolo-src")
        });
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

    harness.await_refreshed(local).await;
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/yolo-src/replace"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    peer.await.unwrap();
    let reply: serde_json::Value = serde_json::from_str(&body).expect("a JSON reply");
    assert_eq!(
        reply.get("delete_notice"),
        None,
        "a delete without a notice adds no field: {reply}"
    );

    let (_, preferences) = get_json(&harness, "/api/preferences").await;
    assert_eq!(
        preferences.get("remembered_permissions"),
        None,
        "a plain Replace must not remember the listed row's permissions: {preferences}"
    );
    assert!(
        harness
            .store
            .launch_history(local, "local-identity")
            .await
            .unwrap()
            .is_empty(),
        "a plain Replace must not add the listed row's launch to recent setups"
    );
}

/// Run one Replace with a wrapper in its `with` body to completion, and return
/// the helm's preferences and its recent setups for the host afterwards.
///
/// The helm starts out remembering a different wrapper for the same agent and
/// YOLO permissions, so a caller sees both a value wrongly written and one
/// wrongly cleared. The two callers differ only in `settings_from_source`,
/// which makes the difference between their results the flag's alone.
async fn remembered_after_replace_with(
    settings_from_source: bool,
) -> (serde_json::Value, Vec<store::LaunchHistoryEntry>) {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, LaunchPermission, LaunchSelection};

    let selection = LaunchSelection {
        custom_agent: None,
        guarded_reviewer: None,
        permission_flags: None,
        harness: farhelm_proto::LaunchHarness::Codex,
        model: None,
        effort: None,
        permissions: Some(LaunchPermission::Guarded),
        wrapper_prefix: Some(vec!["listed-wrapper".into(), "--".into()]),
        container: None,
        workspace_trust: None,
    };
    let mut source = rest_harness::session("wrapped-src", 1_700_000_000);
    source.launch = crate::launches::test_agent_launch(LaunchSelection {
        permissions: Some(LaunchPermission::Yolo),
        ..selection.clone()
    });
    let cwd = source.cwd.clone();
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client_side, vec![source]).await;
    let fleet = harness.fleet.clone();
    let listed = selection.clone();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        // The user's own earlier launch, then the Replace's create.
        for id in ["own-choice", "wrapped-new"] {
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::CreateSession { req_id, launch, .. } = request else {
                panic!("expected CreateSession, got {request:?}");
            };
            let launch = launch.expect("the create names its launch");
            if id == "wrapped-new" {
                assert_eq!(
                    launch
                        .agent_selection()
                        .and_then(|sent| sent.wrapper_prefix.clone()),
                    listed.wrapper_prefix,
                    "the replacement still starts through the wrapper"
                );
            }
            let mut created = rest_harness::session(id, 1_700_000_500);
            created.launch = launch;
            fleet.edit(local, |script| script.sessions.push(created.clone()));
            writer
                .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                    req_id,
                    session: created,
                }))
                .await
                .unwrap();
        }
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession { req_id, .. } = request else {
            panic!("expected DeleteSession, got {request:?}");
        };
        fleet.edit(local, |script| {
            script.sessions.retain(|s| s.id != "wrapped-src")
        });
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

    harness.await_refreshed(local).await;
    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({
            "cwd": "/own",
            "confirm_yolo": true,
            "launch": {
                "harness": "codex", "permissions": "yolo", "wrapper_prefix": ["own-wrapper"],
            },
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let (_, before) = get_json(&harness, "/api/preferences").await;
    assert_eq!(
        before["remembered_wrapper_prefixes"],
        serde_json::json!({ "codex": ["own-wrapper"] }),
        "test premise: the user's own launch was remembered"
    );
    assert_eq!(before["remembered_permissions"], "yolo");

    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/wrapped-src/replace"),
        serde_json::json!({
            "with": { "cwd": cwd, "title": "replacement", "launch": selection },
            "settings_from_source": settings_from_source,
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    peer.await.unwrap();

    let (_, preferences) = get_json(&harness, "/api/preferences").await;
    let history = harness
        .store
        .launch_history(local, "local-identity")
        .await
        .unwrap();
    (preferences, history)
}

/// Spec (R-2ET33): a Replace whose `with` was copied from the listed session
/// starts through that session's wrapper but leaves the remembered wrapper,
/// the remembered permissions and the recent setups as the user's own last
/// launch left them.
///
/// Why: this is Replace as guarded instead. The wrapper is a command line the
/// owning host listed, so a remote host or an agent may have written it.
/// Remembering it would run it on every host the user launches on next, and
/// the body alone looks exactly like the launcher's Replace with.
#[farhelm_testtrace::test]
async fn a_replace_with_settings_copied_from_the_source_remembers_nothing() {
    let (preferences, history) = remembered_after_replace_with(true).await;
    assert_eq!(
        preferences["remembered_wrapper_prefixes"],
        serde_json::json!({ "codex": ["own-wrapper"] }),
        "the listed wrapper must not replace the user's own: {preferences}"
    );
    assert_eq!(
        preferences["remembered_permissions"], "yolo",
        "nor may the guarded answer change the remembered mode: {preferences}"
    );
    assert_eq!(
        history.len(),
        1,
        "only the user's own launch is a recent setup"
    );
}

/// Spec (R-2ET33, R-0S4WZ): the same body without the copied mark, which is
/// what the launcher's Replace with sends, is the user's own choice and is
/// remembered as any create's settings are.
///
/// Why: the mark exists to separate these two requests. If the helm stopped
/// remembering every `with`, the test beside this one would still pass while
/// Replace with quietly lost the user's choices.
#[farhelm_testtrace::test]
async fn a_replace_with_the_user_chose_is_still_remembered() {
    let (preferences, history) = remembered_after_replace_with(false).await;
    assert_eq!(
        preferences["remembered_wrapper_prefixes"],
        serde_json::json!({ "codex": ["listed-wrapper", "--"] }),
        "{preferences}"
    );
    // Guarded is Codex's default, which is remembered as no mode at all.
    assert_eq!(
        preferences.get("remembered_permissions"),
        None,
        "{preferences}"
    );
    assert_eq!(history.len(), 2, "the replacement joins the recent setups");
}

/// Spec: when the source's Delete completes with a notice, the Replace reply
/// carries it as `delete_notice` beside the new session's own fields, with
/// its ID only when saved. A failed save never loses the replacement.
///
/// Why: Replace's source removal is a Delete, and a checkout that could not
/// be archived must never be released silently; its notice is shown wherever
/// a Delete's result is (R-74JV4). Replace keeps the
/// source's folder, so this is not expected in normal use, but the helm
/// passes on whatever the host's Delete reports rather than assuming it away.
/// The reply stays a session object so a client that ignores the field is
/// unaffected.
#[farhelm_testtrace::test]
async fn a_replace_reply_carries_the_source_deletes_notice() {
    for save in [true, false] {
        timely_replace_notice(save).await;
    }
}

/// Replace must report the source's notice even if its own result is the
/// new session, including when only the inline copy can reach the user.
async fn timely_replace_notice(save: bool) {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame};

    // The old and new IDs must both differ from the name the user saw before Replace.
    let mut source = rest_harness::session("noted-src", 1_700_000_000);
    source.title = "Original shell".into();
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client_side, vec![source]).await;
    if !save {
        refuse_cleanup_notice(&harness);
    }
    let fleet = harness.fleet.clone();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        let created = rest_harness::session("noted-new", 1_700_000_500);
        fleet.edit(local, |script| script.sessions.push(created.clone()));
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            }))
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession { req_id, .. } = request else {
            panic!("expected DeleteSession, got {request:?}");
        };
        fleet.edit(local, |script| {
            script.sessions.retain(|s| s.id != "noted-src")
        });
        writer
            .write_control(&ControlMsg::SessionDeleted {
                notice_paths: vec!["/work/bar".into()],
                req_id,
                archived: false,
                notice: Some("The managed checkout at /work/bar was not archived".to_string()),
            })
            .await
            .unwrap();
    });

    harness.await_refreshed(local).await;
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/noted-src/replace"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    peer.await.unwrap();
    let body: serde_json::Value = serde_json::from_str(&body).expect("a JSON reply");
    assert_eq!(
        body["id"],
        harness.local_session_ref("noted-new"),
        "the reply is still the new session"
    );
    assert_eq!(
        body["delete_notice"], "The managed checkout at /work/bar was not archived",
        "the source delete's notice reaches the caller verbatim"
    );
    assert_eq!(
        body["delete_notice_paths"],
        serde_json::json!(["/work/bar"])
    );
    if save {
        let id = saved_cleanup_id(
            &harness,
            "The managed checkout at /work/bar was not archived",
            "Original shell",
            "/work/bar",
        )
        .await;
        assert_eq!(body["delete_notice_id"], id);
    } else {
        assert!(body.get("delete_notice_id").is_none());
        assert!(harness.store.notices().await.unwrap().notices.is_empty());
    }
}

/// Give the source a command whose conversation can become resumable.
/// The generic fixture command has no reporting integration or resume command.
fn replace_source(id: &str, yolo: bool) -> farhelm_proto::SessionInfo {
    let mut source = rest_harness::session(id, 1_700_000_000);
    source.invocation = "claude {farhelm_args}".into();
    source.launch = farhelm_proto::SessionLaunch::Command(farhelm_proto::CommandLaunch {
        command: source.invocation.clone(),
        yolo,
        agent: Some(farhelm_proto::LaunchHarness::Claude),
        custom_agent: None,
        resume: Some("claude --resume {conversation} {farhelm_args}".into()),
    });
    source.agent_kind = source.launch.agent_kind();
    source
}

/// A protocol failure can recur with the exact same words on another
/// launch. Keep everything except the run identity fixed across the race.
fn failed_replace_source(run: farhelm_proto::FailedRun) -> farhelm_proto::SessionInfo {
    let mut source = rest_harness::session("guarded-src", 1_700_000_000);
    source.launch = crate::launches::compile(
        serde_json::from_value(serde_json::json!({"harness": "antigravity-acp"})).unwrap(),
    )
    .unwrap();
    source.agent_kind = source.launch.agent_kind();
    source.invocation = source.launch.display_command();
    source.status = farhelm_proto::SessionStatus::Error {
        detail: "session failed".into(),
        failed_run: Some(run),
        agent_ended: false,
    };
    source
}

/// If a fresh read cannot confirm the displayed run, even an intentional
/// single Replace or a confirmed YOLO retry must leave the user with only
/// the original session. A missing identity needn't mean the run changed.
#[farhelm_testtrace::test]
async fn replace_refuses_a_changed_failed_run_before_creating() {
    use farhelm_proto::FailedRun;
    let shown = FailedRun::Id([1; 16]);
    let source = failed_replace_source(shown);
    let (client, server) = tokio::io::duplex(64 * 1024);
    let (h, local) = spliced_replace_harness(client, vec![source]).await;
    let (observe, peer) = silent_supervisor(server);
    h.await_refreshed(local).await;
    let cached = h
        .store
        .cached_session(local, "guarded-src")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(cached.failed_run_guard(), Some(shown));
    assert!(!cached.restart_offer.can_restart());
    assert!(cached.tabs.is_empty());
    for current in [FailedRun::Id([2; 16]), FailedRun::Unknown] {
        h.fleet.edit(local, |script| {
            script.sessions[0] = failed_replace_source(current);
        });
        for bulk in [false, true] {
            let path = h.local_session_uri("/api/sessions/guarded-src/replace");
            let (status, reply) = post_text(&h, &path, serde_json::json!({
                "bulk": bulk, "failed_run": shown, "refuse_if_tabs_open": true, "confirm_yolo": true,
            })).await;
            assert_eq!(status, axum::http::StatusCode::CONFLICT, "{reply}");
            assert!(reply.contains("same failed run"), "{reply}");
        }
    }
    observe.send(()).unwrap();
    peer.await.unwrap();
}

/// A queued Replace has only the action selected at the press. The owning
/// host may have learned of a conversation while the row was off screen.
/// A fresh Resume offer refuses even a confirmed YOLO retry and a guarded
/// answer that supplies a new launch. Neither may reach CreateSession.
#[farhelm_testtrace::test]
async fn bulk_replace_checks_the_live_offer_before_creating() {
    use farhelm_proto::{RestartOffer, SessionStatus};

    let mut source = replace_source("source", true);
    source.status = SessionStatus::Interrupted;
    let (client, server) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client, vec![source]).await;
    let (observe, peer) = silent_supervisor(server);
    harness.await_refreshed(local).await;
    let shown = harness
        .store
        .cached_session(local, "source")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(shown.status, SessionStatus::Interrupted);
    assert_eq!(shown.restart_offer, RestartOffer::NotCaptured);
    assert!(shown.tabs.is_empty());
    harness.fleet.edit(local, |script| {
        script.sessions[0].restart_offer = RestartOffer::Resume;
    });

    for body in [
        serde_json::json!({"bulk": true, "only_if_nothing_alive": true, "confirm_yolo": true}),
        serde_json::json!({
            "bulk": true, "only_if_nothing_alive": true,
            "with": {"cwd": "/source", "command": {"command": "agent", "yolo": false}},
        }),
    ] {
        let path = harness.local_session_uri("/api/sessions/source/replace");
        let (status, reply) = post_text(&harness, &path, body).await;
        assert_eq!(status, axum::http::StatusCode::CONFLICT, "{reply}");
        assert!(reply.contains("can now resume"), "{reply}");
    }
    observe.send(()).unwrap();
    peer.await.unwrap();
}

/// Replace must carry the user's guard all the way to the source Delete.
///
/// A tab may open during creation, even after a batch checked the source
/// (R-MSEN9). A bulk Replace requires the same guard on both calls. A
/// single Replace remains intentional even when the source offers Resume.
/// Neither form can skip an unreadable launch record.
#[farhelm_testtrace::test]
async fn a_replace_forwards_its_source_delete_precondition() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, DeleteGuard, Frame};

    for (body, expected, bulk) in [
        (
            serde_json::json!({ "only_if_nothing_alive": true }),
            DeleteGuard::NothingAlive,
            false,
        ),
        (
            serde_json::json!({ "only_if_agent_ended": true }),
            DeleteGuard::AgentEnded,
            false,
        ),
        (
            serde_json::json!({ "refuse_if_tabs_open": true }),
            DeleteGuard::NoTabs,
            false,
        ),
        (
            serde_json::json!({ "only_if_agent_ended": true, "refuse_if_tabs_open": true }),
            DeleteGuard::NothingAlive,
            false,
        ),
        (serde_json::json!({}), DeleteGuard::Unconditional, false),
        (
            serde_json::json!({ "bulk": true, "only_if_nothing_alive": true }),
            DeleteGuard::NothingAlive,
            true,
        ),
        (
            serde_json::json!({ "bulk": true, "refuse_if_tabs_open": true }),
            DeleteGuard::NoTabs,
            true,
        ),
        (
            serde_json::json!({ "bulk": true, "failed_run": "abababababababababababababababab", "refuse_if_tabs_open": true }),
            DeleteGuard::FailedRun {
                run: farhelm_proto::FailedRun::Id([0xab; 16]),
                refuse_if_tabs_open: true,
            },
            true,
        ),
    ] {
        let mut source = replace_source("guarded-src", false);
        if bulk {
            if let Some(run) = expected.failed_run() {
                source = failed_replace_source(run);
            } else if expected == DeleteGuard::NoTabs {
                // A missing terminal qualifies for a batch without proving exit.
                source.status = farhelm_proto::SessionStatus::Unknown;
                source.terminal_missing = true;
            } else {
                source.status = farhelm_proto::SessionStatus::Interrupted;
            }
            assert_eq!(DeleteGuard::for_session(&source), expected);
        } else {
            source.restart_offer = farhelm_proto::RestartOffer::Resume;
        }
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let (harness, local) = spliced_replace_harness(client_side, vec![source]).await;
        let fleet = harness.fleet.clone();
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::CreateSession {
                req_id,
                bulk_replace,
                ..
            } = request
            else {
                panic!("expected CreateSession, got {request:?}");
            };
            assert_eq!(
                bulk_replace,
                bulk.then(|| farhelm_proto::BulkReplace {
                    session_id: "guarded-src".into(),
                    guard: expected,
                })
            );
            let created = rest_harness::session("guarded-new", 1_700_000_500);
            fleet.edit(local, |script| script.sessions.push(created.clone()));
            writer
                .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                    req_id,
                    session: created,
                }))
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::DeleteSession {
                req_id,
                bulk_replace,
                force_damaged_records: false,
                session_id,
                guard,
                ..
            } = request
            else {
                panic!("expected DeleteSession, got {request:?}");
            };
            assert_eq!(bulk_replace, bulk);
            assert_eq!(session_id, "guarded-src");
            fleet.edit(local, |script| {
                script.sessions.retain(|s| s.id != "guarded-src")
            });
            writer
                .write_control(&ControlMsg::SessionDeleted {
                    notice_paths: Vec::new(),
                    req_id,
                    archived: false,
                    notice: None,
                })
                .await
                .unwrap();
            guard
        });

        harness.await_refreshed(local).await;
        let (status, reply) = post_text(
            &harness,
            &harness.local_session_uri("/api/sessions/guarded-src/replace"),
            body.clone(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}: {reply}");
        assert_eq!(peer.await.unwrap(), expected, "{body}");
    }
}

/// The simplest replace: a live, raw-invocation source. R-FHFW5's contract
/// is a NEW id carrying the source's cwd, title, and invocation, with the
/// old id gone from the list at once — this pins that promise against the
/// real handler and a scripted supervisor. The removed source's read/unread
/// row goes too, as it does for a plain delete (R-FT2PX): replace used to leave it behind.
/// A move from another client must be refused once Replace has copied the
/// original's group. Otherwise a successful move could vanish at cleanup.
/// The source's blocked mark is cleared and not inherited: the replacement
/// is a fresh agent that has asked nothing (R-KAMR0). Likewise its row
/// must never inherit the old session's late successes.
#[farhelm_testtrace::test]
async fn replace_of_a_live_raw_session_creates_a_new_id_and_removes_the_old() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    let fleet = harness.fleet.clone();
    let (delete_seen, deletion) = tokio::sync::oneshot::channel();
    let (allow_delete, held_delete) = tokio::sync::oneshot::channel();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();

        // The create half: cwd, title, and invocation copied verbatim from
        // the source; no overrides, no idempotency key (the
        // request body below sends none).
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession {
            prompt: None,
            named_start: None,
            req_id,
            cwd,
            launch,
            title,
            intent_key,
            ..
        } = request
        else {
            panic!("expected CreateSession, got {request:?}");
        };
        assert_eq!(cwd, "/sess-1");
        assert_eq!(
            launch,
            Some(farhelm_proto::SessionLaunch::plain_command("agent"))
        );
        assert_eq!(title, Some("sess-1".to_string()));
        assert_eq!(intent_key, None);
        let created = SessionInfo {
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
            id: "sess-2".into(),
            title: "sess-1".into(),
            created_at: 1_700_000_500,
            last_activity_at: 1_700_000_500,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/sess-1".into(),
            canonical_cwd: None,
            invocation: "agent".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("agent"),
            status: farhelm_proto::SessionStatus::Unknown,
            annotation: None,
            restart_offer: farhelm_proto::RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        // See `spliced_replace_harness`'s doc: the fixture is updated BEFORE
        // the reply that tells the client about it, matching what a REAL
        // supervisor's own list would already show if asked — a background
        // refresh this create's `Unknown` status triggers can otherwise read
        // this harness's still-stale scripted list before the peer gets
        // here and overwrite the row `record_session` just wrote.
        fleet.edit(local, |script| script.sessions.push(created.clone()));
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            }))
            .await
            .unwrap();

        // The delete half: the OLD id, sent only once the new one exists.
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        delete_seen.send(()).unwrap();
        held_delete.await.unwrap();
        // Same ordering rule as the create half, mirrored for the delete:
        // the fixture drops the source before the reply that tells the
        // client it is gone.
        fleet.edit(local, |script| script.sessions.retain(|s| s.id != "sess-1"));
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

    harness.await_refreshed(local).await;
    let viewer_host = rest_harness::local_id(&harness.store).await;
    harness
        .store
        .mark_seen(
            &store::SessionKey::new(viewer_host, "sess-1"),
            1_700_000_000,
        )
        .await
        .unwrap();
    assert_eq!(
        harness
            .store
            .seen_activity(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .get(&store::SessionKey::new(viewer_host, "sess-1")),
        Some(&1_700_000_000),
        "fixture premise: the source's seen-state row exists before the replace"
    );
    harness
        .store
        .raise_notification_marks(
            &store::SessionKey::new(viewer_host, "sess-1"),
            2,
            crate::store::NotificationMark::Cleared,
        )
        .await
        .unwrap();
    assert_eq!(
        harness
            .store
            .notification_marks(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .get(&store::SessionKey::new(viewer_host, "sess-1")),
        Some(&(2, 2)),
        "fixture premise: the source's notification marks exist before the replace"
    );
    assert!(
        harness
            .store
            .set_pinned(&store::SessionKey::new(viewer_host, "sess-1"), true)
            .await
            .unwrap()
    );
    assert!(
        harness
            .store
            .pinned_sessions(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .contains(&store::SessionKey::new(viewer_host, "sess-1")),
        "fixture premise: source pin exists"
    );
    let source = store::SessionKey::new(viewer_host, "sess-1");
    let replacement = store::SessionKey::new(viewer_host, "sess-2");
    assert!(
        harness
            .store
            .mark_blocked(&source)
            .await
            .unwrap()
            .newly_blocked,
        "fixture premise: the source is blocked"
    );
    let group = harness
        .store
        .create_session_group("Work".into(), vec![source.clone()])
        .await
        .unwrap();
    let view = harness
        .store
        .session_group_projection(std::slice::from_ref(&source))
        .await
        .unwrap();
    assert_eq!(view.roster[0].id, group);
    assert_eq!(view.placements[&source].group, Some(group));
    let successes = &harness.manager.late_successes;
    successes.record(&source, super::LateAction::Restart);
    assert!(!successes.get(&source).is_empty());
    let replace_uri = harness.local_session_uri("/api/sessions/sess-1/replace");
    let ((status, body), ()) = tokio::join!(
        post_text(&harness, &replace_uri, serde_json::json!({})),
        async {
            tokio::time::timeout(std::time::Duration::from_secs(10), deletion)
                .await
                .expect("fixture premise: Replace sent its source Delete")
                .expect("fixture premise: supervisor peer is still running");
            let move_uri = harness.local_session_uri("/api/sessions/sess-1/group");
            let (status, body) = tokio::time::timeout(
                std::time::Duration::from_secs(5),
                put_json(
                    &harness,
                    &move_uri,
                    serde_json::json!({ "target": "ungrouped" }),
                ),
            )
            .await
            .expect("a viewer write must answer while the peer holds Delete");
            assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
            assert!(
                body.as_str()
                    .is_some_and(|words| words.contains("this session is being removed")),
                "{body}"
            );
            allow_delete.send(()).unwrap();
        }
    );
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert!(successes.get(&source).is_empty());
    assert!(successes.get(&replacement).is_empty());
    assert!(
        harness
            .store
            .blocked_sessions(&[source.clone(), replacement.clone()])
            .await
            .unwrap()
            .is_empty(),
        "Replace clears the source's blocked mark and the replacement inherits none"
    );
    let view = harness
        .store
        .session_group_projection(&[source.clone(), replacement.clone()])
        .await
        .unwrap();
    assert_eq!(view.roster[0].members, 1);
    assert_eq!(view.placements[&source].group, None);
    assert_eq!(view.placements[&replacement].group, Some(group));
    assert!(
        harness
            .store
            .seen_activity(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .is_empty(),
        "the replaced source's seen-state row must not survive it"
    );
    assert!(
        harness
            .store
            .notification_marks(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .is_empty(),
        "the replaced source's notification marks must not survive it"
    );
    assert!(
        !harness
            .store
            .pinned_sessions(&[store::SessionKey::new(viewer_host, "sess-1")])
            .await
            .unwrap()
            .contains(&store::SessionKey::new(viewer_host, "sess-1")),
        "deleted source pin must be cleared"
    );
    assert!(
        harness
            .store
            .pinned_sessions(&[store::SessionKey::new(viewer_host, "sess-2")])
            .await
            .unwrap()
            .contains(&store::SessionKey::new(viewer_host, "sess-2")),
        "replacement inherits the pin"
    );
    let session: farhelm_proto::SessionInfo = serde_json::from_str(&body).unwrap();
    assert_eq!(session.id, harness.local_session_ref("sess-2"));
    assert_eq!(session.cwd, "/sess-1");
    assert_eq!(session.title, "sess-1");
    assert_eq!(session.invocation, "agent");

    // Waits for the background refresh this create's `Unknown` status
    // triggered to actually finish (`refresh_to_completion`'s own doc: the
    // second request arriving proves the first has committed), so this
    // assertion proves the STABLE fixture state rather than winning — or
    // losing — a scheduling race against that refresh.
    harness.refresh_to_completion(local).await;
    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-2")],
        "the old id must be gone and the new one routable at once, with no \
         wait for a refresh"
    );

    peer.await.unwrap();
}

/// A CREATE reply that replays the SOURCE's own id is refused before any
/// delete is sent — the reachable idempotency-key-reuse case
/// `do_replace_session`'s own `accept_result` veto exists to catch,
/// mirroring `clone_for_agent`'s identical guard.
///
/// The collision is real, not merely hostile-peer input: a same-host
/// replace with no field overrides reconstructs the EXACT fingerprint the
/// source's own creation used (same cwd, title, raw invocation,
/// default dimensions), so a caller that reuses the source's own
/// creation key hits a legitimate reservation REPLAY at the target, which
/// answers with the source row rather than a new one. Accepting that reply
/// would send `DeleteSession` for the id just "created", forget it, and
/// report success describing the session it had just destroyed — violating
/// every promise replace makes. This pins the refusal instead.
#[farhelm_testtrace::test]
async fn a_create_reply_that_replays_the_source_id_is_refused_before_any_delete() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        // A REPLAY: the target answers with the SOURCE's own row rather
        // than a new one, exactly as a supervisor's fingerprint match would
        // for a create key already used to make "sess-1" itself.
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: SessionInfo {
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
                    id: "sess-1".into(),
                    title: "sess-1".into(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: None,
                    cwd: "/sess-1".into(),
                    canonical_cwd: None,
                    invocation: "agent".into(),
                    launch: farhelm_proto::SessionLaunch::plain_command("agent"),
                    status: farhelm_proto::SessionStatus::Running,
                    annotation: None,
                    restart_offer: farhelm_proto::RestartOffer::default(),
                    tabs: Vec::new(),
                    github_repo: None,
                    working_copy: None,
                    notifications: Vec::new(),
                },
            }))
            .await
            .unwrap();
        // No `DeleteSession` must follow: `do_create_session`'s veto refuses
        // BEFORE any bookkeeping (see `CreateSpec::accept_result`'s own
        // "Two phases" doc), so `do_replace_session` never reaches its own
        // delete call — this peer reads nothing more.
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({"intent_key": "reused-key"}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("no replacement was made") && body.contains("a key that has not been used"),
        "the refusal must tell the caller which key mistake to fix: {body}"
    );

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-1")],
        "a rejected replay must leave the source exactly as it was — no delete was ever sent"
    );

    peer.await.unwrap();
}

/// Spec: plain Replace of a legacy session (one created before launch
/// kinds) is refused with a remedy naming Replace with, and nothing is
/// created or deleted.
///
/// Why: a legacy launch carries no YOLO answer and was never classified,
/// so copying it as a new session would launch something nobody described
/// under the new rules (R-EY4Z6). The refusal must
/// come before the create, or the user would be left with two sessions.
#[farhelm_testtrace::test]
async fn plain_replace_of_a_legacy_session_is_refused_with_its_remedy() {
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let source = farhelm_proto::SessionInfo {
        invocation: "claude --model opus".to_string(),
        launch: farhelm_proto::SessionLaunch::Legacy {
            invocation: "claude --model opus".to_string(),
            agent_kind: farhelm_proto::AgentKind::Claude,
            resume_template: None,
        },
        ..rest_harness::session("sess-1", 1_700_000_000)
    };
    let (harness, local) = spliced_replace_harness(client_side, vec![source]).await;
    let (observe, peer) = silent_supervisor(peer_side);
    harness.await_refreshed(local).await;
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
    assert!(
        body.contains("before launch kinds") && body.contains("Replace with"),
        "{body}"
    );
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// Even without a token, ignoring the endpoint could bill the host's own
/// Codex account. Reject the create before contacting the supervisor.
#[farhelm_testtrace::test]
async fn codex_direct_refuses_a_host_endpoint_before_dispatch() {
    use serde_json::json;
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let (observe, responder) = silent_supervisor(peer);
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@build.example",
            rest_harness::HostScript {
                identity: Some("build".into()),
                peer: Some(client),
                ..Default::default()
            },
        )
        .await;
    let h = builder.start().await;
    h.await_refreshed(host).await;
    let credentials = json!({"codex": {"base_url": "https://codex.example/v1"}});
    h.store
        .save_host_credentials(
            host,
            serde_json::from_value(credentials).unwrap(),
            Some("build".into()),
        )
        .await
        .unwrap();
    assert!(
        crate::hosts::codex_endpoint_configured(&h.state, host)
            .await
            .unwrap()
    );
    let (status, text) = post_text(
        &h,
        "/api/sessions",
        json!({
            "host": host, "cwd": "~",
            "launch": {"harness": "codex-direct", "permissions": "guarded"}
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{text}");
    assert!(text.contains("Codex API endpoint"), "{text}");
    observe
        .send(())
        .expect("observe no dispatched work after refusal");
    responder.await.unwrap();
}

/// An old client can still select or declare Cursor. Both requests must fail
/// before environment registration, a create, or a restart that could stop
/// the source. Plain Replace copies the saved launch without compiling it,
/// so a check only in the compiler would let that request through.
#[farhelm_testtrace::test]
async fn cursor_requests_leave_the_source_and_launch_defaults_intact() {
    check_retired_requests("cursor", "Cursor", "cursor-agent --force", None).await;
}

/// Even a named Restart with must not turn an old Grok session into a
/// Grok Build session. A missing resume command still explains the refusal.
#[farhelm_testtrace::test]
async fn old_grok_requests_leave_the_source_and_launch_defaults_intact() {
    check_retired_requests(
        "grok",
        "Grok (old)",
        "grok --no-leader --always-approve",
        Some("no stored resume command"),
    )
    .await;
}

/// Give the helm a connected supervisor that will fail the test on a
/// mutation. A refusal must precede any side effect, including a change
/// to launch history or a new host registration.
async fn check_retired_requests(
    harness: &str,
    label: &str,
    program: &str,
    restart_reason: Option<&str>,
) {
    use farhelm_proto::{Place, SessionInfo, SessionLaunch};
    use serde_json::json;

    let selection = json!({"harness": harness});
    let command = json!({"agent": harness, "command": "wrapper {farhelm_args}", "yolo": false});
    let start = program
        .split_ascii_whitespace()
        .chain(["{farhelm_args}"])
        .map(str::to_owned)
        .collect();
    let saved = [
        (
            "selected",
            SessionLaunch::Agent {
                selection: serde_json::from_value(selection.clone()).unwrap(),
                start,
                resume: None,
                custom_reporting: None,
            },
        ),
        (
            "declared",
            SessionLaunch::Command(serde_json::from_value(command.clone()).unwrap()),
        ),
    ];
    let sources = saved
        .iter()
        .map(|(id, launch)| {
            launch.validate_new().expect("valid pre-upgrade launch");
            SessionInfo {
                invocation: launch.display_command(),
                agent_kind: launch.agent_kind(),
                restart_offer: if launch.is_old_grok() {
                    farhelm_proto::RestartOffer::NoResumeCommand
                } else {
                    farhelm_proto::RestartOffer::NoConversationReporting
                },
                launch: launch.clone(),
                ..rest_harness::session(id, 1)
            }
        })
        .collect();
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let (h, local) = spliced_replace_harness(client, sources).await;
    let (observe, peer) = silent_supervisor(peer);
    h.await_refreshed(local).await;
    let preferences = h.store.preferences().await.unwrap();
    for request in [
        json!({"cwd": "~", "launch": selection}),
        json!({"cwd": "~", "command": command}),
    ] {
        let environment = json!({
            "place": Place::PodmanHost(local), "recipe": "dev", "request": request,
        });
        for (path, body) in [
            ("/api/sessions", request),
            ("/api/environment-sessions", environment),
        ] {
            let (status, text) = post_text(&h, path, body).await;
            assert_eq!(
                status,
                axum::http::StatusCode::BAD_REQUEST,
                "{path}: {text}"
            );
            assert!(
                text.contains(label) && text.contains("Change or remove"),
                "{path}: {text}"
            );
        }
    }
    for (id, launch) in saved {
        let cached = || h.store.cached_session(local, id);
        let source = cached().await.unwrap().unwrap();
        assert_eq!(source.launch, launch);
        if restart_reason.is_some() {
            assert!(!source.launch.has_resume());
            assert_eq!(
                source.restart_offer,
                farhelm_proto::RestartOffer::NoResumeCommand
            );
        }
        for (action, body) in [
            ("replace", json!({})),
            ("restart", json!({})),
            ("restart", json!({"with": {"harness": "codex"}})),
            (
                "restart",
                json!({"with": {"harness": "grok-build"},
                "conversation": "019a0000-0000-7000-8000-00000000c0de"}),
            ),
        ] {
            let path = h.local_session_uri(&format!("/api/sessions/{id}/{action}"));
            let (status, text) = post_text(&h, &path, body).await;
            if let Some(reason) = restart_reason.filter(|_| action == "restart") {
                assert_eq!(status, axum::http::StatusCode::CONFLICT, "{path}: {text}");
                assert!(text.contains(reason), "{path}: {text}");
                assert!(
                    !text.contains("saved command and permissions"),
                    "{path}: {text}"
                );
            } else {
                assert_eq!(
                    status,
                    axum::http::StatusCode::BAD_REQUEST,
                    "{path}: {text}"
                );
                assert!(
                    text.contains(label) && text.contains("Replace with"),
                    "{path}: {text}"
                );
            }
        }
        assert_eq!(cached().await.unwrap().unwrap().launch, launch);
    }
    assert_eq!(h.store.preferences().await.unwrap(), preferences);
    assert!(
        h.store
            .launch_history(local, "local-identity")
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        !h.store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .any(|row| row.is_session_owned())
    );
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// Legacy launches have only a recorded integration kind. The presence
/// of the saved resume template still distinguishes an unverified command
/// from a missing one. Neither case can authorize stopping the agent.
#[farhelm_testtrace::test]
async fn legacy_grok_restart_refuses_for_the_recorded_offer() {
    use farhelm_proto::{AgentKind, RestartOffer, SessionInfo, SessionLaunch};
    let sources = [
        (
            "without",
            None,
            RestartOffer::NoResumeCommand,
            "no stored resume command",
        ),
        (
            "with",
            Some(vec![
                "grok".into(),
                "--no-leader".into(),
                "--resume".into(),
                "{conversation}".into(),
            ]),
            RestartOffer::NotCaptured,
            farhelm_proto::OLD_GROK_RESTART_UNAVAILABLE,
        ),
    ];
    let rows = sources
        .iter()
        .map(|(id, template, offer, _)| SessionInfo {
            invocation: "grok --no-leader".into(),
            agent_kind: AgentKind::Grok,
            launch: SessionLaunch::Legacy {
                invocation: "grok --no-leader".into(),
                agent_kind: AgentKind::Grok,
                resume_template: template.clone(),
            },
            restart_offer: *offer,
            ..rest_harness::session(id, 1)
        })
        .collect();
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let (h, local) = spliced_replace_harness(client, rows).await;
    let (observe, peer) = silent_supervisor(peer);
    h.await_refreshed(local).await;
    for (id, _, offer, reason) in sources {
        let cached = h.store.cached_session(local, id).await.unwrap().unwrap();
        assert_eq!(cached.restart_offer, offer);
        let path = h.local_session_uri(&format!("/api/sessions/{id}/restart"));
        let (status, text) =
            post_text(&h, &path, serde_json::json!({"stop_if_running": true})).await;
        assert_eq!(status, axum::http::StatusCode::CONFLICT, "{path}: {text}");
        assert!(text.contains(reason), "{path}: {text}");
    }
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// A command's text is opaque. Removing its declaration and correcting
/// its placeholders lets the user keep running the program they named.
#[test]
fn an_undeclared_cursor_agent_command_keeps_its_own_words() {
    let command = farhelm_proto::CommandLaunch {
        command: "cursor-agent --model 'literal name'".into(),
        agent: None,
        custom_agent: None,
        yolo: false,
        resume: None,
    };
    assert_eq!(
        super::resolve_launch_request(farhelm_proto::LaunchRequest::Command(command.clone()), None)
            .unwrap(),
        farhelm_proto::SessionLaunch::Command(command),
    );
}

/// Plain Replace of an agent launch copies its stored launch exactly —
/// selection, composed start and resume commands — rather than composing
/// anew through today's catalog.
///
/// Why: R-QK6P5 has plain Replace copy the launch as stored; recompiling
/// could change an older choice (a catalog change, a retired flag) behind
/// a confirmation that promised the same settings.
#[farhelm_testtrace::test]
async fn replace_of_an_agent_launch_copies_its_stored_launch() {
    use farhelm_proto::{LaunchEffort, LaunchHarness, LaunchSelection};

    let selection = LaunchSelection {
        custom_agent: None,
        guarded_reviewer: None,
        permission_flags: None,
        harness: LaunchHarness::Claude,
        model: Some("claude-opus-4-6".to_string()),
        effort: Some(LaunchEffort::High.into()),
        permissions: None,
        wrapper_prefix: None,
        container: None,
        workspace_trust: None,
    };
    // A launch an older catalog composed: the start command carries a flag
    // today's compiler would not write, which a recompile would lose.
    let stored = farhelm_proto::SessionLaunch::Agent {
        custom_reporting: None,
        selection: selection.clone(),
        start: vec![
            "claude".to_string(),
            "--model".to_string(),
            "claude-opus-4-6".to_string(),
            "--older-flag".to_string(),
            "{farhelm_args}".to_string(),
        ],
        resume: Some(vec![
            "claude".to_string(),
            "--resume".to_string(),
            "{conversation}".to_string(),
            "{farhelm_args}".to_string(),
        ]),
    };
    assert_plain_replace_copies_stored_launch(stored, true).await;
    // A command launch reaches the listing by its own fields, so its copy in
    // the YOLO answer needs its own round trip.
    assert_plain_replace_copies_stored_launch(yolo_command("wrapped-agent {farhelm_args}"), true)
        .await;
}

/// A command launch the user marked as running without checks.
fn yolo_command(command: &str) -> farhelm_proto::SessionLaunch {
    farhelm_proto::SessionLaunch::Command(farhelm_proto::CommandLaunch {
        custom_agent: None,
        command: command.to_string(),
        yolo: true,
        agent: None,
        resume: None,
    })
}

/// A command with an initial prompt must fail before the app is asked
/// about YOLO. Removing the prompt leaves a launch the user can confirm,
/// but an agent making the same request must still get Replace's refusal.
/// Otherwise the shared dispatch check could offer an override to an agent
/// or ask the user to authorize a launch that can't work. When the host
/// permits the command, only the agent's Replace binds its approved path.
#[farhelm_testtrace::test]
async fn launch_dispatch_checks_the_prompt_before_applying_the_callers_yolo_rule() {
    use super::{CreateOrigin, LaunchForDispatch, check_launch_for_dispatch};
    use crate::SupervisorError;
    use farhelm_proto::ErrorKind;

    let h = rest_harness::idle_helm().await;
    let (claim, client) = super::create_target(&h.state, None).await.unwrap();
    assert!(!host_yolo_without_asking(&h.store, claim.host).await);
    let mode = crate::workspace_trust::try_without_workspace_trust(yolo_command("run")).unwrap();
    assert_eq!(mode.as_launch().yolo(), Some(true));
    let request = || LaunchForDispatch {
        mode: &mode,
        prompt: None,
        named_start: None,
        goal_consent: None,
        cwd: Some("/project"),
        expected_cwd: None,
        origin: CreateOrigin::User,
        agent_replace: false,
        confirm_yolo: false,
        settings_from_source: false,
        custom_registration: None,
    };
    let check = |request| check_launch_for_dispatch(&h.state, &claim, &client, request);
    let invalid = check(LaunchForDispatch {
        prompt: Some("hello"),
        ..request()
    })
    .await
    .err()
    .expect("a command cannot take a first message");
    let invalid = invalid.downcast_ref::<SupervisorError>().unwrap();
    assert_eq!(invalid.kind(), ErrorKind::InvalidRequest);
    assert!(invalid.message().contains("initial prompt"));

    let unconfirmed = check(request()).await.err().expect("missing confirmation");
    assert!(unconfirmed.is::<crate::yolo_guard::YoloNeedsConfirmation>());
    let user = check(LaunchForDispatch {
        confirm_yolo: true,
        ..request()
    })
    .await
    .expect("the user's confirmed command can run");
    assert_eq!(user.approved_cwd, None);
    // Deliberately leave the confirmation set. Only the origin decides
    // whether the caller gets to use it.
    let agent = || LaunchForDispatch {
        origin: CreateOrigin::Agent {
            agent_wrapper_supplied: false,
            wrapper_approved: false,
        },
        agent_replace: true,
        confirm_yolo: true,
        ..request()
    };
    let refused = check(agent())
        .await
        .err()
        .expect("an agent cannot use the user's override");
    let refused = refused.downcast_ref::<SupervisorError>().unwrap();
    assert_eq!(refused.kind(), ErrorKind::Unauthorized);
    assert!(refused.message().contains("farhelm agent replace"));

    allow_yolo_here(&h.store).await;
    let approved = check(agent()).await.unwrap();
    assert_eq!(approved.approved_cwd.as_deref(), Some("/project"));
}

/// A YOLO approval covers the launch its question showed (R-WCVME,
/// R-QT4W7). The app's listing can lag behind the host, so only the helm's
/// live read can notice that the session's launch is another one by now;
/// copying it anyway would run something unchecked that the user never saw.
///
/// Specified, for an agent launch and for a command launch: the helm has
/// listed the session, and then its launch changes on the host. A confirmed
/// Replace naming the listed launch is refused with a 409 that says so. It is
/// not the YOLO refusal, which would ask the question again. The host gets
/// neither a create nor a delete, and the original stays listed.
#[farhelm_testtrace::test]
async fn a_yolo_answer_for_another_launch_replaces_nothing() {
    let agent = |model: &str| {
        crate::launches::compile(
            serde_json::from_value(serde_json::json!({
                "harness": "codex", "model": model, "permissions": "yolo",
            }))
            .unwrap(),
        )
        .unwrap()
    };
    for (shown, now) in [
        (agent("gpt-6-astra"), agent("gpt-6-sol")),
        (yolo_command("wrapped-agent"), yolo_command("other-agent")),
    ] {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let (observe, peer) = silent_supervisor(peer_side);
        let source = farhelm_proto::SessionInfo {
            invocation: shown.display_command(),
            launch: shown,
            ..rest_harness::session("sess-1", 1_700_000_000)
        };
        let (harness, local) = spliced_replace_harness(client_side, vec![source]).await;
        harness.await_refreshed(local).await;
        let (_, listing) = get_json(&harness, "/api/sessions").await;
        harness
            .fleet
            .edit(local, |script| script.sessions[0].launch = now.clone());
        let (status, headers, body) = post_text_headers(
            &harness,
            &harness.local_session_uri("/api/sessions/sess-1/replace"),
            serde_json::json!({
                "confirm_yolo": true,
                "expected_launch": listing["sessions"][0]["launch"],
            }),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
        assert!(
            body.contains("settings changed, so nothing was replaced"),
            "{body}"
        );
        assert!(!headers.contains_key(farhelm_proto::http::YOLO_CONFIRMATION_HEADER));
        let (_, value) = get_json(&harness, "/api/sessions").await;
        assert_eq!(row_ids(&value), [harness.local_session_ref("sess-1")]);
        observe.send(()).unwrap();
        peer.await.unwrap();
    }
}

/// Plain Replace retains true, false and omitted trust without consulting
/// current Settings, and sends a Guarded Codex launch an earlier helm stored
/// (before protocol 106) to the supervisor word for word. The wire assertion
/// also catches recompilation that loses historical argv, rather than
/// checking only selection metadata.
///
/// Why the hand-written Guarded case: since protocol 106 the compiler leaves
/// Codex's effort and trust out of the command and spells Guarded as
/// `--approve-for-me`, so the compiled fixtures below no longer carry any of
/// the `-c` words a launch saved by an earlier helm still has. Those saved
/// launches must keep working on plain Replace (R-QK6P5, R-JRBR8), with the
/// supervisor filling the old trust marker (R-B4ZCE); a recompile here would
/// silently trade them for today's words. The words are written out rather
/// than taken from the compiler for the same reason: the compiler no longer
/// produces them. The case is Guarded, not YOLO, so it also covers the Replace
/// that needs no YOLO confirmation.
#[farhelm_testtrace::test]
async fn plain_replace_retains_stored_workspace_trust_and_historical_words() {
    use farhelm_proto::{
        LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection, SessionLaunch,
    };

    // A Guarded Codex launch with effort `high` and trust granted, exactly as
    // the helm compiled it before protocol 106: effort as a `-c` override, the
    // `-a`/`-s`/`-c approvals_reviewer` Guarded flags, and the trust marker,
    // with the resume command sharing that prefix.
    let prefix = [
        "codex",
        "-c",
        "model_reasoning_effort=high",
        "-a",
        "on-request",
        "-s",
        "workspace-write",
        "-c",
        r#"approvals_reviewer="auto_review""#,
        "-c",
        "{codex:trusted-cwd}",
    ];
    let words = |tail: &[&str]| -> Vec<String> {
        prefix
            .iter()
            .chain(tail)
            .map(|word| (*word).to_string())
            .collect()
    };
    let earlier_guarded = SessionLaunch::Agent {
        custom_reporting: None,
        selection: LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: None,
            effort: Some(LaunchEffort::High.into()),
            permissions: Some(LaunchPermission::Guarded),
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: Some(true),
        },
        start: words(&["{farhelm_args}"]),
        resume: Some(words(&["resume", "{conversation}", "{farhelm_args}"])),
    };
    // Premise: today's compiler would compose this selection differently, so
    // only a byte-for-byte copy can produce the words asserted on the wire.
    let SessionLaunch::Agent { selection, .. } = &earlier_guarded else {
        unreachable!("built as an agent launch above");
    };
    assert_ne!(
        crate::launches::compile(selection.clone()).unwrap(),
        earlier_guarded,
        "premise: the earlier helm's words differ from today's composition"
    );
    assert_plain_replace_copies_stored_launch(earlier_guarded, false).await;

    for trust in [None, Some(false), Some(true)] {
        let mut stored = crate::launches::compile(LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Yolo),
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: trust,
        })
        .unwrap();
        let SessionLaunch::Agent { start, resume, .. } = &mut stored else {
            panic!("fixture must compile an agent launch");
        };
        start.insert(1, "--historical-flag".into());
        resume
            .as_mut()
            .expect("Codex has a resume command")
            .insert(1, "--historical-flag".into());
        assert_plain_replace_copies_stored_launch(stored, true).await;
    }
}

/// Exercise the complete plain-Replace route against an exact stored launch.
/// The peer accepts only create then delete, so a new trust ownership query
/// fails instead of silently changing this same-folder retention policy.
///
/// `yolo` is whether the stored launch counts as YOLO: such a Replace is first
/// refused with the confirmation header and then sent with the confirmation
/// and the launch as the helm's own listing gave it, which the app shows and
/// sends back. That one must equal the launch read live, or no YOLO session
/// could be replaced at all. Any other Replace is sent once without either and
/// must not be refused.
async fn assert_plain_replace_copies_stored_launch(
    stored: farhelm_proto::SessionLaunch,
    yolo: bool,
) {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};

    assert_eq!(
        crate::yolo_guard::create_is_yolo(&stored),
        yolo,
        "premise: the stored launch's YOLO classification decides the confirmation asserted below"
    );
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let source = SessionInfo {
        invocation: stored.display_command(),
        launch: stored.clone(),
        ..rest_harness::session("sess-1", 1_700_000_000)
    };
    let (harness, local) = spliced_replace_harness(client_side, vec![source]).await;
    // A new Codex composition would consult ownership with this switch on.
    // The peer below accepts only Create, so even a new ownership read is a
    // regression, regardless of whether its answer would retain the same trust.
    harness
        .store
        .set_agent_trust(farhelm_proto::LaunchHarness::Codex, true)
        .await
        .unwrap();
    // Confirmation permits copying this stored launch; it must not recompile
    // the launch or replace its historical choices with today's defaults.
    let fleet = harness.fleet.clone();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, launch, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        assert_eq!(launch.as_ref(), Some(&stored));

        let created = SessionInfo {
            id: "sess-2".to_string(),
            launch: stored,
            ..rest_harness::session("sess-2", 1_700_000_500)
        };
        fleet.edit(local, |script| script.sessions.push(created.clone()));
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            }))
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        fleet.edit(local, |script| script.sessions.retain(|s| s.id != "sess-1"));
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

    harness.await_refreshed(local).await;
    let (_, listing) = get_json(&harness, "/api/sessions").await;
    if yolo {
        let (refused, headers, _) = post_text_headers(
            &harness,
            &harness.local_session_uri("/api/sessions/sess-1/replace"),
            serde_json::json!({}),
        )
        .await;
        assert_eq!(refused, axum::http::StatusCode::CONFLICT);
        assert_eq!(
            headers[farhelm_proto::http::YOLO_CONFIRMATION_HEADER],
            farhelm_proto::http::YOLO_CONFIRMATION_REQUIRED
        );
    }
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        if yolo {
            serde_json::json!({
                "confirm_yolo": true,
                "expected_launch": listing["sessions"][0]["launch"],
            })
        } else {
            serde_json::json!({})
        },
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert_eq!(
        serde_json::from_str::<SessionInfo>(&body).unwrap().id,
        harness.local_session_ref("sess-2")
    );
    peer.await.unwrap();
}

/// If the create fails, the source is untouched: the handler returns before
/// ever sending a delete, and the row stays listed exactly as it was — the
/// "nothing was lost" half of `do_replace_session`'s asymmetric failure
/// rule (see its own doc).
#[farhelm_testtrace::test]
async fn a_create_refusal_leaves_the_source_listed() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind, Frame};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        writer
            .write_frame(&Frame::control(&ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                req_id,
                message: "working directory does not exist: /sess-1".into(),
                kind: ErrorKind::InvalidRequest,
            }))
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let (status, headers, body) = post_text_headers(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
    assert!(body.contains("does not exist"), "{body}");
    assert!(!says_the_replacement_exists(&headers), "none was created");

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(row_ids(&value), vec![harness.local_session_ref("sess-1")]);

    peer.await.unwrap();
}

/// A refusal after creation leaves both rows. Rolling the create back would
/// kill the agent the user asked for, so the reply says which session to
/// delete and why Farhelm couldn't remove it.
#[farhelm_testtrace::test]
async fn a_delete_failure_after_a_successful_create_explains_cleanup_and_leaves_both_rows() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind, Frame, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    let fleet = harness.fleet.clone();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        let created = SessionInfo {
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
            id: "sess-2".into(),
            title: "sess-1".into(),
            created_at: 1_700_000_500,
            last_activity_at: 1_700_000_500,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/sess-1".into(),
            canonical_cwd: None,
            invocation: "agent".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("agent"),
            status: farhelm_proto::SessionStatus::Unknown,
            annotation: None,
            restart_offer: farhelm_proto::RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        // See `spliced_replace_harness`'s doc: this test's whole point is
        // what the LIST shows after the failure below, so the fixture must
        // not itself be the reason "sess-2" is missing from it — updated
        // before the reply, like every other successful create in this file.
        fleet.edit(local, |script| script.sessions.push(created.clone()));
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            }))
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        // No fixture change here: the supervisor REFUSED the delete, so
        // "sess-1" genuinely still exists on the (simulated) far end too —
        // unlike the happy-path tests, this peer must NOT remove it.
        writer
            .write_frame(&Frame::control(&ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                req_id,
                message: "supervisor lost the process table entry".into(),
                kind: ErrorKind::Internal,
            }))
            .await
            .unwrap();
    });

    harness.await_refreshed(local).await;
    let (status, headers, body) = post_text_headers(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        "{body}"
    );
    assert!(says_the_replacement_exists(&headers), "{headers:?}");
    assert_eq!(
        body,
        "The new session started, but the original (older) session couldn't be removed: \
         supervisor lost the process table entry. Delete the original when you're ready."
    );

    // See `replace_of_a_live_raw_session_creates_a_new_id_and_removes_the_old`'s
    // own comment on why this waits for the create's background refresh to
    // finish before reading the list.
    harness.refresh_to_completion(local).await;
    let (_, value) = get_json(&harness, "/api/sessions").await;
    let mut ids = row_ids(&value);
    ids.sort();
    assert_eq!(
        ids,
        vec![
            harness.local_session_ref("sess-1"),
            harness.local_session_ref("sess-2")
        ],
        "both sessions must stay listed until the user removes the old one by hand"
    );

    peer.await.unwrap();
}

/// The original can go by another route while its replacement starts: a Delete
/// that an agent asked for, say. Replace then has nothing left to do. A reply that
/// both sessions still exist would send the user looking for one that does not
/// (R-WBB7X).
///
/// Specified: on an ordinary host, for a plain Replace and a Replace with, a
/// supervisor that answers the removal with not-found makes Replace succeed
/// with the replacement, with no notice, and the helm stops listing the
/// original at once, before the host's next list says so.
#[farhelm_testtrace::test]
async fn a_replace_whose_original_is_gone_by_its_removal_succeeds() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind};

    for body in [
        serde_json::json!({}),
        serde_json::json!({
            "with": { "cwd": "/sess-1", "command": {"command": "override-agent", "yolo": false} }
        }),
    ] {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let (harness, local) = spliced_replace_harness(
            client_side,
            vec![rest_harness::session("sess-1", 1_700_000_000)],
        )
        .await;
        assert!(
            !harness.manager.status(local).unwrap().is_session_owned,
            "premise: an ordinary host"
        );
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::CreateSession { req_id, .. } = request else {
                panic!("expected CreateSession, got {request:?}");
            };
            // The host's own list keeps the original throughout, so only
            // Replace itself can drop its row.
            let created = rest_harness::session("sess-2", 1_700_000_500);
            writer
                .write_control(&ControlMsg::SessionCreated {
                    req_id,
                    session: created,
                })
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::DeleteSession {
                req_id, session_id, ..
            } = request
            else {
                panic!("expected DeleteSession, got {request:?}");
            };
            assert_eq!(session_id, "sess-1");
            writer
                .write_control(&ControlMsg::Error {
                    create_unaccepted: false,
                    lasting_refusal: false,
                    req_id,
                    message: "no such session: sess-1".into(),
                    kind: ErrorKind::NotFound,
                })
                .await
                .unwrap();
        });

        harness.await_refreshed(local).await;
        let (status, reply) = post_text(
            &harness,
            &harness.local_session_uri("/api/sessions/sess-1/replace"),
            body.clone(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}: {reply}");
        let reply: serde_json::Value = serde_json::from_str(&reply).unwrap();
        let replacement = harness.local_session_ref("sess-2");
        assert_eq!(reply["id"], replacement, "{body}");
        assert_eq!(reply.get("delete_notice"), None, "{body}");
        let (_, listed) = get_json(&harness, "/api/sessions").await;
        assert_eq!(row_ids(&listed), vec![replacement], "{body}");
        peer.await.unwrap();
    }
}

/// A Delete that an agent sent can still be running when the user presses
/// Replace. The create waits for it on the host, and the helm clears the
/// original's group, pin and mute when it ends. The replacement would start
/// without them, beside a plain success, although Replace promises to carry them
/// (R-0X06T, R-CPW3S, R-AVVY5). A list that no longer has the original clears the
/// group alone, and the group itself goes with its only member.
///
/// Specified: an original that is alone in a collapsed group, pinned below another
/// session and muted is deleted during the create, once through this helm and once
/// by somebody else, with a refresh finding it gone. Replace succeeds, and the
/// replacement is in the same group (ID, name, place and collapse), at the same
/// pin position, with the same mute. The original has nothing left.
#[farhelm_testtrace::test]
async fn a_replacement_keeps_the_group_pin_and_mute_of_an_original_deleted_meanwhile() {
    use farhelm_proto::session_requests::UpdateSessionGroup;
    use farhelm_proto::{ControlMsg, ErrorKind};

    for through_this_helm in [true, false] {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(rest_harness::FakeSupervisor::accept(peer_side));
        let (harness, local) = spliced_replace_harness(
            client_side,
            vec![
                rest_harness::session("sess-0", 1_700_000_000),
                rest_harness::session("sess-1", 1_700_000_000),
            ],
        )
        .await;
        harness.await_refreshed(local).await;
        let mut peer = peer.await.unwrap();

        let key = |id: &str| store::SessionKey::new(local, id);
        let store = &harness.store;
        let group = store
            .create_session_group("Projects".into(), vec![key("sess-1")])
            .await
            .unwrap();
        store
            .update_session_group(
                group,
                UpdateSessionGroup {
                    name: None,
                    collapsed: Some(true),
                },
            )
            .await
            .unwrap();
        for id in ["sess-0", "sess-1"] {
            store.set_pinned(&key(id), true).await.unwrap();
        }
        let until = crate::session_mute::now_ms() + 3_600_000;
        assert_eq!(
            store
                .mute_session(&key("sess-1"), Some(until), None)
                .await
                .unwrap(),
            Some(true)
        );
        let carried = async |id: &str| {
            let keys = [key(id)];
            let view = store.session_group_projection(&keys).await.unwrap();
            let placed = view.placements.get(&keys[0]);
            (
                view.roster,
                placed.and_then(|placed| placed.group),
                placed.and_then(|placed| placed.pin_position),
                store.session_mutes(&keys).await.unwrap().remove(&keys[0]),
            )
        };
        let before = carried("sess-1").await;
        assert_eq!((before.1, before.2), (Some(group), Some(1)), "premise");

        let uri = harness.local_session_uri("/api/sessions/sess-1/replace");
        let ((status, reply), ()) =
            tokio::join!(post_text(&harness, &uri, serde_json::json!({})), async {
                let ControlMsg::CreateSession { req_id: create, .. } = peer.recv().await else {
                    panic!("expected CreateSession");
                };
                if through_this_helm {
                    answer_a_delete_of_sess_1(&harness, local, &mut peer).await;
                } else {
                    harness.fleet.edit(local, |script| {
                        script.sessions.retain(|session| session.id != "sess-1");
                    });
                    harness.refresh_to_completion(local).await;
                }
                assert!(
                    carried("sess-1").await.0.is_empty(),
                    "premise: the group went with the original"
                );
                let session = rest_harness::session("sess-2", 1_700_000_500);
                harness.fleet.edit(local, |script| {
                    script.sessions.push(session.clone());
                });
                peer.send(&ControlMsg::SessionCreated {
                    req_id: create,
                    session,
                })
                .await;
                let ControlMsg::DeleteSession { req_id, .. } = peer.recv().await else {
                    panic!("expected DeleteSession");
                };
                peer.send(&ControlMsg::Error {
                    create_unaccepted: false,
                    lasting_refusal: false,
                    req_id,
                    message: "no such session: sess-1".into(),
                    kind: ErrorKind::NotFound,
                })
                .await;
            });
        assert_eq!(status, axum::http::StatusCode::OK, "{reply}");
        assert_eq!(
            carried("sess-2").await,
            before,
            "through this helm: {through_this_helm}"
        );
        let original = carried("sess-1").await;
        assert_eq!((original.1, original.2, original.3), (None, None, None));
    }
}

/// While the original still exists, the user's latest choice about it is what the
/// replacement gets, also when it was made during a slow create. The sessions of
/// a host without an identity are never in the helm's stored list, so a check of
/// that list alone would take every one of them for deleted and pin the session
/// again. Not looking at such a host at all would lose the pin of one that really
/// was deleted.
///
/// Specified, for a pinned original on such a host: unpinned during the create, it
/// gives a replacement that is not pinned. Deleted through this helm during the
/// create, it gives one that is.
#[farhelm_testtrace::test]
async fn a_host_without_an_identity_tells_a_deleted_original_from_an_unpinned_one() {
    use farhelm_proto::{ControlMsg, ErrorKind};

    for deleted in [false, true] {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(rest_harness::FakeSupervisor::accept(peer_side));
        let harness = rest_harness::FleetBuilder::new()
            .await
            .local(rest_harness::HostScript {
                identity: None,
                sessions: vec![rest_harness::session("sess-1", 1_700_000_000)],
                peer: Some(client_side),
                ..rest_harness::HostScript::default()
            })
            .await
            .start()
            .await;
        let local = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(local).await;
        let mut peer = peer.await.unwrap();
        let source = store::SessionKey::new(local, "sess-1");
        assert!(harness.store.set_pinned(&source, true).await.unwrap());

        let uri = harness.local_session_uri("/api/sessions/sess-1/replace");
        let ((status, reply), ()) =
            tokio::join!(post_text(&harness, &uri, serde_json::json!({})), async {
                let ControlMsg::CreateSession { req_id: create, .. } = peer.recv().await else {
                    panic!("expected CreateSession");
                };
                if deleted {
                    answer_a_delete_of_sess_1(&harness, local, &mut peer).await;
                } else {
                    assert!(harness.store.set_pinned(&source, false).await.unwrap());
                }
                assert!(
                    harness
                        .store
                        .pinned_sessions(std::slice::from_ref(&source))
                        .await
                        .unwrap()
                        .is_empty(),
                    "premise: the original has no pin when the create ends"
                );
                let session = rest_harness::session("sess-2", 1_700_000_500);
                harness.fleet.edit(local, |script| {
                    script.sessions.push(session.clone());
                });
                peer.send(&ControlMsg::SessionCreated {
                    req_id: create,
                    session,
                })
                .await;
                let ControlMsg::DeleteSession { req_id, .. } = peer.recv().await else {
                    panic!("expected DeleteSession");
                };
                let answer = if deleted {
                    ControlMsg::Error {
                        create_unaccepted: false,
                        lasting_refusal: false,
                        req_id,
                        message: "no such session: sess-1".into(),
                        kind: ErrorKind::NotFound,
                    }
                } else {
                    ControlMsg::SessionDeleted {
                        notice_paths: Vec::new(),
                        req_id,
                        notice: None,
                        archived: false,
                    }
                };
                peer.send(&answer).await;
            });
        assert_eq!(status, axum::http::StatusCode::OK, "{reply}");
        let replacement = store::SessionKey::new(local, "sess-2");
        let pinned = harness
            .store
            .pinned_sessions(&[source, replacement.clone()])
            .await
            .unwrap();
        let expected = if deleted { vec![replacement] } else { vec![] };
        assert_eq!(
            pinned.into_iter().collect::<Vec<_>>(),
            expected,
            "deleted: {deleted}"
        );
    }
}

/// Delete `sess-1` through the helm to its end, with `peer` answering as its
/// host, whose list no longer has it either: a refresh could otherwise bring the
/// session back.
async fn answer_a_delete_of_sess_1(
    harness: &rest_harness::Harness,
    host: store::HostId,
    peer: &mut rest_harness::FakeSupervisor,
) {
    use farhelm_proto::ControlMsg;

    harness.fleet.edit(host, |script| {
        script.sessions.retain(|session| session.id != "sess-1");
    });
    let uri = harness.local_session_uri("/api/sessions/sess-1");
    let ((status, body), ()) = tokio::join!(delete_text(harness, &uri), async {
        let ControlMsg::DeleteSession { req_id, .. } = peer.recv().await else {
            panic!("expected DeleteSession");
        };
        peer.send(&ControlMsg::SessionDeleted {
            notice_paths: Vec::new(),
            req_id,
            notice: None,
            archived: false,
        })
        .await;
    });
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
}

/// Replace reads the original's group, pin and mute before its create. If that
/// fails, its error says that nothing was started, and the user will press
/// Replace again on the strength of it.
///
/// Specified: with the pins table gone, Replace answers with an internal error in
/// those words and without the marker of an existing replacement, and sends the
/// host nothing.
#[farhelm_testtrace::test]
async fn a_replace_that_cannot_read_the_viewer_state_starts_nothing() {
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);
    let harness = rest_harness::spliced_helm_listing(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    harness
        .store
        .break_session_pins_table_for_test()
        .await
        .expect("drop the table for the fixture");
    let (status, headers, body) = post_text_headers(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        "{body}"
    );
    assert!(!says_the_replacement_exists(&headers), "{headers:?}");
    assert!(
        body.starts_with(
            "could not read the original's group, pin and mute, so nothing was started"
        ),
        "{body}"
    );
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// A delete whose frame reaches the peer, but whose CONNECTION ends before
/// any reply comes back, is NOT the same failure as an explicit refusal —
/// `ReplacementExists::removal_error` draws the line between them. The
/// supervisor may have completed the deletion and lost only the
/// confirmation, so the reply must not claim the source definitely still
/// exists (unlike the explicit-refusal test above); it must say the
/// replacement is real and that the source's fate needs checking.
///
/// Dropping the PEER's own `reader`/`writer` does NOT model this: this
/// harness's spliced relay deliberately keeps the manager-side connection
/// open after a scripted peer's own exchange ends (`rest_harness`'s own
/// module doc — "a spliced peer's EXIT is deliberately not propagated"),
/// so a peer that simply stops talking leaves `client.delete_session`
/// waiting forever rather than failing it. The connection has to be killed
/// from the OUTSIDE instead — `ScriptedFleet::kill_connection`, the same
/// primitive the reconnect-path tests use — timed with a handshake so it
/// fires only once the delete frame has genuinely reached the peer.
#[farhelm_testtrace::test]
async fn a_delete_lost_after_the_supervisor_applied_it_reports_an_unknown_outcome() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    let fleet = harness.fleet.clone();
    // Signals that the delete frame has been read, so the connection is
    // only killed once the request has GENUINELY reached the peer — killing
    // it any earlier would test `NotSent`, not `SentUnanswered`.
    let (delete_seen_tx, delete_seen_rx) = tokio::sync::oneshot::channel();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        let created = SessionInfo {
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
            id: "sess-2".into(),
            title: "sess-1".into(),
            created_at: 1_700_000_500,
            last_activity_at: 1_700_000_500,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/sess-1".into(),
            canonical_cwd: None,
            invocation: "agent".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("agent"),
            status: farhelm_proto::SessionStatus::Unknown,
            annotation: None,
            restart_offer: farhelm_proto::RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        fleet.edit(local, |script| script.sessions.push(created.clone()));
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            }))
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession { session_id, .. } = request else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        // The supervisor APPLIES the delete — the fixture drops "sess-1",
        // modeling that reality — but never gets to answer: the test kills
        // the connection out from under this exchange the moment it learns
        // the frame arrived (see `delete_seen_tx` below), which is what
        // actually produces `SupervisorTransportError::SentUnanswered` on
        // the client side.
        fleet.edit(local, |script| script.sessions.retain(|s| s.id != "sess-1"));
        let _ = delete_seen_tx.send(());
    });

    harness.await_refreshed(local).await;
    let kill_fleet = harness.fleet.clone();
    let replace_uri = harness.local_session_uri("/api/sessions/sess-1/replace");
    let (status, headers, body) = {
        let post = post_text_headers(&harness, &replace_uri, serde_json::json!({}));
        let kill = async move {
            delete_seen_rx
                .await
                .expect("peer dropped before reading the delete");
            kill_fleet.kill_connection(local);
        };
        let (response, ()) = tokio::join!(post, kill);
        response
    };
    assert_eq!(
        status,
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        "{body}"
    );
    assert!(says_the_replacement_exists(&headers), "{headers:?}");
    assert_eq!(
        body,
        "The new session started, but Farhelm couldn't confirm that the original (older) \
         session was removed (the supervisor connection closed after the request was sent). \
         If the original is still listed once the host is connected, delete it."
    );

    peer.await.unwrap();
}

/// A failed copy of the group, pin and mute stops Replace after its create, with
/// both sessions left. An unmarked reply would make the launcher say that
/// nothing was launched, although the replacement is running (R-WBB7X).
///
/// Specified: with the pins table lost during the create, the create is answered
/// and no removal follows. The reply carries the marker and explains how
/// to clean up after the failed copy.
#[farhelm_testtrace::test]
async fn a_replace_that_could_not_copy_the_viewer_state_says_the_replacement_exists() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    let fleet = harness.fleet.clone();
    let store = harness.store.clone();
    let (finished, mut held) = tokio::sync::oneshot::channel::<()>();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        // Not before: Replace also reads the pin ahead of its create, and would
        // then start nothing.
        store
            .break_session_pins_table_for_test()
            .await
            .expect("drop the table for the fixture");
        let mut session = rest_harness::session("sess-2", 1_700_000_500);
        session.cwd = "/sess-1".into();
        fleet.edit(local, |script| script.sessions.push(session.clone()));
        writer
            .write_control(&ControlMsg::SessionCreated { req_id, session })
            .await
            .unwrap();
        tokio::select! {
            biased;
            frame = reader.read_frame() => panic!("the original must be kept: {frame:?}"),
            _ = &mut held => {}
        }
    });
    harness.await_refreshed(local).await;

    let (status, headers, body) = post_text_headers(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        "{body}"
    );
    assert!(says_the_replacement_exists(&headers), "{headers:?}");
    assert!(
        body.starts_with(
            "The new session started. Delete the original (older) session when you're ready. \
             Farhelm couldn't copy its group, pin or mute settings: "
        ),
        "{body}"
    );
    finished.send(()).unwrap();
    peer.await.unwrap();
}

/// A create that was sent and lost its answer may still start its session. The
/// launcher reads any other status as "Not launched.", which would invite a
/// second agent on the same prompt in the same folder (R-JEEEJ, R-9972H).
///
/// Specified, for a plain folder, a managed checkout and Replace, each with the
/// connection ending after the create arrived and with a reply that no create
/// accepts: the reply is the host timeout's 504 without a marker. Its words are
/// whole sentences that say what may have started, to check the session list
/// first, and then the cause. Replace sends no removal, and its words say that
/// the original was not removed.
#[farhelm_testtrace::test]
async fn a_create_that_lost_its_answer_may_still_start() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    for route in ["folder", "checkout", "replace"] {
        for wrong_reply in [false, true] {
            let case = format!("{route}, wrong reply: {wrong_reply}");
            let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
            let (harness, local) = spliced_replace_harness(
                client_side,
                vec![rest_harness::session("sess-1", 1_700_000_000)],
            )
            .await;
            let (create_seen, seen) = tokio::sync::oneshot::channel();
            let (finished, mut held) = tokio::sync::oneshot::channel::<()>();
            let peer = tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer_side);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::CreateSession {
                    req_id,
                    github_checkout,
                    ..
                } = request
                else {
                    panic!("expected CreateSession, got {request:?}");
                };
                assert_eq!(
                    github_checkout.is_some(),
                    route == "checkout",
                    "the premise: {route} takes its own route"
                );
                if wrong_reply {
                    writer
                        .write_control(&ControlMsg::SessionDeleted {
                            notice_paths: Vec::new(),
                            req_id,
                            archived: false,
                            notice: None,
                        })
                        .await
                        .unwrap();
                }
                create_seen.send(()).unwrap();
                tokio::select! {
                    biased;
                    // The connection's end reads as an error or as no frame.
                    frame = reader.read_frame() => assert!(
                        !matches!(frame, Ok(Some(_))),
                        "nothing follows the create: {frame:?}"
                    ),
                    _ = &mut held => {}
                }
            });
            harness.await_refreshed(local).await;
            let mut uri = "/api/sessions".to_owned();
            let mut body = serde_json::json!({
                "cwd": "/project", "command": {"command": "agent", "yolo": false},
            });
            match route {
                "checkout" => {
                    harness
                        .store
                        .set_checkout_root(None, "/checkouts")
                        .await
                        .unwrap();
                    let (claim, _) = super::create_target(&harness.state, None).await.unwrap();
                    let config = harness.store.resolve_checkout_config(None).await.unwrap();
                    body["cwd"] = serde_json::json!("/checkouts/bar-1");
                    body["github_checkout"] = serde_json::json!({
                        "repo": "acme/bar", "title": null, "preview": {
                            "canonical_root": "/checkouts", "basename": "bar-1",
                            "cwd": "/checkouts/bar-1",
                            "config_revision": config.config_revision,
                            "host": claim.host.to_string(), "incarnation": claim.incarnation,
                            "installation_identity": "local-identity"
                        }
                    });
                }
                "replace" => {
                    uri = harness.local_session_uri("/api/sessions/sess-1/replace");
                    body = serde_json::json!({});
                }
                _ => {}
            }
            let fleet = harness.fleet.clone();
            // A refusal before the create is sent ends the request while the
            // peer still waits for it, so only a create that arrives may hold
            // the test: the reply's own status and words then say what broke.
            let mut request = std::pin::pin!(post_text_headers(&harness, &uri, body));
            let (status, headers, words) = tokio::select! {
                early = &mut request => early,
                arrived = seen => {
                    arrived.expect("the create reached the peer");
                    if !wrong_reply {
                        fleet.kill_connection(local);
                    }
                    request.await
                }
            };
            assert_eq!(
                status,
                axum::http::StatusCode::GATEWAY_TIMEOUT,
                "{case}: {words}"
            );
            assert!(
                !headers.contains_key(farhelm_proto::http::CREATE_OUTCOME_HEADER)
                    && !says_the_replacement_exists(&headers),
                "{case}: neither outcome is known: {headers:?}"
            );
            assert!(
                !headers.contains_key(farhelm_proto::http::HOST_REPLY_BOUND_HEADER),
                "{case}: the request has ended: {headers:?}"
            );
            let advice = if route == "replace" {
                "The original (older) session wasn't removed, but its replacement may have \
                 started. Check the session list before replacing it again."
            } else {
                "The session may still start. Check the session list before launching again."
            };
            let cause = if wrong_reply {
                "the supervisor answered CreateSession with an unexpected SessionDeleted"
            } else {
                "the supervisor connection closed after the request was sent"
            };
            assert_eq!(
                words,
                format!("{advice} The host didn't confirm the launch: {cause}"),
                "{case}"
            );
            let _ = finished.send(());
            peer.await.unwrap();
            assert_feed_stays_empty(&harness, &case).await;
        }
    }
}

/// The status that says "it may still start" belongs to a create that was sent.
/// Given to anything else it would keep the user from launching again for no
/// reason, or describe a read or a Delete as a launch (R-9972H).
///
/// Specified: of a create's transport failures, all but a request that was
/// never sent get the host timeout's status. A create never sent, a refusal,
/// and the same lost answer to another request keep the statuses they had.
/// Not covered: that Replace marks its create alone. The route tests' harness
/// answers Replace's read of the source itself, so that read cannot be lost.
#[farhelm_testtrace::test]
fn only_a_create_that_was_sent_may_still_start() {
    use crate::SupervisorTransportError as Lost;
    use anyhow::Error;
    use axum::http::StatusCode;

    let status = |error: Error| crate::http_error(error).status();
    let sent = [
        Lost::SentUnanswered,
        Lost::SentWrongReply {
            request: "CreateSession",
            reply: "SessionRenamed",
        },
        Lost::SentInvalidReply {
            request: "CreateSession",
            reply: "SessionCreated",
            problem: "an empty id",
        },
    ];
    for lost in sent {
        assert_eq!(
            status(super::mark_unanswered_create(Error::new(lost.clone()))),
            StatusCode::GATEWAY_TIMEOUT,
            "{lost}"
        );
        assert_eq!(
            status(Error::new(lost.clone())),
            StatusCode::INTERNAL_SERVER_ERROR,
            "another request: {lost}"
        );
    }
    assert_eq!(
        status(super::mark_unanswered_create(Error::new(Lost::NotSent))),
        StatusCode::INTERNAL_SERVER_ERROR
    );
    let refused = Error::new(crate::SupervisorError::helm(
        farhelm_proto::ErrorKind::Conflict,
        "refused".into(),
    ));
    assert_eq!(
        status(super::mark_unanswered_create(refused)),
        StatusCode::CONFLICT
    );
}

/// A replace on a session whose host is unreachable is refused, with the
/// state named, before anything is created — the same owner-lookup refusal
/// every lifecycle operation gets (`route_session`), exercised here through
/// `/replace`.
#[farhelm_testtrace::test]
async fn replace_on_an_unreachable_host_is_refused_before_anything_is_created() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@breaks",
            rest_harness::HostScript {
                identity: Some("identity-original".to_string()),
                sessions: vec![rest_harness::session("sess-1", 100)],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;

    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;

    let (status, body) = post_text(
        &harness,
        &harness.session_uri(host, "/api/sessions/sess-1/replace"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("user@breaks") && body.contains("is unreachable"),
        "{body}"
    );

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.session_ref(host, "sess-1")],
        "nothing may be created while the source's host is unreachable"
    );
}

/// `intent_key` reaches the create half exactly as an ordinary create's
/// does: retried under the same key, the create REPLAYS rather than
/// minting a second session. The only place a retry can meaningfully land
/// is after a delete failure — a fully successful replace 404s the source
/// on any later retry (see `do_replace_session`'s own doc) — so this test
/// chains the retry off exactly that state, and the peer script plays the
/// supervisor's own idempotent reply by hand (this helm keeps no local
/// dedup of its own; the guarantee is entirely the supervisor's).
/// A proof flag on Delete is deliberately ignored: that error comes after
/// the successful create and must not authorize a second replacement.
#[farhelm_testtrace::test]
async fn a_replace_retried_with_the_same_intent_key_after_a_delete_failure_creates_only_once() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind, Frame, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    let fleet = harness.fleet.clone();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();

        let created = SessionInfo {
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
            id: "sess-2".into(),
            title: "sess-1".into(),
            created_at: 1_700_000_500,
            last_activity_at: 1_700_000_500,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/sess-1".into(),
            canonical_cwd: None,
            invocation: "agent".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("agent"),
            status: farhelm_proto::SessionStatus::Unknown,
            annotation: None,
            restart_offer: farhelm_proto::RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        let created_reply = |req_id| {
            Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created.clone(),
            })
        };
        // See `spliced_replace_harness`'s doc. `retain`-then-`push` rather
        // than a plain `push`, because THIS test calls it twice for the
        // SAME session id (the replay below is scripted as a second,
        // identical create) — a bare push would leave the scripted list
        // naming "sess-2" twice, which `drain_sessions`'s own duplicate-id
        // guard would then refuse to read at all.
        let sync_created = || {
            fleet.edit(local, |script| {
                script.sessions.retain(|s| s.id != created.id);
                script.sessions.push(created.clone());
            });
        };

        // First attempt: create succeeds, delete fails.
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession {
            prompt: None,
            named_start: None,
            req_id,
            intent_key,
            ..
        } = request
        else {
            panic!("expected CreateSession, got {request:?}");
        };
        assert_eq!(intent_key.as_deref(), Some("replace-key"));
        sync_created();
        writer.write_frame(&created_reply(req_id)).await.unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        // No fixture change: the supervisor REFUSES this delete, so
        // "sess-1" genuinely still exists on the far end too.
        writer
            .write_frame(&Frame::control(&ControlMsg::Error {
                create_unaccepted: true,
                lasting_refusal: false,
                req_id,
                message: "transient failure".into(),
                kind: ErrorKind::Internal,
            }))
            .await
            .unwrap();

        // Retry, same key: the reply below is a hand-played REPLAY of the
        // first create, exactly what the supervisor's own fingerprint match
        // would answer with — same session, no second launch.
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession {
            prompt: None,
            named_start: None,
            req_id,
            intent_key,
            ..
        } = request
        else {
            panic!("expected CreateSession, got {request:?}");
        };
        assert_eq!(intent_key.as_deref(), Some("replace-key"));
        sync_created();
        writer.write_frame(&created_reply(req_id)).await.unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        // This delete SUCCEEDS, so the fixture drops the source before the
        // reply that tells the client it is gone — same rule as every other
        // successful delete in this file.
        fleet.edit(local, |script| script.sessions.retain(|s| s.id != "sess-1"));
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

    harness.await_refreshed(local).await;
    let (status, headers, _) = post_text_headers(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({"intent_key": "replace-key"}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        !headers.contains_key(farhelm_proto::http::CREATE_OUTCOME_HEADER),
        "a failed delete cannot retire the successful create's key"
    );

    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({"intent_key": "replace-key"}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let session: farhelm_proto::SessionInfo = serde_json::from_str(&body).unwrap();
    assert_eq!(
        session.id,
        harness.local_session_ref("sess-2"),
        "the retry must replay the same session"
    );

    // See the live-raw-session test's own comment on why this waits for the
    // create's background refresh to finish before reading the list — this
    // test triggers TWO such refreshes (one per attempt), and both must have
    // settled before the assertion below means anything.
    harness.refresh_to_completion(local).await;
    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-2")],
        "exactly one new session must exist once the retry succeeds"
    );

    peer.await.unwrap();
}

// ----- "replace with": `ReplaceReq::with` overriding the create half -----
//
// Everything above this point pins UNQUALIFIED replace (`with` absent),
// which the tests below leave completely alone. These pin the override
// body: the create half launches `with`'s fields instead of the source's
// own, while every failure shape, the same-destination rule (host and
// folder), and the delete half stay exactly as `do_replace_session`'s doc
// describes for either form.

/// The plainest "replace with": a raw override of the command and title,
/// with the body's cwd repeating the source's own folder exactly.
///
/// Why: R-VXX1F and R-8885F let the launch and title be edited
/// while the folder stays the source's, and the desktop app sends that folder
/// back verbatim; the helm's folder refusal must not catch that honest body.
/// What: the OVERRIDE's command and title — not the source's own — reach the
/// supervisor, the create runs in the source's folder, and the source is
/// still removed exactly as an unqualified replace removes it.
#[farhelm_testtrace::test]
async fn a_replace_with_override_keeps_the_source_folder_and_removes_the_source() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};

    let source = rest_harness::session("sess-1", 1_700_000_000);
    assert_eq!(
        source.cwd, "/sess-1",
        "fixture premise: the source's folder"
    );
    assert_ne!(
        source.invocation, "new-agent --flag",
        "fixture premise: the override differs from the source's command"
    );
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client_side, vec![source]).await;
    let fleet = harness.fleet.clone();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();

        // The create half must carry the OVERRIDE's command and title —
        // never the source's own — in the source's folder, with no
        // idempotency key (the request body below sends none).
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession {
            prompt: None,
            named_start: None,
            req_id,
            cwd,
            launch,
            title,
            intent_key,
            ..
        } = request
        else {
            panic!("expected CreateSession, got {request:?}");
        };
        assert_eq!(cwd, "/sess-1");
        assert_eq!(
            launch,
            Some(farhelm_proto::SessionLaunch::plain_command(
                "new-agent --flag"
            ))
        );
        assert_eq!(title, Some("replaced-with-title".to_string()));
        assert_eq!(intent_key, None);
        let created = SessionInfo {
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
            id: "sess-2".into(),
            title: "replaced-with-title".into(),
            created_at: 1_700_000_500,
            last_activity_at: 1_700_000_500,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/sess-1".into(),
            canonical_cwd: None,
            invocation: "new-agent --flag".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("new-agent --flag"),
            status: farhelm_proto::SessionStatus::Unknown,
            annotation: None,
            restart_offer: farhelm_proto::RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        fleet.edit(local, |script| script.sessions.push(created.clone()));
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            }))
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        fleet.edit(local, |script| script.sessions.retain(|s| s.id != "sess-1"));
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

    harness.await_refreshed(local).await;
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({
            "with": {
                "cwd": "/sess-1",
                "command": {"command": "new-agent --flag", "yolo": false},
                "title": "replaced-with-title",
            }
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let session: farhelm_proto::SessionInfo = serde_json::from_str(&body).unwrap();
    assert_eq!(session.id, harness.local_session_ref("sess-2"));
    assert_eq!(session.cwd, "/sess-1");
    assert_eq!(session.invocation, "new-agent --flag");
    assert_eq!(session.title, "replaced-with-title");

    harness.refresh_to_completion(local).await;
    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-2")],
        "the source must be gone once the override's create and the delete both succeed"
    );

    peer.await.unwrap();
}

/// A "replace with" body's initial prompt reaches the replacement's create.
///
/// Why: the launcher's Replace with dialog offers the initial-prompt box and
/// sends what the user typed in the same body an ordinary create uses. Before
/// this was pinned, the helm forwarded the conversation id but created the
/// replacement with no prompt, so a folder replacement silently dropped the
/// user's first message while the same request through a managed checkout kept
/// it. What: the supervisor's `CreateSession`, in the source's own folder,
/// carries the body's exact multiline prompt for a prompt-capable agent
/// launch, and the source is still deleted afterwards.
#[farhelm_testtrace::test]
async fn a_replace_with_body_forwards_its_initial_prompt_to_the_create() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};

    const PROMPT: &str = "first message\n\twith a second line";
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    let fleet = harness.fleet.clone();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession {
            prompt,
            req_id,
            cwd,
            ..
        } = request
        else {
            panic!("expected CreateSession, got {request:?}");
        };
        assert_eq!(
            prompt.as_deref(),
            Some(PROMPT),
            "the replacement must start with the prompt the Replace with body carried"
        );
        assert_eq!(cwd, "/sess-1");
        let created = SessionInfo {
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
            id: "sess-2".into(),
            title: "replaced-with-title".into(),
            created_at: 1_700_000_500,
            last_activity_at: 1_700_000_500,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/sess-1".into(),
            canonical_cwd: None,
            invocation: "codex".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("codex"),
            status: farhelm_proto::SessionStatus::Unknown,
            annotation: None,
            restart_offer: farhelm_proto::RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        fleet.edit(local, |script| script.sessions.push(created.clone()));
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            }))
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        fleet.edit(local, |script| script.sessions.retain(|s| s.id != "sess-1"));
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

    harness.await_refreshed(local).await;
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({
            "with": {
                "cwd": "/sess-1",
                "launch": { "harness": "codex", "model": null, "effort": null, "permissions": null },
                "title": "replaced-with-title",
                "prompt": PROMPT,
            }
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let session: farhelm_proto::SessionInfo = serde_json::from_str(&body).unwrap();
    assert_eq!(session.id, harness.local_session_ref("sess-2"));

    peer.await.unwrap();
}

/// "Replace with" keeps the source's own folder: a body whose `cwd` is
/// anything but the source's listed `cwd`, byte for byte, is a 409 before
/// either the create or the delete runs.
///
/// Why: R-8885F holds the folder fixed in Replace with (Clone is the way to a
/// different folder), and the desktop launcher enforces that only on its own
/// side; this pins the helm-side refusal that keeps every other caller to the
/// same rule. A trailing slash is refused too, because the comparison is the
/// exact text the desktop app sends back, not a path normalization. What:
/// each mismatched body answers `Conflict` with the folder refusal and no
/// stale-connection precondition marker (which would mean a different 409),
/// the connected supervisor receives no request at all, and the listing
/// still holds only the source.
#[farhelm_testtrace::test]
async fn a_replace_with_body_naming_another_folder_is_refused_before_anything_is_created() {
    let source = rest_harness::session("sess-1", 1_700_000_000);
    assert_eq!(
        source.cwd, "/sess-1",
        "fixture premise: the source's folder"
    );
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client_side, vec![source]).await;
    let (observe, peer) = silent_supervisor(peer_side);
    harness.await_refreshed(local).await;
    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-1")],
        "fixture premise: the source is listed before the replace"
    );

    for cwd in ["/elsewhere", "/sess-1/"] {
        let (status, headers, body) = post_text_headers(
            &harness,
            &harness.local_session_uri("/api/sessions/sess-1/replace"),
            serde_json::json!({
                "with": { "cwd": cwd, "command": {"command": "agent", "yolo": false} }
            }),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::CONFLICT, "{cwd}: {body}");
        assert!(
            body.contains("keeps the source session's own folder"),
            "{cwd}: the refusal must be the folder rule, not another conflict: {body}"
        );
        assert!(
            !is_stale_precondition(&headers),
            "{cwd}: a folder refusal is not a stale connection: {body}"
        );
    }

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-1")],
        "nothing may be created or removed while replace with names another folder"
    );
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// "Replace with" never starts its replacement in a new managed checkout: a
/// body carrying `github_checkout` is a 400 before routing, whatever else it
/// says.
///
/// Why: R-J31VM's Replace with keeps the source's folder and the checkout it
/// belongs to, so a request for a fresh checkout is not a replace at all, and
/// silently ignoring the field would launch somewhere the caller did not ask
/// for. What: the body answers `InvalidRequest` with the checkout refusal for
/// a listed source and for an id no host lists (a refusal after routing would
/// be that id's 404 instead); its `cwd` matches the source's, so no other
/// rule can explain the refusal. The checkout refusal also wins over the
/// body's other local refusals: naming both `command` and `launch`, or a
/// `with.intent_key` that disagrees with the top-level key, still answers
/// with the checkout message. The connected supervisor receives no request,
/// and the source stays listed.
#[farhelm_testtrace::test]
async fn a_replace_with_body_naming_a_managed_checkout_is_refused_before_routing() {
    let source = rest_harness::session("sess-1", 1_700_000_000);
    assert_eq!(
        source.cwd, "/sess-1",
        "fixture premise: the source's folder"
    );
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client_side, vec![source]).await;
    let (observe, peer) = silent_supervisor(peer_side);
    harness.await_refreshed(local).await;
    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-1")],
        "fixture premise: the source is listed before the replace"
    );

    let checkout_only = serde_json::json!({
        "with": {
            "cwd": "/sess-1",
            "command": {"command": "agent", "yolo": false},
            "github_checkout": {"repo": "acme/bar"},
        }
    });
    // Each extra fault is refused on its own by an earlier-tested rule
    // (`a_replace_with_body_shape_problem_is_refused_before_routing`,
    // `a_replace_with_mismatched_intent_key_is_refused_as_a_bad_request`);
    // here the checkout message must still be the answer.
    let mut both_selectors = checkout_only.clone();
    both_selectors["with"]["launch"] = serde_json::json!({ "harness": "codex" });
    let mut mismatched_key = checkout_only.clone();
    mismatched_key["intent_key"] = serde_json::json!("top-level-key");
    mismatched_key["with"]["intent_key"] = serde_json::json!("a-different-key");
    for (case, id, body) in [
        ("listed source", "sess-1", &checkout_only),
        ("unknown id", "does-not-exist", &checkout_only),
        ("both selectors", "sess-1", &both_selectors),
        ("mismatched key", "sess-1", &mismatched_key),
    ] {
        let (status, body) = post_text(
            &harness,
            &harness.local_session_uri(&format!("/api/sessions/{id}/replace")),
            body.clone(),
        )
        .await;
        assert_eq!(
            status,
            axum::http::StatusCode::BAD_REQUEST,
            "{case}: {body}"
        );
        assert!(
            body.contains("cannot start the replacement in a new managed checkout"),
            "{case}: the refusal must be the checkout rule: {body}"
        );
    }

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-1")],
        "nothing may be created or removed while replace with names a managed checkout"
    );
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// "Replace with" keeps the source's own host: R-8885F draws that line
/// explicitly (clone is the way to a different host), and this pins the
/// helm-side refusal that enforces it — a 409 before either the create or
/// the delete runs, with both hosts' listings left exactly as they were.
#[farhelm_testtrace::test]
async fn a_replace_with_body_naming_another_host_is_refused_before_anything_is_created() {
    let (builder, other) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            sessions: vec![rest_harness::session("sess-1", 100)],
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@other",
            rest_harness::HostScript {
                identity: Some("identity-other".to_string()),
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(local).await;
    harness.await_refreshed(other).await;

    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({
            "with": { "cwd": "/sess-1", "command": {"command": "agent", "yolo": false}, "host": other }
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("clone"),
        "must point at clone as the way to start a session elsewhere: {body}"
    );

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-1")],
        "nothing may be created or removed while replace with names another host"
    );
}

/// A "replace with" override whose CREATE fails leaves the source
/// untouched, exactly like an unqualified replace's own create-refusal
/// case (`a_create_refusal_leaves_the_source_listed`) — the override
/// changes what would have been launched, never the promise that a failed
/// create loses nothing.
#[farhelm_testtrace::test]
async fn a_replace_with_override_whose_create_fails_leaves_the_source_untouched() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind, Frame};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, cwd, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        assert_eq!(cwd, "/sess-1");
        writer
            .write_frame(&Frame::control(&ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                req_id,
                message: "working directory does not exist: /sess-1".into(),
                kind: ErrorKind::InvalidRequest,
            }))
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({ "with": { "cwd": "/sess-1", "command": {"command": "agent", "yolo": false} } }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
    assert!(body.contains("does not exist"), "{body}");

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(row_ids(&value), vec![harness.local_session_ref("sess-1")]);

    peer.await.unwrap();
}

/// Replace with can change the title, so the launcher needs the same
/// cleanup advice as plain Replace even when the rows look different.
/// A refused removal leaves both rows and tells the user which to delete.
#[farhelm_testtrace::test]
async fn a_replace_with_override_whose_delete_fails_after_a_successful_create_explains_cleanup() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind, Frame, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    let fleet = harness.fleet.clone();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession {
            prompt: None,
            named_start: None,
            req_id,
            cwd,
            launch,
            ..
        } = request
        else {
            panic!("expected CreateSession, got {request:?}");
        };
        assert_eq!(cwd, "/sess-1");
        assert_eq!(
            launch,
            Some(farhelm_proto::SessionLaunch::plain_command(
                "override-agent"
            ))
        );
        let created = SessionInfo {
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
            id: "sess-2".into(),
            title: "sess-1".into(),
            created_at: 1_700_000_500,
            last_activity_at: 1_700_000_500,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/sess-1".into(),
            canonical_cwd: None,
            invocation: "override-agent".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("override-agent"),
            status: farhelm_proto::SessionStatus::Unknown,
            annotation: None,
            restart_offer: farhelm_proto::RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        // See `spliced_replace_harness`'s doc: fixture updated before the
        // reply, matching every other successful create in this file.
        fleet.edit(local, |script| script.sessions.push(created.clone()));
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: created,
            }))
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected DeleteSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        // No fixture change: the supervisor REFUSES this delete, so
        // "sess-1" genuinely still exists on the far end too.
        writer
            .write_frame(&Frame::control(&ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                req_id,
                message: "supervisor lost the process table entry".into(),
                kind: ErrorKind::Internal,
            }))
            .await
            .unwrap();
    });

    harness.await_refreshed(local).await;
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({
            "with": { "cwd": "/sess-1", "command": {"command": "override-agent", "yolo": false} }
        }),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        "{body}"
    );
    assert_eq!(
        body,
        "The new session started, but the original (older) session couldn't be removed: \
         supervisor lost the process table entry. Delete the original when you're ready."
    );

    harness.refresh_to_completion(local).await;
    let (_, value) = get_json(&harness, "/api/sessions").await;
    let mut ids = row_ids(&value);
    ids.sort();
    assert_eq!(
        ids,
        vec![
            harness.local_session_ref("sess-1"),
            harness.local_session_ref("sess-2")
        ],
        "both sessions must stay listed until the user removes the old one by hand"
    );

    peer.await.unwrap();
}

/// A "replace with" body whose OWN `intent_key` disagrees with the
/// top-level one is refused as a bad request — see `ReplaceReq::with`'s own
/// doc for why the wire must not silently pick a winner between two
/// candidate keys for what is supposed to be one intended create. Checked
/// before any routing happens, so it 400s even for a session id this fleet
/// has never heard of and a host it never had to contact.
#[farhelm_testtrace::test]
async fn a_replace_with_mismatched_intent_key_is_refused_as_a_bad_request() {
    let harness = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            ..rest_harness::HostScript::default()
        })
        .await
        .start()
        .await;

    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/does-not-exist/replace"),
        serde_json::json!({
            "intent_key": "top-level-key",
            "with": { "cwd": "/x", "command": {"command": "agent", "yolo": false}, "intent_key": "a-different-key" }
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
    assert!(body.contains("key"), "{body}");
}

/// A "replace with" body with a create-shape problem — here naming BOTH
/// `invocation` and `launch` — is a 400 with the SAME precedence an
/// ordinary create gives it: before routing, before any supervisor round
/// trip, and therefore even for a session id this fleet has never heard
/// of. `ReplaceReq::with`'s doc promises the override is resolved "exactly
/// as an ordinary create's body is", and this pins that the promise covers
/// WHEN the refusal happens, not only what it says — a version that
/// resolved the mode after the live source read answered such a body with
/// a 404 for the missing session instead.
#[farhelm_testtrace::test]
async fn a_replace_with_body_shape_problem_is_refused_before_routing() {
    let harness = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            ..rest_harness::HostScript::default()
        })
        .await
        .start()
        .await;

    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/does-not-exist/replace"),
        serde_json::json!({
            "with": {
                "cwd": "/x",
                "command": {"command": "agent", "yolo": false},
                "launch": { "harness": "codex", "model": null, "effort": null, "permissions": null }
            }
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
}

/// A "replace with" body whose `expected_incarnation` names a connection
/// the source's host is no longer on is a 409 carrying
/// the precondition header (`farhelm_proto::http::PRECONDITION_HEADER`) before the live read, the
/// create, or the delete — the same precondition an ordinary create's
/// `expected_incarnation` gets, applied to the override's own claim. The
/// listing is untouched afterwards.
#[farhelm_testtrace::test]
async fn a_replace_with_stale_incarnation_is_refused_before_anything_is_created() {
    let harness = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            sessions: vec![rest_harness::session("sess-1", 100)],
            ..rest_harness::HostScript::default()
        })
        .await
        .start()
        .await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(local).await;
    let current = harness
        .manager
        .status(local)
        .expect("the local host has an actor")
        .incarnation;

    let (status, precondition_headers, body) = post_text_headers(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({
            "with": { "cwd": "/sess-1", "command": {"command": "agent", "yolo": false}, "expected_incarnation": current - 1 }
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert!(
        is_stale_precondition(&precondition_headers),
        "a client must be able to tell this from a host that is merely busy: {body}"
    );

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-1")],
        "nothing may be created or removed on a stale incarnation claim"
    );
}

/// The idempotency-replay veto holds under `with` too. A "replace with"
/// whose override reproduces the source's own fingerprint, sent with the
/// source's own creation key, hits the same reservation REPLAY a plain
/// replace can (see `a_create_reply_that_replays_the_source_id_is_refused_before_any_delete`):
/// the target answers with the SOURCE row, and accepting it would delete
/// the very session just "created". The veto is shared code, and this pins
/// that a future "skip the veto when the caller supplied its own fields"
/// shortcut would fail rather than pass silently.
#[farhelm_testtrace::test]
async fn a_replace_with_create_reply_that_replays_the_source_id_is_refused_before_any_delete() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();

        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: SessionInfo {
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
                    id: "sess-1".into(),
                    title: "sess-1".into(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: None,
                    cwd: "/sess-1".into(),
                    canonical_cwd: None,
                    invocation: "agent".into(),
                    launch: farhelm_proto::SessionLaunch::plain_command("agent"),
                    status: farhelm_proto::SessionStatus::Running,
                    annotation: None,
                    restart_offer: farhelm_proto::RestartOffer::default(),
                    tabs: Vec::new(),
                    github_repo: None,
                    working_copy: None,
                    notifications: Vec::new(),
                },
            }))
            .await
            .unwrap();
        // No `DeleteSession` follows: the veto refuses before any
        // bookkeeping, so this peer reads nothing more.
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/replace"),
        serde_json::json!({
            "intent_key": "reused-key",
            "with": { "cwd": "/sess-1", "command": {"command": "agent", "yolo": false}, "title": "sess-1" }
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("no replacement was made"),
        "the refusal must say the replay made nothing: {body}"
    );

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("sess-1")],
        "a rejected replay must leave the source exactly as it was — no delete was ever sent"
    );

    peer.await.unwrap();
}

/// `GET /api/sessions`'s JSON shape, which the UI decodes and which
/// PLAN_M6.md item 5 extended without breaking.
///
/// Two halves, both load-bearing for the UI. The M2 envelope
/// (`sessions`/`total`/`truncated`) is still there under the same names,
/// so the list UI keeps decoding it unchanged — and there is no
/// `next_cursor`: the list is served whole, by contract;
/// and each row now carries `host`/`host_identity`/`host_name`/`stale`
/// as ADDITIVE siblings of the session's own fields, never nested under
/// a wrapper — which is the whole reason `SessionRow` flattens
/// `SessionInfo` instead of embedding it.
///
/// Asserted on raw JSON rather than a decoded type, because the old
/// browser UI decoded JSON, not proto types: a serialization change that a
/// round trip through the same Rust types would hide is exactly what would
/// have broken the list in that client. The desktop app decodes the same
/// Rust type (`ui_channel::SessionRow`).
#[farhelm_testtrace::test]
async fn list_sessions_returns_the_merged_listing_object_shape() {
    let harness =
        rest_harness::helm_listing(vec![rest_harness::session("sess-1", 1_700_000_000)]).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("GET")
        .uri("/api/sessions")
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();

    let response = tower::ServiceExt::oneshot(app, request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["total"], 1, "total counts the merged view");
    assert_eq!(
        value["truncated"], false,
        "the whole view fit under the cap"
    );
    assert!(
        value.get("next_cursor").is_none(),
        "the reply carries no resume key: the list is one object, never a page"
    );

    let row = &value["sessions"][0];
    assert_eq!(row["id"], harness.local_session_ref("sess-1"));
    assert_eq!(
        row["title"], "sess-1",
        "the session's own fields stay at the row's top level"
    );
    assert_eq!(
        row["host"],
        rest_harness::local_id(&harness.store).await,
        "every row names the host it lives on"
    );
    assert_eq!(
        row["host_name"], "this machine",
        "the reserved local row is described, never addressed"
    );
    assert_eq!(
        row["stale"], false,
        "a connected host's rows are live knowledge"
    );
    assert_eq!(
        row["host_identity"], "local-identity",
        "the row carries the registry's RECORDED identity for its host — \
         the helm.db join, not a snapshot-side copy that would sit null \
         until the next reconcile (the serialized-even-when-NULL half of \
         the wire contract is pinned where a host is actually \
         identity-less, in \
         an_identity_less_hosts_sessions_serve_while_connected_and_vanish_after)"
    );
}

/// Each row's `host_identity` is ITS host's registry identity, not the
/// fleet's first or only one.
///
/// Why this exists: the single-host shape test above cannot tell a
/// correct per-host join from a join by the wrong key, a copy of the
/// first identity onto every row, or a connection-scoped value that
/// happens to coincide — any of those regressions stays green with one
/// host whose identities all agree. Two hosts with distinct recorded
/// identities make the join's key observable.
#[farhelm_testtrace::test]
async fn each_listing_row_carries_its_own_hosts_identity() {
    let (builder, remote) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("install-local".to_string()),
            sessions: vec![rest_harness::session("on-local", 200)],
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@remote",
            rest_harness::HostScript {
                identity: Some("install-remote".to_string()),
                sessions: vec![rest_harness::session("on-remote", 100)],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(local).await;
    harness.await_refreshed(remote).await;

    let (status, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let rows = value["sessions"].as_array().expect("rows array");
    assert_eq!(rows.len(), 2);
    for row in rows {
        let expected = if row["host"] == serde_json::json!(local) {
            "install-local"
        } else {
            "install-remote"
        };
        assert_eq!(
            row["host_identity"], expected,
            "row {} must carry the identity recorded for ITS host",
            row["id"]
        );
    }
}

/// `GET /api/sessions/{id}` — the session-detail route a session view
/// actually fetches — must pass a NON-EMPTY `tabs` list through
/// intact. `farhelm-proto`'s own tests already pin `SessionInfo`'s
/// JSON shape exhaustively (order, nesting, everything); what the helm
/// still owes is exactly one HTTP-boundary check that THIS route does
/// not drop or mangle the field on its way from the supervisor's
/// `ListSessions` reply to the JSON body a client decodes — this
/// replaces an earlier version of the same check aimed at the bulk
/// LISTING route, which no session view reads tabs from.
#[farhelm_testtrace::test]
async fn get_session_passes_a_non_empty_tabs_list_through() {
    let harness = rest_harness::helm_listing(vec![farhelm_proto::SessionInfo {
        terminal_missing: false,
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
        tabs: vec![
            farhelm_proto::TabInfo {
                id: "tab-1".into(),
                number: None,
            },
            farhelm_proto::TabInfo {
                id: "tab-2".into(),
                number: None,
            },
        ],
        ..rest_harness::session("sess-1", 1_700_000_000)
    }])
    .await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("GET")
        .uri(harness.local_session_uri("/api/sessions/sess-1"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();

    let response = tower::ServiceExt::oneshot(app, request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        value["tabs"],
        serde_json::json!([
            {"id": "tab-1"},
            {"id": "tab-2"},
        ])
    );
    assert_eq!(
        value["stale"], false,
        "a connected host's detail is live, and says so"
    );
    assert_eq!(
        value["host"],
        rest_harness::local_id(&harness.store).await,
        "the detail route carries the same host fields a list row does"
    );
    assert_eq!(
        value["host_identity"], "local-identity",
        "the live detail branch joins the registry identity like a list \
         row — a detail refresh that dropped it would silently downgrade \
         the create default to the row-id-only check"
    );
}

/// `GET /api/sessions/{id}` derives `host_name` from
/// `aggregate::host_display_name` on its OWN call
/// (`sessions.rs:1481`), independently of the merged-listing route's
/// derivation — the two share a function, not a code path, so a future
/// regression at this call specifically would leave list rows renamed
/// while a session's own detail view kept showing the destination.
/// `hosts.rs`'s `session_rows_carry_the_alias_in_host_name` pins the
/// listing side; this pins the detail side.
#[farhelm_testtrace::test]
async fn get_session_carries_the_hosts_alias() {
    let harness =
        rest_harness::helm_listing(vec![rest_harness::session("aliased-detail", 1_700_000_000)])
            .await;
    let local = rest_harness::local_id(&harness.store).await;
    harness
        .store
        .update_alias(local, Some("Aliased Detail Host"))
        .await
        .expect("alias the local host");
    // A direct store write does not itself reach the manager's live
    // snapshot — see `hosts.rs`'s `set_alias` for why a real client always
    // resyncs after writing through the route.
    harness
        .manager
        .sync_registry()
        .await
        .expect("resync after aliasing directly through the store");
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("GET")
        .uri(harness.local_session_uri("/api/sessions/aliased-detail"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = tower::ServiceExt::oneshot(app, request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["host_name"], "Aliased Detail Host");
}

/// The helm is a passthrough for classification, and PLAN_M3.md item 2
/// is the first change that makes that claim testable with something
/// the helm could plausibly get wrong: `interrupted` is a status
/// variant no earlier milestone had, and the stop annotation is a
/// field nothing used to populate. Neither is invented, renamed, or
/// dropped here — the supervisor is authoritative (R-Y06B7), and this
/// pins that the JSON the client receives says exactly what the
/// supervisor said.
///
/// Asserted on the raw JSON rather than a decoded `SessionInfo`,
/// because the old browser UI decoded JSON, not proto types: a
/// serialization change that a round trip through the same Rust types
/// would hide is precisely what would have broken the badge in that
/// client. The desktop app decodes the same Rust type
/// (`ui_channel::SessionRow`).
///
/// As of PLAN_M6.md item 5 the claim is stronger than it was: these
/// rows now reach the client by way of helm.db's session cache, so
/// they survive a serialize/store/deserialize round trip on the way.
/// A status variant or annotation field that failed to persist would
/// fail here too, which is exactly the coverage a durable cache of
/// supervisor-authored data needs.
#[farhelm_testtrace::test]
async fn list_sessions_passes_interrupted_status_and_stop_annotation_through() {
    let session = |id: &str, status, annotation: Option<&str>| farhelm_proto::SessionInfo {
        status,
        annotation: annotation.map(str::to_string),
        // `created_at` is shared, so the merged order falls to the id
        // tiebreak — which is what fixes "lost" ahead of "stopped"
        // below rather than leaving the two positions to chance.
        ..rest_harness::session(id, 1_700_000_000)
    };
    let harness = rest_harness::helm_listing(vec![
        session("lost", farhelm_proto::SessionStatus::Interrupted, None),
        session(
            "stopped",
            farhelm_proto::SessionStatus::Exited { exit_code: Some(0) },
            Some(farhelm_proto::STOP_ANNOTATION),
        ),
    ])
    .await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("GET")
        .uri("/api/sessions")
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();

    let response = tower::ServiceExt::oneshot(app, request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["sessions"][0]["status"]["state"], "interrupted");
    assert_eq!(value["sessions"][0]["annotation"], serde_json::Value::Null);
    assert_eq!(value["sessions"][1]["status"]["state"], "exited");
    assert_eq!(value["sessions"][1]["annotation"], "stopped by user");
}

/// The DNS-rebinding origin guard is route-agnostic middleware, and the
/// Playwright suite (`terminal.spec.ts`, "requests from a foreign
/// origin are refused") already proves it holds through the real
/// stack. What that suite does NOT cover is this PR's own change: that
/// the guard sits in front of the new mutating routes too, not just
/// `GET /api/sessions`, and that a refused request never reaches the
/// supervisor at all. A loopback `Host` (same-origin by that half of
/// the check) paired with a foreign `Origin` isolates exactly the
/// half the browser itself supplies from the requesting page's origin
/// — same setup as `foreign_or_missing_authorities_are_refused`
/// above, aimed at the stop route instead of the pure function.
///
/// Observation lasts through the HTTP response, then the test explicitly ends
/// and joins the peer. The harness retains the connection, so EOF cannot mark
/// completion; an elapsed window could end during setup before the request.
/// The original two-second silence window starts after that signal, keeping
/// the peer alive for frames still queued in the harness's asynchronous relay.
/// Neither setup time nor the HTTP request can consume that window.
#[farhelm_testtrace::test]
async fn foreign_origin_is_refused_on_the_stop_route() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (finish, finished) = tokio::sync::oneshot::channel();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let incoming = reader.read_frame();
        tokio::pin!(incoming);
        tokio::select! {
            leaked = &mut incoming => {
                panic!("foreign-origin stop must not reach the supervisor: {leaked:?}");
            }
            result = finished => result.expect("the response must finish observation"),
        }
        // Continue the same read so a partially relayed frame is not discarded
        // at the response boundary. Only silence through this window passes.
        let leaked = tokio::time::timeout(Duration::from_secs(2), &mut incoming).await;
        assert!(
            leaked.is_err(),
            "foreign-origin stop reached the supervisor: {leaked:?}"
        );
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-1/stop"))
        .header("host", "127.0.0.1:7433")
        .header("origin", "http://evil.example")
        .body(axum::body::Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    finish.send(()).expect("the peer must still be observing");
    peer.await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::FORBIDDEN);
}

/// `http_error`'s status mapping, pinned through the real handler and
/// middleware stack rather than by calling `http_error` directly: what
/// actually matters is that a `ControlMsg::Error`'s `kind` survives
/// `SupervisorClient::request`'s downcast and reaches the HTTP status,
/// not just that the mapping function has the right match arms.
///
/// `InvalidRequest` is exercised here (400) rather than `NotFound`
/// (404): both go through the identical downcast path in `http_error`,
/// and the supervisor-side classification for a bad cwd — the
/// realistic `InvalidRequest` case — is itself pinned end-to-end
/// against a real supervisor in `farhelm/tests/e2e.rs`
/// (`create_in_missing_directory_errors`). This test's job is narrower
/// and complementary: prove the *client-and-HTTP* half of the chain
/// (scripted `Error` reply in, status code out) without needing a real
/// supervisor, terminal, or filesystem precondition to produce one.
#[farhelm_testtrace::test]
async fn create_session_error_reply_maps_to_bad_request_status() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind, Frame};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        writer
            .write_frame(&Frame::control(&ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                req_id,
                message: "working directory does not exist: /nope".into(),
                kind: ErrorKind::InvalidRequest,
            }))
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("POST")
        .uri("/api/sessions")
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({"cwd": "/nope", "command": {"command": "some-agent", "yolo": false}}).to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert!(
        String::from_utf8_lossy(&body).contains("does not exist"),
        "body must still carry the supervisor's concrete message"
    );

    peer.await.unwrap();
}

/// A typed alias with a trailing slash is valid. Only the host can
/// resolve it, and a change since the launcher showed it must stop
/// Create before any project code could run.
#[farhelm_testtrace::test]
async fn claude_create_pins_the_folder_shown_in_the_launcher() {
    use farhelm_proto::ControlMsg;
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let (helm, mut peer) = tokio::join!(
        rest_harness::spliced_helm_listing(client, vec![]),
        rest_harness::FakeSupervisor::accept(peer)
    );
    helm.store
        .update_preferences(crate::store::PreferencePatch {
            allow_claude_direct: Some(Some(true)),
            ..Default::default()
        })
        .await
        .unwrap();
    helm.store.set_claude_trust(true).await.unwrap();
    for shown in [Some("/previous"), Some("/actual"), None] {
        let create = post_text(
            &helm,
            "/api/sessions",
            serde_json::json!({
                "cwd": "/alias/", "expected_cwd": shown,
                "prompt": "inspect changes",
                "launch": {"harness":"claude-direct","permissions":"guarded"}
            }),
        );
        tokio::pin!(create);
        let lookup = tokio::select! {
            response = &mut create => panic!("Create returned before lookup: {response:?}"),
            message = peer.recv() => message,
        };
        let ControlMsg::BrowseDirectory {
            req_id,
            cwd,
            membership_only: true,
        } = lookup
        else {
            panic!("expected a folder lookup: {lookup:?}");
        };
        assert_eq!(cwd, "/alias/");
        peer.send(&ControlMsg::DirectoryListing {
            req_id,
            cwd: "/actual".into(),
            parent: None,
            children: vec![],
            truncated: false,
            invalid_utf8: None,
            managed_checkout: false,
        })
        .await;
        if shown == Some("/previous") {
            tokio::select! {
                biased;
                message = peer.recv() => panic!("retargeted launch: {message:?}"),
                (status, body) = &mut create => assert!(status.is_client_error() && body.contains("folder changed"), "{status}: {body}"),
            }
            continue;
        }
        let request = tokio::select! {
            response = &mut create => panic!("Create returned before dispatch: {response:?}"),
            message = peer.recv() => message,
        };
        let ControlMsg::CreateSession {
            req_id,
            cwd,
            launch: Some(launch),
            synthetic_prompt: false,
            prompt: Some(prompt),
            ..
        } = request
        else {
            panic!("expected Create: {request:?}");
        };
        assert_eq!(prompt, "inspect changes");
        assert_eq!(cwd, "/actual");
        let mut session = rest_harness::session(
            if shown.is_some() {
                "checked"
            } else {
                "unchecked"
            },
            100,
        );
        session.cwd = cwd;
        session.agent_kind = launch.agent_kind();
        session.launch = launch;
        peer.send(&ControlMsg::SessionCreated { req_id, session })
            .await;
        let (status, body) = create.await;
        assert!(status.is_success(), "{status}: {body}");
    }
}

/// A plain Restart can stop a live Claude session. The supervisor must
/// receive both the agent the user saw and the launch the helm checked.
/// Revoking either switch must keep the same request from reaching the
/// supervisor at all.
#[farhelm_testtrace::test]
async fn claude_restart_binds_the_saved_launch_and_checks_current_consent() {
    use farhelm_proto::{ControlMsg, LaunchHarness, LaunchPermission, LaunchSelection};

    let mut session = rest_harness::session("sess-1", 100);
    session.agent_instance = Some("second".into());
    session.launch = crate::launches::compile(LaunchSelection {
        custom_agent: None,
        guarded_reviewer: None,
        permission_flags: None,
        harness: LaunchHarness::ClaudeDirect,
        model: None,
        effort: None,
        permissions: Some(LaunchPermission::Guarded),
        wrapper_prefix: None,
        container: None,
        workspace_trust: Some(true),
    })
    .unwrap();
    session.agent_kind = session.launch.agent_kind();
    session.restart_offer = farhelm_proto::RestartOffer::Resume;
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let (helm, mut peer) = tokio::join!(
        rest_harness::spliced_helm_listing(client, vec![session.clone()]),
        rest_harness::FakeSupervisor::accept(peer)
    );
    let uri = helm.local_session_uri("/api/sessions/sess-1/restart");
    let restart = || {
        post_text(
            &helm,
            &uri,
            serde_json::json!({"stop_if_running": true, "expected_agent_instance": "second"}),
        )
    };
    let consent = |enabled| {
        helm.store
            .update_preferences(crate::store::PreferencePatch {
                allow_claude_direct: Some(Some(enabled)),
                ..Default::default()
            })
    };
    consent(true).await.unwrap();
    helm.store.set_claude_trust(true).await.unwrap();
    let authorized = restart();
    tokio::pin!(authorized);
    let request = tokio::select! {
        response = &mut authorized => panic!("Restart returned before dispatch: {response:?}"),
        message = peer.recv() => message,
    };
    let ControlMsg::RestartSession {
        req_id,
        expected_launch: Some(saved),
        expected_agent_instance,
        with: None,
        stop_if_running: true,
        ..
    } = request
    else {
        panic!("plain Restart must bind the saved launch");
    };
    assert_eq!(expected_agent_instance, session.agent_instance);
    assert_eq!(saved, session.launch);
    peer.send(&ControlMsg::SessionRestarted { req_id, session })
        .await;
    let (status, body) = authorized.await;
    assert!(status.is_success(), "{status}: {body}");

    // A request sent despite revocation would wait for the peer's reply.
    // Observe that connection throughout both refusals without a delay.
    tokio::select! {
        biased;
        message = peer.recv() => panic!("unexpected supervisor request: {message:?}"),
        () = async {
            consent(false).await.unwrap();
            let (status, body) = restart().await;
            assert!(status.is_client_error() && body.contains("Allow Claude (Farhelm)"), "{status}: {body}");
            consent(true).await.unwrap();
            helm.store.set_claude_trust(false).await.unwrap();
            let (status, body) = restart().await;
            assert!(status.is_client_error() && body.contains("folder trust"), "{status}: {body}");
        } => {}
    }
}

/// `POST /api/sessions/{id}/restart` end to end (PLAN_M3.md item 9):
/// the body's `stop_if_running` reaches the supervisor unaltered, and the
/// success body is the session's own recomputed `SessionInfo` — including
/// the freshly computed `restart_offer` a caller re-renders its row from
/// without listing again.
///
/// The consent is asserted at the WIRE, not merely accepted by the
/// handler: it is the user's permission to kill a running agent, so a
/// route that dropped or defaulted it would be a silent safety regression
/// rather than a visible failure.
///
/// A restarted agent starts over, so the restart also clears a blocked mark
/// the previous run left (R-KAMR0).
#[farhelm_testtrace::test]
async fn restart_session_passes_consent_through_and_returns_the_session() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::RestartSession {
            named_start: None,
            bulk: false,
            req_id,
            session_id,
            stop_if_running,
            ..
        } = request
        else {
            panic!("expected RestartSession, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        assert!(
            stop_if_running,
            "the user's consent to stop a live agent must reach the supervisor"
        );
        writer
            .write_control(&ControlMsg::SessionRestarted {
                req_id,
                session: farhelm_proto::SessionInfo {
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
                    id: "sess-1".into(),
                    title: "t".into(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_000,
                    last_work_started_at: 0,
                    creation_seq: None,
                    cwd: "/some/dir".into(),
                    canonical_cwd: None,
                    invocation: "some-agent".into(),
                    launch: farhelm_proto::SessionLaunch::plain_command("some-agent"),
                    status: farhelm_proto::SessionStatus::Unknown,
                    annotation: None,
                    restart_offer: farhelm_proto::RestartOffer::Resume,
                    tabs: Vec::new(),
                    github_repo: None,
                    working_copy: None,
                    notifications: Vec::new(),
                },
            })
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let key = store::SessionKey::new(rest_harness::local_id(&harness.store).await, "sess-1");
    assert!(
        harness
            .store
            .mark_blocked(&key)
            .await
            .unwrap()
            .newly_blocked
    );
    let app = harness.router();
    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-1/restart"))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({ "stop_if_running": true }).to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["id"], harness.local_session_ref("sess-1"));
    assert_eq!(
        value["restart_offer"], "resume",
        "the reply carries the offer the session has NOW, which is what a client re-renders"
    );
    assert!(
        harness
            .store
            .blocked_sessions(std::slice::from_ref(&key))
            .await
            .unwrap()
            .is_empty(),
        "the restart clears the blocked mark"
    );

    peer.await.unwrap();
}

/// A structured restart-with request is compiled by the helm and forwards
/// every compiled launch field to the supervisor wire message.
#[farhelm_testtrace::test]
async fn restart_with_compiles_and_forwards_structured_launch_bundle() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::RestartSession { req_id, with, .. } = request else {
            panic!("expected restart request");
        };
        let with = with.expect("restart with carries a launch");
        assert_eq!(
            with.display_command(),
            "claude --dangerously-skip-permissions"
        );
        assert_eq!(
            with.agent_selection().expect("an agent launch").permissions,
            Some(farhelm_proto::LaunchPermission::Yolo)
        );
        assert_eq!(
            with.resume_argv().unwrap(),
            Some(vec![
                "claude".to_string(),
                "--dangerously-skip-permissions".to_string(),
                "--resume".to_string(),
                "{conversation}".to_string(),
                "{farhelm_args}".to_string(),
            ]),
            "the helm composes the resume command from the same choices"
        );
        writer
            .write_control(&ControlMsg::SessionRestarted {
                req_id,
                session: rest_harness::session("sess-1", 1),
            })
            .await
            .unwrap();
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    // YOLO launch on the fixture's ask-first host; the guard
    // is not what this test is about (see `yolo_guard`'s own tests).
    allow_yolo_here(&harness.store).await;
    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-1/restart"))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(serde_json::json!({
            "with": {"harness":"claude","model":null,"effort":null,"permissions":"yolo","workspace_trust":null}
        }).to_string())).unwrap();
    assert_eq!(
        harness.router().oneshot(request).await.unwrap().status(),
        axum::http::StatusCode::OK
    );
    peer.await.unwrap();
}

/// The three REST surfaces share a destination policy but have different
/// dispatches. This fixture keeps their request boundaries explicit.
#[derive(Clone, Copy, Debug)]
enum TrustComposeSurface {
    Create,
    RestartWith,
    ReplaceWith,
}

/// Exercise both registered Tensorlake roles as well as ordinary local routing.
#[derive(Clone, Copy)]
enum TrustFixtureHost {
    Local,
    PersistentSandbox,
    DisposableSandbox,
}

/// Exercise the real routes on a local host, a persistent sandbox and a
/// session's own disposable sandbox. The peer expects the mutation first to
/// catch a reintroduced ownership lookup. Both the reusable launch and named
/// start carry the trust choice: from Settings on the first two, and
/// automatically on the disposable one.
async fn assert_workspace_trust_dispatch(
    surface: TrustComposeSurface,
    harness_kind: farhelm_proto::LaunchHarness,
    target: TrustFixtureHost,
) {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, LaunchPermission, LaunchSelection};

    let owned = matches!(target, TrustFixtureHost::DisposableSandbox);
    // With the switch off, a disposable launch must carry the trust choice
    // even when the submitted selection also declines it.
    let settings_cases: &[bool] = if owned { &[false] } else { &[false, true] };
    for &enabled in settings_cases {
        let selection = LaunchSelection {
            custom_agent: None,
            harness: harness_kind,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Guarded),
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: Some(!enabled && !owned),
        };
        let mut final_selection = selection.clone();
        final_selection.workspace_trust = (enabled || owned).then_some(true);
        let expected = crate::launches::compile(final_selection).unwrap();
        let expected_named =
            crate::launches::named_start(&expected, "named-target".into()).unwrap();
        // Replace with keeps the source's folder, so only a create names a
        // folder of its own; the trust policy under test is the
        // destination's either way.
        let destination = if matches!(surface, TrustComposeSurface::ReplaceWith) {
            "/source"
        } else {
            "/destination"
        };
        let mut source = rest_harness::session("source", 1);
        source.cwd = "/source".into();
        source.launch = crate::launches::compile(selection.clone()).unwrap();
        source.invocation = source.launch.display_command();
        source.agent_kind = harness_kind.agent_kind();
        source.restart_offer = farhelm_proto::RestartOffer::Resume;
        assert!(
            source.working_copy.is_none(),
            "premise: the source is a plain folder"
        );
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let (harness, host) = if matches!(target, TrustFixtureHost::Local) {
            spliced_replace_harness(client_side, vec![source]).await
        } else {
            environment_checkout_harness(Some(client_side), vec![source], owned).await
        };
        let fleet = harness.fleet.clone();
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let message = parse_control(&next_control_frame(&mut reader).await).unwrap();
            let (req_id, launch, named_start, restarting) = match message {
                ControlMsg::CreateSession {
                    req_id,
                    launch: Some(launch),
                    named_start,
                    cwd,
                    ..
                } if !matches!(surface, TrustComposeSurface::RestartWith) => {
                    assert_eq!(
                        cwd, destination,
                        "direct launches keep the submitted directory"
                    );
                    (req_id, launch, named_start, false)
                }
                ControlMsg::RestartSession {
                    req_id,
                    with: Some(launch),
                    named_start,
                    session_id,
                    ..
                } if matches!(surface, TrustComposeSurface::RestartWith) => {
                    assert_eq!(session_id, "source");
                    (req_id, launch, named_start, true)
                }
                other => panic!(
                    "expected {surface:?} dispatch, not an extra browse or another mutation: {other:?}"
                ),
            };
            assert_eq!(launch, expected, "{surface:?}, enabled {enabled}");
            assert_eq!(
                named_start,
                Some(expected_named),
                "named starts need the same final trust argv"
            );
            let mut result =
                rest_harness::session(if restarting { "source" } else { "created" }, 2);
            result.cwd = if restarting { "/source" } else { destination }.into();
            result.invocation = launch.display_command();
            result.launch = launch;
            fleet.edit(host, |script| {
                script.sessions.retain(|session| session.id != result.id);
                script.sessions.push(result.clone());
            });
            writer
                .write_control(&if restarting {
                    ControlMsg::SessionRestarted {
                        req_id,
                        session: result,
                    }
                } else {
                    ControlMsg::SessionCreated {
                        req_id,
                        session: result,
                    }
                })
                .await
                .unwrap();
            if matches!(surface, TrustComposeSurface::ReplaceWith) {
                let message = parse_control(&next_control_frame(&mut reader).await).unwrap();
                let ControlMsg::DeleteSession {
                    req_id, session_id, ..
                } = message
                else {
                    panic!("replacement must delete only after the normalized create: {message:?}");
                };
                assert_eq!(session_id, "source");
                fleet.edit(host, |script| {
                    script.sessions.retain(|session| session.id != "source")
                });
                writer
                    .write_control(&ControlMsg::SessionDeleted {
                        notice_paths: Vec::new(),
                        req_id,
                        archived: false,
                        notice: None,
                    })
                    .await
                    .unwrap();
            }
        });
        if !matches!(target, TrustFixtureHost::Local) {
            harness.manager.sync_registry().await.unwrap();
        }
        harness.await_refreshed(host).await;
        harness
            .store
            .set_agent_trust(harness_kind, enabled)
            .await
            .unwrap();
        assert_eq!(
            crate::launches::workspace_trust_enabled(
                harness_kind,
                &harness.store.resolve_checkout_config(None).await.unwrap()
            ),
            enabled
        );
        let live = harness.manager.status(host).unwrap();
        assert_eq!(live.is_session_owned, owned);
        assert!(
            live.client.is_some(),
            "fixture requires a connected destination"
        );
        let create = serde_json::json!({
            "host": host, "cwd": destination, "launch": selection, "conversation": "named-target"
        });
        let source_ref = farhelm_proto::SessionRef::new(&live.entry_uuid, "source").unwrap();
        let (route, body) = match surface {
            TrustComposeSurface::Create => ("/api/sessions".to_owned(), create),
            TrustComposeSurface::RestartWith => (
                format!("/api/sessions/{source_ref}/restart"),
                serde_json::json!({"with": selection, "conversation": "named-target"}),
            ),
            TrustComposeSurface::ReplaceWith => (
                format!("/api/sessions/{source_ref}/replace"),
                serde_json::json!({"with": create}),
            ),
        };
        let (status, text) = post_text(&harness, &route, body).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{surface:?}: {text}");
        tokio::time::timeout(Duration::from_secs(10), peer)
            .await
            .expect("the destination peer must finish after the acknowledged dispatch")
            .unwrap();
    }
}

/// New and GUI Clone compose trust from Settings in an ordinary directory.
/// A legacy client's contrary choice cannot override the switch.
#[farhelm_testtrace::test]
async fn create_normalizes_workspace_trust_at_destination_dispatch() {
    assert_workspace_trust_dispatch(
        TrustComposeSurface::Create,
        farhelm_proto::LaunchHarness::Codex,
        TrustFixtureHost::Local,
    )
    .await;
    assert_workspace_trust_dispatch(
        TrustComposeSurface::Create,
        farhelm_proto::LaunchHarness::Claude,
        TrustFixtureHost::Local,
    )
    .await;
}

/// Restart with composes fresh choices for the source's fixed folder.
/// The setting applies even though the source has no managed checkout.
#[farhelm_testtrace::test]
async fn restart_with_normalizes_workspace_trust_before_named_resume() {
    assert_workspace_trust_dispatch(
        TrustComposeSurface::RestartWith,
        farhelm_proto::LaunchHarness::Codex,
        TrustFixtureHost::Local,
    )
    .await;
    assert_workspace_trust_dispatch(
        TrustComposeSurface::RestartWith,
        farhelm_proto::LaunchHarness::Claude,
        TrustFixtureHost::Local,
    )
    .await;
}

/// Replace with applies the current setting to the source folder it keeps. Source
/// deletion still follows successful admission of the replacement.
#[farhelm_testtrace::test]
async fn replace_with_normalizes_workspace_trust_before_create_and_delete() {
    assert_workspace_trust_dispatch(
        TrustComposeSurface::ReplaceWith,
        farhelm_proto::LaunchHarness::Codex,
        TrustFixtureHost::Local,
    )
    .await;
    assert_workspace_trust_dispatch(
        TrustComposeSurface::ReplaceWith,
        farhelm_proto::LaunchHarness::Claude,
        TrustFixtureHost::Local,
    )
    .await;
}

/// A Tensorlake host added for continued use follows Settings even though
/// disposable sessions can use the same recipe and provider.
#[farhelm_testtrace::test]
async fn a_persistent_sandbox_uses_its_workspace_trust_setting() {
    assert_workspace_trust_dispatch(
        TrustComposeSurface::Create,
        farhelm_proto::LaunchHarness::Claude,
        TrustFixtureHost::PersistentSandbox,
    )
    .await;
}

/// New launch choices take the source host's disposable trust policy even
/// when the original launch and the current setting both decline trust.
#[farhelm_testtrace::test]
async fn disposable_restart_with_and_replace_with_apply_workspace_trust() {
    assert_workspace_trust_dispatch(
        TrustComposeSurface::RestartWith,
        farhelm_proto::LaunchHarness::Codex,
        TrustFixtureHost::DisposableSandbox,
    )
    .await;
    assert_workspace_trust_dispatch(
        TrustComposeSurface::ReplaceWith,
        farhelm_proto::LaunchHarness::Claude,
        TrustFixtureHost::DisposableSandbox,
    )
    .await;
}

/// POST a JSON body to `uri` through the router, returning the status, the
/// headers and the body text.
async fn post_json(
    harness: &rest_harness::Harness,
    uri: &str,
    body: serde_json::Value,
) -> (axum::http::StatusCode, axum::http::HeaderMap, String) {
    post_text_headers(harness, uri, body).await
}

/// Spec: Restart with of a command launch sends the edited command launch
/// (`with_command`) to the supervisor whole, refuses a body naming both an
/// agent selection and a command, and holds an asserted-YOLO command to
/// the host's YOLO question like any other YOLO launch.
///
/// Why: this is the API the changelog advertises for changing a command
/// launch's command, resume command and YOLO answer. A body naming both
/// shapes has no single meaning, and an asserted-YOLO restart that skipped
/// the guard would be the one YOLO launch a host that asks never asked
/// about. Both refusals happen before anything reaches the supervisor.
#[farhelm_testtrace::test]
async fn restart_with_a_command_launch_forwards_it_and_refuses_bad_shapes() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let edited = farhelm_proto::CommandLaunch {
        custom_agent: None,
        command: "claude --model sonnet {farhelm_args}".to_string(),
        yolo: false,
        agent: Some(farhelm_proto::LaunchHarness::Claude),
        resume: Some("claude --model sonnet --resume {conversation} {farhelm_args}".to_string()),
    };
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let expected = edited.clone();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::RestartSession { req_id, with, .. } = request else {
            panic!("expected restart request, got {request:?}");
        };
        assert_eq!(with, Some(farhelm_proto::SessionLaunch::Command(expected)));
        writer
            .write_control(&ControlMsg::SessionRestarted {
                req_id,
                session: rest_harness::session("sess-1", 1),
            })
            .await
            .unwrap();
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    let (status, _, body) = post_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/restart"),
        serde_json::json!({ "with_command": edited }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    peer.await.unwrap();

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);
    let harness = rest_harness::spliced_helm(client_side).await;
    let (status, _, body) = post_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/restart"),
        serde_json::json!({
            "with": {"harness":"claude","model":null,"effort":null,"permissions":null,"workspace_trust":null},
            "with_command": edited,
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
    let local = rest_harness::local_id(&harness.store).await;
    assert!(
        !host_yolo_without_asking(&harness.store, local).await,
        "premise: the local host starts asking before YOLO launches"
    );
    let (status, headers, body) = post_json(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/restart"),
        serde_json::json!({ "with_command": farhelm_proto::CommandLaunch { yolo: true, ..edited.clone() } }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
    assert_eq!(
        headers[farhelm_proto::http::YOLO_CONFIRMATION_HEADER],
        farhelm_proto::http::YOLO_CONFIRMATION_REQUIRED
    );
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// A registration can disappear after the launcher checks it. Both tabs need
/// the Add custom agent offer in that case. A supervisor returning the same
/// 404 and even the same words must never be able to trigger it.
#[farhelm_testtrace::test]
async fn restart_with_marks_only_a_missing_custom_registration() {
    use axum::http::StatusCode;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind};
    use serde_json::json;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        // Only the last request should get this far.
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::RestartSession {
            req_id,
            with: Some(launch),
            ..
        } = request
        else {
            panic!("expected RestartSession, got {request:?}");
        };
        assert_eq!(launch.display_command(), "other-agent");
        writer
            .write_control(&ControlMsg::Error {
                req_id,
                kind: ErrorKind::NotFound,
                message: crate::custom_agents::missing_agent().to_string(),
                create_unaccepted: false,
                lasting_refusal: false,
            })
            .await
            .unwrap();
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    let uri = harness.local_session_uri("/api/sessions/sess-1/restart");
    let (name, value) = farhelm_proto::ui_channel::HelmMarker::RestartRegistrationMissing.header();
    assert!(
        harness
            .store
            .custom_agent("acme-code")
            .await
            .unwrap()
            .is_none()
    );
    for edit in [
        json!({"with": {"harness": "custom", "custom_agent": "acme-code"}}),
        json!({"with_command": {
            "agent": "custom", "custom_agent": "acme-code", "yolo": true,
            "command": "acme {farhelm_args}", "resume": "acme {conversation} {farhelm_args}"
        }}),
    ] {
        let (status, headers, body) = post_json(&harness, &uri, edit).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert_eq!(body, crate::custom_agents::missing_agent().to_string());
        assert_eq!(headers[name], value);
    }
    let other = json!({"with_command": {"command": "other-agent", "yolo": false}});
    let (status, headers, body) = post_json(&harness, &uri, other).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body, crate::custom_agents::missing_agent().to_string());
    assert!(!headers.contains_key(name));
    peer.await.unwrap();
}

/// Spec: a create or replace-with body still carrying a field launch kinds
/// retired (`invocation`, `agent_kind`, `resume_template`) is refused with
/// a 400 naming that field and what replaced it, before anything is sent
/// to a supervisor.
///
/// Why: a client written before launch kinds would otherwise have its old
/// field silently ignored, launching something other than what it asked
/// for; naming the replacement lets its author fix it from the message.
#[farhelm_testtrace::test]
async fn bodies_naming_a_retired_launch_field_are_refused_by_name() {
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);
    let harness = rest_harness::spliced_helm(client_side).await;
    let command = serde_json::json!({"command": "agent", "yolo": false});
    for (field, value, replacement) in [
        ("invocation", serde_json::json!("agent"), "command"),
        ("agent_kind", serde_json::json!("claude"), "command.agent"),
        (
            "resume_template",
            serde_json::json!(["agent", "{conversation}"]),
            "command.resume",
        ),
    ] {
        let mut create = serde_json::json!({"cwd": "/project", "command": command});
        create[field] = value.clone();
        let (status, _, body) = post_json(&harness, "/api/sessions", create).await;
        assert_eq!(
            status,
            axum::http::StatusCode::BAD_REQUEST,
            "{field}: {body}"
        );
        assert!(
            body.contains(&format!("{field} was replaced by {replacement}")),
            "{field}: {body}"
        );
        let mut with = serde_json::json!({"cwd": "/project", "command": command});
        with[field] = value;
        let (status, _, body) = post_json(
            &harness,
            &harness.local_session_uri("/api/sessions/sess-1/replace"),
            serde_json::json!({ "with": with }),
        )
        .await;
        assert_eq!(
            status,
            axum::http::StatusCode::BAD_REQUEST,
            "{field}: {body}"
        );
        assert!(
            body.contains(&format!("{field} was replaced")),
            "{field}: {body}"
        );
    }
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// A restart-with selection the catalog refuses is the caller's mistake, so
/// the route must answer 400 with the catalog's reason and send nothing to
/// the supervisor. Grok refuses an explicit model, which makes the refusal
/// deterministic. Before this was classified, the untyped compile error
/// reached the browser as a 500 with no usable explanation.
#[farhelm_testtrace::test]
async fn restart_with_an_invalid_selection_is_a_400_and_never_reaches_the_supervisor() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        // The next read ends only when the helm side closes: any frame here
        // would be a request the refused selection should never have sent.
        let next = reader.read_frame().await;
        assert!(
            !matches!(next, Ok(Some(_))),
            "a refused selection must not reach the supervisor"
        );
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-1/restart"))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({
                "with": {"harness":"grok-build","model":"x-ai/grok-4.5","effort":null,"permissions":null,"workspace_trust":null}
            })
            .to_string(),
        ))
        .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    drop(harness);
    peer.await.unwrap();
}

/// The request that asks for YOLO confirmation and the answer must both target their original Restart connection.
/// The peer's first frame proves that no stale request reached it. Both
/// Restart actions must report a definite refusal. A fresh retry still starts normally.
#[farhelm_testtrace::test]
async fn restart_with_yolo_rejects_a_stale_connection_before_dispatch() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let message = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::RestartSession {
            req_id,
            with: Some(launch),
            ..
        } = message
        else {
            panic!("expected the current connection's edited restart, got {message:?}");
        };
        assert_eq!(launch.display_command(), "fresh-agent");
        writer
            .write_control(&ControlMsg::SessionRestarted {
                req_id,
                session: rest_harness::session("sess-1", 1),
            })
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let local = rest_harness::local_id(&harness.store).await;
    let current = harness
        .manager
        .status(local)
        .expect("live host actor")
        .incarnation;
    assert_ne!(current, 0);
    let route = harness.local_session_uri("/api/sessions/sess-1/restart");
    for edit in [None, Some(false), Some(true)] {
        let mut request = serde_json::json!({"expected_incarnation": current - 1});
        if let Some(confirm_yolo) = edit {
            request["with_command"] = serde_json::json!({"command":"earlier-agent", "yolo": true});
            request["confirm_yolo"] = confirm_yolo.into();
        }
        let (status, headers, body) = post_text_headers(&harness, &route, request).await;
        assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");
        assert!(is_stale_precondition(&headers), "{body}");
        assert!(!headers.contains_key(farhelm_proto::http::RESTART_OUTCOME_HEADER));
    }
    let (status, body) = post_text(
        &harness,
        &route,
        serde_json::json!({
            "with_command": {"command":"fresh-agent", "yolo": true},
            "expected_incarnation": current,
            "confirm_yolo": true,
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    peer.await.unwrap();
}

/// A queued Restart carries the batch restriction to its owner. A stale-offer
/// refusal must reach the client as a 409 carrying the
/// supervisor's own prose — that message names the CURRENT offer, and
/// re-presenting it is the client's prescribed response (the wire
/// vocabulary's staleness contract). A route that flattened it to a
/// generic 500 would leave the UI with nothing to say.
#[farhelm_testtrace::test]
async fn restart_session_conflict_reaches_the_caller_as_409_with_its_message() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind};
    use tower::ServiceExt;

    const SENTINEL: &str = "SENTINEL-restart-4b1e: the offer is now resume";

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::RestartSession {
            req_id, bulk: true, ..
        } = request
        else {
            panic!("expected RestartSession, got {request:?}");
        };
        writer
            .write_control(&ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                req_id,
                message: SENTINEL.to_string(),
                kind: ErrorKind::Conflict,
            })
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();
    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-1/restart"))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({"bulk": true}).to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::CONFLICT);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&body).trim(), SENTINEL);

    peer.await.unwrap();
}

/// `POST /api/sessions/{id}/rename` end to end (PLAN_M5.md item 4), for
/// every shape a title can take: an ordinary title, the empty string
/// (an explicit empty title is a legal rename, symmetric with an
/// explicit empty title on create — PLAN_M5.md item 3), leading/
/// trailing whitespace, and embedded control characters (the very
/// thing the supervisor's own validation refuses, so this helm-level
/// hop must not pre-filter or normalize it away before the refusal can
/// even run). One route, four shapes, because the property under
/// test — "no trimming, no validation, no rewriting" — is the same
/// claim for each and a shared body keeps the cases from drifting
/// into subtly different assertions.
///
/// The success body is checked as a FULL `SessionInfo`, field for
/// field against the scripted reply with its ID qualified by the reporting
/// entry, not just `id`/`title`: a route
/// that echoed a stale or partially-rebuilt session (the bug
/// `SessionRenamed`'s own docs warn against — see
/// `ControlMsg::SessionRenamed`) would still pass an id/title-only
/// check while failing every other field.
#[farhelm_testtrace::test]
async fn rename_session_forwards_the_title_verbatim() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, RestartOffer, SessionInfo, SessionStatus, TabInfo};
    use tower::ServiceExt;

    let cases = [
        "an ordinary title",
        "",
        "  leading and trailing spaces  ",
        "bell\u{7}esc\u{1b}nl\ntab\t",
    ];

    for title in cases {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let expected_title = title.to_string();
        // Distinctive on every field, not just `title`: a handler
        // that echoed back a stale or default-filled `SessionInfo`
        // must fail the full-struct comparison below even if the
        // title alone looked right.
        let mut expected_session = SessionInfo {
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
            id: "sess-1".into(),
            title: expected_title.clone(),
            created_at: 1_700_000_000,
            last_activity_at: 1_700_000_000,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: "/distinctive/dir".into(),
            canonical_cwd: None,
            invocation: "distinctive-agent --flag".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("distinctive-agent --flag"),
            status: SessionStatus::Running,
            annotation: None,
            restart_offer: RestartOffer::Resume,
            tabs: vec![TabInfo {
                id: "tab-1".into(),
                number: None,
            }],
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        };
        let reply_session = expected_session.clone();
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::RenameSession {
                req_id, title: got, ..
            } = request
            else {
                panic!("expected RenameSession, got {request:?}");
            };
            assert_eq!(
                got, expected_title,
                "the title must reach the supervisor byte-for-byte unchanged"
            );
            writer
                .write_control(&ControlMsg::SessionRenamed {
                    req_id,
                    session: reply_session,
                })
                .await
                .unwrap();
        });

        let harness = rest_harness::spliced_helm(client_side).await;
        expected_session.id = harness.local_session_ref(&expected_session.id);
        let app = harness.router();
        let request = axum::http::Request::builder()
            .method("POST")
            .uri(harness.local_session_uri("/api/sessions/sess-1/rename"))
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(
                serde_json::json!({ "title": title }).to_string(),
            ))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::OK,
            "for title {title:?}"
        );
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let got_session: SessionInfo = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            got_session, expected_session,
            "the success body must preserve the full supervisor reply under its entry, \
             for title {title:?}"
        );

        peer.await.unwrap();
    }
}

/// A body whose `title` field is MISSING entirely must be refused
/// before this route's handler ever runs — 422 from axum 0.8's `Json`
/// extractor rejecting a body that parses as JSON but fails to
/// deserialize into `RenameReq` (a missing required field), distinct
/// from the 400 a body that is not valid JSON at all would get
/// (`RenameReq`'s own docs name the same distinction) — and
/// distinctly from a body whose `title` is PRESENT but explicitly
/// empty, which must reach the supervisor and be accepted (R-EGXWB
/// names control characters, not absence of content, as rename's
/// refusal — PLAN_M5.md item 3; `rename_session_forwards_the_title_verbatim`
/// also carries the empty-string case among its shapes). Both halves
/// live in this one test, rather than as two that could quietly drift
/// apart, because "missing" and "explicit empty" are exactly the pair
/// a route that collapsed `Option<String>` handling could confuse.
#[farhelm_testtrace::test]
async fn rename_session_missing_title_is_422_but_an_explicit_empty_title_is_accepted() {
    use tower::ServiceExt;

    // Half 1: `title` absent. No frame may reach the supervisor at
    // all — a rejected extractor never calls `rename_session`'s body.
    {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = farhelm_proto::io::FrameReader::new(r);
            let mut writer = farhelm_proto::io::FrameWriter::new(w);
            farhelm_proto::io::handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            reader
        });

        let harness = rest_harness::spliced_helm(client_side).await;
        let app = harness.router();
        let request = axum::http::Request::builder()
            .method("POST")
            .uri(harness.local_session_uri("/api/sessions/sess-1/rename"))
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(serde_json::json!({}).to_string()))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "a body missing the required `title` field must be a 422 from the JSON extractor"
        );

        // Dropping `app`/`response` above already dropped this
        // block's only `SupervisorClient` handle, which closes the
        // transport — so the peer seeing EOF proves nothing about
        // whether a frame was sent first; only the SHAPE of what (if
        // anything) arrives does. A still-open connection with
        // nothing to read, or a clean EOF with nothing read, are both
        // consistent with "no frame was ever sent"; an actual frame
        // is the one outcome that is not.
        let mut reader = peer.await.unwrap();
        match tokio::time::timeout(Duration::from_millis(200), reader.read_frame()).await {
            Err(_) | Ok(Ok(None)) => {}
            Ok(Ok(Some(frame))) => panic!(
                "a rejected extractor must never let a RenameSession reach the \
                 supervisor, but this frame arrived: {frame:?}"
            ),
            Ok(Err(e)) => {
                panic!("unexpected transport error while checking for a stray frame: {e}")
            }
        }
    }

    // Half 2: `title` present and explicitly empty. Must reach the
    // supervisor (not be treated as if it were absent) and succeed.
    {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::RenameSession { req_id, title, .. } = request else {
                panic!("expected RenameSession, got {request:?}");
            };
            assert_eq!(
                title, "",
                "an explicit empty title must reach the supervisor, not be treated as \
                 though it were absent"
            );
            writer
                .write_control(&ControlMsg::SessionRenamed {
                    req_id,
                    session: farhelm_proto::SessionInfo {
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
                        id: "sess-1".into(),
                        title: String::new(),
                        created_at: 1_700_000_000,
                        last_activity_at: 1_700_000_000,
                        last_work_started_at: 0,
                        creation_seq: None,
                        cwd: "/some/dir".into(),
                        canonical_cwd: None,
                        invocation: "some-agent".into(),
                        launch: farhelm_proto::SessionLaunch::plain_command("some-agent"),
                        status: farhelm_proto::SessionStatus::Unknown,
                        annotation: None,
                        restart_offer: farhelm_proto::RestartOffer::default(),
                        tabs: Vec::new(),
                        github_repo: None,
                        working_copy: None,
                        notifications: Vec::new(),
                    },
                })
                .await
                .unwrap();
        });

        let harness = rest_harness::spliced_helm(client_side).await;
        let app = harness.router();
        let request = axum::http::Request::builder()
            .method("POST")
            .uri(harness.local_session_uri("/api/sessions/sess-1/rename"))
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(
                serde_json::json!({ "title": "" }).to_string(),
            ))
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::OK,
            "an explicit empty title must be ACCEPTED, distinctly from the missing-field \
             case in the first half of this test"
        );

        peer.await.unwrap();
    }
}

/// Renaming an unknown session must 404 from the helm's own owner
/// lookup, without reaching a supervisor — the rename-side twin of
/// `stop_session_unknown_id_returns_404_with_supervisor_message`, whose
/// docs carry the reasoning.
#[farhelm_testtrace::test]
async fn rename_session_unknown_id_returns_404_with_supervisor_message() {
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();
    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-missing/rename"))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({ "title": "doesn't matter" }).to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&body),
        "Session not found. The session or its host may have been removed.",
        "the helm must refuse absent membership on the selected entry"
    );

    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// A title the supervisor refuses (control characters, per PLAN_M5.md
/// item 3's validation) must surface as a 400 carrying the
/// supervisor's own refusal text — the UI's only source for that
/// message, since this route performs no local validation of its own
/// to phrase a redundant one from.
#[farhelm_testtrace::test]
async fn rename_session_invalid_title_returns_400_with_supervisor_message() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind};
    use tower::ServiceExt;

    const SENTINEL: &str = "SENTINEL-rename-e91f: title must not contain control characters";

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::RenameSession { req_id, .. } = request else {
            panic!("expected RenameSession, got {request:?}");
        };
        writer
            .write_control(&ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                req_id,
                message: SENTINEL.to_string(),
                kind: ErrorKind::InvalidRequest,
            })
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();
    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-1/rename"))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({ "title": "bad\u{7}title" }).to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&body),
        SENTINEL,
        "body must carry the supervisor's own refusal text verbatim"
    );

    peer.await.unwrap();
}

/// `POST /api/sessions/{id}/tabs` happy path (PLAN_M4.md item 5): the
/// scripted `TabOpened` reply's `TabInfo` must round-trip through the
/// success body under a `tab` key. The client can then show the new
/// tab's number and attach by id before the next listing.
#[farhelm_testtrace::test]
async fn open_tab_happy_path_returns_200_with_tab() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, TabInfo};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::OpenTab { req_id, session_id } = request else {
            panic!("expected OpenTab, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        writer
            .write_control(&ControlMsg::TabOpened {
                req_id,
                tab: TabInfo {
                    id: "tab-1".into(),
                    number: Some(7),
                },
            })
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-1/tabs"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["tab"]["id"], "tab-1");
    assert_eq!(value["tab"]["number"], 7);

    peer.await.unwrap();
}

/// `DELETE /api/sessions/{id}/tabs/{tab_id}` happy path, mirroring
/// `stop_session_happy_path_returns_200_with_empty_object_body`: a
/// scripted `TabClosed` reply must reach the caller as 200 with the
/// same empty-object body every no-payload success shares. The peer
/// asserts both path segments landed in the right `CloseTab` fields —
/// a route that swapped `id`/`tab_id` would still 200 here, just
/// against the wrong tab.
#[farhelm_testtrace::test]
async fn close_tab_happy_path_returns_200_with_empty_object_body() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CloseTab {
            req_id,
            session_id,
            tab_id,
        } = request
        else {
            panic!("expected CloseTab, got {request:?}");
        };
        assert_eq!(session_id, "sess-1");
        assert_eq!(tab_id, "tab-1");
        writer
            .write_control(&ControlMsg::TabClosed { req_id })
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("DELETE")
        .uri(harness.local_session_uri("/api/sessions/sess-1/tabs/tab-1"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value, serde_json::json!({}));

    peer.await.unwrap();
}

/// `POST /api/sessions/{id}/tabs` must map a supervisor `Error` reply
/// to the right HTTP status AND carry its message through verbatim.
/// `http_error`'s own unit tests already pin the full four-`ErrorKind`
/// table exhaustively, so this route owes only ONE representative
/// case through the real handler — `NotFound`, the same choice
/// `stop_session_unknown_id_returns_404_with_supervisor_message` made
/// for the same reason. The body assertion is the COMPLETE sentinel,
/// not a substring: a handler that truncated or rewrapped the
/// supervisor's message would still pass a status-only check here,
/// which is exactly the gap an exact-body assertion closes.
#[farhelm_testtrace::test]
async fn open_tab_error_reply_maps_to_404_with_the_supervisors_message() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind};
    use tower::ServiceExt;

    const SENTINEL: &str = "SENTINEL-open-tab-3f1a2c: no such session";

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::OpenTab { req_id, .. } = request else {
            panic!("expected OpenTab, got {request:?}");
        };
        writer
            .write_control(&ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                req_id,
                message: SENTINEL.to_string(),
                kind: ErrorKind::NotFound,
            })
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("POST")
        .uri(harness.local_session_uri("/api/sessions/sess-1/tabs"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&body),
        SENTINEL,
        "body must carry the supervisor's own message verbatim, not a substring of it"
    );

    peer.await.unwrap();
}

/// `DELETE /api/sessions/{id}/tabs/{tab_id}`'s twin of
/// `open_tab_error_reply_maps_to_404_with_the_supervisors_message` —
/// same reasoning (one representative `ErrorKind`, exact-body
/// assertion), aimed at `close_tab` instead so a route wired to the
/// wrong client method (or dropping `http_error` entirely) cannot hide
/// behind the open-tab coverage above.
#[farhelm_testtrace::test]
async fn close_tab_error_reply_maps_to_404_with_the_supervisors_message() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind};
    use tower::ServiceExt;

    const SENTINEL: &str = "SENTINEL-close-tab-9d4e17: no such tab";

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CloseTab { req_id, .. } = request else {
            panic!("expected CloseTab, got {request:?}");
        };
        writer
            .write_control(&ControlMsg::Error {
                create_unaccepted: false,
                lasting_refusal: false,
                req_id,
                message: SENTINEL.to_string(),
                kind: ErrorKind::NotFound,
            })
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("DELETE")
        .uri(harness.local_session_uri("/api/sessions/sess-1/tabs/tab-1"))
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&body),
        SENTINEL,
        "body must carry the supervisor's own message verbatim, not a substring of it"
    );

    peer.await.unwrap();
}

/// A create prepared against a connection that is no longer this host's
/// reaches NO supervisor.
///
/// Spec: `POST /api/sessions` with an `expected_incarnation` that does not
/// match the host's current connection is a 409 carrying
/// the precondition header (`farhelm_proto::http::PRECONDITION_HEADER`), forwarded nowhere; the same
/// body naming the current connection is created normally.
///
/// The action names one installation. The client checks before it sends so
/// a retarget or adoption cannot launch the bundle on a successor host the
/// user did not choose.
///
/// "Reaches no supervisor" is asserted by ORDER rather than by a timeout:
/// the peer asserts on the FIRST create it is sent, and a forwarded stale
/// create would arrive in that slot and fail there by name.
#[farhelm_testtrace::test]
async fn a_create_prepared_against_a_replaced_connection_reaches_no_supervisor() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame, SessionInfo};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, launch, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        assert_eq!(
            launch.map(|launch| launch.display_command()).as_deref(),
            Some("claude"),
            "the only create that may reach a supervisor is the current-connection one"
        );
        writer
            .write_frame(&Frame::control(&ControlMsg::SessionCreated {
                req_id,
                session: SessionInfo {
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
                    id: "sess-new".into(),
                    title: "sess-new".into(),
                    created_at: 1_700_000_500,
                    last_activity_at: 1_700_000_500,
                    last_work_started_at: 0,
                    creation_seq: None,
                    cwd: "/work".into(),
                    canonical_cwd: None,
                    invocation: "claude".into(),
                    launch: farhelm_proto::SessionLaunch::plain_command("claude"),
                    status: farhelm_proto::SessionStatus::Unknown,
                    annotation: None,
                    restart_offer: farhelm_proto::RestartOffer::default(),
                    tabs: Vec::new(),
                    github_repo: None,
                    working_copy: None,
                    notifications: Vec::new(),
                },
            }))
            .await
            .unwrap();
    });

    let harness = rest_harness::spliced_helm(client_side).await;
    let local = rest_harness::local_id(&harness.store).await;
    let current = harness
        .manager
        .status(local)
        .expect("the local host has an actor")
        .incarnation;

    let (status, precondition_headers, body) = post_text_headers(
        &harness,
        "/api/sessions",
        serde_json::json!({
            "cwd": "/work",
            "command": {"command": "claude", "yolo": false},
            "expected_incarnation": current - 1,
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT);
    assert!(
        is_stale_precondition(&precondition_headers),
        "a client must be able to tell this from a host that is merely busy: {body}"
    );

    // The same body naming the connection this host is actually on goes
    // through, which is what makes the refusal a precondition rather than
    // a broken path.
    let (status, _) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({
            "cwd": "/work",
            "command": {"command": "claude", "yolo": false},
            "expected_incarnation": current,
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    peer.await.unwrap();
}

/// Browse results are destination-specific just like creates. A stale
/// connection claim must be refused before dispatch, or an old dialog could
/// populate itself with paths from the replacement installation.
#[farhelm_testtrace::test]
async fn a_browse_prepared_against_a_replaced_connection_reaches_no_supervisor() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (reader, writer) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(reader);
        let mut writer = FrameWriter::new(writer);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::BrowseDirectory {
            req_id,
            cwd,
            membership_only,
        } = request
        else {
            panic!("expected the current browse request, got {request:?}");
        };
        assert_eq!(cwd, "/work");
        assert!(
            !membership_only,
            "ordinary folder browsing still lists children"
        );
        writer
            .write_frame(&Frame::control(&ControlMsg::DirectoryListing {
                req_id,
                cwd: "/work".to_string(),
                parent: Some("/".to_string()),
                children: Vec::new(),
                truncated: false,
                invalid_utf8: None,
                managed_checkout: false,
            }))
            .await
            .unwrap();
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    let local = rest_harness::local_id(&harness.store).await;
    let current = harness
        .manager
        .status(local)
        .expect("local actor")
        .incarnation;

    let (status, precondition_headers, body) = post_text_headers(
        &harness,
        "/api/browse-directory",
        serde_json::json!({"host": local, "cwd": "/work", "expected_incarnation": current - 1}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT);
    assert!(is_stale_precondition(&precondition_headers), "{body}");

    let (status, body) = post_text(
        &harness,
        "/api/browse-directory",
        serde_json::json!({"host": local, "cwd": "/work", "expected_incarnation": current}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    peer.await
        .expect("only the current request reaches the peer");
}

/// Issue one request against `app` and return its status and JSON body.
///
/// The tests below make several requests each and none of them is about
/// HTTP mechanics, so the builder boilerplate lives here once.
async fn get_json(
    harness: &rest_harness::Harness,
    uri: &str,
) -> (axum::http::StatusCode, serde_json::Value) {
    let request = axum::http::Request::builder()
        .method("GET")
        .uri(uri)
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = tower::ServiceExt::oneshot(harness.router(), request)
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value = serde_json::from_slice(&body)
        .unwrap_or_else(|_| serde_json::Value::String(String::from_utf8_lossy(&body).into()));
    (status, value)
}

/// POST with a JSON body, returning the status and the body as text —
/// the shape every refusal assertion below needs, since a refusal's
/// body is prose rather than JSON.
async fn post_text(
    harness: &rest_harness::Harness,
    uri: &str,
    body: serde_json::Value,
) -> (axum::http::StatusCode, String) {
    let (status, _, text) = post_text_headers(harness, uri, body).await;
    (status, text)
}

/// DELETE without a body, returning the status and the body as text.
async fn delete_text(
    harness: &rest_harness::Harness,
    uri: &str,
) -> (axum::http::StatusCode, String) {
    let (status, _, text) = delete_text_headers(harness, uri).await;
    (status, text)
}

/// The body may quote a host verbatim. Only the headers can tell the
/// caller whether the helm is offering another confirmation.
async fn delete_text_headers(
    harness: &rest_harness::Harness,
    uri: &str,
) -> (axum::http::StatusCode, axum::http::HeaderMap, String) {
    let request = axum::http::Request::builder()
        .method("DELETE")
        .uri(uri)
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = tower::ServiceExt::oneshot(harness.router(), request)
        .await
        .unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

/// Whether a refusal carries the helm's stale-connection precondition header,
/// the one signal a client may act on by discarding its intent and
/// re-reading. Checked on the header because the body can quote a supervisor.
fn is_stale_precondition(headers: &axum::http::HeaderMap) -> bool {
    headers
        .get(farhelm_proto::http::PRECONDITION_HEADER)
        .is_some_and(|value| value == farhelm_proto::http::PRECONDITION_INCARNATION)
}

/// Whether a failed Replace says that its new session exists. Checked on the
/// header, the one thing the launcher goes by: the body can quote a supervisor.
fn says_the_replacement_exists(headers: &axum::http::HeaderMap) -> bool {
    headers
        .get(farhelm_proto::http::REPLACEMENT_HEADER)
        .is_some_and(|value| value == farhelm_proto::http::REPLACEMENT_EXISTS)
}

/// Retain outcome headers as well as prose: a Conflict's text cannot prove
/// whether a fresh create was rejected before dispatch or already accepted.
async fn post_text_headers(
    harness: &rest_harness::Harness,
    uri: &str,
    body: serde_json::Value,
) -> (axum::http::StatusCode, axum::http::HeaderMap, String) {
    let request = axum::http::Request::builder()
        .method("POST")
        .uri(uri)
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(body.to_string()))
        .unwrap();
    let response = tower::ServiceExt::oneshot(harness.router(), request)
        .await
        .unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

/// PUT with a JSON body, returning the status and the body — mirroring
/// [`get_json`] rather than [`post_text`]: `PUT /api/sessions/{id}/seen`'s
/// success body is JSON (`{}`), and its refusal is the same plain-text
/// `http_error` prose every other route's 404 uses, which the fallback
/// wraps as a JSON string the same way `get_json` does for a non-JSON body.
async fn put_json(
    harness: &rest_harness::Harness,
    uri: &str,
    body: serde_json::Value,
) -> (axum::http::StatusCode, serde_json::Value) {
    let request = axum::http::Request::builder()
        .method("PUT")
        .uri(uri)
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(body.to_string()))
        .unwrap();
    let response = tower::ServiceExt::oneshot(harness.router(), request)
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value = serde_json::from_slice(&body)
        .unwrap_or_else(|_| serde_json::Value::String(String::from_utf8_lossy(&body).into()));
    (status, value)
}

/// The `id` of every row of a session-list body, in order.
fn row_ids(value: &serde_json::Value) -> Vec<String> {
    value["sessions"]
        .as_array()
        .expect("sessions is an array")
        .iter()
        .map(|row| row["id"].as_str().expect("id is a string").to_string())
        .collect()
}

/// A three-host fleet where every host has sessions, sharing one
/// interleaved creation order — the fixture the merge, ordering, and
/// staleness assertions all need.
///
/// The interleaving is the point: `created_at` values alternate between
/// hosts, so a merge that concatenated per-host lists (or sorted only
/// within a host) would produce a visibly different order rather than
/// happening to agree.
async fn three_host_fleet() -> (rest_harness::Harness, store::HostId, store::HostId) {
    let (builder, alpha) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            sessions: vec![rest_harness::session("local-mid", 200)],
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@alpha",
            rest_harness::HostScript {
                identity: Some("identity-alpha".to_string()),
                sessions: vec![
                    rest_harness::session("alpha-new", 300),
                    rest_harness::session("alpha-old", 100),
                ],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let (builder, beta) = builder
        .ssh(
            "user@beta",
            rest_harness::HostScript {
                identity: Some("identity-beta".to_string()),
                sessions: vec![
                    rest_harness::session("beta-newest", 400),
                    rest_harness::session("beta-oldest", 50),
                ],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    for host in [local, alpha, beta] {
        harness.await_refreshed(host).await;
    }
    (harness, alpha, beta)
}

/// The merged list is ONE list: every connected host's sessions in a
/// single creation-time order, each row naming its host.
///
/// R-39AY2 and R-Y12FT promise one flat list across all registered hosts,
/// with each row saying which host it lives on, and the ordering half is
/// what makes it a list rather than a concatenation. The fixture
/// interleaves creation times across hosts specifically so a
/// per-host-then-append implementation fails here instead of passing by
/// coincidence.
#[farhelm_testtrace::test]
async fn the_session_list_merges_every_host_into_one_creation_order() {
    let (harness, alpha, beta) = three_host_fleet().await;
    let local = rest_harness::local_id(&harness.store).await;

    let (status, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![
            harness.session_ref(beta, "beta-newest"),
            harness.session_ref(alpha, "alpha-new"),
            harness.local_session_ref("local-mid"),
            harness.session_ref(alpha, "alpha-old"),
            harness.session_ref(beta, "beta-oldest")
        ],
        "the merge is creation-time descending across hosts, not host by host"
    );
    assert_eq!(value["total"], 5, "total is the merged count");

    let rows = value["sessions"].as_array().unwrap();
    assert_eq!(rows[0]["host"], beta);
    assert_eq!(rows[0]["host_name"], "user@beta");
    assert_eq!(rows[1]["host"], alpha);
    assert_eq!(rows[1]["host_name"], "user@alpha");
    assert_eq!(rows[2]["host"], local);
    assert_eq!(
        rows[2]["host_name"], "this machine",
        "the helm's own machine is described rather than addressed"
    );
    assert!(
        rows.iter().all(|row| row["stale"] == false),
        "every host is connected, so nothing is last-known knowledge"
    );
}

/// A host going dark must not remove its sessions from the list: they
/// stay, marked stale, while every other host's rows keep their place
/// in the same order.
///
/// This is R-MYHGM's central multi-host promise — "Sessions on an
/// unreachable host stay listed from the helm's last-known data, with a
/// neutral cause mark, rather than vanishing" — at the REST boundary,
/// where the UI actually reads it as each row's `stale` mark.
#[farhelm_testtrace::test]
async fn a_down_hosts_sessions_stay_listed_and_marked_stale() {
    let (harness, alpha, beta) = three_host_fleet().await;

    harness.fleet.take_down(beta);
    harness
        .await_state(beta, |state| state.phase() == "unreachable-reprobing")
        .await;

    let (status, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![
            harness.session_ref(beta, "beta-newest"),
            harness.session_ref(alpha, "alpha-new"),
            harness.local_session_ref("local-mid"),
            harness.session_ref(alpha, "alpha-old"),
            harness.session_ref(beta, "beta-oldest")
        ],
        "a down host's rows keep their place in the merged order"
    );
    let rows = value["sessions"].as_array().unwrap();
    for row in rows {
        let expected_stale = row["host"] == beta;
        assert_eq!(
            row["stale"], expected_stale,
            "only the down host's rows are stale: {row}"
        );
    }
    assert_eq!(
        rows[1]["host"], alpha,
        "one host going down must not disturb another's rows"
    );
}

/// A session operation must reach the host that OWNS the session, and
/// only that host.
///
/// The assertion needs two live hosts, because a single-host fleet
/// cannot distinguish "routed correctly" from "sent to the only
/// connection there is" — which is exactly the bug this whole lookup
/// exists to prevent once a fleet has more than one member.
#[farhelm_testtrace::test]
async fn a_session_operation_routes_to_the_host_that_owns_it() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    // The host that must NOT be asked, and the one that must.
    let (alpha_client, alpha_peer) = tokio::io::duplex(64 * 1024);
    let (observe, alpha_task) = silent_supervisor(alpha_peer);
    let (beta_client, beta_peer) = tokio::io::duplex(64 * 1024);
    let beta_task = tokio::spawn(async move {
        let (r, w) = tokio::io::split(beta_peer);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::StopSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected StopSession, got {request:?}");
        };
        assert_eq!(session_id, "beta-1");
        writer
            .write_control(&ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: None,
            })
            .await
            .unwrap();
    });

    let (builder, alpha) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@alpha",
            rest_harness::HostScript {
                identity: Some("identity-alpha".to_string()),
                sessions: vec![rest_harness::session("alpha-1", 100)],
                peer: Some(alpha_client),
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let (builder, beta) = builder
        .ssh(
            "user@beta",
            rest_harness::HostScript {
                identity: Some("identity-beta".to_string()),
                sessions: vec![rest_harness::session("beta-1", 200)],
                peer: Some(beta_client),
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(alpha).await;
    harness.await_refreshed(beta).await;

    let (status, body) = post_text(
        &harness,
        &harness.session_uri(beta, "/api/sessions/beta-1/stop"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");

    beta_task.await.unwrap();
    observe.send(()).expect("start post-request observation");
    alpha_task.await.unwrap();
}

/// Every non-connected state refuses a session operation, names itself
/// in the error, and queues nothing.
///
/// Three states are reached the way they are reached in life — a host
/// switched off, a host upgraded past this helm's protocol, a host
/// reinstalled under a new identity — and the assertion is deliberately
/// uniform across them. R-5Z5D9 refuses lifecycle operations against an
/// unreachable host; PLAN_M6.md item 5 makes explicit that unreachable
/// is not special, only common, and that all of these refuse alike. A
/// helm that special-cased one of them would pass a test written per
/// state and fail this one.
///
/// The direct refusal tests cover the remaining states, including ones
/// that can be hard to catch between retries or have no cached sessions.
///
/// Each host CONNECTS first, so its session is genuinely in the merged
/// view before the host breaks — otherwise there would be nothing to
/// operate on and the 409 under test would be a 404 instead.
#[farhelm_testtrace::test]
async fn every_non_connected_state_refuses_a_session_operation_naming_itself() {
    struct Case {
        /// How the far side changes under the host's feet.
        break_it: fn(&rest_harness::ScriptedFleet, store::HostId),
        /// The stable phase is a readiness oracle. Only the description
        /// belongs in the refusal.
        phase: &'static str,
        words: &'static str,
    }

    let cases = [
        Case {
            break_it: |fleet, host| fleet.take_down(host),
            phase: "unreachable-reprobing",
            words: "is unreachable",
        },
        Case {
            break_it: |fleet, host| {
                fleet.edit(host, |script| {
                    script.protocol = farhelm_proto::PROTOCOL_VERSION + 1;
                });
                fleet.kill_connection(host);
            },
            phase: "version-skew",
            words: "uses protocol",
        },
        Case {
            break_it: |fleet, host| {
                fleet.edit(host, |script| {
                    script.identity = Some("a-different-install".to_string());
                });
                fleet.kill_connection(host);
            },
            phase: "identity-mismatch",
            words: "identity of",
        },
    ];

    for case in cases {
        let (builder, host) = rest_harness::FleetBuilder::new()
            .await
            .ssh(
                "user@breaks",
                rest_harness::HostScript {
                    identity: Some("identity-original".to_string()),
                    sessions: vec![rest_harness::session("owned", 100)],
                    ..rest_harness::HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed(host).await;

        (case.break_it)(&harness.fleet, host);
        harness
            .await_state(host, |state| state.phase() == case.phase)
            .await;

        let (status, body) = post_text(
            &harness,
            &harness.session_uri(host, "/api/sessions/owned/stop"),
            serde_json::json!({}),
        )
        .await;
        assert_eq!(
            status,
            axum::http::StatusCode::CONFLICT,
            "a {} host must refuse rather than 404 or 500: {body}",
            case.phase
        );
        assert!(
            body.contains("user@breaks") && body.contains(case.words) && !body.contains(case.phase),
            "the refusal must name the host's state ({}): {body}",
            case.phase
        );
        assert!(
            body.contains("nothing was queued"),
            "the refusal must say nothing was deferred: {body}"
        );

        // Still listed, and still marked as what it is: refusing an
        // operation must not make the session disappear.
        let (_, value) = get_json(&harness, "/api/sessions").await;
        assert_eq!(row_ids(&value), vec![harness.session_ref(host, "owned")]);
        assert_eq!(value["sessions"][0]["stale"], true);
    }
}

/// A Stop refused because its host was down is refused for good: it is
/// not held back and delivered once the host returns, when the user may
/// long since have decided the agent should keep running.
///
/// The test above pins the refusal's words ("nothing was queued"); this
/// pins the promise they make, the old `terminal-multihost.spec.ts` case
/// "a refused Stop leaves the remote agent live after reconnect" at
/// reference commit `24bc0580`, which has no GUI half. The returning host
/// is a [`silent_supervisor`], which fails on any request the helm sends
/// it, so a late Stop anywhere in the reconnect or its refresh fails the
/// test; its observation window starts only once that refresh is done.
///
/// Specified: a host with one running session, taken down, refuses a Stop
/// of it with a 409; brought back and retried, the host reconnects and
/// refreshes, receives no request at all, and the session lists live (not
/// stale) and running.
#[farhelm_testtrace::test]
async fn a_stop_refused_on_a_down_host_is_not_delivered_when_it_returns() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@returns",
            rest_harness::HostScript {
                identity: Some("identity-returns".to_string()),
                sessions: vec![rest_harness::session("owned", 100)],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;

    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;
    let (status, body) = post_text(
        &harness,
        &harness.session_uri(host, "/api/sessions/owned/stop"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{body}");

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);
    let down = harness
        .manager
        .status(host)
        .expect("the host has a status")
        .incarnation;
    harness.fleet.edit(host, |script| {
        script.reachable = true;
        script.peer = Some(client_side);
    });
    assert!(
        harness.manager.retry_now(host).await.unwrap(),
        "the host is registered"
    );
    harness.await_refreshed_after(host, down).await;

    // The listing is the harness's script, so these show only that the
    // host reconnected; what can fail on a late Stop is the silent peer.
    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.session_ref(host, "owned")],
        "the premise: reconnected"
    );
    assert_eq!(
        value["sessions"][0]["stale"], false,
        "the premise: reconnected: {value}"
    );
    assert_eq!(
        value["sessions"][0]["status"]["state"], "running",
        "the premise: reconnected: {value}"
    );
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// A different entry may hold the ID by the time someone clicks Stop.
/// The desktop needs raw values, HTTP and agent callers need one visible
/// spelling, and transfers must leave the comparison to Hosts.
#[farhelm_testtrace::test]
async fn duplicate_session_refusal_names_only_the_current_holder() {
    use crate::manager::HostState;
    use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};
    use rest_harness::{FleetBuilder, HostScript};

    let (builder, former) = FleetBuilder::new()
        .await
        .local(HostScript {
            identity: Some("prod 1".into()),
            ..Default::default()
        })
        .await
        .ssh(
            "former",
            HostScript {
                identity: Some("different".into()),
                ..Default::default()
            },
        )
        .await;
    let (builder, host) = builder
        .ssh(
            "build",
            HostScript {
                identity: Some("original".into()),
                sessions: vec![rest_harness::session("owned", 100)],
                ..Default::default()
            },
        )
        .await;
    let h = builder.start().await;
    let local = rest_harness::local_id(&h.store).await;
    for id in [local, former, host] {
        h.await_refreshed(id).await;
    }
    let duplicate = HostState::Duplicate {
        twin: former,
        identity: "prod 1".into(),
    };
    assert!(h.manager.hold_connection(host, duplicate).await);
    assert!(h.manager.status(host).unwrap().client.is_none());
    assert_eq!(h.manager.status(former).unwrap().name, "former");
    let rows = h.store.list_hosts().await.unwrap();
    assert!(
        rows.iter()
            .any(|row| row.id == local && row.host_identity.as_deref() == Some("prod 1"))
    );
    assert!(
        h.store
            .has_cached_session(&store::SessionKey::new(host, "owned"))
            .await
            .unwrap()
    );

    for suffix in [
        "stop",
        "files/stat",
        "files/download",
        "attachments?filename=file",
    ] {
        let body = if suffix == "stop" {
            "{}"
        } else {
            r#"{"path":"file"}"#
        };
        let request = axum::http::Request::post(
            h.session_uri(host, &format!("/api/sessions/owned/{suffix}")),
        )
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .header("content-length", body.len())
        .body(axum::body::Body::from(body))
        .unwrap();
        let response = tower::ServiceExt::oneshot(h.router(), request)
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::CONFLICT,
            "{suffix}"
        );
        let raw = response
            .extensions()
            .get::<DuplicateIdentityRefusal>()
            .cloned();
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let text = std::str::from_utf8(&body).unwrap();
        assert!(
            text.contains("Hosts panel in the main window"),
            "{suffix}: {text}"
        );
        assert!(!text.contains("former"), "{suffix}: {text}");
        if suffix == "stop" {
            let raw = raw.unwrap();
            assert_eq!(raw.identity, "prod 1");
            assert_eq!(raw.holder_name.as_deref(), Some("Local (this machine)"));
            assert!(
                matches!(raw.surface, DuplicateIdentitySurface::HostAction { host_name } if host_name == "build")
            );
            assert_eq!(
                text,
                r#"Request refused, so nothing was queued. "build" reported Farhelm ID "prod<U+0020>1", which matches the ID of "Local (this machine)". Resolve the conflict in the Hosts panel in the main window."#
            );
            assert_eq!(
                text,
                super::session_refusal_for_test(&h.manager, host).await
            );
        } else {
            assert!(raw.is_none());
            assert!(
                text.contains("The session's host reported a Farhelm ID") && !text.contains("<U+"),
                "{suffix}: {text}"
            );
        }
    }
}

/// A background launch can fail after preflight. Keep its plain error
/// free of ID escapes. Grouped Stops use the same fallback alongside
/// the raw fields carried on each failed result.
#[test]
fn duplicate_background_failures_leave_the_escaped_id_in_hosts() {
    let error = anyhow::Error::new(super::duplicate_action(
        "build",
        store::HostKind::Ssh,
        "prod 1",
        Some("owner".into()),
    ))
    .context("starting");
    assert!(format!("{error:#}").contains("prod<U+0020>1"));
    let message = super::background_failure(&error);
    assert!(message.contains("matched another entry's ID") && message.contains("Hosts panel"));
    assert!(!message.contains("<U+") && !message.contains("owner"));
    assert_eq!(
        super::background_failure(&anyhow::anyhow!("offline").context("starting")),
        "starting: offline"
    );
}

/// Even states with no cached session need a useful refusal for creates.
/// Check the words and evidence separately from the diagnostic phase. The
/// stopped and suspended cases below also exercise each kind of machine.
#[test]
fn refusal_text_names_every_non_connected_state() {
    use crate::manager::{HostState, UnreachableCause};

    let cases = [
        (HostState::SignInNeeded, "needs SSH sign-in", "Sign in"),
        (
            HostState::Unreachable {
                cause: UnreachableCause::LocalSupervisorNotRunning,
                last_error: "socket refused".into(),
            },
            "supervisor isn't running",
            "Quit and reopen Farhelm",
        ),
        (
            HostState::IdentityUnverified {
                recorded: "identity-old".into(),
            },
            "didn't report its identity",
            "identity-old",
        ),
        (
            HostState::OwnedElsewhere {
                host_identity: "identity-old".into(),
                owner: farhelm_proto::HelmOwnerRefusal {
                    tag: "other-helm".into(),
                    owner_revision: "revision".into(),
                    connected: true,
                    last_connected_at: 0,
                },
                suspending_observed_at: None,
            },
            "other-helm",
            "Take over",
        ),
        (
            HostState::EnvironmentChanging {
                direction: farhelm_proto::LifecycleDirection::Suspending,
                requested_at: Some(1),
                observed_at: None,
                starting: false,
            },
            "suspending",
            "Resume it",
        ),
        (
            HostState::Deleting { failure: None },
            "deleting",
            "sandbox or container",
        ),
        (
            HostState::Deleting {
                failure: Some("provider refused".into()),
            },
            "couldn't delete",
            "provider refused",
        ),
        (
            HostState::Connecting {
                attempt: 2,
                stage: crate::manager::ConnectionStage::WaitingToConnect,
                last_error: Some("ssh: connect to host timed out".to_string()),
            },
            "connecting",
            "timed out",
        ),
        (
            HostState::Connecting {
                attempt: 1,
                stage: crate::manager::ConnectionStage::WaitingForSignIn,
                last_error: None,
            },
            "waiting for SSH sign-in",
            "Answer the prompt",
        ),
        (
            HostState::Unreachable {
                cause: UnreachableCause::TransportFailure,
                last_error: "no route to host".to_string(),
            },
            "is unreachable",
            "no route to host",
        ),
        (
            HostState::VersionSkew {
                peer_protocol: 9,
                peer_build: "0.0.2".to_string(),
                our_protocol: 8,
                our_build: "0.0.1".to_string(),
                remediation: "Update Farhelm on this computer.".to_string(),
                known_manager: None,
                identity_unexpected: false,
            },
            "uses protocol 9, while this helm uses protocol 8",
            "8. Update Farhelm on this computer.",
        ),
        (
            HostState::IdentityMismatch {
                recorded: "identity-old".to_string(),
                reported: "identity-new".to_string(),
            },
            "identity of",
            "Compare the identities in Hosts",
        ),
        (
            HostState::Duplicate {
                twin: 7,
                identity: "identity-shared".to_string(),
            },
            r#"Farhelm ID "identity-shared""#,
            "another entry",
        ),
        (
            HostState::Retired {
                reason: "its connection actor panicked".to_string(),
            },
            "disconnected",
            "panicked",
        ),
    ];
    for (state, words, detail) in cases {
        let text = super::refusal_text("Build box", store::HostKind::Ssh, &state, None);
        if matches!(state, HostState::IdentityMismatch { .. }) {
            assert!(
                !text.contains("identity-old") && !text.contains("identity-new"),
                "{text}"
            );
        }
        if matches!(
            state,
            HostState::IdentityUnverified { .. } | HostState::IdentityMismatch { .. }
        ) {
            assert!(text.contains("SSH destination"), "{text}");
        }
        assert!(text.contains(words), "{text}");
        let phase = state.phase();
        assert!(!phase.contains('-') || !text.contains(phase), "{text}");
        assert!(
            !text
                .split("host ")
                .skip(1)
                .any(|tail| tail.starts_with(|c: char| c.is_ascii_digit())),
            "{text}"
        );
        assert!(
            text.contains(detail),
            "the refusal must carry the state's own evidence ({detail:?}): {text}"
        );
        assert!(
            text.contains("nothing was queued"),
            "every refusal must say nothing was deferred: {text}"
        );
        assert!(
            text.contains("Build box"),
            "every refusal must name the host: {text}"
        );
    }
}

/// A stopped remote supervisor needs action. The refusal must send the user
/// to the host's Update command even though background probes continue.
#[test]
fn stopped_remote_refusal_points_to_update_in_hosts() {
    use crate::manager;

    let state = manager::HostState::Unreachable {
        cause: manager::UnreachableCause::RemoteSupervisorStopped,
        last_error: "no supervisor is running".into(),
    };
    let text = super::refusal_text("Build box", crate::store::HostKind::Ssh, &state, None);
    for part in [
        "Farhelm isn't running",
        "Update",
        "menu in Hosts",
        "nothing was queued",
    ] {
        assert!(text.contains(part), "{text}");
    }
    assert!(!text.contains("wait"), "{text}");
}

/// A suspended host's refusal names what its provider made, since a paused
/// container is not a Tensorlake sandbox and the GUI shows this detail as it
/// is (a real container run read "Tensorlake sandbox" for a paused container).
/// A failed resume replaces the generic remedy with the actual failure.
#[test]
fn a_suspended_hosts_refusal_is_worded_by_its_provider() {
    use crate::manager::HostState;
    use store::HostKind;
    let suspended = |resume_failed: Option<&str>| HostState::Suspended {
        observed_at: 0,
        suspension: None,
        resume_failed: resume_failed.map(str::to_owned),
    };
    let refused = |detail: &str| format!("Request refused, so nothing was queued. {detail}");
    for (kind, resumable, failed) in [
        (
            HostKind::Tensorlake,
            "The Tensorlake sandbox for \"Build box\" is suspended. Resume it to continue.",
            "The Tensorlake sandbox for \"Build box\" is suspended. The last resume failed — quota",
        ),
        (
            HostKind::Podman,
            "The container for \"Build box\" is paused. Resume it to continue.",
            "The container for \"Build box\" is paused. The last resume failed — quota",
        ),
        (
            HostKind::Local,
            "The sandbox or container for \"Build box\" is suspended. Resume it to continue.",
            "The sandbox or container for \"Build box\" is suspended. The last resume failed — quota",
        ),
    ] {
        assert_eq!(
            super::refusal_text("Build box", kind, &suspended(None), None),
            refused(resumable),
            "{kind:?}"
        );
        assert_eq!(
            super::refusal_text("Build box", kind, &suspended(Some("quota")), None),
            refused(failed),
            "{kind:?}, resume failed"
        );
    }
}

/// A stopped host needs a start, even though the button says Resume. Name
/// the right machine without losing the cause of a failed automatic start.
#[test]
fn a_stopped_hosts_refusal_names_the_machine_remedy_and_start_failure() {
    use crate::manager::HostState;
    use store::HostKind;
    for (kind, machine) in [
        (HostKind::Tensorlake, "Tensorlake sandbox"),
        (HostKind::Podman, "container"),
        (HostKind::Local, "sandbox or container"),
    ] {
        let refusal = |start_failed| {
            super::refusal_text(
                "Build box",
                kind,
                &HostState::Stopped { start_failed },
                None,
            )
        };
        let prefix = format!(
            "Request refused, so nothing was queued. The {machine} for \"Build box\" is stopped."
        );
        assert_eq!(refusal(None), format!("{prefix} Use Resume to start it."));
        assert_eq!(
            refusal(Some("start refused".into())),
            format!("{prefix} Use Resume to try again. Automatic start failed — start refused")
        );
    }
}

/// The routing snapshot must name the entry as Hosts does and keep the
/// kind that determines which remedies actually exist. A duplicate should
/// name the confirmed holder without assuming deleting it is safe.
#[farhelm_testtrace::test]
async fn a_hosts_status_names_the_provider_its_kind_records() {
    use farhelm_proto::ProviderKind;

    let h = rest_harness::idle_helm().await;
    let local = rest_harness::local_id(&h.store).await;
    let container = h
        .store
        .register_pending_session_container("farhelm-sess-paused".into(), "dev".into(), local, None)
        .await
        .unwrap();
    let sandbox = h
        .store
        .register_session_sandbox(store::NewTensorlakeHost {
            destination: crate::tensorlake::ssh::destination("farhelm-sess-sandbox"),
            entry: store::NewHostEntry::new(Some("Status sandbox")).unwrap(),
            sandbox: "farhelm-sess-sandbox".into(),
            recipe: "dev".into(),
            resources: farhelm_proto::tensorlake::recipes::RecipeSize {
                cpus: 1,
                memory_gb: 1,
                disk_gb: 10,
            },
        })
        .await
        .unwrap();
    h.manager.sync_registry().await.unwrap();
    for (host, name, provider) in [
        (container, "farhelm-sess-paused", Some(ProviderKind::Podman)),
        (sandbox, "Status sandbox", Some(ProviderKind::Tensorlake)),
        (local, "this machine", None),
    ] {
        let status = h.manager.status(host).unwrap();
        assert_eq!(status.name, name);
        assert_eq!(status.kind.environment_provider(), provider);
        // None of these entries has an editable SSH destination.
        for state in [
            crate::manager::HostState::IdentityMismatch {
                recorded: "old".into(),
                reported: "new".into(),
            },
            crate::manager::HostState::IdentityUnverified {
                recorded: "old".into(),
            },
        ] {
            let refusal = super::refusal_text(&status.name, status.kind, &state, None);
            assert!(
                refusal.contains(name) && !refusal.contains("destination"),
                "{refusal}"
            );
        }
    }

    // Removing a sandbox host can destroy the sandbox. Only Hosts can
    // give advice specific to the current pair of entries.
    let refusal = super::refusal_text(
        "Build box",
        store::HostKind::Ssh,
        &crate::manager::HostState::Duplicate {
            twin: sandbox,
            identity: "shared".into(),
        },
        Some("Status sandbox"),
    );
    for expected in ["Build box", "Status sandbox", "Hosts"] {
        assert!(refusal.contains(expected), "{refusal}");
    }
    for unexpected in [
        "remove",
        "delete",
        "destination",
        "farhelm-sess-sandbox",
        &format!("host {sandbox}"),
    ] {
        assert!(!refusal.to_lowercase().contains(unexpected), "{refusal}");
    }
}

/// Creating on a non-connected host is a PRECONDITION FAILURE: a
/// visible error naming the host's state, and no session anywhere.
///
/// R-WN0VK lists "unreachable host" beside "nonexistent directory" as a
/// precondition that fails a create outright, and the silent supervisor
/// is what turns "no session anywhere" into an assertion rather than a
/// claim — a helm that refused the caller but still sent the create
/// would leave a real agent running that nobody asked for.
#[farhelm_testtrace::test]
async fn creating_on_a_non_connected_host_is_refused_with_no_session() {
    let (alpha_client, alpha_peer) = tokio::io::duplex(64 * 1024);
    let (observe, alpha_task) = silent_supervisor(alpha_peer);

    let (builder, down) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            peer: Some(alpha_client),
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@down",
            rest_harness::HostScript {
                reachable: false,
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(local).await;
    harness
        .await_state(down, |state| state.phase() == "unreachable-reprobing")
        .await;

    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({
            "cwd": "/tmp",
            "command": {"command": "agent", "yolo": false},
            "host": down,
        }),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::CONFLICT,
        "a create against a down host fails as a precondition: {body}"
    );
    assert!(
        body.contains("user@down") && body.contains("is unreachable"),
        "the error must name the host's state: {body}"
    );

    // The connected host must not have been used as a fallback: a
    // create that silently landed somewhere else would be worse than
    // one that failed.
    observe.send(()).expect("start post-request observation");
    alpha_task.await.unwrap();
}

/// A create that names no host lands on the reserved LOCAL row, and one
/// that names a host lands there instead.
///
/// The default is the tail of R-8X97J's own creation default ("…else
/// the helm's own host"), and keeping it a default rather than a
/// requirement is what leaves a curl or a script meaning the obvious
/// thing. Both halves are asserted against a two-host fleet, since a
/// single-host fleet cannot tell a default from an accident.
#[farhelm_testtrace::test]
async fn a_create_defaults_to_the_local_host_and_honors_an_explicit_one() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    /// Answer one `CreateSession` with a session whose id says which
    /// host answered.
    async fn create_once(peer_side: tokio::io::DuplexStream, id: &'static str) {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession { req_id, .. } = request else {
            panic!("expected CreateSession, got {request:?}");
        };
        writer
            .write_control(&ControlMsg::SessionCreated {
                req_id,
                session: rest_harness::session(id, 1),
            })
            .await
            .unwrap();
    }

    for (explicit, expected) in [(false, "created-on-local"), (true, "created-on-remote")] {
        let (local_client, local_peer) = tokio::io::duplex(64 * 1024);
        let local_task = tokio::spawn(create_once(local_peer, "created-on-local"));
        let (remote_client, remote_peer) = tokio::io::duplex(64 * 1024);
        let remote_task = tokio::spawn(create_once(remote_peer, "created-on-remote"));

        let (builder, remote) = rest_harness::FleetBuilder::new()
            .await
            .local(rest_harness::HostScript {
                identity: Some("identity-local".to_string()),
                peer: Some(local_client),
                ..rest_harness::HostScript::default()
            })
            .await
            .ssh(
                "user@remote",
                rest_harness::HostScript {
                    identity: Some("identity-remote".to_string()),
                    peer: Some(remote_client),
                    ..rest_harness::HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        let local = rest_harness::local_id(&harness.store).await;
        harness.await_refreshed(local).await;
        harness.await_refreshed(remote).await;

        let mut body =
            serde_json::json!({ "cwd": "/tmp", "command": {"command": "agent", "yolo": false} });
        if explicit {
            body["host"] = serde_json::json!(remote);
        }
        let (status, text) = post_text(&harness, "/api/sessions", body).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{text}");
        let created: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            created["id"],
            harness.session_ref(if explicit { remote } else { local }, expected),
            "a create with host {} must land on {expected}",
            if explicit { "named" } else { "omitted" }
        );

        // Whichever peer was not chosen is still parked on its read;
        // aborting is how this test declines to wait for it.
        local_task.abort();
        remote_task.abort();
    }
}

/// Directory browse has the same target-host safety boundary as create: a
/// remote path is only meaningful on the remote supervisor, and silently
/// reading the helm's local filesystem would present a valid-looking but
/// wrong destination to the person selecting it. Check both peers' verdicts:
/// the remote reply alone cannot prove that the local host stayed untouched.
/// A skipped name must reach the picker alongside usable siblings without
/// implying a scan limit or turning into a selectable path.
#[farhelm_testtrace::test]
async fn browse_directory_routes_to_the_named_host_and_preserves_its_reply() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, Frame};

    let (local_client, local_peer) = tokio::io::duplex(64 * 1024);
    let (observe, local_task) = silent_supervisor(local_peer);
    let (remote_client, remote_peer) = tokio::io::duplex(64 * 1024);
    let remote_task = tokio::spawn(async move {
        let (reader, writer) = tokio::io::split(remote_peer);
        let mut reader = FrameReader::new(reader);
        let mut writer = FrameWriter::new(writer);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::BrowseDirectory {
            req_id,
            cwd,
            membership_only,
        } = request
        else {
            panic!("expected BrowseDirectory, got {request:?}");
        };
        assert_eq!(cwd, "~/project");
        assert!(
            !membership_only,
            "ordinary folder browsing still lists children"
        );
        writer
            .write_frame(&Frame::control(&ControlMsg::DirectoryListing {
                req_id,
                cwd: "/remote/home/project".to_string(),
                parent: Some("/remote/home".to_string()),
                children: vec!["/remote/home/project/src".to_string()],
                truncated: false,
                invalid_utf8: Some(farhelm_proto::InvalidFolderNames {
                    count: 1,
                    examples: vec!["old�".into()],
                }),
                managed_checkout: false,
            }))
            .await
            .unwrap();
    });
    let (builder, remote) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            peer: Some(local_client),
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@remote",
            rest_harness::HostScript {
                identity: Some("identity-remote".to_string()),
                peer: Some(remote_client),
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(local).await;
    harness.await_refreshed(remote).await;

    let (status, body) = post_text(
        &harness,
        "/api/browse-directory",
        serde_json::json!({"host": remote, "cwd": "~/project"}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let listing: farhelm_proto::session_requests::BrowseDirectoryReply =
        serde_json::from_str(&body).expect("browse JSON");
    assert_eq!(listing.cwd, "/remote/home/project");
    assert_eq!(listing.parent.as_deref(), Some("/remote/home"));
    assert_eq!(listing.children, ["/remote/home/project/src"]);
    assert!(!listing.truncated);
    assert_eq!(
        listing.invalid_utf8,
        Some(farhelm_proto::InvalidFolderNames {
            count: 1,
            examples: vec!["old�".into()],
        })
    );

    observe.send(()).expect("start post-request observation");
    local_task.await.expect("local browse peer stayed silent");
    remote_task.await.expect("remote browse peer");
}

/// Automatic folder checks validate through the target's non-listing mode,
/// preserve its refusal words, and never refine a stored folder suggestion.
/// A stale connection must be rejected before reaching the peer, as for
/// ordinary Browse: a warning about a successor installation is misleading.
#[farhelm_testtrace::test]
async fn folder_checks_do_not_list_or_refine_history() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind, Frame};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (reader, writer) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(reader);
        let mut writer = FrameWriter::new(writer);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        for expected in ["~/project", "/missing"] {
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::BrowseDirectory {
                req_id,
                cwd,
                membership_only,
            } = request
            else {
                panic!("expected directory check, got {request:?}");
            };
            assert_eq!(cwd, expected, "the stale request must never reach the peer");
            assert!(
                membership_only,
                "checking must not enumerate directory children"
            );
            let reply = if cwd == "~/project" {
                ControlMsg::DirectoryListing {
                    req_id,
                    cwd: "/resolved/project".into(),
                    parent: None,
                    children: Vec::new(),
                    truncated: false,
                    // Even a host that volunteered a listing warning cannot
                    // attach one to the launcher's automatic check.
                    invalid_utf8: Some(farhelm_proto::InvalidFolderNames {
                        count: 1,
                        examples: vec!["unexpected�".into()],
                    }),
                    managed_checkout: false,
                }
            } else {
                ControlMsg::Error {
                    req_id,
                    kind: ErrorKind::InvalidRequest,
                    message: "working directory does not exist: /missing".into(),
                    create_unaccepted: false,
                    lasting_refusal: false,
                }
            };
            writer.write_frame(&Frame::control(&reply)).await.unwrap();
        }
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    let local = rest_harness::local_id(&harness.store).await;
    let current = harness.manager.status(local).unwrap().incarnation;
    let recorded = farhelm_proto::SessionInfo {
        cwd: "~/project".into(),
        canonical_cwd: None,
        ..rest_harness::session("folder-check", 1)
    };
    assert!(
        harness
            .store
            .record_create_history(local, "local-identity", &recorded)
            .await
            .unwrap()
    );
    let before = harness
        .store
        .folder_history(local, "local-identity")
        .await
        .unwrap();
    assert_eq!(before.len(), 1);
    assert!(
        !before[0].canonical_proven,
        "the fixture must be refinable by ordinary Browse"
    );
    let (status, headers, body) = post_text_headers(&harness, "/api/browse-directory", serde_json::json!({
        "host": local, "cwd": "/stale", "expected_incarnation": current - 1, "membership_only": true
    })).await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT);
    assert!(is_stale_precondition(&headers), "{body}");

    let (status, body) = post_text(&harness, "/api/browse-directory", serde_json::json!({
        "host": local, "cwd": "~/project", "expected_incarnation": current, "membership_only": true
    })).await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body).unwrap(),
        serde_json::json!({
            "cwd": "/resolved/project", "parent": null, "children": [], "truncated": false
        })
    );
    assert_eq!(
        harness
            .store
            .folder_history(local, "local-identity")
            .await
            .unwrap(),
        before,
        "an advisory check cannot refine a legacy folder spelling"
    );

    let (status, body) = post_text(&harness, "/api/browse-directory", serde_json::json!({
        "host": local, "cwd": "/missing", "expected_incarnation": current, "membership_only": true
    })).await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
    assert!(
        body.contains("working directory does not exist: /missing"),
        "{body}"
    );
    peer.await.unwrap();
}

/// A terminal socket for a session on a non-connected host must be
/// refused the same way every other operation is — and must SAY so, as
/// the ordinary `detached` notice, rather than closing bare.
///
/// R-WHJ9X wants no terminal to show and no pretense of one, and a
/// silent close is exactly a pretense the client would blame on the
/// network. Riding the existing notice shape is also what lets the UI
/// render this without a new message type.
/// A shell tab gets the same unmarked retryable detach. The unreachable host had no opportunity to refuse the tab.
#[farhelm_testtrace::test]
async fn a_terminal_socket_on_a_down_host_is_refused_with_the_hosts_state() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@breaks",
            rest_harness::HostScript {
                identity: Some("identity-original".to_string()),
                sessions: vec![rest_harness::session("owned", 100)],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let mut harness = builder.start().await;
    harness.await_refreshed(host).await;
    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;

    let addr = harness.serve().await;
    for path in [
        "/api/sessions/owned/term",
        "/api/sessions/owned/term?tab=some-tab",
    ] {
        let mut ws = WsTestClient::connect(addr, &harness.session_uri(host, path)).await;
        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("the down host never sent its refusal")
            .expect("a notice, not a bare close");
        assert_eq!(opcode, 1, "the refusal arrives as a text notice");
        let notice: serde_json::Value = serde_json::from_slice(&payload).unwrap();
        assert_eq!(notice["type"], "detached");
        assert_eq!(notice["code"], "other", "{path}: {notice}");
        assert!(notice.get("tab_unavailable").is_none(), "{path}: {notice}");
        let reason = notice["reason"].as_str().unwrap();
        assert!(
            reason.contains("user@breaks") && reason.contains("is unreachable"),
            "the notice must name the host's state: {reason}"
        );
        assert!(
            tokio::time::timeout(Duration::from_secs(5), ws.recv())
                .await
                .expect("the down host socket never closed")
                .is_none(),
            "the socket closes once its refusal is delivered"
        );
    }
}

/// A session created HERE must be operable at once — the create's own
/// reply is not a promise the helm may then take a refresh interval to
/// honour.
///
/// This is a regression test for a real gap, not a hypothetical: owner
/// routing resolves hosts from the cache, and for a while `create`
/// never seeded it, so the create dialog's own flow — create, then open
/// the terminal — 404'd until the owning host's next refresh. Every
/// verb is exercised because they route through one lookup and the
/// failure was in the lookup, not in any one of them.
///
/// No refresh tick is allowed to rescue it: the harness's cadence
/// refreshes once at connect and then not for an hour, so anything that
/// works here worked because the create seeded it.
#[farhelm_testtrace::test]
async fn a_session_created_here_is_routable_before_any_refresh() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        // Create, then answer every later request for the session it
        // just minted. The point is that these are REACHED at all.
        loop {
            let Ok(Some(frame)) = reader.read_frame().await else {
                return;
            };
            match parse_control(&frame) {
                Ok(ControlMsg::CreateSession { req_id, .. }) => writer
                    .write_control(&ControlMsg::SessionCreated {
                        req_id,
                        session: rest_harness::session("brand-new", 900),
                    })
                    .await
                    .unwrap(),
                Ok(ControlMsg::StopSession {
                    req_id, session_id, ..
                }) => {
                    assert_eq!(session_id, "brand-new");
                    writer
                        .write_control(&ControlMsg::SessionStopped {
                            agent_instance: None,
                            req_id,
                            notice: None,
                        })
                        .await
                        .unwrap();
                }
                Ok(ControlMsg::RenameSession {
                    req_id, session_id, ..
                }) => {
                    assert_eq!(session_id, "brand-new");
                    writer
                        .write_control(&ControlMsg::SessionRenamed {
                            req_id,
                            session: rest_harness::session("brand-new", 900),
                        })
                        .await
                        .unwrap();
                }
                _ => return,
            }
        }
    });

    // The scripted host's own list is EMPTY, so nothing but the create
    // can put this session where routing will find it.
    let harness = rest_harness::spliced_helm_listing(client_side, Vec::new()).await;

    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({ "cwd": "/tmp", "command": {"command": "agent", "yolo": false} }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    let created: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(created["id"], harness.local_session_ref("brand-new"));

    for (uri, request_body) in [
        (
            &harness.local_session_uri("/api/sessions/brand-new/stop"),
            serde_json::json!({}),
        ),
        (
            &harness.local_session_uri("/api/sessions/brand-new/rename"),
            serde_json::json!({ "title": "renamed" }),
        ),
    ] {
        let (status, body) = post_text(&harness, uri, request_body).await;
        assert_eq!(
            status,
            axum::http::StatusCode::OK,
            "{uri} must route immediately after the create that made it: {body}"
        );
    }

    // Deliberately NOT asserted here: the detail route asks the owning
    // host live rather than reading the cache, so what it reports is
    // the scripted list (empty) and not the seed. That is the correct
    // division — the seed exists to make the session ROUTABLE, and the
    // host remains authority for what it is — and asserting otherwise
    // would pin the cache as a detail-serving layer, which PLAN_M6.md
    // explicitly rules out.
    peer.abort();
}

/// A connected host reporting NO identity caches nothing, and its
/// sessions must still list and route — then vanish when it drops.
///
/// The gap this closes was total and silent: the manager deliberately
/// skips persisting an identity-less host's refreshes (the cache write
/// is identity-bound), while aggregation and owner lookup read only
/// persisted rows — so such a host read as connected and EMPTY, with
/// its sessions absent from the list and unroutable for every
/// operation.
///
/// The disappearance half is equally deliberate and is asserted here so
/// nobody "fixes" it later: with no durable copy there is nothing to
/// vouch for these rows once the connection is gone, so they must not
/// linger as stale entries the helm cannot stand behind.
#[farhelm_testtrace::test]
async fn an_identity_less_hosts_sessions_serve_while_connected_and_vanish_after() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::StopSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected StopSession, got {request:?}");
        };
        assert_eq!(session_id, "unbound-1");
        writer
            .write_control(&ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: None,
            })
            .await
            .unwrap();
    });

    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@no-identity",
            rest_harness::HostScript {
                // A supervisor with no standing to mint one reports
                // none; the wire allows it and the store cannot bind a
                // cache write to it.
                identity: None,
                sessions: vec![rest_harness::session("unbound-1", 100)],
                peer: Some(client_side),
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;

    let (status, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![harness.session_ref(host, "unbound-1")],
        "an identity-less host's sessions must appear in the merged list"
    );
    assert_eq!(value["total"], 1, "and must be counted in the total");
    assert_eq!(value["sessions"][0]["host"], host);
    assert_eq!(
        value["sessions"][0]["stale"], false,
        "it is connected, so these are live rows"
    );
    assert!(
        value["sessions"][0]
            .as_object()
            .unwrap()
            .contains_key("host_identity"),
        "host_identity is serialized even when null: key PRESENCE is how \
         a client tells \"this helm records no identity\" apart from \
         \"this helm predates the field\", and only the latter may \
         degrade the create default to the row-id-only check"
    );
    assert_eq!(
        value["sessions"][0]["host_identity"],
        serde_json::Value::Null,
        "an identity-less host's rows say null explicitly — a \
         skip_serializing_if regression would erase the \
         current-helm-vs-old-helm distinction and no other test would \
         notice"
    );

    // Nothing is persisted — the identity binding has nothing to bind
    // to — which is exactly why the manager has to hold them.
    assert!(
        harness
            .store
            .cached_sessions(host)
            .await
            .expect("cache read")
            .is_empty(),
        "an identity-less host must write no cache at all"
    );

    // Restart cannot infer that goal and endpoint checks are unnecessary
    // from the empty cache. It must see the live row's actual launch.
    let key = store::SessionKey {
        host,
        session_id: "unbound-1".into(),
    };
    let (claim, _, source) = super::restart_source(&harness.state, &key).await.unwrap();
    assert!(claim.identity.is_none());
    assert_eq!(source, Some(rest_harness::session("unbound-1", 100).launch));

    let (status, body) = post_text(
        &harness,
        &harness.session_uri(host, "/api/sessions/unbound-1/stop"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::OK,
        "an identity-less host's sessions must route like any other: {body}"
    );
    peer.await.unwrap();

    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert!(
        row_ids(&value).is_empty(),
        "with no durable copy there is nothing to serve stale: {value}"
    );
    assert_eq!(value["total"], 0);
    let (status, _) = get_json(
        &harness,
        &harness.session_uri(host, "/api/sessions/unbound-1"),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::NOT_FOUND,
        "and nothing to show behind a host-unreachable notice either"
    );
}

/// A create can reuse another entry's suffix without naming that entry.
/// Exercise durable and identity-less creators through REST while connected.
/// Separately stage reply delivery, actual transport withdrawal, then the same
/// acceptance helper REST uses: a stale seed cannot turn success into failure
/// or change its captured entry prefix. The splice intentionally absorbs peer
/// EOF, so the withdrawal cases explicitly take down the manager's connection.
#[farhelm_testtrace::test]
async fn a_create_with_another_entries_suffix_returns_its_own_prefix() {
    use super::{CreateAcceptance, accept_created_session, create_target, qualify_session_info};
    use crate::rest_harness::FakeSupervisor;
    use farhelm_proto::ControlMsg;

    for (identity, disconnect) in [
        (Some("creator-install"), false),
        (None, false),
        (Some("creator-install"), true),
        (None, true),
    ] {
        let (creator_client, creator_peer) = tokio::io::duplex(64 * 1024);
        let (release, hold) = tokio::sync::oneshot::channel();
        let creator_task = tokio::spawn(async move {
            let mut peer = FakeSupervisor::accept(creator_peer).await;
            let request = peer.recv().await;
            let ControlMsg::CreateSession { req_id, .. } = request else {
                panic!("expected CreateSession, got {request:?}");
            };
            peer.send(&ControlMsg::SessionCreated {
                req_id,
                session: rest_harness::session("shared", 200),
            })
            .await;
            if !disconnect {
                let _ = hold.await;
            }
        });
        let (builder, owner) = rest_harness::FleetBuilder::new()
            .await
            .ssh(
                "owner.example",
                rest_harness::HostScript {
                    identity: Some("owner-install".to_string()),
                    sessions: vec![rest_harness::session("shared", 100)],
                    ..Default::default()
                },
            )
            .await;
        let (builder, creator) = builder
            .ssh(
                "creator.example",
                rest_harness::HostScript {
                    identity: identity.map(str::to_string),
                    peer: Some(creator_client),
                    ..Default::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed(owner).await;
        harness.await_refreshed(creator).await;
        assert!(
            harness
                .store
                .has_cached_session(&store::SessionKey::new(owner, "shared"))
                .await
                .unwrap()
        );
        assert!(
            !harness
                .store
                .has_cached_session(&store::SessionKey::new(creator, "shared"))
                .await
                .unwrap()
        );
        let result: serde_json::Value = if disconnect {
            let (claim, client) = create_target(&harness.state, Some(creator)).await.unwrap();
            let reply = client
                .create_session("/work", "agent", None, 80, 24)
                .await
                .expect("the successful create reply must arrive before withdrawal");
            assert_eq!(reply.id, "shared");
            harness.fleet.take_down(creator);
            tokio::time::timeout(
                std::time::Duration::from_secs(10),
                harness.manager.wait_for_state(creator, |state| {
                    !matches!(state, crate::manager::HostState::Connected { .. })
                }),
            )
            .await
            .expect("the owned transport must withdraw before acceptance")
            .expect("the creator's entry remains registered");
            let withdrawn = harness.manager.status(creator).unwrap();
            assert!(withdrawn.client.is_none());
            assert_ne!(withdrawn.incarnation, claim.incarnation);
            assert!(
                harness
                    .manager
                    .remember_session(
                        &claim,
                        &crate::store::CachedRow::new(claim.host, (reply).clone()).unwrap()
                    )
                    .await
                    .is_err(),
                "premise: this reply cannot be seeded through its stale connection claim"
            );
            let accepted = accept_created_session(
                &harness.state,
                &claim,
                reply,
                CreateAcceptance {
                    environment_target: None,
                    origin: super::CreateOrigin::User,
                    github_repo: None,
                    requested_cwd: "/work".into(),
                    accept_result: None,
                    explicit_selection: None,
                    custom_registration: None,
                },
            )
            .await
            .expect("connection loss after a delivered reply cannot revoke success");
            assert!(
                !harness
                    .store
                    .has_cached_session(&store::SessionKey::new(creator, "shared"))
                    .await
                    .unwrap(),
                "acceptance must not republish a stale connection's row"
            );
            assert!(
                harness
                    .manager
                    .status(creator)
                    .unwrap()
                    .live_sessions
                    .is_none(),
                "a withdrawn identity-less connection must not regain live membership"
            );
            serde_json::to_value(qualify_session_info(&claim.entry_uuid, accepted).unwrap())
                .unwrap()
        } else {
            let (status, body) = post_text(
                &harness,
                "/api/sessions",
                serde_json::json!({
                    "host": creator,
                    "cwd": "/work",
                    "command": {"command": "agent", "yolo": false},
                }),
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::OK, "{body}");
            serde_json::from_str(&body).unwrap()
        };
        assert_eq!(result["id"], harness.session_ref(creator, "shared"));
        assert_ne!(result["id"], harness.session_ref(owner, "shared"));
        let original = harness
            .store
            .cached_session(owner, "shared")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            original.created_at, 100,
            "the other entry's row is untouched"
        );
        if !disconnect {
            let (_, value) = get_json(&harness, "/api/sessions").await;
            let mut ids = row_ids(&value);
            ids.sort();
            let mut expected = vec![
                harness.session_ref(owner, "shared"),
                harness.session_ref(creator, "shared"),
            ];
            expected.sort();
            assert_eq!(ids, expected, "both entries remain visible: {value}");
            assert_eq!(value["total"], 2);
            let _ = release.send(());
        }
        creator_task.await.unwrap();
    }
}

/// A refresh whose drain PREDATES a create must not erase the create.
///
/// The window is wide and entirely ordinary: a refresh drains a host's
/// whole list over the network, a create lands during that drain and is
/// recorded, and the drain then commits a wholesale replacement built
/// from a snapshot in which the new session did not exist. The caller
/// has already been told its session exists; the list and the routing
/// would then contradict the answer they just gave it.
///
/// Driven by a BARRIER rather than by timing: the scripted host's next
/// list reply is held until the create has completed, so the
/// interleaving under test is the one that actually happens rather than
/// whichever one a sleep happened to produce.
#[farhelm_testtrace::test]
async fn a_refresh_that_predates_a_create_cannot_erase_it() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        loop {
            let Ok(Some(frame)) = reader.read_frame().await else {
                return;
            };
            let Ok(ControlMsg::CreateSession { req_id, .. }) = parse_control(&frame) else {
                return;
            };
            writer
                .write_control(&ControlMsg::SessionCreated {
                    req_id,
                    session: rest_harness::session("created-mid-drain", 900),
                })
                .await
                .unwrap();
        }
    });

    // Drive refreshes explicitly so no automatic successor can repair a
    // stale publication before it is inspected. The initial canned list
    // omits the new session: it describes the world before the create.
    let harness = rest_harness::FleetBuilder::new()
        .await
        .refresh_every(std::time::Duration::from_secs(3600))
        .local(rest_harness::HostScript {
            identity: Some("local-identity".to_string()),
            sessions: vec![rest_harness::session("pre-existing", 100)],
            peer: Some(client_side),
            ..rest_harness::HostScript::default()
        })
        .await
        .start()
        .await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(local).await;

    // Arm the barrier, then wait until the held walk has actually
    // STARTED: from here on, whatever it eventually replies describes a
    // world that predates the create below.
    let before = harness.fleet.host_requests(local);
    let release = harness.fleet.hold_next_list(local);
    harness.manager.refresh_now(local);
    harness.fleet.await_host_requests(local, before + 1).await;
    // The successor must not repair an erroneously published stale snapshot
    // before either the list or routing assertion observes it.
    let successor = harness.fleet.hold_next_list(local);

    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({ "cwd": "/tmp", "command": {"command": "agent", "yolo": false} }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");

    // The host now genuinely has the session, as a real one would the
    // moment it answered the create. Only the HELD reply — built before
    // any of this — still describes the world without it.
    harness.fleet.edit(local, |script| {
        script.sessions = vec![
            rest_harness::session("created-mid-drain", 900),
            rest_harness::session("pre-existing", 100),
        ];
    });

    // Let the stale walk commit — or rather, discover that it may not.
    let _ = release.send(());
    // The held walk has committed (or declined to) by the time the NEXT
    // one has started, which is a state the fleet reports rather than a
    // duration this test has to guess at.
    harness.manager.refresh_now(local);
    harness.fleet.await_host_requests(local, before + 2).await;

    let (status, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let mut ids = row_ids(&value);
    ids.sort();
    assert_eq!(
        ids,
        vec![
            harness.local_session_ref("created-mid-drain"),
            harness.local_session_ref("pre-existing")
        ],
        "a refresh built before the create must not erase it: {value}"
    );

    // And it is routable, which is the promise the create made.
    let (host, _) = resolve_owner(
        &harness.state,
        &store::SessionKey::new(local, "created-mid-drain"),
    )
    .await
    .expect("the created session must still have an owner");
    assert_eq!(host, local);
    let _ = successor.send(());
    peer.abort();
}

/// A create naming a host id nothing holds must 404, and must not fall
/// back to any other host.
///
/// The fallback is the dangerous half: a create that quietly landed on
/// the local machine because the named host was gone would put a live
/// agent somewhere the user never asked for, and the reply would look
/// like success. The silent supervisor is what turns "no fallback" into
/// an assertion rather than a claim.
#[farhelm_testtrace::test]
async fn creating_on_an_unknown_host_is_refused_without_falling_back() {
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);
    let harness = rest_harness::spliced_helm(client_side).await;

    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({ "cwd": "/tmp", "command": {"command": "agent", "yolo": false}, "host": 9999 }),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::NOT_FOUND,
        "a create naming a host nothing holds is a 404, not a create somewhere else: {body}"
    );
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// A supervisor may list in ANY order: a reply in reverse creation order
/// refreshes cleanly, caches every row, and the REST list comes back in the
/// order the CLIENT asked for.
///
/// Protocol 14 removed the wire-order contract and its ingress validation;
/// this is the test that keeps them removed. Every scripted fixture in the
/// suite happens to list newest-first, so a validator accidentally retained
/// (or a REST path trusting peer order) would pass everything else and fail
/// only here.
#[farhelm_testtrace::test]
async fn a_supervisors_reply_order_is_accepted_and_resorted_per_request() {
    let harness = rest_harness::helm_listing(vec![
        // OLDEST first — the reverse of what every real supervisor sends.
        rest_harness::session("oldest", 100),
        rest_harness::session("middle", 200),
        rest_harness::session("newest", 300),
    ])
    .await;
    let (status, value) = get_json(&harness, "/api/sessions?sort=created").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("newest"),
            harness.local_session_ref("middle"),
            harness.local_session_ref("oldest")
        ],
        "the helm sorts for itself; the peer's order neither fails the refresh nor leaks through"
    );
    assert_eq!(value["truncated"], false);
}

/// An identity-less host's cap flag reaches the REST reply through the
/// in-memory path.
///
/// The persisted path's flag is pinned elsewhere; this host writes no
/// cache, so its `truncated` word travels on the snapshot beside its rows —
/// a different branch of the merge, and one nothing else exercises end to
/// end.
#[farhelm_testtrace::test]
async fn an_identity_less_hosts_cap_flag_reaches_the_rest_reply() {
    let harness = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            // No identity: this host caches nothing, and its sessions and
            // flag are merged from the actor's own memory.
            identity: None,
            sessions: vec![rest_harness::session("memory-1", 100)],
            truncated: true,
            ..rest_harness::HostScript::default()
        })
        .await
        .start()
        .await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(local).await;

    let (status, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(row_ids(&value), vec![harness.local_session_ref("memory-1")]);
    assert_eq!(
        value["truncated"], true,
        "the in-memory host's cap flag must reach the reply: {value}"
    );
}

/// A host whose supervisor cut its list at the cap makes the merged reply
/// say `truncated: true` — while the host is connected, after it goes
/// DOWN, and after the helm is restarted over the same helm.db.
///
/// R-39S32 forbids presenting a cut list as the
/// whole one, and the two later legs are where that used to fail: the cut
/// rows go on being served stale in every non-connected state and across a
/// restart, so the flag has to be a property of the cached list rather than
/// of the connection. The whole path is exercised end to end — scripted
/// supervisor reply, drain, registry row, merge, REST body — because each
/// hop is a place the word can be dropped.
#[farhelm_testtrace::test]
async fn a_capped_hosts_notice_survives_the_host_going_down_and_a_helm_restart() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@capped",
            rest_harness::HostScript {
                identity: Some("identity-capped".to_string()),
                sessions: vec![rest_harness::session("cut-survivor", 100)],
                truncated: true,
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;

    let (status, connected) = get_json(&harness, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&connected),
        vec![harness.session_ref(host, "cut-survivor")]
    );
    assert_eq!(
        connected["truncated"], true,
        "a supervisor's cut reaches the merged reply: {connected}"
    );

    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;
    let (_, down) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&down),
        vec![harness.session_ref(host, "cut-survivor")]
    );
    assert_eq!(
        down["truncated"], true,
        "the stale rows are still the cut rows, so the notice stays: {down}"
    );

    let expected = harness.session_ref(host, "cut-survivor");
    let restarted = harness.restart_with(|fleet| fleet.take_down(host)).await;
    restarted
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;
    let (_, after_restart) = get_json(&restarted, "/api/sessions").await;
    assert_eq!(row_ids(&after_restart), vec![expected]);
    assert_eq!(
        after_restart["truncated"], true,
        "a helm restarted over the same helm.db must not present the cut list as whole: \
         {after_restart}"
    );
}

/// The stale list must survive a HELM restart: a fresh helm over the
/// same helm.db, with the host still down and no ensure file, serves
/// its sessions from the database alone.
///
/// PLAN_M6.md's testing decisions are explicit that the restart leg runs
/// WITHOUT the ensure file, because an ensure file would rebuild the
/// registry entry and mask a broken persistence path — the assertion is
/// that the destination, the identity, and the stale sessions all come
/// from helm.db.
#[farhelm_testtrace::test]
async fn the_stale_list_survives_a_helm_restart_from_helm_db_alone() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@remembered",
            rest_harness::HostScript {
                identity: Some("identity-remembered".to_string()),
                sessions: vec![rest_harness::session("survivor", 100)],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let first = builder.start().await;
    first.await_refreshed(host).await;
    let (_, before) = get_json(&first, "/api/sessions").await;
    assert_eq!(row_ids(&before), vec![first.session_ref(host, "survivor")]);

    // A NEW helm over the same database, with the host now down — the
    // manager, its actors, and the router are all built from scratch.
    let restarted = first.restart_with(|fleet| fleet.take_down(host)).await;
    restarted
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;

    let (status, value) = get_json(&restarted, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![restarted.session_ref(host, "survivor")],
        "the stale list must come back from helm.db alone: {value}"
    );
    assert_eq!(value["sessions"][0]["stale"], true);
    assert_eq!(value["sessions"][0]["host_name"], "user@remembered");

    let (status, body) = post_text(
        &restarted,
        &restarted.session_uri(host, "/api/sessions/survivor/stop"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT);
    assert!(
        body.contains("is unreachable") && body.contains("user@remembered"),
        "stop must name the stale owner's host and current state: {body}"
    );

    let (_, hosts) = get_json(&restarted, "/api/hosts").await;
    let row = hosts["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["id"] == host)
        .expect("the registry entry survived too");
    assert_eq!(
        row["identity"], "identity-remembered",
        "the identity is durable, not re-learned from a host that is down"
    );
}

/// A session created on an IDENTITY-LESS host must be routable at once,
/// exactly like one created on a host that caches.
///
/// Such a host writes no cache at all, so the create's durable seed has
/// nowhere to go — and the version of this that only seeded the store
/// skipped it silently, leaving every immediate operation 404ing on
/// precisely the hosts whose sessions are hardest to see. The promise is
/// "created here is routable now", and it cannot hold for one storage
/// shape and not the other.
#[farhelm_testtrace::test]
async fn a_session_created_on_an_identity_less_host_is_routable_at_once() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        loop {
            let Ok(Some(frame)) = reader.read_frame().await else {
                return;
            };
            match parse_control(&frame) {
                Ok(ControlMsg::CreateSession { req_id, .. }) => writer
                    .write_control(&ControlMsg::SessionCreated {
                        req_id,
                        session: rest_harness::session("unbound-new", 900),
                    })
                    .await
                    .unwrap(),
                Ok(ControlMsg::StopSession {
                    req_id, session_id, ..
                }) => {
                    assert_eq!(session_id, "unbound-new");
                    writer
                        .write_control(&ControlMsg::SessionStopped {
                            agent_instance: None,
                            req_id,
                            notice: None,
                        })
                        .await
                        .unwrap();
                }
                _ => return,
            }
        }
    });

    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@no-identity",
            rest_harness::HostScript {
                identity: None,
                sessions: Vec::new(),
                peer: Some(client_side),
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;

    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({ "cwd": "/tmp", "command": {"command": "agent", "yolo": false}, "host": host }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");

    let (status, body) = post_text(
        &harness,
        &harness.session_uri(host, "/api/sessions/unbound-new/stop"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::OK,
        "a session created on an identity-less host must route immediately too: {body}"
    );

    // And it is in the list, in order, without waiting for a refresh.
    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.session_ref(host, "unbound-new")]
    );
    assert_eq!(value["total"], 1);
    peer.abort();
}

/// A host that carries out every Stop and tab request it gets, for tests about
/// what the helm records from the replies. Opening a tab always answers with
/// the id `opened` and a number distinct from its list position, so a
/// number reconstructed from that position would fail the test. Every
/// Stop reply carries `notice`.
async fn obliging_peer(peer_side: tokio::io::DuplexStream, notice: Option<&'static str>) {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, TabInfo};

    let (r, w) = tokio::io::split(peer_side);
    let mut reader = FrameReader::new(r);
    let mut writer = FrameWriter::new(w);
    handshake(&mut reader, &mut writer, "supervisor")
        .await
        .unwrap();
    while let Ok(Some(frame)) = reader.read_frame().await {
        let reply = match parse_control(&frame).unwrap() {
            ControlMsg::StopSession { req_id, .. } => ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: notice.map(str::to_owned),
            },
            ControlMsg::OpenTab { req_id, .. } => ControlMsg::TabOpened {
                req_id,
                tab: TabInfo {
                    id: "opened".into(),
                    number: Some(7),
                },
            },
            ControlMsg::CloseTab { req_id, .. } => ControlMsg::TabClosed { req_id },
            other => panic!("unexpected request: {other:?}"),
        };
        writer.write_control(&reply).await.unwrap();
    }
}

/// Read from the merged list, which is what the UI channel pushes. The
/// single-session route would ask the host and so say nothing about what the
/// helm has recorded.
async fn listed_session(
    harness: &rest_harness::Harness,
    title: &str,
) -> farhelm_proto::SessionInfo {
    let (_, value) = get_json(harness, "/api/sessions").await;
    let row = value["sessions"]
        .as_array()
        .expect("the reply lists sessions")
        .iter()
        .find(|row| row["title"] == title)
        .unwrap_or_else(|| panic!("{title} is not listed: {value}"));
    serde_json::from_value(row.clone()).unwrap()
}

/// For assertions about which tabs remain after a mutation, only the
/// ids matter. A tab can change its displayed name without being replaced.
async fn listed(
    harness: &rest_harness::Harness,
    title: &str,
) -> (farhelm_proto::SessionStatus, Vec<String>) {
    let session = listed_session(harness, title).await;
    let tabs = session.tabs.into_iter().map(|tab| tab.id).collect();
    (session.status, tabs)
}

/// Spec (R-86HKJ): once opening a tab, closing a tab or stopping a session has
/// answered, the list already shows the result, on a host with an identity
/// (whose rows are in the database) and on one without (whose rows are in
/// memory). That includes the new tab's number, so the strip can name it
/// immediately. A listing that the host was asked for before those changes
/// cannot undo them.
///
/// Why: these replies carry no `SessionInfo`, so nothing used to be recorded.
/// A stopped session kept reading as running, and a closed tab stayed in the
/// strip where a second press on it was refused.
///
/// The host's listing is held throughout, so only the recording can have
/// changed the list. The held listing still describes the session as it was
/// before. When it is let go, the request after it is held as well: that
/// request arrives only once the first listing has been dealt with.
#[farhelm_testtrace::test]
async fn stop_and_tab_changes_are_listed_before_their_replies() {
    use farhelm_proto::{SessionStatus, TabInfo};

    for identity in [Some("identity-obliging"), None] {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(obliging_peer(peer_side, None));
        let mut worker = rest_harness::session("worker", 900);
        worker.tabs = vec![TabInfo {
            id: "old".into(),
            number: None,
        }];
        let (builder, host) = rest_harness::FleetBuilder::new()
            .await
            .refresh_every(Duration::from_secs(3600))
            .ssh(
                "user@obliging",
                rest_harness::HostScript {
                    identity: identity.map(str::to_owned),
                    sessions: vec![worker],
                    peer: Some(client_side),
                    ..rest_harness::HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed(host).await;
        assert_eq!(
            listed(&harness, "worker").await,
            (SessionStatus::Running, vec!["old".to_string()]),
            "premise, identity {identity:?}"
        );

        let before = harness.fleet.host_requests(host);
        let stale = harness.fleet.hold_next_list(host);
        harness.manager.refresh_now(host);
        harness.fleet.await_host_requests(host, before + 1).await;
        let _next = harness.fleet.hold_next_list(host);

        let tabs = harness.session_uri(host, "/api/sessions/worker/tabs");
        let (status, body) = post_text(&harness, &tabs, serde_json::json!({})).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert!(
            harness
                .manager
                .late_successes
                .get(&store::SessionKey::new(host, "worker"))
                .is_empty(),
            "a timely open must not settle another window's waiting line"
        );
        let opened = listed_session(&harness, "worker").await;
        assert_eq!(opened.status, SessionStatus::Running);
        assert_eq!(
            opened.tabs,
            [
                TabInfo {
                    id: "old".into(),
                    number: None
                },
                TabInfo {
                    id: "opened".into(),
                    number: Some(7)
                },
            ],
            "after opening a tab, identity {identity:?}"
        );

        let old = harness.session_uri(host, "/api/sessions/worker/tabs/old");
        let (status, body) = delete_text(&harness, &old).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert_eq!(
            listed(&harness, "worker").await,
            (SessionStatus::Running, vec!["opened".to_string()]),
            "after closing a tab, identity {identity:?}"
        );

        let stop = harness.session_uri(host, "/api/sessions/worker/stop");
        let (status, body) = post_text(&harness, &stop, serde_json::json!({})).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        let stopped = (SessionStatus::Exited { exit_code: None }, Vec::new());
        assert_eq!(
            listed(&harness, "worker").await,
            stopped,
            "after a Stop, identity {identity:?}"
        );

        harness.manager.refresh_now(host);
        stale.send(()).expect("the first listing is still held");
        harness.fleet.await_host_requests(host, before + 2).await;
        assert_eq!(
            listed(&harness, "worker").await,
            stopped,
            "the listing from before must not undo the changes, identity {identity:?}"
        );
        peer.abort();
    }
}

/// Spec (R-86HKJ): a Stop changes only what its reply proves. A cleanup notice
/// means that some tabs remain, and it names them only in words for the user,
/// so the recorded tabs stay. A status that didn't claim a running agent stays as well: a failed
/// direct agent's `Error`, and `Unknown`. A settling restart loses its flag
/// with its live status (R-36NEP).
///
/// Why: both statuses make Delete ask a stronger question than an ended
/// session does (R-CF6Z6, R-PR742). Recording an exit here would weaken that
/// question on no evidence.
#[farhelm_testtrace::test]
async fn a_stop_records_only_what_its_reply_proves() {
    use farhelm_proto::{SessionStatus, TabInfo};

    let failed = SessionStatus::Error {
        detail: "the agent stopped responding".into(),
        failed_run: None,
        agent_ended: false,
    };
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(obliging_peer(peer_side, Some("one tab is still open")));
    let sessions = [
        ("running", SessionStatus::Running),
        ("failed", failed.clone()),
        ("unknown", SessionStatus::Unknown),
    ]
    .into_iter()
    .map(|(id, status)| {
        let mut session = rest_harness::session(id, 900);
        session.status = status;
        session.restart_settling = id == "running";
        if id == "failed" {
            // Only a directly integrated agent can fail and still run.
            session.agent_kind = farhelm_proto::AgentKind::AntigravityAcp;
            assert!(!session.agent_known_ended(), "premise: it may still run");
        }
        // The answer of a host that has classified it, so that the helm does
        // not ask for a new listing.
        session.unknown_authoritative = id == "unknown";
        session.tabs = vec![TabInfo {
            id: "kept".into(),
            number: None,
        }];
        session
    })
    .collect();
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .refresh_every(Duration::from_secs(3600))
        .ssh(
            "user@obliging",
            rest_harness::HostScript {
                identity: Some("identity-obliging".into()),
                sessions,
                peer: Some(client_side),
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;

    let _held = harness.fleet.hold_next_list(host);
    let running = harness
        .store
        .cached_session(host, "running")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(running.status, SessionStatus::Running);
    assert!(running.restart_settling, "premise: still starting up");
    for (title, expected) in [
        ("running", SessionStatus::Exited { exit_code: None }),
        ("failed", failed),
        ("unknown", SessionStatus::Unknown),
    ] {
        let stop = harness.session_uri(host, &format!("/api/sessions/{title}/stop"));
        let (status, body) = post_text(&harness, &stop, serde_json::json!({})).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert!(body.contains("one tab is still open"), "{body}");
        let cached = harness
            .store
            .cached_session(host, title)
            .await
            .unwrap()
            .unwrap();
        assert!(!cached.restart_settling, "{title}");
        assert_eq!(
            listed(&harness, title).await,
            (expected, vec!["kept".to_string()]),
            "{title}"
        );
    }
    peer.abort();
}

/// Spec (R-TD4PH): a Stop whose result cannot be recorded still answers with
/// success, and the list keeps what it had until the host's next listing.
///
/// Why: the session was stopped. An error here would invite the user to stop
/// it again.
///
/// A trigger refuses the write in the database itself, so the real recording
/// path meets a real failure.
#[farhelm_testtrace::test]
async fn a_stop_that_cannot_be_recorded_still_succeeds() {
    use farhelm_proto::SessionStatus;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(obliging_peer(peer_side, None));
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .refresh_every(Duration::from_secs(3600))
        .ssh(
            "user@obliging",
            rest_harness::HostScript {
                identity: Some("identity-obliging".into()),
                sessions: vec![rest_harness::session("worker", 900)],
                peer: Some(client_side),
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;
    let _held = harness.fleet.hold_next_list(host);
    harness
        .store
        .conn()
        .call("refuse session cache writes", |conn| {
            for event in ["INSERT", "UPDATE"] {
                conn.execute_batch(&format!(
                    "CREATE TRIGGER refuse_{event} BEFORE {event} ON session_cache
                     BEGIN SELECT RAISE(ABORT, 'fixture refusal'); END;"
                ))?;
            }
            let refused = conn
                .execute("UPDATE session_cache SET created_at = created_at", [])
                .unwrap_err();
            assert!(refused.to_string().contains("fixture refusal"));
            Ok(())
        })
        .await
        .unwrap();

    let stop = harness.session_uri(host, "/api/sessions/worker/stop");
    let (status, body) = post_text(&harness, &stop, serde_json::json!({})).await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert_eq!(
        listed(&harness, "worker").await,
        (SessionStatus::Running, Vec::new()),
        "nothing can have been recorded"
    );
    peer.abort();
}

/// A session created on an identity-less host BEFORE its first session
/// listing has completed must be routable at once too.
///
/// Such a host's in-memory list used to exist only after a successful
/// refresh, and recording a created session into a list that does not exist
/// is refused. A create accepted in the window after the host connected (or
/// while its refreshes kept failing) therefore answered "no such session" to
/// every operation until a refresh succeeded. The host's first listing is
/// held for the whole test, so the window stays open throughout.
#[farhelm_testtrace::test]
async fn a_session_created_before_an_identity_less_hosts_first_refresh_is_routable() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        loop {
            let Ok(Some(frame)) = reader.read_frame().await else {
                return;
            };
            match parse_control(&frame) {
                Ok(ControlMsg::CreateSession { req_id, .. }) => writer
                    .write_control(&ControlMsg::SessionCreated {
                        req_id,
                        session: rest_harness::session("early-new", 900),
                    })
                    .await
                    .unwrap(),
                Ok(ControlMsg::StopSession {
                    req_id, session_id, ..
                }) => {
                    assert_eq!(session_id, "early-new");
                    writer
                        .write_control(&ControlMsg::SessionStopped {
                            agent_instance: None,
                            req_id,
                            notice: None,
                        })
                        .await
                        .unwrap();
                }
                _ => return,
            }
        }
    });

    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@no-identity-early",
            rest_harness::HostScript {
                identity: None,
                sessions: Vec::new(),
                peer: Some(client_side),
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let release_first_list = builder.hold_first_list(host);
    let harness = builder.start().await;
    let state = harness
        .await_state(host, |state| state.phase() == "connected")
        .await;
    assert!(
        matches!(
            state,
            crate::manager::HostState::Connected {
                last_refresh: crate::manager::RefreshHealth::Pending,
                ..
            }
        ),
        "fixture premise: no refresh has completed: {state:?}"
    );

    let (status, body) = post_text(
        &harness,
        "/api/sessions",
        serde_json::json!({ "cwd": "/tmp", "command": {"command": "agent", "yolo": false}, "host": host }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");

    let (status, body) = post_text(
        &harness,
        &harness.session_uri(host, "/api/sessions/early-new/stop"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(
        status,
        axum::http::StatusCode::OK,
        "a session created before the first refresh must route immediately: {body}"
    );
    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.session_ref(host, "early-new")]
    );
    drop(release_first_list);
    peer.abort();
}

/// An identity-less host publishes an empty list before its first refresh.
/// A completion in that window must not erase other sessions' numbers.
#[farhelm_testtrace::test]
async fn an_empty_list_before_refresh_cannot_retire_a_late_success() {
    use super::{LateAction, record_late_success};

    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "live.example",
            rest_harness::HostScript {
                identity: None,
                ..Default::default()
            },
        )
        .await;
    let release = builder.hold_first_list(host);
    let harness = builder.start().await;
    harness
        .await_state(host, |state| state.phase() == "connected")
        .await;
    let status = harness.manager.status(host).unwrap();
    assert!(!status.list_complete);
    assert!(status.live_sessions.unwrap().is_empty());
    let first = store::SessionKey::new(host, "first");
    let second = store::SessionKey::new(host, "second");
    record_late_success(&harness.state, &first, LateAction::Stop).await;
    let number = harness.manager.late_successes.get(&first)[&LateAction::Stop];
    record_late_success(&harness.state, &second, LateAction::Rename).await;
    assert_eq!(
        harness.manager.late_successes.get(&first)[&LateAction::Stop],
        number
    );
    drop(release);
}

/// A live-to-live Restart can leave every host field unchanged. Its number
/// must reach both reads, including for a host without a cache. Recording
/// another action there must preserve the first number on the listed row
/// and discard only other sessions that have fallen out of the listing.
#[farhelm_testtrace::test]
async fn late_successes_follow_cached_and_identity_less_rows() {
    use super::{LateAction, record_late_success};

    let mut builder = rest_harness::FleetBuilder::new().await;
    let mut keys = Vec::new();
    for (destination, identity) in [("cached.example", Some("cached")), ("live.example", None)] {
        let host;
        (builder, host) = builder
            .ssh(
                destination,
                rest_harness::HostScript {
                    identity: identity.map(str::to_owned),
                    sessions: vec![rest_harness::session("shared", 100)],
                    ..Default::default()
                },
            )
            .await;
        keys.push(store::SessionKey::new(host, "shared"));
    }
    let harness = builder.start().await;
    let successes = &harness.manager.late_successes;
    let mut last = 0;
    for (index, key) in keys.iter().enumerate() {
        harness.await_refreshed(key.host).await;
        let live = index == 1;
        assert_eq!(
            harness
                .manager
                .status(key.host)
                .unwrap()
                .live_sessions
                .is_some(),
            live
        );
        assert_eq!(harness.store.has_cached_session(key).await.unwrap(), !live);
        assert!(
            successes.get(key).is_empty(),
            "equal suffixes must stay separate"
        );

        // A reply can land after its session has gone from the listing.
        // Keep that success until the next one on this host.
        let gone = store::SessionKey::new(key.host, "gone");
        record_late_success(&harness.state, &gone, LateAction::Stop).await;
        let first = successes.get(&gone)[&LateAction::Stop];
        assert!(first > last);
        record_late_success(&harness.state, key, LateAction::Restart).await;
        assert!(successes.get(&gone).is_empty());
        let restart = successes.get(key)[&LateAction::Restart];
        assert!(restart > first);
        // A listing that keeps only the just-recorded key would erase
        // Restart here. Reusing the evicted key must advance its number too.
        record_late_success(&harness.state, &gone, LateAction::Stop).await;
        let second = successes.get(&gone)[&LateAction::Stop];
        assert!(second > restart);
        record_late_success(&harness.state, key, LateAction::Rename).await;
        last = successes.get(key)[&LateAction::Rename];
        assert!(last > second);

        let expected = serde_json::json!({"restart": restart, "rename": last});
        let (status, list) = get_json(&harness, "/api/sessions").await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let row = list["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["host"] == key.host)
            .unwrap();
        assert_eq!(row["late_successes"], expected);
        let uri = harness.session_uri(key.host, "/api/sessions/shared");
        let (status, detail) = get_json(&harness, &uri).await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(detail["late_successes"], expected);
    }
}

/// Equal suffixes remain distinct across durable and identity-less entries.
/// Both storage paths must contribute their own rows and counts; deduplicating
/// by bare ID would hide a valid session the caller can address by its full ID.
#[farhelm_testtrace::test]
async fn an_identity_less_entry_can_list_the_same_suffix_as_a_cached_entry() {
    let (builder, unbound) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("local-identity".to_string()),
            sessions: vec![rest_harness::session("shared-id", 100)],
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@no-identity-dup",
            rest_harness::HostScript {
                identity: None,
                sessions: vec![
                    rest_harness::session("shared-id", 200),
                    rest_harness::session("only-unbound", 300),
                ],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(local).await;
    harness.await_refreshed(unbound).await;

    let (status, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let mut ids = row_ids(&value);
    ids.sort();
    let mut expected = vec![
        harness.session_ref(unbound, "only-unbound"),
        harness.session_ref(unbound, "shared-id"),
        harness.local_session_ref("shared-id"),
    ];
    expected.sort();
    assert_eq!(ids, expected, "{value}");
    assert_eq!(value["total"], 3, "each entry contributes its own sessions");
    let shared = value["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == harness.local_session_ref("shared-id"))
        .expect("the shared id is listed");
    assert_eq!(shared["host"], local, "the cached entry keeps its own row");
}

/// A Restart reply with provisional `Unknown` must not erase a status the
/// helm already knew.
///
/// This is the lost-restart-reply case, reduced to the fact that
/// produced it. The removed browser suite's `a restart whose response is lost
/// still recovers the terminal` restarted a LIVE session with the reply
/// dropped on the client side, then read the list and expected `alive`.
/// The restart itself really happened — the supervisor relaunched, and
/// the helm received and recorded the reply — but that reply carries
/// `SessionStatus::Unknown` BY CONTRACT: at the instant it is built the
/// terminal exists and the agent's own `exec` inside it has not been
/// observed. Recording it verbatim answered a successful restart with "the helm has no
/// idea", for a session it had definite knowledge about a moment
/// earlier.
///
/// Keeping the old status still has to let the new run's offer through.
/// Rename has its own rule for a delayed definite reply (R-PR742).
#[farhelm_testtrace::test]
async fn a_reply_carrying_unknown_never_erases_a_known_status() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let alive = rest_harness::session("sess-1", 500);
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        loop {
            let Ok(Some(frame)) = reader.read_frame().await else {
                return;
            };
            let Ok(ControlMsg::RestartSession { req_id, .. }) = parse_control(&frame) else {
                return;
            };
            // Exactly what a real supervisor sends: a freshly computed
            // offer and a deliberately unknown status (`publish_relaunched`).
            writer
                .write_control(&ControlMsg::SessionRestarted {
                    req_id,
                    session: farhelm_proto::SessionInfo {
                        status: farhelm_proto::SessionStatus::Unknown,
                        restart_offer: farhelm_proto::RestartOffer::Resume,
                        title: "restarted".to_string(),
                        ..rest_harness::session("sess-1", 500)
                    },
                })
                .await
                .unwrap();
        }
    });

    // The cached row is ALIVE, and the harness refreshes once an hour —
    // so nothing but this restart can change what the list says.
    let harness = rest_harness::spliced_helm_listing(client_side, vec![alive]).await;
    let (_, before) = get_json(&harness, "/api/sessions").await;
    assert_eq!(before["sessions"][0]["status"]["state"], "running");

    // An Unknown-carrying mutation deliberately wakes a refresh so a
    // previously exited status can converge promptly. Hold that refresh
    // here: this test is about what the MUTATION REPLY records, and its
    // fixed list fixture still describes the world before the restart.
    // Letting the refresh race the assertion made the test depend on how
    // much unrelated middleware work happened between the POST and GET.
    let local = rest_harness::local_id(&harness.store).await;
    let release_refresh = harness.fleet.hold_next_list(local);

    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/restart"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");

    let (_, after) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        after["sessions"][0]["status"]["state"], "running",
        "a reply that says 'not yet known' must not replace knowledge with its absence: \
         {after}"
    );
    assert_eq!(
        after["sessions"][0]["title"], "restarted",
        "retaining the previous status must still let the new title through"
    );
    assert_eq!(
        after["sessions"][0]["restart_offer"], "resume",
        "including the freshly recomputed offer the restart exists to produce"
    );
    drop(release_refresh);
    peer.abort();
}

/// A mutation whose reply could not improve the cached status must
/// WAKE the owning host's refresh, so the definite answer arrives in one
/// round trip rather than one refresh interval.
///
/// This is the other half of the no-degrade rule, and without it that
/// rule pays for its own correctness with a visible lag. Restarting an
/// EXITED session is the case that shows it: the reply says `Unknown`
/// (deliberately — the terminal exists, the agent's exec has not been
/// observed), the merge declines to record it over the cached `exited`,
/// and the list therefore goes on saying `exited` after a restart that
/// succeeded. A user watching that sees their own successful action
/// look like a failed one, for as long as the cadence says — which is
/// exactly what the old browser suite caught, on one engine and not the
/// other, because a one-shot assertion races the interval.
///
/// The harness refreshes once an HOUR and this test never advances the
/// clock, so the transition asserted below cannot have come from the
/// ordinary cadence: only the wake can have produced it. The woken drain
/// must also be a POST-seed one — it samples the seed epoch when it
/// starts, so a pre-seed snapshot would correctly decline to commit and
/// leave the lag in place.
#[farhelm_testtrace::test]
async fn a_restart_that_cannot_improve_the_status_wakes_the_refresh() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let exited = farhelm_proto::SessionInfo {
        status: farhelm_proto::SessionStatus::Exited { exit_code: Some(1) },
        ..rest_harness::session("sess-1", 500)
    };
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        loop {
            let Ok(Some(frame)) = reader.read_frame().await else {
                return;
            };
            let Ok(ControlMsg::RestartSession { req_id, .. }) = parse_control(&frame) else {
                return;
            };
            // What a real supervisor sends: the relaunch happened, and
            // its liveness is not yet knowable.
            writer
                .write_control(&ControlMsg::SessionRestarted {
                    req_id,
                    session: farhelm_proto::SessionInfo {
                        status: farhelm_proto::SessionStatus::Unknown,
                        ..rest_harness::session("sess-1", 500)
                    },
                })
                .await
                .unwrap();
        }
    });

    let harness = rest_harness::spliced_helm_listing(client_side, vec![exited]).await;
    let (_, before) = get_json(&harness, "/api/sessions").await;
    assert_eq!(before["sessions"][0]["status"]["state"], "exited");

    // The host is ALIVE from here on — which the helm can only learn by
    // listing again.
    harness
        .fleet
        .edit(rest_harness::local_id(&harness.store).await, |script| {
            script.sessions = vec![rest_harness::session("sess-1", 500)];
        });

    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/restart"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");

    // Wait for the SECOND list request — the woken drain. Counting
    // requests rather than watching for a refresh state is what makes
    // this deterministic: the connect-time refresh already produced a
    // successful one-session result, so a state-shaped wait is
    // satisfied by the pre-restart pass and proves nothing. No clock is
    // advanced anywhere in this test, so a second request can only have
    // come from the wake — and the bound turns a missing one into a
    // failed test rather than a hung CI run.
    tokio::time::timeout(
        std::time::Duration::from_secs(30),
        harness.fleet.await_list_requests(2),
    )
    .await
    .expect("the write must wake a refresh; no second list request ever arrived");
    // The wait above resolves when the fake RECEIVES the second request;
    // the helm still has to process the reply and commit it, and a loaded
    // runner can stretch that gap past a one-shot assertion (seen twice
    // in full-workspace runs, never in isolation). Polling briefly does
    // not weaken the proof: the cadence is an hour of real time, so
    // within this window the woken drain is still the only thing that
    // can have produced the transition.
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(10);
    let after = loop {
        let (_, after) = get_json(&harness, "/api/sessions").await;
        if after["sessions"][0]["status"]["state"] == "running"
            || tokio::time::Instant::now() >= deadline
        {
            break after;
        }
        // sleep-ok: poll committed running status after the refresh request, checking time between reads.
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    };
    assert_eq!(
        after["sessions"][0]["status"]["state"], "running",
        "the definite status must arrive in one round trip, not one refresh interval: {after}"
    );
    peer.abort();
}

/// A stale session's DETAIL is served, not refused — the one
/// `/api/sessions/{id}` route a down host does not turn away.
///
/// R-08DR0: "A session on an unreachable host shows one calm accent card
/// naming the cause", and "Its metadata (title, directory, last-known
/// status) remains available". Refusing here would leave the UI nothing
/// to draw behind that card, so the read is served from the cache and
/// marked `stale`, while every mutating route on the same session still
/// refuses (pinned above). A disconnect must preserve late successes
/// alongside the cached session even though they live only in memory.
#[farhelm_testtrace::test]
async fn a_stale_sessions_detail_is_served_from_the_cache_and_marked_stale() {
    let builder = rest_harness::FleetBuilder::new().await;
    let (builder, host) = builder
        .ssh(
            "user@breaks",
            rest_harness::HostScript {
                identity: Some("identity-original".to_string()),
                sessions: vec![farhelm_proto::SessionInfo {
                    terminal_missing: false,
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
                    title: "the work in progress".to_string(),
                    cwd: "/home/user/project".to_string(),
                    canonical_cwd: None,
                    ..rest_harness::session("owned", 100)
                }],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;
    let key = store::SessionKey::new(host, "owned");
    let number = harness
        .manager
        .late_successes
        .record(&key, super::LateAction::Stop);
    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;

    let (status, value) =
        get_json(&harness, &harness.session_uri(host, "/api/sessions/owned")).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(value["title"], "the work in progress");
    assert_eq!(value["late_successes"]["stop"], number);
    assert_eq!(value["cwd"], "/home/user/project");
    assert_eq!(value["host"], host);
    assert_eq!(
        value["stale"], true,
        "the metadata is last-known knowledge and must say so"
    );
    assert_eq!(
        value["host_identity"], "identity-original",
        "the cached detail branch must carry the registry identity too — \
         a stale session is exactly the one whose install binding the \
         create default still leans on"
    );
}

// ---- Server-side filtering (PLAN_M6_75.md item 5) ----------------
//
// Every test below drives the REAL query string through the real
// handler, because the contract is the query string: the UI builds
// these parameters and the helm answers them, and a filter asserted
// only against `SessionFilter::matches` would prove the predicate
// works without proving anything reaches it.

/// A session with the fields the filters actually read.
///
/// `rest_harness::session` fills everything with the id, which is fine
/// for ordering tests and useless here — a directory filter that
/// matched the title would pass against it.
fn filterable(
    id: &str,
    created_at: i64,
    cwd: &str,
    title: &str,
    status: farhelm_proto::SessionStatus,
) -> farhelm_proto::SessionInfo {
    farhelm_proto::SessionInfo {
        cwd: cwd.to_string(),
        canonical_cwd: None,
        title: title.to_string(),
        status,
        ..rest_harness::session(id, created_at)
    }
}

/// A two-host fleet whose four sessions differ along every filter
/// dimension at once, so that each single-dimension assertion below
/// distinguishes ONE property rather than accidentally selecting on
/// several.
async fn filterable_fleet() -> (rest_harness::Harness, store::HostId, store::HostId) {
    use farhelm_proto::SessionStatus;

    let (builder, alpha) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            sessions: vec![
                farhelm_proto::SessionInfo {
                    terminal_missing: false,
                    launch_order: Default::default(),
                    screen_yolo: false,
                    permission_summary: None,
                    claude_trust_prompt: false,
                    unknown_authoritative: false,
                    workspace_trust_prompt: false,
                    ..filterable(
                        "local-running",
                        400,
                        "/home/me/src/farhelm",
                        "Refactor the drain",
                        SessionStatus::Running,
                    )
                },
                filterable(
                    "local-idle",
                    300,
                    "/home/me/notes",
                    "Read the SPEC",
                    SessionStatus::Idle,
                ),
            ],
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@alpha",
            rest_harness::HostScript {
                identity: Some("identity-alpha".to_string()),
                sessions: vec![
                    filterable(
                        "alpha-waiting",
                        200,
                        "/srv/alpha/work",
                        "Nightly sweep",
                        SessionStatus::Waiting,
                    ),
                    farhelm_proto::SessionInfo {
                        terminal_missing: false,
                        launch_order: Default::default(),
                        screen_yolo: false,
                        permission_summary: None,
                        claude_trust_prompt: false,
                        unknown_authoritative: false,
                        workspace_trust_prompt: false,
                        ..filterable(
                            "alpha-exited",
                            100,
                            "/srv/alpha/other",
                            "Drain the queue",
                            SessionStatus::Exited { exit_code: Some(0) },
                        )
                    },
                ],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    for host in [local, alpha] {
        harness.await_refreshed(host).await;
    }
    (harness, local, alpha)
}

/// Every dimension the list filters by (R-DS2K6) — host, directory, status,
/// title — narrows the list by itself, with the semantics
/// `store::SessionFilter` documents. A bare session id where a full
/// reference belongs is a 400, never an empty list, since several hosts can
/// have a session with the same bare id.
///
/// One test rather than four because the fixture is the expensive part
/// and the assertions are one line each; what matters is that each
/// parameter selects a DIFFERENT subset, which is only visible with all
/// four side by side.
#[farhelm_testtrace::test]
async fn every_filter_dimension_narrows_the_list_on_its_own() {
    let (harness, local, alpha) = filterable_fleet().await;

    let (status, value) = get_json(&harness, &format!("/api/sessions?host={alpha}")).await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![
            harness.session_ref(alpha, "alpha-waiting"),
            harness.session_ref(alpha, "alpha-exited")
        ]
    );

    // Substring, and case-insensitive: a user searching a path types a
    // fragment of it, not the whole thing.
    let (_, value) = get_json(&harness, "/api/sessions?directory=SRC/farhelm").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("local-running")]
    );

    // Exact, on the state tag the wire uses.
    let (_, value) = get_json(&harness, "/api/sessions?status=waiting").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.session_ref(alpha, "alpha-waiting")]
    );

    // A status that carries a payload still filters by its tag alone —
    // `exited` selects the session whatever its exit code was.
    let (_, value) = get_json(&harness, "/api/sessions?status=exited").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.session_ref(alpha, "alpha-exited")]
    );

    // Substring again, and case-insensitive again.
    let (_, value) = get_json(&harness, "/api/sessions?title=drain").await;
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("local-running"),
            harness.session_ref(alpha, "alpha-exited")
        ]
    );

    let (status, refusal) = get_json(&harness, "/api/sessions?id=root-session").await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    assert!(
        refusal.as_str().unwrap().contains("full session"),
        "{refusal}"
    );

    // And the local host, so the host filter is shown selecting rather
    // than merely excluding the other one.
    let (_, value) = get_json(&harness, &format!("/api/sessions?host={local}")).await;
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("local-running"),
            harness.local_session_ref("local-idle")
        ]
    );
}

/// Filters AND together, and the combination narrows further than
/// either alone.
///
/// Pinned because the alternative (OR, or last-parameter-wins) reads
/// identically in a single-filter test: a client refining a search would
/// see the list GROW, which is the opposite of what refining means.
#[farhelm_testtrace::test]
async fn combined_filters_narrow_rather_than_widen() {
    let (harness, _local, alpha) = filterable_fleet().await;

    let (_, value) = get_json(&harness, "/api/sessions?title=drain").await;
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("local-running"),
            harness.session_ref(alpha, "alpha-exited")
        ]
    );

    let (status, value) = get_json(
        &harness,
        &format!("/api/sessions?title=drain&host={alpha}&status=exited"),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![harness.session_ref(alpha, "alpha-exited")]
    );
    assert_eq!(value["matching"], 1);
    assert_eq!(
        value["total"], 4,
        "the fleet total is not a function of the filter"
    );

    // A combination nothing satisfies is an empty list with an honest
    // pair of counts, never an error.
    let (status, value) = get_json(&harness, "/api/sessions?title=drain&status=waiting").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert!(row_ids(&value).is_empty());
    assert_eq!(value["matching"], 0);
    assert_eq!(value["total"], 4);
}
/// A status word this build does not know is a 400 naming the
/// vocabulary, never an empty list.
///
/// The failure mode this prevents is a silent lie: a client (or a user
/// hand-editing a URL) that misspells a status would otherwise be told
/// there are no such sessions, which is indistinguishable from the truth
/// and far more likely to be believed.
#[farhelm_testtrace::test]
async fn an_unknown_status_filter_is_refused_rather_than_matching_nothing() {
    let (harness, _local, _alpha) = filterable_fleet().await;

    let (status, body) = get_json(&harness, "/api/sessions?status=alive").await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    let text = body.as_str().unwrap_or_default();
    assert!(
        text.contains("running") && text.contains("interrupted"),
        "the refusal must name the vocabulary it accepts, got {text:?}"
    );
}

/// Whitespace is CONTENT, not noise: only the exactly-empty value clears
/// a filter.
///
/// Trimming looks harmless and is not. Directories and titles genuinely
/// contain spaces, so a trimmed search cannot find `/srv/my project`
/// by what the user typed; and trimming makes `?title=%20` mean the same
/// as `?title=`, so typing a space would silently clear the filter and
/// show everything — a change the user can see and cannot explain.
#[farhelm_testtrace::test]
async fn only_an_empty_filter_value_clears_it_and_whitespace_is_content() {
    use farhelm_proto::SessionStatus;

    let harness = rest_harness::helm_listing(vec![
        filterable(
            "spaced",
            200,
            "/srv/my project",
            "fix  the  spacing",
            SessionStatus::Running,
        ),
        filterable(
            "plain",
            100,
            "/srv/plain",
            "ordinary",
            SessionStatus::Running,
        ),
    ])
    .await;

    // Searchable by text that only exists WITH its whitespace.
    let (status, value) = get_json(&harness, "/api/sessions?directory=my%20project").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(row_ids(&value), vec![harness.local_session_ref("spaced")]);
    let (_, value) = get_json(&harness, "/api/sessions?title=the%20%20spacing").await;
    assert_eq!(row_ids(&value), vec![harness.local_session_ref("spaced")]);

    // A lone space is a real search that matches only what contains one
    // — emphatically not a cleared filter.
    let (_, value) = get_json(&harness, "/api/sessions?title=%20").await;
    assert_eq!(row_ids(&value), vec![harness.local_session_ref("spaced")]);
    assert_eq!(value["matching"], 1);

    // Clearing the only predicate restores the unfiltered response, which
    // omits the matching count rather than duplicating the fleet total.
    let (_, value) = get_json(&harness, "/api/sessions?title=").await;
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("spaced"),
            harness.local_session_ref("plain")
        ]
    );
    assert_eq!(value["total"], 2);
    assert!(value.get("matching").is_none());
}
/// An identity-less host's sessions live in the manager's MEMORY rather
/// than in helm.db, so they reach the merged list by a different path —
/// and the filter has to apply on that path too.
///
/// The bug this pins is a silent one: a filter applied to one source and
/// not the other would let such a host's rows flow through unfiltered, so
/// a search would return sessions that plainly do not match beside ones
/// that do, with `matching` counting them.
#[farhelm_testtrace::test]
async fn a_filter_applies_to_an_identity_less_hosts_in_memory_rows() {
    use farhelm_proto::SessionStatus;

    let harness = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            // No identity: this host caches nothing, and its sessions
            // are merged in from the actor's own memory.
            identity: None,
            sessions: vec![
                filterable(
                    "memory-running",
                    200,
                    "/opt/work",
                    "Live one",
                    SessionStatus::Running,
                ),
                filterable(
                    "memory-idle",
                    100,
                    "/opt/other",
                    "Quiet one",
                    SessionStatus::Idle,
                ),
            ],
            ..rest_harness::HostScript::default()
        })
        .await
        .start()
        .await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(local).await;

    let (status, value) = get_json(&harness, "/api/sessions?status=idle").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("memory-idle")]
    );
    assert_eq!(value["matching"], 1);
    assert_eq!(
        value["total"], 2,
        "an identity-less host's rows count toward the fleet total like any other"
    );
}
// ---- Listing order (`?sort=`) ------------------------------------
//
// Same posture as the filter tests above: every assertion drives the real
// query string through the real handler, because the query string IS the
// contract. An order asserted only against `ListSort::position` would prove
// the comparison works without proving a request can ask for it.

/// A session with the two fields the non-default orders read.
///
/// The default fixture falls back to creation for work ordering and copies
/// the id into the title, which makes every order the same order — useless
/// here, where the whole point is telling three sequences apart.
fn sortable(
    id: &str,
    created_at: i64,
    work_start_seconds: i64,
    title: &str,
) -> farhelm_proto::SessionInfo {
    sortable_as(
        id,
        created_at,
        work_start_seconds,
        title,
        farhelm_proto::SessionStatus::Running,
    )
}

/// [`sortable`], with the reported status the activity grouping reads.
///
/// Statuses are explicit per row rather than inherited from the harness
/// default, because a mixed-status sort test that left them implicit would
/// be a same-status test wearing a comment.
fn sortable_as(
    id: &str,
    created_at: i64,
    work_start_seconds: i64,
    title: &str,
    status: farhelm_proto::SessionStatus,
) -> farhelm_proto::SessionInfo {
    farhelm_proto::SessionInfo {
        last_work_started_at: work_start_seconds * 1000,
        title: title.to_string(),
        status,
        ..rest_harness::session(id, created_at)
    }
}

/// A two-host fleet whose four sessions produce three DIFFERENT sequences
/// under the three orders.
///
/// That distinctness is the fixture's job: an implementation that ignored
/// `?sort=` and served creation order throughout would pass a fixture whose
/// orders happened to coincide. Every leading component also TIES for one
/// pair, so the shared creation-order tail is under test rather than merely
/// present.
async fn sortable_fleet() -> (rest_harness::Harness, store::HostId) {
    let (builder, alpha) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            sessions: vec![
                sortable("local-quiet", 400, 100, "Ärger"),
                sortable("local-busy", 300, 900, "Alpha"),
            ],
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@alpha",
            rest_harness::HostScript {
                identity: Some("identity-alpha".to_string()),
                sessions: vec![
                    sortable("alpha-busy", 200, 900, "alpha"),
                    // The legacy shape: a supervisor that predates
                    // `last_work_started_at` sends 0, which is "unknown" and must
                    // sort by creation time rather than at the epoch.
                    sortable("alpha-legacy", 100, 0, "zeta"),
                ],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    for host in [local, alpha] {
        harness.await_refreshed(host).await;
    }
    (harness, alpha)
}

/// `?sort=` selects which of the three orders the merged list is served
/// in, and an unrecognized word is a 400 naming the vocabulary.
///
/// Spec: R-0D2WF's session list can be ordered by recent activity, by
/// creation, or by title. The refusal matters for an unknown status's
/// reason, one dimension over: a list quietly served in a different order
/// than the one asked for looks entirely plausible, so a typo would be
/// believed rather than noticed.
#[farhelm_testtrace::test]
async fn the_sort_parameter_selects_the_order_and_an_unknown_word_is_refused() {
    let (harness, alpha) = sortable_fleet().await;

    let created = vec![
        harness.local_session_ref("local-quiet"),
        harness.local_session_ref("local-busy"),
        harness.session_ref(alpha, "alpha-busy"),
        harness.session_ref(alpha, "alpha-legacy"),
    ];
    for uri in [
        // Absent, empty (a cleared control), and named: the default order is
        // what every client written before there was a choice keeps getting.
        "/api/sessions",
        "/api/sessions?sort=",
        "/api/sessions?sort=created",
    ] {
        let (status, value) = get_json(&harness, uri).await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(row_ids(&value), created, "{uri} must serve creation order");
    }

    let (status, value) = get_json(&harness, "/api/sessions?sort=activity").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("local-busy"),
            harness.session_ref(alpha, "alpha-busy"),
            harness.local_session_ref("local-quiet"),
            harness.session_ref(alpha, "alpha-legacy")
        ],
        "equal activity falls through to creation time descending, and a legacy 0 stamp sorts \
         by its own creation time rather than at the epoch"
    );

    let (status, value) = get_json(&harness, "/api/sessions?sort=title").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("local-busy"),
            harness.session_ref(alpha, "alpha-busy"),
            harness.session_ref(alpha, "alpha-legacy"),
            harness.local_session_ref("local-quiet")
        ],
        "the title order folds case, so Alpha and alpha tie and split on the tail — and Ärger \
         sorts after zeta, which is the ordinal, locale-free collation this helm documents"
    );

    // The order is not a filter: it changes the sequence, never the
    // membership, so the numbers beside the rows do not move with it.
    for uri in [
        "/api/sessions",
        "/api/sessions?sort=activity",
        "/api/sessions?sort=title",
    ] {
        let (_, value) = get_json(&harness, uri).await;
        assert_eq!(value["total"], 4, "{uri} changed the fleet total");
        assert!(
            value.get("matching").is_none(),
            "{uri} added a filter count"
        );
    }

    let (status, body) = get_json(&harness, "/api/sessions?sort=cwd").await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    let text = body.as_str().unwrap_or_default();
    assert!(
        text.contains("created") && text.contains("activity") && text.contains("title"),
        "the refusal must name the vocabulary it accepts, got {text:?}"
    );
}

/// `?sort=activity` serves connected Running and Waiting rows first even
/// when idle and ended rows hold newer burst keys, while the other two
/// orders and both counts ignore the grouping entirely.
///
/// Spec: R-PFCSP's most-recent-activity order groups by reported liveness
/// before comparing burst keys. The fixture inverts the keys on purpose —
/// the active rows are the oldest bursts — so a key-only order would come
/// out backwards. The `status=running` leg pins that a filter still matches
/// the REPORTED status: sorting and filtering are independent dimensions,
/// and grouping changes only the sequence.
#[farhelm_testtrace::test]
async fn activity_groups_by_reported_status_while_other_orders_and_counts_ignore_it() {
    use farhelm_proto::SessionStatus;

    let (builder, alpha) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            sessions: vec![
                sortable_as("local-idle", 400, 900, "Delta", SessionStatus::Idle),
                sortable_as("local-running", 300, 100, "Charlie", SessionStatus::Running),
            ],
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@alpha",
            rest_harness::HostScript {
                identity: Some("identity-alpha".to_string()),
                sessions: vec![
                    sortable_as("alpha-waiting", 200, 500, "Bravo", SessionStatus::Waiting),
                    sortable_as(
                        "alpha-exited",
                        100,
                        950,
                        "Alpha",
                        SessionStatus::Exited { exit_code: Some(0) },
                    ),
                ],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    for host in [local, alpha] {
        harness.await_refreshed(host).await;
    }

    let (status, value) = get_json(&harness, "/api/sessions?sort=activity").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![
            harness.session_ref(alpha, "alpha-waiting"),
            harness.local_session_ref("local-running"),
            harness.session_ref(alpha, "alpha-exited"),
            harness.local_session_ref("local-idle")
        ],
        "Waiting sorts with Running on its older key; the ended and idle rows follow in key \
         order despite holding the newest bursts"
    );

    let (_, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("local-idle"),
            harness.local_session_ref("local-running"),
            harness.session_ref(alpha, "alpha-waiting"),
            harness.session_ref(alpha, "alpha-exited")
        ],
        "creation order follows creation time across the mixed statuses"
    );
    let (_, value) = get_json(&harness, "/api/sessions?sort=title").await;
    assert_eq!(
        row_ids(&value),
        vec![
            harness.session_ref(alpha, "alpha-exited"),
            harness.session_ref(alpha, "alpha-waiting"),
            harness.local_session_ref("local-running"),
            harness.local_session_ref("local-idle")
        ],
        "title order follows titles across the mixed statuses"
    );

    for uri in [
        "/api/sessions",
        "/api/sessions?sort=activity",
        "/api/sessions?sort=title",
    ] {
        let (_, value) = get_json(&harness, uri).await;
        assert_eq!(value["total"], 4, "{uri} changed the fleet total");
        assert!(
            value.get("matching").is_none(),
            "{uri} added a filter count"
        );
    }

    let (_, value) = get_json(&harness, "/api/sessions?sort=activity&status=running").await;
    assert_eq!(
        row_ids(&value),
        vec![harness.local_session_ref("local-running")],
        "a status filter matches the reported status, not the group"
    );
    assert_eq!(value["matching"], 1);
    assert_eq!(
        value["total"], 4,
        "the denominator still describes the whole view"
    );
}

/// Taking a host down demotes its Running rows to the inactive group —
/// through the real connection state, not a hand-built flag.
///
/// The rows keep their cached burst keys and their reported Running status
/// (a `status=running` filter still matches them); what changes is the
/// `stale` bit the grouping reads, set from the host actually leaving the
/// connected state. That is the whole stale plumbing under test: scripted
/// disconnect, awaited non-connected state, cached rows re-served marked.
#[farhelm_testtrace::test]
async fn disconnecting_a_host_demotes_its_running_rows_through_real_stale_plumbing() {
    let (builder, alpha) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("identity-local".to_string()),
            sessions: vec![sortable("local-running", 300, 100, "Local")],
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@alpha",
            rest_harness::HostScript {
                identity: Some("identity-alpha".to_string()),
                sessions: vec![sortable("alpha-running", 200, 900, "Alpha")],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    for host in [local, alpha] {
        harness.await_refreshed(host).await;
    }

    let (_, value) = get_json(&harness, "/api/sessions?sort=activity").await;
    assert_eq!(
        row_ids(&value),
        vec![
            harness.session_ref(alpha, "alpha-running"),
            harness.local_session_ref("local-running")
        ],
        "while both hosts are connected, the newer burst leads"
    );

    harness.fleet.take_down(alpha);
    harness
        .await_state(alpha, |state| state.phase() == "unreachable-reprobing")
        .await;

    let (status, value) = get_json(&harness, "/api/sessions?sort=activity").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("local-running"),
            harness.session_ref(alpha, "alpha-running")
        ],
        "the disconnected host's newer burst drops below the connected row"
    );
    let rows = value["sessions"].as_array().expect("sessions is an array");
    assert_eq!(rows[0]["stale"], false);
    assert_eq!(
        rows[1]["stale"], true,
        "the demoted row is last-known knowledge and says so"
    );
    assert_eq!(
        rows[1]["last_work_started_at"], 900_000,
        "the demotion moved the row without touching its cached key"
    );
    assert_eq!(value["total"], 2);
    assert!(value.get("matching").is_none());

    let (_, value) = get_json(&harness, "/api/sessions?sort=activity&status=running").await;
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("local-running"),
            harness.session_ref(alpha, "alpha-running")
        ],
        "a stale Running row still matches a Running filter — it sorts second, it is not filtered out"
    );
}

/// An identity-less host's IN-MEMORY rows are sorted into ONE sequence with
/// the cached rows, under every order the request can ask for.
///
/// The two sources reach the merge by different paths — helm.db for hosts
/// with an identity, the actor's memory for hosts without — and the order
/// is established over the union, in memory, per request. A merge that
/// sorted only the cached side, or trusted the host's own reported order
/// for the in-memory side, would interleave the two by whichever happened
/// to be at the front and serve a list in neither order. The fixture keeps
/// all three sequences distinct precisely so that failure could not hide
/// behind orders that happen to coincide.
#[farhelm_testtrace::test]
async fn an_identity_less_hosts_rows_are_reordered_into_the_requested_order() {
    let (builder, alpha) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            // No identity: this host caches nothing, and its sessions are
            // merged in from the actor's own memory, in the order the host
            // reported them.
            identity: None,
            sessions: vec![
                // "Alpha" capitalized on the IN-MEMORY side deliberately: the
                // title order folds case, and a fold applied to one source
                // but not the other is where the two would come apart.
                sortable("memory-quiet", 300, 100, "Alpha"),
                sortable("memory-busy", 200, 900, "mid"),
            ],
            ..rest_harness::HostScript::default()
        })
        .await
        .ssh(
            "user@alpha",
            rest_harness::HostScript {
                identity: Some("identity-alpha".to_string()),
                sessions: vec![sortable("cached-mid", 250, 500, "zebra")],
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    for host in [local, alpha] {
        harness.await_refreshed(host).await;
    }

    let (status, value) = get_json(&harness, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("memory-quiet"),
            harness.session_ref(alpha, "cached-mid"),
            harness.local_session_ref("memory-busy")
        ],
        "creation order, for the contrast the other two are against"
    );

    let (_, value) = get_json(&harness, "/api/sessions?sort=activity").await;
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("memory-busy"),
            harness.session_ref(alpha, "cached-mid"),
            harness.local_session_ref("memory-quiet")
        ],
        "the in-memory rows must land on either side of the cached one, once each"
    );
    let (_, value) = get_json(&harness, "/api/sessions?sort=title").await;
    assert_eq!(
        row_ids(&value),
        vec![
            harness.local_session_ref("memory-quiet"),
            harness.local_session_ref("memory-busy"),
            harness.session_ref(alpha, "cached-mid")
        ],
        "and the title order is a third sequence again: the cached row's own title puts it last, \
         behind two in-memory rows that neither of the other orders puts together"
    );
}

/// Malformed repository text is refused before preview or launch validation.
/// A connected silent peer proves that neither lookup nor create reaches the
/// supervisor, while the error still names the user's malformed identifier.
#[farhelm_testtrace::test]
async fn create_with_invalid_github_repo_names_the_parse_error() {
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);
    let harness = rest_harness::spliced_helm(client_side).await;
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("POST")
        .uri("/api/sessions")
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({
                "cwd": "/tmp/whatever",
                "command": {"command": "some-agent", "yolo": false},
                "github_checkout": {"repo": "no separator here", "title": null}
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let text = String::from_utf8(body.to_vec()).unwrap();
    assert!(
        text.contains("invalid GitHub repository"),
        "the refusal must be the parse error, not the backend refusal: {text}"
    );
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// A create body with a valid repository and accepted preview proceeds to the
/// fresh-checkout resolution, and with no checkout folder configured the
/// refusal points to Settings where the user can fix it — an actionable
/// message, not a generic failure, and still before any host contact,
/// history write, or supervisor frame.
///
/// No intent key is supplied, so no reconciliation lookup is needed. The
/// connected silent peer is joined to prove that no create frame is sent.
#[farhelm_testtrace::test]
async fn create_with_valid_github_repo_without_a_root_points_to_settings() {
    use tower::ServiceExt;

    // A CONNECTED silent supervisor, not a dropped peer: the refusal must
    // fire at the helm's resolution (before any create frame reaches the
    // host), which needs the host dial to succeed first.
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);
    let harness = rest_harness::spliced_helm(client_side).await;
    let (claim, _) = super::create_target(&harness.state, None).await.unwrap();
    let preview = serde_json::json!({
        "canonical_root": "/old-root", "basename": "bar-1", "cwd": "/old-root/bar-1",
        "config_revision": 1, "host": claim.host.to_string(), "incarnation": claim.incarnation,
        "installation_identity": claim.identity,
    });
    let app = harness.router();

    let request = axum::http::Request::builder()
        .method("POST")
        .uri("/api/sessions")
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({
                "cwd": "",
                "command": {"command": "some-agent", "yolo": false},
                "github_checkout": {"repo": "acme/bar", "title": null, "preview": preview}
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let text = String::from_utf8(body.to_vec()).unwrap();
    assert!(
        text.contains("no checkout folder is configured") && text.contains("Settings"),
        "a valid repository without a configured root must hit the actionable \
         Settings refusal: {text}"
    );
    // The refusal happened at the helm: the connected silent supervisor
    // proves no create frame reached it. (It panics inside its own task on
    // a leaked frame; joining asserts it stayed silent for the window.)
    observe.send(()).expect("start post-request observation");
    peer.await.unwrap();
}

/// A recorded fresh request must reach lookup before stale settings can
/// refuse it. Unknown keys still face current
/// preconditions; a different installation must not receive even the lookup.
/// The scripted peer observes the actual frame sequence and stays open until
/// both REST calls finish, so an accidental create cannot hide behind EOF.
#[farhelm_testtrace::test]
async fn fresh_rest_reconciliation_precedes_mutable_resolution_and_binds_installation() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (finished_tx, mut finished_rx) = tokio::sync::oneshot::channel();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        for expected_key in ["recorded-key", "unknown-key", "unknown-stale-config"] {
            let frame = reader.read_frame().await.unwrap().expect("lookup frame");
            let ControlMsg::ReconcileGithubCheckout {
                req_id,
                intent_key,
                client_identity,
                refuse_unknown,
                ..
            } = parse_control(&frame).unwrap()
            else {
                panic!("expected lookup, never create");
            };
            assert_eq!(intent_key, expected_key);
            assert!(
                !refuse_unknown,
                "the initial lookup must not spend an unknown key"
            );
            let identity: serde_json::Value = serde_json::from_str(&client_identity).unwrap();
            assert_eq!(identity[0], "github_create_request_v2");
            assert!(client_identity.contains("recorded-agent"));
            assert!(client_identity.contains("local-identity"));
            let session = if expected_key == "recorded-key" {
                Some(rest_harness::session("recorded-session", 12))
            } else {
                None
            };
            writer
                .write_control(&ControlMsg::GithubCheckoutReconciled {
                    req_id,
                    session,
                    snapshot: None,
                })
                .await
                .unwrap();
            if expected_key != "recorded-key" {
                let frame = reader
                    .read_frame()
                    .await
                    .unwrap()
                    .expect("durable refusal request");
                let ControlMsg::ReconcileGithubCheckout {
                    req_id,
                    intent_key,
                    client_identity: refused_identity,
                    refuse_unknown: true,
                    ..
                } = parse_control(&frame).unwrap()
                else {
                    panic!("a local keyed refusal must be settled, never dispatched as create");
                };
                assert_eq!(intent_key, expected_key);
                assert_eq!(refused_identity, client_identity);
                writer
                    .write_control(&ControlMsg::Error {
                        create_unaccepted: false,
                        lasting_refusal: false,
                        req_id,
                        kind: farhelm_proto::ErrorKind::CheckoutConflict,
                        message: "fixture durable refusal".into(),
                    })
                    .await
                    .unwrap();
            }
        }
        tokio::select! {
            biased;
            frame = reader.read_frame() => panic!("unexpected frame after lookup: {frame:?}"),
            result = &mut finished_rx => result.unwrap(),
        }
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    let (claim, _) = super::create_target(&harness.state, None).await.unwrap();
    harness
        .store
        .set_checkout_root(None, "/current-root")
        .await
        .unwrap();
    let current = harness.store.resolve_checkout_config(None).await.unwrap();
    let mut body = serde_json::json!({
        "cwd": "", "command": {"command": "recorded-agent", "yolo": false}, "intent_key": "recorded-key",
        "expected_incarnation": claim.incarnation + 100,
        "github_checkout": { "repo": "acme/bar", "title": null, "preview": {
            "canonical_root": "/old-root", "basename": "bar-1", "cwd": "/old-root/bar-1",
            "config_revision": current.config_revision - 1,
            "host": claim.host.to_string(), "incarnation": claim.incarnation + 100,
            "installation_identity": "local-identity"
        }}
    });
    let (status, text) = post_text(&harness, "/api/sessions", body.clone()).await;
    assert_eq!(status, axum::http::StatusCode::OK, "{text}");
    let returned: farhelm_proto::SessionInfo = serde_json::from_str(&text).unwrap();
    assert_eq!(returned.id, harness.local_session_ref("recorded-session"));

    body["intent_key"] = serde_json::json!("unknown-key");
    let (status, precondition_headers, text) =
        post_text_headers(&harness, "/api/sessions", body.clone()).await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
    assert!(is_stale_precondition(&precondition_headers), "{text}");

    body["intent_key"] = serde_json::json!("unknown-stale-config");
    body["expected_incarnation"] = serde_json::json!(claim.incarnation);
    body["github_checkout"]["preview"]["incarnation"] = serde_json::json!(claim.incarnation);
    let (status, headers, text) = post_text_headers(&harness, "/api/sessions", body.clone()).await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
    assert_eq!(headers["x-farhelm-create-outcome"], "definitely-unaccepted");
    assert!(text.contains("checkout settings changed"), "{text}");

    body["github_checkout"]["preview"]["installation_identity"] =
        serde_json::json!("different-installation");
    let (status, text) = post_text(&harness, "/api/sessions", body).await;
    assert_eq!(status, axum::http::StatusCode::CONFLICT, "{text}");
    assert!(text.contains("different host installation"), "{text}");
    finished_tx.send(()).unwrap();
    peer.await.unwrap();
}

/// Local resolution failures need a second, atomic supervisor decision. This
/// covers late launch compilation as well as stale settings, and proves that
/// unknown/transport/ordinary failure replies cannot acquire the durable-proof
/// marker.
///
/// Why: a keyed request that failed locally may still have been accepted by a
/// concurrent request after an unknown lookup, so only the supervisor's
/// durable refusal may tell a client its key is free to discard.
#[farhelm_testtrace::test]
async fn fresh_local_refusals_require_durable_proof() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ControlMsg, ErrorKind};

    for cause in ["settings", "launch"] {
        for disposition in ["refused", "unknown", "unavailable", "stored-failure"] {
            let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
            let (harness, local) = spliced_replace_harness(client_side, Vec::new()).await;
            let (finished_tx, mut finished_rx) = tokio::sync::oneshot::channel();
            let peer = tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer_side);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                let message = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::ReconcileGithubCheckout {
                    req_id,
                    intent_key,
                    client_identity,
                    refuse_unknown: false,
                    ..
                } = message
                else {
                    panic!("expected non-mutating lookup: {message:?}")
                };
                assert_eq!(intent_key, "failed-local-resolution");
                writer
                    .write_control(&ControlMsg::GithubCheckoutReconciled {
                        req_id,
                        session: None,
                        snapshot: None,
                    })
                    .await
                    .unwrap();
                let message = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::ReconcileGithubCheckout {
                    req_id,
                    intent_key: refused_key,
                    client_identity: refused_identity,
                    refuse_unknown: true,
                    ..
                } = message
                else {
                    panic!("expected atomic refusal, never create: {message:?}")
                };
                assert_eq!(refused_key, intent_key);
                assert_eq!(
                    refused_identity, client_identity,
                    "selector consumption must not change the original identity"
                );
                let reply = match disposition {
                    "refused" => ControlMsg::Error {
                        create_unaccepted: false,
                        lasting_refusal: false,
                        req_id,
                        kind: ErrorKind::CheckoutConflict,
                        message: "stored durable refusal".into(),
                    },
                    "unknown" => ControlMsg::GithubCheckoutReconciled {
                        req_id,
                        session: None,
                        snapshot: None,
                    },
                    "unavailable" => ControlMsg::Error {
                        create_unaccepted: false,
                        lasting_refusal: false,
                        req_id,
                        kind: ErrorKind::Unavailable,
                        message: "refusal outcome unavailable".into(),
                    },
                    "stored-failure" => ControlMsg::Error {
                        create_unaccepted: false,
                        lasting_refusal: false,
                        req_id,
                        kind: ErrorKind::InvalidRequest,
                        message: "original stored failure".into(),
                    },
                    _ => unreachable!(),
                };
                writer.write_control(&reply).await.unwrap();
                tokio::select! {
                    biased;
                    frame = reader.read_frame() => panic!("refusal sent a mutation: {frame:?}"),
                    result = &mut finished_rx => result.unwrap(),
                }
            });
            harness.await_refreshed(local).await;
            harness
                .store
                .set_checkout_root(None, "/configured-root")
                .await
                .unwrap();
            let config = harness.store.resolve_checkout_config(None).await.unwrap();
            let (claim, _) = super::create_target(&harness.state, None).await.unwrap();
            assert!(
                harness
                    .store
                    .global_github_repository_history()
                    .await
                    .unwrap()
                    .is_empty()
            );
            let mut request = serde_json::json!({
                "cwd": "",
                "github_checkout": {"repo": "acme/bar", "preview": {
                    "canonical_root": "/configured-root", "basename": "bar-1", "cwd": "/configured-root/bar-1",
                    "config_revision": config.config_revision - i64::from(cause == "settings"),
                    "host": claim.host.to_string(), "incarnation": claim.incarnation,
                    "installation_identity": "local-identity"
                }}
            });
            // A Grok launch naming a model is refused only when the
            // selection compiles, which is the late local step this
            // cause needs; the settings cause uses a valid raw command.
            if cause == "launch" {
                request["launch"] = serde_json::json!({
                    "harness": "grok-build", "model": "grok-x", "effort": null, "permissions": null
                });
            } else {
                request["command"] = serde_json::json!({"command": "claude", "yolo": false});
            }
            request["intent_key"] = serde_json::json!("failed-local-resolution");
            let (status, headers, text) =
                post_text_headers(&harness, "/api/sessions", request).await;
            let expected = match disposition {
                "refused" => axum::http::StatusCode::CONFLICT,
                "unavailable" => axum::http::StatusCode::SERVICE_UNAVAILABLE,
                "stored-failure" => axum::http::StatusCode::BAD_REQUEST,
                "unknown" if cause == "launch" => axum::http::StatusCode::BAD_REQUEST,
                _ => axum::http::StatusCode::CONFLICT,
            };
            assert_eq!(status, expected, "{cause}/{disposition}: {text}");
            assert_eq!(
                headers.contains_key("x-farhelm-create-outcome"),
                disposition == "refused",
                "{text}"
            );
            if disposition == "stored-failure" {
                assert!(text.contains("original stored failure"), "{text}");
            }
            assert!(
                text.contains(if cause == "settings" {
                    "checkout settings changed"
                } else {
                    "Grok Build 2.x does not currently expose a verified model choice"
                }),
                "{text}"
            );
            assert!(
                harness
                    .store
                    .global_github_repository_history()
                    .await
                    .unwrap()
                    .is_empty()
            );
            finished_tx.send(()).unwrap();
            peer.await.unwrap();
        }
    }
}

/// Two identical submissions can both observe an unknown key before one wins.
/// The first reaches CreateSession under the original settings; a latch then
/// changes configuration before the second resolves locally. Atomic refusal
/// must return the accepted winner without another create or a false
/// non-acceptance marker. Codex's managed trust
/// setting also flips after dispatch; recovery must retain the approved
/// launch rather than inheriting the retry's current setting.
#[farhelm_testtrace::test]
async fn fresh_local_refusal_recovers_a_concurrent_winner_after_settings_change() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client_side, Vec::new()).await;
    let (create_seen_tx, create_seen_rx) = tokio::sync::oneshot::channel();
    let (finished_tx, mut finished_rx) = tokio::sync::oneshot::channel();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let message = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::ReconcileGithubCheckout {
            req_id,
            client_identity,
            refuse_unknown: false,
            ..
        } = message
        else {
            panic!("first request must begin with lookup: {message:?}")
        };
        writer
            .write_control(&ControlMsg::GithubCheckoutReconciled {
                req_id,
                session: None,
                snapshot: None,
            })
            .await
            .unwrap();
        let message = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::CreateSession {
            prompt: None,
            named_start: None,
            req_id: create_id,
            github_checkout: Some(checkout),
            launch: Some(launch),
            ..
        } = message
        else {
            panic!("first request must reach one fresh create: {message:?}")
        };
        assert_eq!(checkout.root, "/original-root");
        assert_eq!(checkout.client_identity, client_identity);
        let expected = crate::launches::compile(farhelm_proto::LaunchSelection {
            custom_agent: None,
            harness: farhelm_proto::LaunchHarness::Codex,
            model: None,
            effort: None,
            permissions: Some(farhelm_proto::LaunchPermission::Guarded),
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: Some(true),
        })
        .unwrap();
        assert_eq!(
            launch, expected,
            "first dispatch must use Settings, not the client's false trust bit"
        );
        let mut winner = rest_harness::session("concurrent-winner", 13);
        winner.cwd = checkout.preview.cwd;
        winner.canonical_cwd = Some(winner.cwd.clone());
        winner.invocation = launch.display_command();
        winner.launch = launch;
        create_seen_tx.send(()).unwrap();
        let message = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::ReconcileGithubCheckout {
            req_id,
            client_identity: second_identity,
            refuse_unknown: false,
            ..
        } = message
        else {
            panic!("second request must observe unknown before the winner commits: {message:?}")
        };
        assert_eq!(second_identity, client_identity);
        writer
            .write_control(&ControlMsg::GithubCheckoutReconciled {
                req_id,
                session: None,
                snapshot: None,
            })
            .await
            .unwrap();
        // Acceptance occurs after both unknown observations. The first
        // response and second local-resolution failure may now interleave.
        writer
            .write_control(&ControlMsg::SessionCreated {
                req_id: create_id,
                session: winner.clone(),
            })
            .await
            .unwrap();
        let message = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::ReconcileGithubCheckout {
            req_id,
            client_identity: refused_identity,
            refuse_unknown: true,
            ..
        } = message
        else {
            panic!("only winner recovery may follow: {message:?}")
        };
        assert_eq!(refused_identity, client_identity);
        writer
            .write_control(&ControlMsg::GithubCheckoutReconciled {
                req_id,
                session: Some(winner.clone()),
                snapshot: None,
            })
            .await
            .unwrap();
        tokio::select! {
            biased;
            frame = reader.read_frame() => panic!("unexpected duplicate mutation: {frame:?}"),
            result = &mut finished_rx => result.unwrap(),
        }
    });
    harness.await_refreshed(local).await;
    harness
        .store
        .set_checkout_root(None, "/original-root")
        .await
        .unwrap();
    harness
        .store
        .set_agent_trust(farhelm_proto::LaunchHarness::Codex, true)
        .await
        .unwrap();
    let config = harness.store.resolve_checkout_config(None).await.unwrap();
    assert!(
        config.codex_trust,
        "the first composed launch must start with trust enabled"
    );
    let (claim, _) = super::create_target(&harness.state, None).await.unwrap();
    let mut request = serde_json::json!({
        "cwd": "", "launch": {"harness": "codex", "permissions": "guarded", "workspace_trust": false},
        "github_checkout": {"repo": "acme/bar", "preview": {
            "canonical_root": "/original-root", "basename": "bar-1", "cwd": "/original-root/bar-1",
            "config_revision": config.config_revision, "host": claim.host.to_string(),
            "incarnation": claim.incarnation, "installation_identity": "local-identity"
        }}
    });
    request["intent_key"] = serde_json::json!("concurrent-key");
    let route = "/api/sessions";
    let first = post_text_headers(&harness, route, request.clone());
    let second = async {
        create_seen_rx
            .await
            .expect("first request must reach dispatch before settings change");
        harness
            .store
            .set_agent_trust(farhelm_proto::LaunchHarness::Codex, false)
            .await
            .unwrap();
        assert!(
            !harness
                .store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .codex_trust
        );
        harness
            .store
            .set_checkout_root(None, "/changed-root")
            .await
            .unwrap();
        assert!(
            harness
                .store
                .resolve_checkout_config(None)
                .await
                .unwrap()
                .config_revision
                > config.config_revision
        );
        post_text_headers(&harness, route, request).await
    };
    let (first, second) = tokio::join!(first, second);
    for (status, headers, text) in [&first, &second] {
        assert_eq!(*status, axum::http::StatusCode::OK, "{text}");
        assert!(
            !headers.contains_key("x-farhelm-create-outcome"),
            "an accepted winner is not a refusal"
        );
        assert!(text.contains("concurrent-winner"), "{text}");
        let recovered: farhelm_proto::SessionInfo = serde_json::from_str(text).unwrap();
        assert_eq!(
            recovered.launch.agent_selection().unwrap().workspace_trust,
            Some(true),
            "both replies must retain the accepted first launch after Settings changes"
        );
    }
    assert_eq!(
        harness
            .store
            .global_github_repository_history()
            .await
            .unwrap(),
        vec![farhelm_proto::parse_github_repo("acme/bar").unwrap()]
    );
    finished_tx.send(()).unwrap();
    peer.await.unwrap();
}

/// Fresh destination validation must reject a contradictory folder before any
/// create reaches the host, independently of which agent selector the request
/// uses.
///
/// Why: a managed checkout's folder is the one its accepted preview showed,
/// and a REST caller may echo that path in `cwd` but cannot name a second
/// destination; silently picking either one would launch somewhere the user
/// did not confirm. What: a body naming an unrelated existing folder beside
/// its checkout is a 400 with the contradiction named and the
/// definitely-unaccepted marker, and the connected supervisor receives
/// nothing.
#[farhelm_testtrace::test]
async fn fresh_create_refuses_a_contradictory_cwd() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake};

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client_side, Vec::new()).await;
    let (finished_tx, mut finished_rx) = tokio::sync::oneshot::channel();
    let peer = tokio::spawn(async move {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        tokio::select! {
            biased;
            frame = reader.read_frame() => panic!("contradictory destination contacted peer: {frame:?}"),
            result = &mut finished_rx => result.unwrap(),
        }
    });
    harness.await_refreshed(local).await;
    harness
        .store
        .set_checkout_root(None, "/fresh-root")
        .await
        .unwrap();
    let config = harness.store.resolve_checkout_config(None).await.unwrap();
    let (claim, _) = super::create_target(&harness.state, None).await.unwrap();
    for (selector, value) in [
        (
            "command",
            serde_json::json!({"command": "agent", "yolo": false}),
        ),
        ("launch", serde_json::json!({"harness": "codex"})),
    ] {
        let mut request = serde_json::json!({
            "cwd": "/unrelated-existing-directory",
            "github_checkout": {"repo": "acme/bar", "preview": {
                "canonical_root": "/fresh-root", "basename": "bar-1", "cwd": "/fresh-root/bar-1",
                "config_revision": config.config_revision, "host": claim.host.to_string(),
                "incarnation": claim.incarnation, "installation_identity": "local-identity"
            }}
        });
        request[selector] = value;
        let (status, headers, text) = post_text_headers(&harness, "/api/sessions", request).await;
        assert_eq!(
            status,
            axum::http::StatusCode::BAD_REQUEST,
            "{selector}: {text}"
        );
        assert!(
            text.contains("cwd must be empty or match the accepted preview"),
            "{selector}: {text}"
        );
        assert_eq!(headers["x-farhelm-create-outcome"], "definitely-unaccepted");
    }
    finished_tx.send(()).unwrap();
    peer.await.unwrap();
}

/// Launch history answers whether a live managed checkout destination needs setup from stored settings.
#[farhelm_testtrace::test]
async fn launch_history_reports_the_effective_checkout_folder_requirement() {
    let h = rest_harness::idle_helm().await;
    let host = rest_harness::local_id(&h.store).await;
    h.await_refreshed(host).await;
    let route = format!("/api/launch-history?host={host}");
    let (status, text) = get_json(&h, &route).await;
    assert_eq!(status, axum::http::StatusCode::OK, "{text}");
    let before: farhelm_proto::session_requests::LaunchHistoryReply =
        serde_json::from_value(text).unwrap();
    assert!(before.needs_checkout_root);

    h.store
        .set_checkout_root(Some(host), "/host-checkouts")
        .await
        .unwrap();
    assert!(
        h.store
            .resolve_checkout_config(None)
            .await
            .unwrap()
            .root
            .is_none()
    );
    let (status, text) = get_json(&h, &route).await;
    assert_eq!(status, axum::http::StatusCode::OK, "{text}");
    let after: farhelm_proto::session_requests::LaunchHistoryReply =
        serde_json::from_value(text).unwrap();
    assert!(!after.needs_checkout_root);
    assert!(after.checkout_config_revision > before.checkout_config_revision);
}

/// Losing an originating supervisor leaves its repositories in the helm-wide history.
/// The fixture waits until routing actually refuses that host, so success
/// proves the endpoint reads durable intent without a live scan connection.
#[farhelm_testtrace::test]
async fn github_repository_rest_preserves_recents_offline() {
    let (builder, host) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "offline.example",
            rest_harness::HostScript {
                identity: Some("repo-installation".into()),
                ..rest_harness::HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(host).await;
    harness
        .store
        .set_checkout_root(None, "/checkouts")
        .await
        .unwrap();
    let repo = farhelm_proto::parse_github_repo("acme/bar").unwrap();
    harness
        .store
        .record_create_history_with_destination(
            host,
            "repo-installation",
            &crate::store::CachedRow::new(host, (rest_harness::session("fresh", 1)).clone())
                .unwrap(),
            crate::store::HistoryPaths {
                canonical_cwd: "/checkouts/bar-1",
                display_cwd: "/checkouts/bar-1",
            },
            Some(&repo),
            None,
        )
        .await
        .unwrap();
    harness.fleet.take_down(host);
    harness
        .await_state(host, |state| state.phase() == "unreachable-reprobing")
        .await;
    assert!(super::host_client(&harness.state, host).await.is_err());
    let (status, text) = get_json(&harness, "/api/github-repositories").await;
    assert_eq!(status, axum::http::StatusCode::OK, "{text}");
    let response: Vec<farhelm_proto::GithubRepo> = serde_json::from_value(text).unwrap();
    assert_eq!(response, [repo]);
}

/// A3, the preview contract at the helm's REST edge: the composer asks for
/// a preview of `acme/bar` with a root stored UNEXPANDED as `~/work`, and
/// the answer must prove the expansion happened on the SUPERVISOR's home —
/// the scripted peer answers with an absent child of an owned temporary root,
/// deliberately distinct from the stored home-relative spelling —
/// and the helm must pass that through verbatim alongside its OWN
/// authoritative claim (host id + incarnation) and the config revision it
/// resolved. NOTHING may be created by a preview: no mkdir on the helm's
/// fixture tree, and the scripted peer creates nothing either.
///
/// Configuration revision is checked by the helm on unknown creates; the
/// supervisor checks the actual root and occupancy. This preview test pins
/// the stored revision and unexpanded root sent to that supervisor.
#[farhelm_testtrace::test]
async fn a_preview_resolves_the_stored_root_and_passes_the_supervisor_answer_through() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;

    let remote_home = tempfile::tempdir().unwrap();
    let remote_root = remote_home.path().join("work");
    assert!(!remote_root.exists(), "preview target must start absent");
    let canonical_root = remote_root.to_str().unwrap().to_owned();
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let seen_root = std::sync::Arc::new(std::sync::Mutex::new(None::<String>));
    let seen_revision = std::sync::Arc::new(std::sync::Mutex::new(None::<i64>));
    // Not joined: the peer loops answering previews until the harness drop
    // closes the stream, and the harness keeps the manager connection open
    // by design, so the peer task's exit is not observable here.
    let _peer = tokio::spawn({
        let seen_root = seen_root.clone();
        let seen_revision = seen_revision.clone();
        let canonical_root = canonical_root.clone();
        async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            loop {
                let Ok(Some(frame)) = reader.read_frame().await else {
                    return;
                };
                match parse_control(&frame) {
                    Ok(ControlMsg::GithubCheckoutPreview {
                        req_id,
                        request:
                            farhelm_proto::GithubPreviewRequest {
                                root,
                                config_revision,
                                ..
                            },
                    }) => {
                        *seen_root.lock().unwrap() = root.clone();
                        *seen_revision.lock().unwrap() = config_revision;
                        // The supervisor's answer uses ITS OWN home's
                        // canonical form — deliberately different from
                        // anything the helm could derive locally.
                        writer
                            .write_control(&ControlMsg::GithubCheckoutPreviewed {
                                req_id,
                                preview: farhelm_proto::GithubPreviewResponse {
                                    canonical_root: canonical_root.clone(),
                                    basename: "bar".to_string(),
                                    cwd: canonical_root.clone(),
                                    config_revision: config_revision.unwrap_or(0),
                                    claim_context: farhelm_proto::ClaimContext {
                                        host: String::new(),
                                        incarnation: 0,
                                    },
                                },
                            })
                            .await
                            .unwrap();
                    }
                    _ => return,
                }
            }
        }
    });

    let harness = rest_harness::spliced_helm_listing(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    let local = rest_harness::local_id(&harness.store).await;
    // The stored root is UNEXPANDED — exactly what the CLI stores.
    harness
        .store
        .set_checkout_root(None, "~/work")
        .await
        .expect("store the checkout root");
    let revision = harness
        .store
        .resolve_checkout_config(None)
        .await
        .unwrap()
        .config_revision;

    let app = harness.router();
    let request = axum::http::Request::builder()
        .method("POST")
        .uri("/api/github-checkout-preview")
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({
                "host": local,
                "repo": "acme/bar",
                "title": null
            })
            .to_string(),
        ))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();

    // The helm sent the root UNEXPANDED; expansion is the supervisor's job.
    assert_eq!(
        seen_root.lock().unwrap().as_deref(),
        Some("~/work"),
        "the helm must send the stored root unexpanded"
    );
    assert_eq!(
        *seen_revision.lock().unwrap(),
        Some(revision),
        "the binding carries the revision the root was resolved under"
    );
    // The supervisor's answer passes through, and the helm stamps its own
    // authoritative claim over the placeholder.
    assert_eq!(body["canonical_root"], canonical_root);
    assert_eq!(body["basename"], "bar");
    assert_eq!(body["cwd"], canonical_root);
    assert_eq!(body["config_revision"], revision);
    assert_eq!(body["host"], local.to_string());
    assert!(body["incarnation"].as_u64().unwrap() >= 1);
    assert_eq!(body["installation_identity"], "local-identity");
    // The parent is owned and the child was absent before the request, so
    // this oracle cannot fail because of an unrelated directory on the host.
    assert!(
        !remote_root.exists(),
        "a preview must not create the checkout directory"
    );
    // The scripted peer loops answering previews until the harness drop
    // closes the stream; it is NOT joined (the harness keeps the manager
    // connection open by design, so the peer task's exit is not observable
    // here).
}

/// The stale-incarnation half of the preview contract: a preview prepared
/// against one incarnation is refused when the connection's incarnation
/// has moved on, BEFORE any frame reaches the host — the same precondition
/// ordering the browse/create routes use.
#[farhelm_testtrace::test]
async fn a_preview_with_a_stale_incarnation_is_refused_before_any_frame() {
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    // Keep the peer alive until the response completes. A fixed silence
    // window can expire during setup under load and cannot prove that the
    // whole request stayed on the helm side of the boundary.
    let (finished_tx, mut finished_rx) = tokio::sync::oneshot::channel();
    let peer = tokio::spawn({
        async move {
            use farhelm_proto::io::{FrameReader, FrameWriter, handshake};
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            tokio::select! {
                biased;
                leaked = reader.read_frame() => {
                    panic!("stale-incarnation preview contacted or lost its peer: {leaked:?}");
                }
                result = &mut finished_rx => result.unwrap(),
            }
        }
    });
    let harness = rest_harness::spliced_helm_listing(
        client_side,
        vec![rest_harness::session("sess-1", 1_700_000_000)],
    )
    .await;
    let local = rest_harness::local_id(&harness.store).await;
    harness
        .store
        .set_checkout_root(None, "~/work")
        .await
        .expect("store the checkout root");

    let app = harness.router();
    let request = axum::http::Request::builder()
        .method("POST")
        .uri("/api/github-checkout-preview")
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({
                "host": local,
                "expected_incarnation": 999,
                "repo": "acme/bar"
            })
            .to_string(),
        ))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::CONFLICT);
    finished_tx.send(()).expect("preview peer must remain live");
    peer.await.expect("preview peer must observe no frame");
}

/// Spec: the fresh-create request identity of a command-launch create is
/// pinned byte for byte: `github_create_request_v2`, then the cwd, the agent
/// launch choices (null here), the command launch whole, the title, host,
/// expected incarnation and checkout request.
///
/// Why: the identity is the key's binding across a lost reply, and the
/// supervisor compares it by string equality, so any change to its shape
/// turns every in-flight fresh-checkout retry into a conflict. Launch kinds
/// made that change once, deliberately (R-Z29RZ); a later edit that reordered or renamed a slot would
/// compile and pass every other test while doing it again by accident.
#[farhelm_testtrace::test]
fn a_command_launch_request_identity_is_pinned() {
    let req: super::CreateReq = serde_json::from_value(serde_json::json!({
        "cwd": "/w",
        "command": {"command": "agent", "yolo": false},
        "title": "t",
    }))
    .expect("a command-launch create body decodes");
    assert_eq!(
        super::fresh_create_request_identity(&req),
        r#"["github_create_request_v2","/w",null,{"command":"agent","yolo":false,"agent":null,"resume":null},"t",null,null,null]"#
    );
}

/// Trash uses the observed host connection and never interprets its paths on
/// the helm. A stale confirmation must be refused before a request reaches the
/// supervisor; the next peer frame distinguishes that from a superficial HTTP
/// error after dispatch.
#[farhelm_testtrace::test]
async fn checkout_trash_routes_pass_host_results_and_fence_stale_deletion() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let (read, write) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(read);
        let mut writer = FrameWriter::new(write);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::ListCheckoutTrash {
            req_id,
            measure_sizes: true,
        } = request
        else {
            panic!("expected size listing, got {request:?}");
        };
        writer
            .write_control(&ControlMsg::CheckoutTrashListed {
                req_id,
                listing: farhelm_proto::CheckoutTrashListing {
                    checkouts: vec![farhelm_proto::ArchivedCheckout {
                        id: "recorded".into(),
                        name: "project-1-20260101T000000Z".into(),
                        repository: "acme/project".into(),
                        path: "/remote/checkouts/.farhelm-trash/project-1-20260101T000000Z".into(),
                        archived_at: Some(1767225600),
                        bytes: Some(4096),
                        removing: false,
                        stuck: None,
                    }],
                    issues: vec![],
                    removing: true,
                    reports_retired: false,
                },
            })
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteCheckoutTrash { req_id, ids } = request else {
            panic!("expected deletion, got {request:?}");
        };
        assert_eq!(
            ids,
            vec!["recorded"],
            "stale deletion must never reach the peer"
        );
        writer
            .write_control(&ControlMsg::CheckoutTrashDeleted {
                req_id,
                deleted: farhelm_proto::CheckoutTrashDeleted {
                    removed: ids,
                    issues: vec![],
                },
            })
            .await
            .unwrap();
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    let local = rest_harness::local_id(&harness.store).await;
    for (endpoint, body, status) in [
        (
            "list",
            serde_json::json!({"host":local,"measure_sizes":true}),
            axum::http::StatusCode::OK,
        ),
        (
            "delete",
            serde_json::json!({"host":local,"expected_incarnation":u64::MAX,"ids":["stale"]}),
            axum::http::StatusCode::CONFLICT,
        ),
        // Missing selection is a malformed request, not an emptying success.
        // The next accepted peer frame also proves it was never dispatched.
        (
            "delete",
            serde_json::json!({"host":local,"id":["misspelled"]}),
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "delete",
            serde_json::json!({"host":local,"ids":["recorded"]}),
            axum::http::StatusCode::OK,
        ),
    ] {
        let request = axum::http::Request::builder()
            .method("POST")
            .uri(format!("/api/checkout-trash/{endpoint}"))
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body.to_string()))
            .unwrap();
        let response = harness.router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), status);
        let bytes = axum::body::to_bytes(response.into_body(), 65536)
            .await
            .unwrap();
        if status == axum::http::StatusCode::OK {
            let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            if endpoint == "list" {
                assert_eq!(value["checkouts"][0]["bytes"], 4096);
                assert_eq!(value["checkouts"][0]["repository"], "acme/project");
                assert_eq!(value["removing"], true);
            } else {
                assert_eq!(value["removed"], serde_json::json!(["recorded"]));
            }
        }
    }
    peer.await.unwrap();
}

/// A trash cleanup on a host that holds its answer (a supervisor waiting on
/// directory admission behind a hung operation, say) must not hold every later
/// GUI command behind it on the ordered UI channel, and it must not lose the
/// cleanup either: the route is bounded like the other host commands rather
/// than turned into an accepted form, because a supervisor of this protocol
/// answers once the folders are moved aside. Specified: a delete whose peer
/// holds its reply answers 504 once `HOST_REPLY_BOUND` passes, saying the
/// cleanup may still be carried out; a listing sent while the cleanup still
/// holds the host's trash gate answers 504 at the bound too, saying a cleanup
/// is waiting for the host, and never reaches the host; when the peer then
/// answers with the checkout accepted, the fleet feed is bumped and the host's
/// Trash epoch advances (what makes the window's Trash read the host again);
/// and a listing after that reaches the host, so the timed-out cleanup did not
/// keep the gate. The cleanup also counts as host activity from before the
/// timeout reply until the host has answered, and no longer: a guard that
/// ended with the reply would let an idle sandbox be suspended while the host
/// is still working on the request (R-AM9XZ). The paused clock makes the bound
/// exact.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_trash_delete_on_a_slow_host_answers_at_the_bound_and_its_late_result_shows() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use tower::ServiceExt;
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (release, held) = tokio::sync::oneshot::channel::<()>();
    let peer = tokio::spawn(async move {
        let (read, write) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(read);
        let mut writer = FrameWriter::new(write);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::DeleteCheckoutTrash { req_id, ids } = request else {
            panic!("expected deletion, got {request:?}");
        };
        // The host holds its answer until the test has seen the bounded reply.
        held.await.expect("the test releases the held answer");
        writer
            .write_control(&ControlMsg::CheckoutTrashDeleted {
                req_id,
                deleted: farhelm_proto::CheckoutTrashDeleted {
                    removed: ids,
                    issues: vec![],
                },
            })
            .await
            .unwrap();
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        // Only the listing sent after the cleanup answered asks without sizes: the one sent while the gate was held
        // must never have reached the host.
        let ControlMsg::ListCheckoutTrash {
            req_id,
            measure_sizes: false,
        } = request
        else {
            panic!("expected the later listing, without sizes, got {request:?}");
        };
        writer
            .write_control(&ControlMsg::CheckoutTrashListed {
                req_id,
                listing: farhelm_proto::CheckoutTrashListing {
                    checkouts: vec![farhelm_proto::ArchivedCheckout {
                        id: "recorded".into(),
                        name: "project-1-20260101T000000Z".into(),
                        repository: "acme/project".into(),
                        path: "/remote/checkouts/.farhelm-trash/project-1-20260101T000000Z".into(),
                        archived_at: Some(1767225600),
                        bytes: Some(4096),
                        removing: true,
                        stuck: None,
                    }],
                    issues: vec![],
                    removing: true,
                    reports_retired: true,
                },
            })
            .await
            .unwrap();
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    let local = rest_harness::local_id(&harness.store).await;
    let post = |endpoint: &str, body: serde_json::Value| {
        axum::http::Request::builder()
            .method("POST")
            .uri(format!("/api/checkout-trash/{endpoint}"))
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body.to_string()))
            .unwrap()
    };
    let epoch = |harness: &rest_harness::Harness| {
        let state = harness.state.clone();
        async move {
            crate::hosts::host_views(&state)
                .await
                .unwrap()
                .iter()
                .map(|view| view.trash_epoch)
                .sum::<u64>()
        }
    };
    assert_eq!(epoch(&harness).await, 0, "premise: no Trash change yet");
    let in_flight = || harness.manager.activity().snapshot(local).in_flight;
    assert_eq!(in_flight(), 0, "premise: nothing else keeps the host busy");

    let response = harness
        .router()
        .oneshot(post(
            "delete",
            serde_json::json!({"host":local,"ids":["recorded"]}),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::GATEWAY_TIMEOUT);
    assert!(
        !response
            .headers()
            .contains_key(farhelm_proto::http::HOST_REPLY_BOUND_HEADER)
    );
    let bytes = axum::body::to_bytes(response.into_body(), 65536)
        .await
        .unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        text.contains("the cleanup may still be carried out"),
        "the bounded reply says the cleanup goes on: {text}"
    );
    assert_eq!(epoch(&harness).await, 0, "nothing was accepted yet");
    assert_eq!(
        in_flight(),
        1,
        "the cleanup still counts as activity after its timeout reply"
    );

    // The cleanup's task still holds the host's trash gate, so a listing waits for it until the bound and says so. The
    // outer timeout turns a listing that waits on the gate past the bound into a failure rather than a hung test.
    let response = tokio::time::timeout(
        crate::sessions::HOST_REPLY_BOUND + std::time::Duration::from_secs(1),
        harness.router().oneshot(post(
            "list",
            serde_json::json!({"host":local,"measure_sizes":true}),
        )),
    )
    .await
    .expect("the listing queued behind the held cleanup answered at the bound")
    .unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::GATEWAY_TIMEOUT);
    let bytes = axum::body::to_bytes(response.into_body(), 65536)
        .await
        .unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        text.contains("a Trash cleanup on this host is still waiting"),
        "the listing's timeout names the waiting cleanup, not the host: {text}"
    );

    let mut feed = harness.manager.events().subscribe();
    let before = *feed.borrow_and_update();
    release.send(()).expect("the peer still holds its answer");
    // `is_ok_and` drops the `watch::Ref` the wait returns at once: kept alive, it would hold the feed's read lock and
    // block the next bump (the final listing's notice recording can make one) forever.
    let bumped = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        feed.wait_for(|value| *value != before),
    )
    .await
    .is_ok_and(|waited| waited.is_ok());
    assert!(
        bumped,
        "the late success never bumped the fleet feed (the peer task finished: {})",
        peer.is_finished()
    );
    assert_eq!(
        epoch(&harness).await,
        1,
        "the late success advanced the Trash epoch"
    );

    let response = harness
        .router()
        .oneshot(post("list", serde_json::json!({"host":local})))
        .await
        .unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 65536)
        .await
        .unwrap();
    let listing: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(listing["checkouts"][0]["id"], "recorded", "{listing}");
    assert_eq!(listing["checkouts"][0]["removing"], true, "{listing}");
    // No wait is needed: this listing got the host's trash gate only once the cleanup's task had ended, and the task
    // gives up the gate and its activity in one step.
    assert_eq!(
        in_flight(),
        0,
        "the cleanup stopped counting as activity once the host answered"
    );
    peer.await.unwrap();
}

/// A trash listing is a read of the host, so one that never answers must not
/// hold the ordered UI channel either. Specified: against a peer that reads
/// the request and never answers, `POST /api/checkout-trash/list` replies 504
/// once `HOST_REPLY_BOUND` passes.
#[farhelm_testtrace::test(start_paused = true)]
async fn a_trash_listing_on_a_host_that_never_answers_replies_at_the_bound() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake};
    use tower::ServiceExt;
    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (asked_tx, asked) = tokio::sync::oneshot::channel();
    let _peer = tokio::spawn(async move {
        let (read, write) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(read);
        let mut writer = FrameWriter::new(write);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request = reader.read_frame().await.unwrap().unwrap();
        let _ = asked_tx.send(request);
        // Never answer, and keep the connection open: a hung host, not a gone one.
        std::future::pending::<()>().await;
    });
    let harness = rest_harness::spliced_helm(client_side).await;
    let local = rest_harness::local_id(&harness.store).await;
    let request = axum::http::Request::builder()
        .method("POST")
        .uri("/api/checkout-trash/list")
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            serde_json::json!({"host":local,"measure_sizes":true}).to_string(),
        ))
        .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::GATEWAY_TIMEOUT);
    let request = tokio::time::timeout(std::time::Duration::from_secs(5), asked)
        .await
        .expect("premise: the listing reached the host")
        .expect("the peer handed over the request it read");
    assert!(
        matches!(
            farhelm_proto::io::parse_control(&request).unwrap(),
            farhelm_proto::ControlMsg::ListCheckoutTrash { .. }
        ),
        "premise: the host was asked for its listing, so the 504 is its silence"
    );
}

/// Bare and malformed targets fail at REST ingress even when a bare target
/// would be unambiguous. A live silent peer distinguishes admission refusal
/// from a supervisor's own rejection or an unavailable fixture.
#[farhelm_testtrace::test]
async fn rest_session_routes_require_full_canonical_references() {
    use tower::ServiceExt;

    let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
    let (observe, peer) = silent_supervisor(peer_side);
    let harness = rest_harness::spliced_helm(client_side).await;
    let local = rest_harness::local_id(&harness.store).await;
    assert!(harness.manager.status(local).unwrap().client.is_some());
    for target in [
        "sess-1",
        "not-a-uuid:sess-1",
        "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA:sess-1",
        "11111111-1111-4111-8111-111111111111:",
    ] {
        let (status, body) = get_json(&harness, &format!("/api/sessions/{target}")).await;
        assert_eq!(
            status,
            axum::http::StatusCode::BAD_REQUEST,
            "{target}: {body}"
        );
        assert!(
            body.as_str().unwrap().contains("full session"),
            "{target}: {body}"
        );
    }
    for suffix in ["stop", "restart", "rename", "replace", "tabs"] {
        let (status, body) = post_text(
            &harness,
            &format!("/api/sessions/sess-1/{suffix}"),
            if suffix == "rename" {
                serde_json::json!({"title": "a title"})
            } else {
                serde_json::json!({})
            },
        )
        .await;
        assert_eq!(
            status,
            axum::http::StatusCode::BAD_REQUEST,
            "{suffix}: {body}"
        );
        assert!(body.contains("full session"), "{suffix}: {body}");
    }
    for (suffix, body) in [
        ("seen", serde_json::json!({"seen_activity_at": 100})),
        ("pin", serde_json::json!({"pinned": true})),
        ("notifications/read", serde_json::json!({"through": 1})),
        ("notifications/cleared", serde_json::json!({"through": 1})),
    ] {
        let (status, body) =
            put_json(&harness, &format!("/api/sessions/sess-1/{suffix}"), body).await;
        assert_eq!(
            status,
            axum::http::StatusCode::BAD_REQUEST,
            "{suffix}: {body}"
        );
    }
    for uri in ["/api/sessions/sess-1", "/api/sessions/sess-1/tabs/tab-1"] {
        let response = harness
            .router()
            .oneshot(
                axum::http::Request::builder()
                    .method("DELETE")
                    .uri(uri)
                    .header("host", "127.0.0.1:7433")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::BAD_REQUEST,
            "{uri}"
        );
    }
    observe
        .send(())
        .expect("observe after all refused requests");
    peer.await.unwrap();
}

/// The same bare suffix is routable from two cached entries. Each full reference
/// must reach its own peer, and the unchanged supervisor wire receives bare IDs.
#[farhelm_testtrace::test]
async fn full_references_route_same_suffix_only_on_the_selected_entry() {
    use crate::rest_harness::FakeSupervisor;
    use farhelm_proto::ControlMsg;

    /// A peer's distinct rename result proves which entry accepted the operation;
    /// both peers deliberately recognize the same bare target.
    async fn rename_once(peer: tokio::io::DuplexStream, title: &'static str) {
        let mut peer = FakeSupervisor::accept(peer).await;
        let request = peer.recv().await;
        let ControlMsg::RenameSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected RenameSession, got {request:?}");
        };
        assert_eq!(
            session_id, "same-suffix",
            "full references never cross the supervisor wire"
        );
        let mut info = rest_harness::session("same-suffix", 100);
        info.title = title.to_string();
        peer.send(&ControlMsg::SessionRenamed {
            req_id,
            session: info,
        })
        .await;
    }

    let (cached_client, cached_peer) = tokio::io::duplex(64 * 1024);
    let cached = tokio::spawn(rename_once(cached_peer, "cached entry"));
    let (live_client, live_peer) = tokio::io::duplex(64 * 1024);
    let live = tokio::spawn(rename_once(live_peer, "second cached entry"));
    let (builder, remote) = rest_harness::FleetBuilder::new()
        .await
        .local(rest_harness::HostScript {
            identity: Some("cached-install".to_string()),
            sessions: vec![rest_harness::session("same-suffix", 100)],
            peer: Some(cached_client),
            ..Default::default()
        })
        .await
        .ssh(
            "second-cache.example",
            rest_harness::HostScript {
                identity: Some("second-cached-install".into()),
                sessions: vec![rest_harness::session("same-suffix", 100)],
                peer: Some(live_client),
                ..Default::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(local).await;
    harness.await_refreshed(remote).await;
    assert_eq!(
        harness.store.cached_sessions(remote).await.unwrap().len(),
        1,
        "premise: the second entry also has durable membership"
    );
    assert_eq!(
        harness.store.cached_sessions(local).await.unwrap().len(),
        1,
        "premise: the first entry retains its own durable membership"
    );
    for (host, title) in [(local, "cached entry"), (remote, "second cached entry")] {
        let (status, body) = post_text(
            &harness,
            &harness.session_uri(host, "/api/sessions/same-suffix/rename"),
            serde_json::json!({"title": "rename"}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        let body: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(body["id"], harness.session_ref(host, "same-suffix"));
        assert_eq!(body["title"], title);
    }
    cached.await.unwrap();
    live.await.unwrap();
}

/// Qualification treats every supervisor suffix as opaque, even when it
/// resembles a full reference itself. List and detail must qualify both
/// session-reference fields, the session's own and its checkout's origin
/// (R-E8PAW, R-MBYYR), with the reporting entry, without altering the
/// supervisor's own rows or the URI's encoded segment and query.
#[farhelm_testtrace::test]
async fn session_views_qualify_prefix_looking_suffixes_and_related_references() {
    const BARE: &str = "22222222-2222-4222-8222-222222222222:x";
    let mut info = rest_harness::session(BARE, 100);
    info.working_copy = Some(farhelm_proto::WorkingCopyInfo {
        id: "working-copy".to_string(),
        repo: farhelm_proto::GithubRepo {
            owner: "acme".to_string(),
            name: "repo".to_string(),
        },
        canonical_path: "/work/repo".to_string(),
        origin_session_id: BARE.to_string(),
    });
    let harness = rest_harness::helm_listing(vec![info]).await;
    let local = rest_harness::local_id(&harness.store).await;
    let encoded_uri = "/api/sessions/22222222-2222-4222-8222-222222222222%3Ax?unused=kept%3Ayes";
    let uri = harness.local_session_uri(encoded_uri);
    assert!(uri.ends_with("22222222-2222-4222-8222-222222222222%3Ax?unused=kept%3Ayes"));
    let (status, detail) = get_json(&harness, &uri).await;
    assert_eq!(status, axum::http::StatusCode::OK, "{detail}");
    let (status, listing) = get_json(&harness, "/api/sessions").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    for row in [&detail, &listing["sessions"][0]] {
        assert_eq!(row["id"], harness.session_ref(local, BARE));
        assert_eq!(
            row["working_copy"]["origin_session_id"],
            harness.session_ref(local, BARE)
        );
        assert!(
            row.get("entry_uuid").is_none(),
            "private provenance is not an extra HTTP field"
        );
    }
    let cached = harness.store.cached_sessions(local).await.unwrap();
    assert_eq!(
        cached[0].id, BARE,
        "public projection must not rewrite supervisor cache rows"
    );
}

/// Re-adding the same SSH destination creates a fresh entry. A full
/// reference captured before removal must fail without dispatching to that
/// new entry, even when it reports the identical bare session suffix.
#[farhelm_testtrace::test]
async fn removed_entry_reference_never_dispatches_to_its_replacement() {
    use crate::rest_harness::FakeSupervisor;
    use farhelm_proto::ControlMsg;

    let (builder, old) = rest_harness::FleetBuilder::new()
        .await
        .ssh(
            "user@readded",
            rest_harness::HostScript {
                identity: Some("old-install".to_string()),
                sessions: vec![rest_harness::session("same-suffix", 100)],
                ..Default::default()
            },
        )
        .await;
    let harness = builder.start().await;
    harness.await_refreshed(old).await;
    let stale_uri = harness.session_uri(old, "/api/sessions/same-suffix/stop");
    let stale_reference = harness.session_ref(old, "same-suffix");
    harness.store.remove_ssh_host(old).await.unwrap();
    harness.manager.sync_registry().await.unwrap();
    assert!(
        harness.manager.status(old).is_none(),
        "the old actor must be gone before re-adding"
    );

    let new = harness
        .store
        .add_ssh_host("user@readded", None, None)
        .await
        .unwrap();
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let (old_checked, permit_live_request) = tokio::sync::oneshot::channel();
    let peer = tokio::spawn(async move {
        let mut peer = FakeSupervisor::accept(peer).await;
        tokio::select! {
            request = peer.recv() => panic!("the stale reference reached the replacement: {request:?}"),
            permit = permit_live_request => permit.expect("the stale request must finish first"),
        }
        let request = peer.recv().await;
        let ControlMsg::StopSession {
            req_id, session_id, ..
        } = request
        else {
            panic!("expected StopSession, got {request:?}");
        };
        assert_eq!(session_id, "same-suffix");
        peer.send(&ControlMsg::SessionStopped {
            agent_instance: None,
            req_id,
            notice: None,
        })
        .await;
    });
    harness.fleet.edit(new, |script| {
        script.identity = Some("new-install".to_string());
        script.sessions = vec![rest_harness::session("same-suffix", 200)];
        script.peer = Some(client);
    });
    harness.manager.sync_registry().await.unwrap();
    harness.await_refreshed(new).await;
    assert_ne!(stale_reference, harness.session_ref(new, "same-suffix"));
    assert!(harness.manager.status(new).unwrap().client.is_some());
    let (status, body) = post_text(&harness, &stale_uri, serde_json::json!({})).await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND, "{body}");
    old_checked
        .send(())
        .expect("the replacement peer is still waiting for its own request");
    let (status, body) = post_text(
        &harness,
        &harness.session_uri(new, "/api/sessions/same-suffix/stop"),
        serde_json::json!({}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    peer.await.unwrap();
}

/// Every mutation returns the same public reference shape as list and detail:
/// two fields are qualified, the session's own ID and its checkout's origin
/// (R-E8PAW, R-MBYYR).
/// A response may carry working-copy provenance even when the
/// request does not, so qualifying only the addressed ID would leave stale
/// bare references in otherwise successful create, rename, restart or replace
/// replies. The scripted wire remains bare throughout all four operations.
#[farhelm_testtrace::test]
async fn mutation_replies_qualify_all_session_reference_fields() {
    use crate::rest_harness::FakeSupervisor;
    use farhelm_proto::ControlMsg;

    let mut source = rest_harness::session("reply-source", 100);
    source.working_copy = Some(farhelm_proto::WorkingCopyInfo {
        id: "working-copy".to_string(),
        repo: farhelm_proto::GithubRepo {
            owner: "acme".to_string(),
            name: "repo".to_string(),
        },
        canonical_path: "/work/repo".to_string(),
        origin_session_id: "reply-origin".to_string(),
    });
    let reply_source = source.clone();
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let peer = tokio::spawn(async move {
        let mut peer = FakeSupervisor::accept(peer).await;
        for operation in ["create", "rename", "restart", "replace", "delete"] {
            let request = peer.recv().await;
            let mut session = reply_source.clone();
            let reply = match (operation, request) {
                ("create", ControlMsg::CreateSession { req_id, .. }) => {
                    session.id = "reply-created".to_string();
                    ControlMsg::SessionCreated { req_id, session }
                }
                (
                    "rename",
                    ControlMsg::RenameSession {
                        req_id, session_id, ..
                    },
                ) => {
                    assert_eq!(session_id, "reply-source");
                    ControlMsg::SessionRenamed { req_id, session }
                }
                (
                    "restart",
                    ControlMsg::RestartSession {
                        req_id, session_id, ..
                    },
                ) => {
                    assert_eq!(session_id, "reply-source");
                    ControlMsg::SessionRestarted { req_id, session }
                }
                ("replace", ControlMsg::CreateSession { req_id, .. }) => {
                    session.id = "reply-replacement".to_string();
                    ControlMsg::SessionCreated { req_id, session }
                }
                (
                    "delete",
                    ControlMsg::DeleteSession {
                        req_id, session_id, ..
                    },
                ) => {
                    assert_eq!(session_id, "reply-source");
                    ControlMsg::SessionDeleted {
                        notice_paths: Vec::new(),
                        req_id,
                        archived: false,
                        notice: None,
                    }
                }
                (operation, request) => panic!("expected {operation}, got {request:?}"),
            };
            peer.send(&reply).await;
        }
    });
    let harness = rest_harness::spliced_helm_listing(client, vec![source]).await;
    for (uri, request, expected_id) in [
        (
            "/api/sessions".to_string(),
            serde_json::json!({"cwd": "/work", "command": {"command": "agent", "yolo": false}}),
            "reply-created",
        ),
        (
            harness.local_session_uri("/api/sessions/reply-source/rename"),
            serde_json::json!({"title": "renamed"}),
            "reply-source",
        ),
        (
            harness.local_session_uri("/api/sessions/reply-source/restart"),
            serde_json::json!({}),
            "reply-source",
        ),
        (
            harness.local_session_uri("/api/sessions/reply-source/replace"),
            serde_json::json!({}),
            "reply-replacement",
        ),
    ] {
        let (status, body) = post_text(&harness, &uri, request).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{uri}: {body}");
        let body: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(body["id"], harness.local_session_ref(expected_id));
        assert_eq!(
            body["working_copy"]["origin_session_id"],
            harness.local_session_ref("reply-origin")
        );
    }
    peer.await.unwrap();
}

/// A historical selection is still decodable, but every new-work admission must
/// recognize it before a create or destructive replacement is dispatched.
fn retired_container_source() -> farhelm_proto::SessionInfo {
    let selection=serde_json::from_value(serde_json::json!({"harness":"codex","model":null,"effort":null,"permissions":null,"container":{"engine":"podman","image_file":"legacy.tar","api_proxy_port":43210}})).unwrap();
    farhelm_proto::SessionInfo {
        launch: farhelm_proto::SessionLaunch::Agent {
            custom_reporting: None,
            selection,
            start: vec!["codex".into(), "{farhelm_args}".into()],
            resume: None,
        },
        ..rest_harness::session("sess-1", 1_700_000_000)
    }
}

/// A client bypassing the deleted switch cannot recreate the old model, even
/// through managed-checkout admission before ordinary launch compilation runs.
#[farhelm_testtrace::test]
async fn retired_container_create_refuses_before_target_routing() {
    let harness = rest_harness::idle_helm().await;
    let source = retired_container_source();
    let selection = source.launch.agent_selection().unwrap();
    for checkout in [None, Some(serde_json::json!({"repo":"acme/project"}))] {
        let mut body = serde_json::json!({"cwd":"~","launch":selection});
        if let Some(checkout) = checkout {
            body["github_checkout"] = checkout;
        }
        let (status, text) = post_text(&harness, "/api/sessions", body).await;
        assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{text}");
        assert!(text.contains("Delete only"), "{text}");
    }
}

/// Plain and edited Replace must inspect the source's stored launch before any
/// create or delete reaches its host. The edited body repeats the source's own folder,
/// so the retired-launch refusal is the only rule that can answer it.
#[farhelm_testtrace::test]
async fn retired_container_plain_and_custom_replace_dispatch_no_create_or_delete() {
    assert_eq!(
        retired_container_source().cwd,
        "/sess-1",
        "fixture premise: the source's folder"
    );
    for body in [
        serde_json::json!({}),
        serde_json::json!({"with":{"cwd":"/sess-1","command":{"command":"echo replacement","yolo":false}}}),
    ] {
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let (harness, local) =
            spliced_replace_harness(client, vec![retired_container_source()]).await;
        let (observe, responder) = silent_supervisor(peer);
        harness.await_refreshed(local).await;
        let (status, text) = post_text(
            &harness,
            &harness.local_session_uri("/api/sessions/sess-1/replace"),
            body,
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{text}");
        assert!(text.contains("Delete only"), "{text}");
        observe
            .send(())
            .expect("observe no dispatched work after refusal");
        responder.await.unwrap();
    }
}

/// A retired row refuses every viewer write, but not a switch to it: its
/// terminal cannot be opened and it cannot be stopped, so switching is the one
/// way left to clear a blocked mark its agent left, short of deleting it.
/// Pinned so a later "retired rows refuse everything" sweep does not take that
/// away. Specified: on a blocked retired row, a `switch` answers 200, clears the
/// mark, and dispatches nothing to the connected (silent) supervisor.
#[farhelm_testtrace::test]
async fn a_switch_clears_a_retired_rows_blocked_mark() {
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client, vec![retired_container_source()]).await;
    let (observe, responder) = silent_supervisor(peer);
    harness.await_refreshed(local).await;
    let key = store::SessionKey::new(local, "sess-1");
    assert!(
        harness
            .store
            .mark_blocked(&key)
            .await
            .unwrap()
            .newly_blocked,
        "fixture premise: the retired row is blocked"
    );
    let (status, body) = post_text(
        &harness,
        &harness.local_session_uri("/api/sessions/sess-1/attention"),
        serde_json::json!({"kind": "switch"}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "{body}");
    assert!(
        harness
            .store
            .blocked_sessions(std::slice::from_ref(&key))
            .await
            .unwrap()
            .is_empty(),
        "the switch clears the retired row's mark"
    );
    observe
        .send(())
        .expect("peer remains alive through the switch");
    responder.await.unwrap();
}

/// A known retired row keeps no mutation or terminal convenience through raw
/// HTTP calls. The connected peer remains alive while the cache fence refuses,
/// so these errors cannot hide a command dispatched behind the local refusal.
#[farhelm_testtrace::test]
async fn retired_container_http_mutations_dispatch_nothing() {
    use tower::ServiceExt;
    let (client, peer) = tokio::io::duplex(64 * 1024);
    let (harness, local) = spliced_replace_harness(client, vec![retired_container_source()]).await;
    let (observe, responder) = silent_supervisor(peer);
    harness.await_refreshed(local).await;
    for (method, suffix, body) in [
        ("POST", "/stop", serde_json::json!({})),
        ("POST", "/restart", serde_json::json!({})),
        ("POST", "/rename", serde_json::json!({"title":"changed"})),
        ("POST", "/tabs", serde_json::json!({})),
        ("PUT", "/seen", serde_json::json!({"seen_activity_at":1})),
        ("PUT", "/pin", serde_json::json!({"pinned":true})),
        (
            "PUT",
            "/notifications/read",
            serde_json::json!({"through":1}),
        ),
        (
            "PUT",
            "/notifications/cleared",
            serde_json::json!({"through":1}),
        ),
    ] {
        let uri = harness.local_session_uri(&format!("/api/sessions/sess-1{suffix}"));
        let response = harness
            .router()
            .oneshot(
                axum::http::Request::builder()
                    .method(method)
                    .uri(uri)
                    .header("host", "127.0.0.1:7433")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::BAD_REQUEST,
            "{method} {suffix}"
        );
        let bytes = axum::body::to_bytes(response.into_body(), 16 * 1024)
            .await
            .unwrap();
        assert!(
            String::from_utf8_lossy(&bytes).contains("Delete only"),
            "{method} {suffix}: {bytes:?}"
        );
    }
    observe
        .send(())
        .expect("peer remains alive through the last refusal");
    responder.await.unwrap();
}

/// The GUI builds its create, environment create, Restart and Replace bodies
/// from the shared client types in `farhelm_proto::session_requests`, while
/// the helm decodes them into its own request types. These tests are the only thing holding
/// the two together: a field renamed, retyped or dropped on either side makes
/// a serialized client body decode differently (or not at all) here, instead
/// of a launcher silently losing a choice in the running app.
mod client_bodies {
    use super::super::{
        CreateReq, InspectResumeGoalReq, ReplaceReq, RestartReq, check_goal_consent,
    };
    use farhelm_proto::session_requests::{
        CreateSessionBody, ReplaceSessionBody, RestartSessionBody,
    };
    use farhelm_proto::{
        AcceptedGithubPreview, CheckoutPreviewBinding, CommandLaunch, GithubCheckoutRequest,
        InspectResumeGoalBody, LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection,
        ResumeGoal, ResumeGoalConsent, ResumeGoalInspection, SessionLaunch,
    };

    /// An agent launch with every choice the launcher can set, so a field the
    /// helm stopped reading shows up as a lost value.
    fn selection() -> LaunchSelection {
        LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: Some("gpt-6-luna".into()),
            effort: Some(LaunchEffort::High.into()),
            permissions: Some(LaunchPermission::Custom),
            guarded_reviewer: None,
            permission_flags: Some(vec!["--sandbox".into(), "danger full".into()]),
            workspace_trust: None,
            wrapper_prefix: Some(vec!["nice".into(), "-n".into(), "5".into()]),
            container: None,
        }
    }

    fn command() -> CommandLaunch {
        CommandLaunch {
            custom_agent: None,
            command: "claude {farhelm_args}".into(),
            yolo: true,
            agent: Some(LaunchHarness::Claude),
            resume: Some("claude --resume {conversation} {farhelm_args}".into()),
        }
    }

    /// Build a stored launch directly. Checking an existing inspection
    /// must work independently of what the launcher currently offers.
    fn inspection() -> ResumeGoalInspection {
        let launch = SessionLaunch::Agent {
            selection: LaunchSelection {
                harness: LaunchHarness::CodexDirect,
                permissions: Some(LaunchPermission::Guarded),
                permission_flags: None,
                wrapper_prefix: None,
                ..selection()
            },
            start: ["codex", "--no-daemon", "app-server", "--listen", "stdio://"]
                .map(String::from)
                .to_vec(),
            resume: None,
            custom_reporting: None,
        };
        ResumeGoalInspection {
            host: 7,
            incarnation: 42,
            entry_uuid: "entry".into(),
            identity: Some("install-1".into()),
            inspection: ResumeGoalConsent {
                thread_id: "0123-abcd".into(),
                goal: ResumeGoal::Active([13; 32]),
                launch,
                expected_launch: None,
            },
        }
    }

    /// A goal answer authorizes one destination and launch. Even another
    /// entry with the same installation and conversation needs its own answer.
    #[test]
    fn a_goal_answer_cannot_follow_a_retarget_or_an_edit() {
        let answer = inspection();
        let claim = crate::manager::SessionClaim {
            host: answer.host,
            is_session_owned: false,
            entry_uuid: answer.entry_uuid.clone(),
            incarnation: answer.incarnation,
            identity: answer.identity.clone(),
        };
        let launch = &answer.inspection.launch;
        let target = farhelm_proto::NamedConversationStart {
            conversation: answer.inspection.thread_id.clone(),
            argv: launch.start_argv().unwrap(),
        };
        let check =
            |answer| check_goal_consent(&claim, answer, None, Some(launch), Some(&target), false);
        assert_eq!(
            check(Some(answer.clone())).unwrap().as_ref(),
            Some(&answer.inspection)
        );
        assert!(check(None).is_err());
        assert!(
            check_goal_consent(&claim, None, None, Some(launch), None, false)
                .unwrap()
                .is_none()
        );
        for change in [
            (|a: &mut ResumeGoalInspection| a.host += 1) as fn(&mut ResumeGoalInspection),
            |a| a.incarnation += 1,
            |a| a.entry_uuid.push('2'),
            |a| a.identity = None,
            |a| a.inspection.thread_id.push('2'),
            |a| a.inspection.launch = SessionLaunch::plain_command("other"),
            |a| a.inspection.expected_launch = Some(a.inspection.launch.clone()),
        ] {
            let mut changed = answer.clone();
            change(&mut changed);
            assert!(check(Some(changed)).is_err());
        }
        let mut restart = answer.clone();
        restart.inspection.expected_launch = Some(launch.clone());
        assert_eq!(
            check_goal_consent(
                &claim,
                Some(restart.clone()),
                Some(launch),
                None,
                None,
                true
            )
            .unwrap(),
            Some(restart.inspection.clone()),
        );
        let other = SessionLaunch::plain_command("other");
        assert!(check_goal_consent(&claim, Some(restart), Some(&other), None, None, true).is_err());
    }

    /// Exercise the actual read RPC. The batch may submit an inactive
    /// observation for rechecking, but neither uncertainty nor an active
    /// goal allows a restart without an individual decision.
    #[farhelm_testtrace::test]
    async fn a_bulk_restart_needs_a_positive_inactive_reading() {
        use farhelm_proto::ControlMsg;
        let (client, peer) = tokio::io::duplex(64 * 1024);
        let (read, write) = tokio::io::split(client);
        let (client, mut peer) = tokio::join!(
            crate::SupervisorClient::start(read, write),
            crate::rest_harness::FakeSupervisor::accept(peer),
        );
        let client = client.unwrap();
        let claim = crate::manager::SessionClaim {
            host: 2,
            is_session_owned: false,
            entry_uuid: "second".into(),
            incarnation: 81,
            identity: Some("second-install".into()),
        };
        for goal in [
            ResumeGoal::Active([1; 32]),
            ResumeGoal::Unknown,
            ResumeGoal::Inactive,
        ] {
            let mut observed = inspection().inspection;
            observed.expected_launch = Some(observed.launch.clone());
            let requires_consent = !matches!(goal, ResumeGoal::Inactive);
            observed.goal = goal;
            let (result, ()) = tokio::join!(
                super::super::inspect_bulk_restart(&claim, &client, "session"),
                async {
                    let ControlMsg::InspectResumeGoal {
                        req_id,
                        session_id: Some(id),
                        cwd: None,
                        named_start: None,
                        with: None,
                        use_authorized_launch: false,
                    } = peer.recv().await
                    else {
                        panic!("expected a read of the session's own conversation")
                    };
                    assert_eq!(id, "session");
                    peer.send(&ControlMsg::ResumeGoalInspected {
                        req_id,
                        inspection: observed.clone(),
                    })
                    .await;
                }
            );
            if requires_consent {
                assert!(
                    result
                        .unwrap_err()
                        .to_string()
                        .contains("Use Restart on this session alone")
                );
            } else {
                let answer = result.unwrap();
                assert_eq!(answer.host, claim.host);
                assert_eq!(answer.entry_uuid, claim.entry_uuid);
                assert_eq!(answer.incarnation, claim.incarnation);
                assert_eq!(answer.identity, claim.identity);
                assert_eq!(answer.inspection, observed);
            }
        }
    }

    /// A create with every field set to a value other than its default, so a
    /// field dropped on either side shows up as a lost value. Not a launch the
    /// helm would accept as a whole (a command launch refuses a prompt and a
    /// conversation selector): this checks decoding, not validation.
    fn create(
        launch: Option<LaunchSelection>,
        command: Option<CommandLaunch>,
    ) -> CreateSessionBody {
        CreateSessionBody {
            expected_cwd: Some("/checkouts/repo-2".into()),
            goal_consent: Some(Box::new(inspection())),
            host: Some(7),
            expected_incarnation: Some(42),
            cwd: "/checkouts/repo-2".into(),
            title: Some("named".into()),
            launch,
            command,
            prompt: Some("first\nmessage".into()),
            conversation: Some("0123-abcd".into()),
            confirm_yolo: true,
            github_checkout: Some(GithubCheckoutRequest {
                repo: "owner/repo".into(),
                title: Some("repo-2".into()),
                preview: Some(AcceptedGithubPreview {
                    binding: CheckoutPreviewBinding {
                        canonical_root: "/checkouts".into(),
                        basename: "repo-2".into(),
                        cwd: "/checkouts/repo-2".into(),
                        config_revision: 3,
                    },
                    host: "7".into(),
                    incarnation: 42,
                    installation_identity: "install-1".into(),
                }),
            }),
        }
    }

    /// Decode a client body as the helm's route would: through its JSON.
    fn decode<T: serde::de::DeserializeOwned>(body: &impl serde::Serialize) -> T {
        serde_json::from_value(serde_json::to_value(body).expect("a client body serializes"))
            .expect("the helm decodes the client's body")
    }

    /// Every field of a create body arrives with its value, and nothing the
    /// GUI never sends (a launch request key, a terminal size) is invented.
    /// Destructured without `..`, so a field added to the client body does not
    /// compile until it is checked here.
    fn assert_create_decodes(body: &CreateSessionBody, req: &CreateReq) {
        let CreateSessionBody {
            expected_cwd,
            goal_consent,
            host,
            expected_incarnation,
            cwd,
            title,
            launch,
            command,
            prompt,
            conversation,
            confirm_yolo,
            github_checkout,
        } = body;
        assert_eq!(req.goal_consent.as_ref(), goal_consent.as_deref());
        assert_eq!(&req.host, host);
        assert_eq!(&req.expected_incarnation, expected_incarnation);
        assert_eq!(&req.cwd, cwd);
        assert_eq!(&req.expected_cwd, expected_cwd);
        assert_eq!(&req.title, title);
        assert_eq!(&req.launch, launch);
        assert_eq!(&req.command, command);
        assert_eq!(&req.prompt, prompt);
        assert_eq!(&req.conversation, conversation);
        assert_eq!(&req.confirm_yolo, confirm_yolo);
        assert_eq!(&req.github_checkout, github_checkout);
        assert_eq!(req.intent_key, None, "the GUI sends no launch request key");
        assert_eq!(
            (req.cols, req.rows),
            (super::super::default_cols(), super::super::default_rows()),
            "the GUI sends no terminal size"
        );
        assert!(req.retired.refusal().is_none());
    }

    /// `POST /api/sessions`: an agent launch's body and a command launch's
    /// body each decode into `CreateReq` with every value intact. Goal
    /// inspection must read the same choices as the create itself.
    #[test]
    fn a_create_body_decodes_into_the_helms_create_request() {
        for body in [
            create(Some(selection()), None),
            create(None, Some(command())),
        ] {
            let req: CreateReq = decode(&body);
            assert_create_decodes(&body, &req);
            let InspectResumeGoalReq::Create { request } =
                decode(&InspectResumeGoalBody::Create { request: &body })
            else {
                panic!("a create must inspect its own request")
            };
            assert_create_decodes(&body, &request);
        }
    }

    /// `POST /api/environment-sessions`: the launcher's create in a new
    /// environment decodes into the helm's `EnvironmentCreateRequest` with
    /// every value intact, its inner create included, at either kind of
    /// place. Why: the helm's type is private and refuses unknown fields, so a
    /// field renamed on one side would refuse every environment launch, or
    /// lose the user's answer to the billed-sandbox question, with nothing
    /// else to notice. Destructured without `..`, so a field added to the
    /// client body fails to compile here until it is checked.
    #[test]
    fn an_environment_create_body_decodes_into_the_helms_request() {
        use super::super::sandbox::EnvironmentCreateRequest;
        use farhelm_proto::launcher::TemplateNameKind;
        use farhelm_proto::recipes::RecipeSize;
        use farhelm_proto::session_requests::EnvironmentCreateBody;
        for (place, confirmed_size, name_kind) in [
            (
                farhelm_proto::Place::TensorlakeAccount,
                Some(RecipeSize {
                    cpus: 2,
                    memory_gb: 4,
                    disk_gb: 20,
                }),
                Some(TemplateNameKind::Fixed),
            ),
            (farhelm_proto::Place::PodmanHost(4), None, None),
        ] {
            let body = EnvironmentCreateBody {
                recipe: "rust".into(),
                place,
                confirmed: confirmed_size.is_some(),
                confirmed_size,
                confirmed_scope: confirmed_size.map(|size| {
                    farhelm_proto::environment::CreationScope::new(
                        "rust",
                        place,
                        farhelm_proto::environment::CreationOwnership::Session,
                        Some(size),
                    )
                }),
                name_kind,
                request: create(None, Some(command())),
            };
            assert_eq!(
                serde_json::to_value(&body)
                    .unwrap()
                    .get("confirmed_size")
                    .is_some(),
                confirmed_size.is_some(),
                "a confirmed body names its size and an unconfirmed one leaves it out"
            );
            let req: EnvironmentCreateRequest = decode(&body);
            let EnvironmentCreateBody {
                recipe,
                place,
                confirmed,
                confirmed_size,
                confirmed_scope,
                name_kind,
                request,
            } = &body;
            assert_eq!(&req.recipe, recipe);
            assert_eq!(&req.place, place);
            assert_eq!(&req.confirmed, confirmed);
            assert_eq!(&req.confirmed_size, confirmed_size);
            assert_eq!(&req.confirmed_scope, confirmed_scope);
            assert_eq!(&req.name_kind, name_kind);
            assert_create_decodes(request, &req.request);
        }
    }

    /// `POST /api/sessions/{id}/restart`: Restart with an agent launch's
    /// choices, and with a command launch's edits, decode into `RestartReq`.
    /// The inspection must keep the session reference beside those edits.
    #[test]
    fn a_restart_body_decodes_into_the_helms_restart_request() {
        for (with, with_command) in [(Some(selection()), None), (None, Some(command()))] {
            let body = RestartSessionBody {
                expected_agent_instance: Some("second".into()),
                goal_consent: Some(Box::new(inspection())),
                bulk: false,
                expected_incarnation: Some(14),
                conversation: Some("0123-abcd".into()),
                stop_if_running: true,
                with,
                with_command,
                confirm_yolo: true,
            };
            let req: RestartReq = decode(&body);
            let InspectResumeGoalReq::Restart {
                session_id,
                request,
            } = decode(&InspectResumeGoalBody::Restart {
                session_id: "entry/session",
                request: &body,
            })
            else {
                panic!("a restart must inspect the session it targets")
            };
            assert_eq!(session_id, "entry/session");
            assert_eq!(request.conversation, req.conversation);
            assert_eq!(request.with, req.with);
            assert_eq!(request.with_command, req.with_command);
            // Without `..`, so a new client field must be checked here.
            let RestartSessionBody {
                expected_agent_instance,
                goal_consent,
                bulk,
                expected_incarnation,
                conversation,
                stop_if_running,
                with,
                with_command,
                confirm_yolo,
            } = body;
            assert_eq!(req.expected_agent_instance, expected_agent_instance);
            assert_eq!(req.goal_consent.as_ref(), goal_consent.as_deref());
            assert_eq!(req.bulk, bulk);
            assert_eq!(req.expected_incarnation, expected_incarnation);
            assert_eq!(req.conversation, conversation);
            assert_eq!(req.stop_if_running, stop_if_running);
            assert_eq!(req.with, with);
            assert_eq!(req.with_command, with_command);
            assert_eq!(req.confirm_yolo, confirm_yolo);
        }
    }

    /// A plain Restart sends consent and whether the marked bar initiated it.
    /// Neither choice may turn it into Restart with or a named conversation.
    #[test]
    fn a_plain_restart_body_decodes_with_only_its_consent() {
        for (stop_if_running, bulk) in [(false, false), (true, false), (false, true)] {
            let body = RestartSessionBody {
                expected_agent_instance: None,
                goal_consent: None,
                bulk,
                expected_incarnation: None,
                conversation: None,
                stop_if_running,
                with: None,
                with_command: None,
                confirm_yolo: false,
            };
            let req: RestartReq = decode(&body);
            assert_eq!(req.bulk, bulk);
            assert_eq!(req.expected_incarnation, None);
            assert_eq!(req.conversation, None);
            assert_eq!(req.stop_if_running, stop_if_running);
            assert_eq!(req.with, None);
            assert_eq!(req.with_command, None);
            assert!(!req.confirm_yolo);
        }
    }

    /// Both Replace and Replace with must preserve the source guard
    /// when the helm decodes the GUI's request. Losing a flag here could
    /// silently authorize stopping more than the user saw.
    #[test]
    fn a_replace_body_decodes_into_the_helms_replace_request() {
        use farhelm_proto::DeleteGuard;
        for (with, guard) in [
            (None, DeleteGuard::NothingAlive),
            (
                Some(create(Some(selection()), None)),
                DeleteGuard::AgentEnded,
            ),
            (Some(create(Some(selection()), None)), DeleteGuard::NoTabs),
            (
                Some(create(Some(selection()), None)),
                DeleteGuard::FailedRun {
                    run: farhelm_proto::FailedRun::Id([1; 16]),
                    refuse_if_tabs_open: true,
                },
            ),
        ] {
            let body = ReplaceSessionBody {
                expected_agent_instance: Some("second".into()),
                bulk: true,
                confirm_yolo: true,
                with,
                settings_from_source: true,
                only_if_nothing_alive: guard.only_if_nothing_alive(),
                only_if_agent_ended: guard.only_if_agent_ended(),
                refuse_if_tabs_open: guard.refuse_if_tabs_open(),
                failed_run: guard.failed_run(),
                expected_launch: Some(super::yolo_command("wrapped-agent {farhelm_args}")),
            };
            let req: ReplaceReq = decode(&body);
            // Without `..`, so a new client field must be checked here.
            let ReplaceSessionBody {
                expected_agent_instance,
                bulk,
                confirm_yolo,
                with,
                settings_from_source,
                only_if_nothing_alive,
                only_if_agent_ended,
                refuse_if_tabs_open,
                failed_run,
                expected_launch,
            } = &body;
            assert_eq!(&req.expected_agent_instance, expected_agent_instance);
            assert_eq!(&req.bulk, bulk);
            assert_eq!(&req.expected_launch, expected_launch);
            assert_eq!(&req.confirm_yolo, confirm_yolo);
            assert_eq!(&req.settings_from_source, settings_from_source);
            assert_eq!(&req.only_if_nothing_alive, only_if_nothing_alive);
            assert_eq!(&req.only_if_agent_ended, only_if_agent_ended);
            assert_eq!(&req.refuse_if_tabs_open, refuse_if_tabs_open);
            assert_eq!(&req.failed_run, failed_run);
            assert_eq!(
                super::super::delete_guard(
                    req.only_if_nothing_alive,
                    req.only_if_agent_ended,
                    req.refuse_if_tabs_open,
                    req.failed_run,
                )
                .unwrap(),
                guard
            );
            assert_eq!(req.intent_key, None, "the GUI sends no launch request key");
            match (with, &req.with) {
                (None, None) => {}
                (Some(body), Some(req)) => assert_create_decodes(body, req),
                (body, req) => panic!(
                    "Replace with's create was lost: {body:?} -> {}",
                    req.is_some()
                ),
            }
        }
    }

    /// `GET /api/launch-history`: the helm's reply decodes into the client's `LaunchHistoryReply` with every value
    /// intact, a launch into a disposable environment and a managed checkout included, and an ordinary launch whose
    /// helm entry leaves out its environment target. Why: the launcher's recent folders, recent setups and stale-preview
    /// check all read this reply, and a field renamed on one side would quietly empty them. Destructured without `..`,
    /// so a field added on either side fails to compile here until it is checked.
    #[test]
    fn a_launch_history_reply_decodes_on_the_client() {
        use super::super::LaunchHistoryBody;
        use farhelm_proto::session_requests::{
            FolderHistoryEntry, LaunchHistoryEntry, LaunchHistoryReply,
        };
        let selection = LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: LaunchHarness::Codex,
            model: Some("gpt-5".into()),
            effort: None,
            permissions: Some(LaunchPermission::Guarded),
            wrapper_prefix: Some(vec!["with-env".into()]),
            container: None,
            workspace_trust: None,
        };
        let environment = farhelm_proto::LaunchTarget::Environment {
            recipe: "rust".into(),
            place: farhelm_proto::Place::PodmanHost(4),
        };
        let repo = farhelm_proto::GithubRepo {
            owner: "acme".into(),
            name: "bar".into(),
        };
        let reply = LaunchHistoryBody {
            launches: vec![
                super::store::LaunchHistoryEntry {
                    host: 7,
                    target: Some(environment.clone()),
                    github_repo: Some(repo.clone()),
                    canonical_cwd: Some("/home/user".into()),
                    cwd: "~".into(),
                    selection: selection.clone(),
                    created_at: 1_700_000_000,
                    creation_seq: Some(12),
                },
                super::store::LaunchHistoryEntry {
                    host: 7,
                    target: None,
                    github_repo: None,
                    canonical_cwd: None,
                    cwd: "~/src".into(),
                    selection: selection.clone(),
                    created_at: 1_600_000_000,
                    creation_seq: None,
                },
            ],
            folders: vec![super::store::FolderHistoryEntry {
                host: 7,
                canonical_cwd: "/home/user/src".into(),
                canonical_proven: true,
                display_cwd: "~/src".into(),
                created_at: 1_600_000_000,
                creation_seq: Some(3),
            }],
            checkout_config_revision: 5,
            needs_checkout_root: true,
        };
        let LaunchHistoryReply {
            launches,
            folders,
            checkout_config_revision,
            needs_checkout_root,
        } = decode(&reply);
        assert!(needs_checkout_root);
        assert_eq!(checkout_config_revision, 5);
        let [first, second] = &launches[..] else {
            panic!("two launches, not {}", launches.len());
        };
        let LaunchHistoryEntry {
            host,
            target,
            github_repo,
            canonical_cwd,
            cwd,
            selection: chosen,
            created_at,
            creation_seq,
        } = first;
        assert_eq!(
            (
                *host,
                target,
                github_repo,
                canonical_cwd.as_deref(),
                cwd.as_str()
            ),
            (7, &Some(environment), &Some(repo), Some("/home/user"), "~")
        );
        assert_eq!(
            (chosen, *created_at, *creation_seq),
            (&selection, 1_700_000_000, Some(12))
        );
        assert_eq!(
            (
                &second.target,
                &second.github_repo,
                &second.canonical_cwd,
                second.creation_seq
            ),
            (&None, &None, &None, None),
            "an ordinary launch's left-out fields decode as absent"
        );
        let [folder] = &folders[..] else {
            panic!("one folder, not {}", folders.len());
        };
        let FolderHistoryEntry {
            host,
            canonical_cwd,
            canonical_proven,
            display_cwd,
            created_at,
            creation_seq,
        } = folder;
        assert_eq!(
            (
                *host,
                canonical_cwd.as_str(),
                *canonical_proven,
                display_cwd.as_str()
            ),
            (7, "/home/user/src", true, "~/src")
        );
        assert_eq!((*created_at, *creation_seq), (1_600_000_000, Some(3)));
    }

    /// The folder check and Browse send the same request type. The helm
    /// must decode every field, including the choice of mode. An earlier
    /// picker can still use a listing with a warning and a newer one can
    /// read a listing from a helm that predates the warning.
    #[test]
    fn a_browse_body_and_its_reply_decode_on_the_other_side() {
        use super::super::BrowseDirectoryReq;
        use farhelm_proto::session_requests::{BrowseDirectoryBody, BrowseDirectoryReply};
        let body = BrowseDirectoryBody {
            host: 7,
            cwd: "~/src/project".into(),
            expected_incarnation: Some(3),
            membership_only: true,
        };
        let BrowseDirectoryReq {
            host,
            cwd,
            expected_incarnation,
            membership_only,
        } = decode(&body);
        assert_eq!(
            (host, cwd, expected_incarnation, membership_only),
            (7, body.cwd.clone(), Some(3), true)
        );
        #[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
        struct EarlierReply {
            cwd: String,
            parent: Option<String>,
            children: Vec<String>,
            truncated: bool,
        }
        let earlier = EarlierReply {
            cwd: "/home/user/src/project".into(),
            parent: Some("/home/user/src".into()),
            children: vec!["a".into(), "b".into()],
            truncated: true,
        };
        let mut reply: BrowseDirectoryReply = decode(&earlier);
        assert_eq!(reply.invalid_utf8, None);
        assert_eq!(
            serde_json::to_value(&reply).unwrap(),
            serde_json::to_value(&earlier).unwrap()
        );
        reply.invalid_utf8 = Some(farhelm_proto::InvalidFolderNames {
            count: 1,
            examples: vec!["src�".into()],
        });
        assert_eq!(decode::<EarlierReply>(&reply), earlier);
        assert_eq!(decode::<BrowseDirectoryReply>(&reply), reply);
    }

    /// The checkout preview's body must decode into the helm's `GithubCheckoutPreviewReq`: a repository or title lost on
    /// the way would preview, and so launch into, a different folder than the user named. Its reply is
    /// `AcceptedGithubPreview` on both sides already. Specified: host, connection, repository and title cross intact,
    /// and so does an unnamed checkout's empty title.
    #[test]
    fn a_checkout_preview_body_decodes_on_the_other_side() {
        use super::super::GithubCheckoutPreviewReq;
        use farhelm_proto::session_requests::GithubCheckoutPreviewBody;
        for title in [Some("Fix parser".to_owned()), Some(String::new()), None] {
            let body = GithubCheckoutPreviewBody {
                host: 7,
                expected_incarnation: Some(3),
                repo: "acme/bar".into(),
                title: title.clone(),
            };
            let GithubCheckoutPreviewReq {
                host,
                expected_incarnation,
                repo,
                title: decoded,
            } = decode(&body);
            assert_eq!(
                (host, expected_incarnation, repo, decoded),
                (7, Some(3), "acme/bar".to_owned(), title)
            );
        }
    }
}
