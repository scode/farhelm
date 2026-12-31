//! Exercise the actual add orchestrator with filesystem-controlled API and
//! backend fakes. No shell or live sandbox is used; ownership and step state
//! remain the production implementations.

use super::*;
use crate::provisioning::e2e::{E2ePayloads, E2eProvisioningBackend};
use crate::rest_harness::{FleetBuilder, Harness};
use crate::tensorlake::e2e::{E2eTensorlake, FakeModel};
use crate::tensorlake::prepared::{PreparedInstallFacts, PreparedSnapshot};
use farhelm_proto::tensorlake::{
    OrphanDiscovery, SaveSettings,
    recipes::{RecipeBase, RecipeSave},
};

/// Once an offer loses its host, point back to the actual recovery surface.
/// The user has no "probe" action to repeat.
#[farhelm_testtrace::test]
fn stale_sandbox_setup_points_back_to_hosts() {
    assert_eq!(
        stale_host_refusal().to_string(),
        "This Tensorlake host was removed or changed. Try again from Hosts."
    );
}

/// Answer the exact one-use setup offer. No saved preference is required.
fn answered(probe_id: String) -> AddRequest {
    AddRequest {
        probe_id,
        consent: Some(SetupConsent::Answered),
    }
}

/// Own all fake paths alongside the helm fixture. Supplying these explicitly
/// keeps concurrent tests isolated without changing process environment.
struct Fixture {
    harness: Harness,
    root: tempfile::TempDir,
    service: Arc<ProvisioningService>,
    tensorlake: Tensorlake,
}

/// Assemble a real provisioning service over the repository's two controlled
/// fakes. Ubuntu fixtures build on add; image fixtures start with a recorded
/// built snapshot so later setup tests still exercise preparation without an
/// unrelated package/agent build. Preparation uses the service's real installer
/// over the same explicit backend and payload fakes as ordinary host setup.
async fn fixture(build_on_add: bool) -> Fixture {
    let harness = FleetBuilder::new().await.start().await;
    let root = tempfile::tempdir().unwrap();
    let api_dir = root.path().join("api");
    let backend_dir = root.path().join("backend");
    for (path, marker) in [
        (&api_dir, "farhelm-e2e-tensorlake-v1\n"),
        (&backend_dir, "farhelm-e2e-provisioning-v1\n"),
    ] {
        std::fs::create_dir(path).unwrap();
        std::fs::write(path.join("ENABLED"), marker).unwrap();
        std::fs::write(path.join("config.json"), "{}").unwrap();
    }
    let api = Arc::new(E2eTensorlake::new(api_dir, root.path()).unwrap());
    let mut model = FakeModel::default();
    let existing_snapshot = (!build_on_add).then(|| model.plant_snapshot("earlierbuilder"));
    std::fs::write(
        root.path().join("api/state.json"),
        serde_json::to_vec(&model).unwrap(),
    )
    .unwrap();
    let tensorlake = Tensorlake::production(harness.store.clone(), root.path())
        .unwrap()
        .with_api(api.clone())
        .with_shell(api);
    harness
        .store
        .save_tensorlake_config(SaveSettings {
            api_key: Some("fixture-key".into()),
            ..Default::default()
        })
        .await
        .ok()
        .unwrap();
    let mut recipe: RecipeSave = crate::environment::recipes::tests_support::save();
    if !build_on_add {
        recipe.base = RecipeBase::TensorlakeImage {
            image: "example/systemd".into(),
        };
    }
    assert!(
        harness
            .store
            .create_tensorlake_recipe("test-recipe".into(), recipe)
            .await
            .unwrap()
            .is_ok()
    );
    if let Some(id) = existing_snapshot {
        harness
            .store
            .update_tensorlake_recipe_state("test-recipe", move |spec, state| {
                state.snapshot = Some(crate::tensorlake::build::BuiltSnapshot {
                    id,
                    base: spec.base.clone(),
                    disk_gb: spec.size.unwrap().disk_gb,
                    packages: spec.packages.clone(),
                    ..Default::default()
                });
            })
            .await
            .unwrap()
            .unwrap();
    }
    let service = ProvisioningService::injected(
        harness.store.clone(),
        Arc::clone(&harness.manager),
        Arc::new(E2eProvisioningBackend::new(backend_dir.clone(), root.path()).unwrap()),
        Arc::new(E2ePayloads(backend_dir.join("ENABLED"))),
        PlanLayout::production(root.path().to_path_buf()),
        "/fixture/farhelm".into(),
    );
    let tensorlake =
        tensorlake.with_preparer(service.snapshot_preparer(), service.credential_delivery());
    Fixture {
        harness,
        root,
        service,
        tensorlake,
    }
}

impl Fixture {
    /// Put the same injected backend and account behind the real user router.
    /// The ordinary Add tests keep their service-only composition; recipe launch
    /// additionally needs the resulting session and cleanup to use this account.
    /// The mutation registry must share the replacement account service so a
    /// failed launch cleans up through the same API that created its resource.
    async fn bind_session_launch(&mut self) {
        self.tensorlake.ensure_host_key().await.unwrap();
        let mut state = crate::AppState::with_provisioning(
            Arc::clone(&self.harness.manager),
            self.harness.store.clone(),
            Arc::clone(&self.service),
        );
        state.tensorlake = self.tensorlake.clone();
        state
            .manager
            .providers()
            .set_test_tensorlake(Arc::new(state.tensorlake.clone()));
        self.harness.state = Arc::new(state);
    }

    /// Exercise the environment-session route at the Tensorlake account, with
    /// ordinary command fields. A confirmed launch names the displayed size
    /// and scope. A skipped launch sends neither. An admitted launch answers 202 at
    /// once, whatever its owned task goes on to do.
    async fn session_launch(&self, confirmed: bool) -> axum::response::Response {
        let mut body = serde_json::json!({
            "recipe": "test-recipe", "confirmed": confirmed,
            "place": {"kind": "tensorlake_account"},
            "request": { "cwd": "~", "command": { "command": "true", "yolo": false } },
        });
        if confirmed {
            let size = self.recipe_size().await;
            body["confirmed_size"] = serde_json::json!(size);
            body["confirmed_scope"] = Self::session_scope(size);
        }
        self.session_launch_request(body).await
    }

    /// The stored size of the fixture's recipe, which a confirmed launch must
    /// name to show it was the size the user agreed to.
    async fn recipe_size(&self) -> farhelm_proto::recipes::RecipeSize {
        let (recipe, _) = self
            .harness
            .store
            .tensorlake_recipe_row("test-recipe")
            .await
            .unwrap()
            .expect("the fixture's recipe is stored");
        recipe.size.expect("the fixture's recipe has a size")
    }

    /// Capture what the launcher would have shown before a racing edit.
    /// Keep the JSON editable so negative cases can forge individual facts.
    fn session_scope(size: farhelm_proto::recipes::RecipeSize) -> serde_json::Value {
        serde_json::json!(farhelm_proto::environment::CreationScope::new(
            "test-recipe",
            farhelm_proto::Place::TensorlakeAccount,
            farhelm_proto::environment::CreationOwnership::Session,
            Some(size),
        ))
    }

    /// Check the saved provider policy before relying on it for a launch.
    async fn set_session_skip(&self, enabled: bool) {
        self.harness
            .store
            .save_tensorlake_config(SaveSettings {
                create_without_asking: Some(enabled),
                ..Default::default()
            })
            .await
            .ok()
            .unwrap();
        assert_eq!(
            self.tensorlake
                .settings()
                .await
                .unwrap()
                .create_without_asking,
            enabled
        );
    }

    /// Send `body` to `POST /api/environment-sessions` through the real
    /// router. Malformed launch cases go this way too: a service-only
    /// rejection would not establish that HTTP admission precedes billing.
    async fn session_launch_request(&self, body: serde_json::Value) -> axum::response::Response {
        use tower::ServiceExt as _;
        let request = axum::http::Request::builder()
            .method("POST")
            .uri("/api/environment-sessions")
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body.to_string()))
            .unwrap();
        tokio::time::timeout(
            Duration::from_secs(15),
            self.harness.router().oneshot(request),
        )
        .await
        .expect("the admission reply arrives before the held setup finishes")
        .unwrap()
    }

    /// Send the protected launch and return the run its 202 names. Once a
    /// launch is admitted that reply is all the route answers; the outcome
    /// arrives on the run ([`Self::launch_outcome`]).
    async fn admitted(&self, confirmed: bool) -> (HostId, String) {
        Self::accepted_run(self.session_launch(confirmed).await).await
    }

    /// Read the run identity an admitted launch's 202 names.
    async fn accepted_run(response: axum::response::Response) -> (HostId, String) {
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        assert_eq!(
            status,
            axum::http::StatusCode::ACCEPTED,
            "{}",
            String::from_utf8_lossy(&bytes)
        );
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let host = body["host_id"]
            .as_i64()
            .unwrap_or_else(|| panic!("the 202 names the launch's host: {body}"));
        let run = body["run_id"]
            .as_str()
            .unwrap_or_else(|| panic!("the 202 names the launch's run: {body}"));
        (host, run.to_owned())
    }

    /// The launch run's end as the pushed host progress lists it, which is
    /// where an accepted environment create's outcome lands, also after a
    /// failed launch's cleanup has removed its host
    /// ([`ProvisioningService::wait_for_run_end`]). A timeout reports the
    /// listing and the host's state.
    async fn launch_outcome(&self, host: HostId, run: &str) -> ProvisioningView {
        match self
            .service
            .wait_for_run_end(host, run, Duration::from_secs(15))
            .await
        {
            Some(view) => view,
            None => panic!(
                "launch run {run} never ended; listed {:?}; host state {:?}",
                self.service.runs().await.runs,
                self.harness.manager.state(host)
            ),
        }
    }

    /// `GET /api/sessions?host=<host>` through the real router, as the GUI
    /// reads a completed launch's session.
    async fn listed_sessions(&self, host: HostId) -> serde_json::Value {
        use tower::ServiceExt as _;
        let request = axum::http::Request::builder()
            .uri(format!("/api/sessions?host={host}"))
            .header("host", "127.0.0.1:7433")
            .body(axum::body::Body::empty())
            .unwrap();
        let response = self.harness.router().oneshot(request).await.unwrap();
        assert!(response.status().is_success(), "{}", response.status());
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    /// Obtain the same one-use offer the GUI would answer or skip, without
    /// making a provider request.
    async fn probe(&self, target: ProbeDestination) -> ProbeResponse {
        self.service
            .probe_tensorlake(
                ProbeRequest {
                    target,
                    remote_farhelm: None,
                    remote_state_dir: None,
                    new_entry: None,
                },
                self.tensorlake.clone(),
            )
            .await
            .unwrap()
    }

    /// Start the ordinary initial Add through its one-use offer, so tests retain
    /// registration and confirmation semantics alongside the controlled backend.
    async fn add(&self) -> RunAccepted {
        let ProbeResponse::TensorlakeProvisionable { probe_id, .. } = self
            .probe(ProbeDestination::Tensorlake {
                name: "Test host".into(),
                recipe: "test-recipe".into(),
            })
            .await
        else {
            panic!("expected a creation plan")
        };
        self.service.start_add(answered(probe_id)).await.unwrap()
    }

    /// The run's final state, never the idle view before its admission.
    async fn finish(&self, host: HostId) -> ProvisioningView {
        tokio::time::timeout(Duration::from_secs(15), async {
            loop {
                let view = self.service.view(host).await.unwrap();
                if view.run_id.is_some() && view.status != RunStatus::Running {
                    return view;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("add run finishes")
    }

    /// Read what the API fake durably owns, rather than inferring billed
    /// resources from a successful setup reply alone.
    fn model(&self) -> FakeModel {
        serde_json::from_slice(&std::fs::read(self.root.path().join("api/state.json")).unwrap())
            .unwrap()
    }

    /// Record a legacy host directly, before the prepared Add path existed.
    /// Its sandbox is already billed but its install coordinates are absent,
    /// which preserves the ordinary copied-state and rerun admission fence.
    async fn legacy_host(&self) -> HostId {
        let sandbox = "farhelm-host-test-legacy";
        let recipe = self
            .harness
            .store
            .tensorlake_recipe_row("test-recipe")
            .await
            .unwrap()
            .unwrap()
            .0;
        let host = self
            .harness
            .store
            .register_tensorlake_host(NewTensorlakeHost {
                destination: crate::tensorlake::ssh::destination(sandbox),
                entry: NewHostEntry::new(Some("Test host")).unwrap(),
                sandbox: sandbox.into(),
                recipe: "test-recipe".into(),
                resources: recipe.size.unwrap(),
            })
            .await
            .unwrap();
        let mut model = self.model();
        let created = model
            .create(&CreateSandbox {
                name: sandbox.into(),
                source: SandboxSource::Image("legacy/systemd".into()),
                resources: Resources {
                    cpus: 2.0,
                    memory_mb: 4096,
                    disk_mb: 20480,
                },
                timeout_secs: 0,
                auto_resume: false,
                max_pending_secs: 900,
            })
            .unwrap();
        std::fs::write(
            self.root.path().join("api/state.json"),
            serde_json::to_vec(&model).unwrap(),
        )
        .unwrap();
        assert!(
            self.harness
                .store
                .set_tensorlake_sandbox_id(
                    host,
                    &created.sandbox_id,
                    &crate::tensorlake::reach::fingerprint_of("fixture-key")
                )
                .await
                .unwrap()
        );
        assert!(
            self.harness
                .store
                .tensorlake_prepared_install(host)
                .await
                .unwrap()
                .is_none()
        );
        self.harness.manager.sync_registry().await.unwrap();
        host
    }

    /// The private key is absent until setup ensures it. The confirmation
    /// test checks that this path is populated by a successful probe.
    fn host_key_path(&self) -> PathBuf {
        crate::tensorlake::ssh_key::private_key_path(&self.root.path().join("tensorlake"))
    }

    /// A controlled existing-host run must use the ordinary installer even
    /// when its recipe later acquires a reusable prepared snapshot.
    async fn rerun(&self, host: HostId) -> RunAccepted {
        let ProbeResponse::TensorlakeProvisionable { probe_id, .. } =
            self.probe(ProbeDestination::TensorlakeHost { host }).await
        else {
            panic!("expected rerun plan")
        };
        self.service.start_add(answered(probe_id)).await.unwrap()
    }

    /// Plant a complete cache only when a test needs its failure injection to
    /// reach host creation rather than the preceding preparer creation.
    async fn seed_prepared(&self) -> PreparedInstallFacts {
        let facts = PreparedInstallFacts {
            home: "/home/cached-user".into(),
            farhelm_path: "/home/cached-user/.local/lib/farhelm/farhelm".into(),
            state_dir: "/home/cached-user/.local/state/farhelm".into(),
            farhelm_version: farhelm_proto::BUILD_VERSION.into(),
        };
        let mut model = self.model();
        let id = model.plant_snapshot("earlierpreparer");
        std::fs::write(
            self.root.path().join("api/state.json"),
            serde_json::to_vec(&model).unwrap(),
        )
        .unwrap();
        let retained = facts.clone();
        self.harness
            .store
            .update_tensorlake_recipe_state("test-recipe", move |_, state| {
                let built = state
                    .snapshot
                    .as_ref()
                    .expect("cache requires a built source");
                state.prepared = Some(PreparedSnapshot {
                    id,
                    prepared_at: crate::environment::recipes::now_secs(),
                    farhelm_version: retained.farhelm_version.clone(),
                    source_snapshot: built.id.clone(),
                    disk_gb: built.disk_gb,
                    facts: retained,
                });
            })
            .await
            .unwrap()
            .unwrap();
        facts
    }

    /// Targeted JSON events distinguish preparer installation from credential
    /// delivery on a host; substring order across both targets cannot do that.
    fn backend_events(&self) -> Vec<serde_json::Value> {
        std::fs::read_to_string(self.root.path().join("backend/events.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    /// Publish gate changes atomically while the backend is rereading them.
    /// A partially written JSON file would fail the run for the wrong reason.
    fn backend_config(&self, config: serde_json::Value) {
        let next = self.root.path().join("backend/config.next");
        std::fs::write(&next, serde_json::to_vec(&config).unwrap()).unwrap();
        std::fs::rename(next, self.root.path().join("backend/config.json")).unwrap();
    }

    /// Observe the deliberately held preparation boundary, rather than merely
    /// the presence of a planned step before execution reaches it.
    async fn wait_for_backend(&self, event: &str) {
        self.wait_for_event("backend", "event", event).await;
    }

    /// Both fakes log before waiting at a gate. Only parse complete
    /// records since the next write can still be in progress.
    async fn wait_for_event(&self, fake: &str, field: &str, event: &str) {
        let path = self.root.path().join(fake).join("events.jsonl");
        tokio::time::timeout(Duration::from_secs(15), async {
            loop {
                let events = tokio::fs::read_to_string(&path).await.unwrap_or_default();
                if events
                    .split_inclusive('\n')
                    .filter(|line| line.ends_with('\n'))
                    .any(|line| {
                        serde_json::from_str::<serde_json::Value>(line).unwrap()[field] == event
                    })
                {
                    return;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!(
                "{fake} never reached {event}: {:?}",
                std::fs::read_to_string(path)
            )
        });
    }

    /// Reassemble from the same durable database and fake files with no retained
    /// service memory. Restart recovery must use the host's saved create facts.
    async fn restart(self) -> Self {
        let Self {
            harness,
            root,
            service,
            tensorlake,
        } = self;
        drop(service);
        drop(tensorlake);
        let harness = harness.restart_with(|_| {}).await;
        let api = Arc::new(E2eTensorlake::new(root.path().join("api"), root.path()).unwrap());
        let backend_dir = root.path().join("backend");
        let service = ProvisioningService::injected(
            harness.store.clone(),
            Arc::clone(&harness.manager),
            Arc::new(E2eProvisioningBackend::new(backend_dir.clone(), root.path()).unwrap()),
            Arc::new(E2ePayloads(backend_dir.join("ENABLED"))),
            PlanLayout::production(root.path().to_path_buf()),
            "/fixture/farhelm".into(),
        );
        let tensorlake = Tensorlake::production(harness.store.clone(), root.path())
            .unwrap()
            .with_api(api.clone())
            .with_shell(api)
            .with_preparer(service.snapshot_preparer(), service.credential_delivery());
        Self {
            harness,
            root,
            service,
            tensorlake,
        }
    }

    /// Every credential operation belongs to this host, while initial install
    /// operations belong to its preparer. This is a workflow assertion, not a
    /// claim about files inherited from a user-supplied base.
    async fn assert_host_delivery(&self, host: HostId, required: &str) {
        let row = self
            .harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        let target = format!("ssh:{}", row.destination.unwrap());
        let events = self.backend_events();
        let delivery = events
            .iter()
            .filter(|event| {
                matches!(
                    event["event"].as_str(),
                    Some(
                        "read-agent-settings"
                            | "read-claude-onboarding"
                            | "write-claude-onboarding"
                            | "wrote-claude-settings"
                            | "wrote-agent-credentials"
                            | "sweep-agent-credentials-copies"
                            | "remove-agent-credentials"
                            | "sweep-github-token-copies"
                            | "remove-github-token"
                            | "configure-github-helper"
                    )
                )
            })
            .collect::<Vec<_>>();
        assert!(
            delivery.iter().any(|event| event["event"] == required),
            "missing {required}: {events:?}"
        );
        assert!(
            delivery.iter().all(|event| event["target"] == target),
            "preparer must receive no credentials: {events:?}"
        );
        assert!(
            !events
                .iter()
                .any(|event| event["target"] == target && event["event"] == "enable-supervisor"),
            "the host must boot the prepared supervisor: {events:?}"
        );
        assert!(
            events
                .iter()
                .any(|event| event["target"] != target && event["event"] == "enable-supervisor"),
            "premise: the preparer performed installation"
        );
        let attach = events
            .iter()
            .position(|event| event["target"] == target && event["event"] == "attach-supervisor")
            .unwrap();
        let delivered = events
            .iter()
            .rposition(|event| event["target"] == target && event["event"] == required)
            .unwrap();
        assert!(
            delivered < attach,
            "delivery finishes before the connection becomes usable: {events:?}"
        );
    }
}

/// Invalid recipe titles must be refused before the REST route reserves or bills a sandbox.
#[farhelm_testtrace::test]
async fn recipe_home_title_is_checked_before_rest_provisioning() {
    use axum::http::StatusCode;
    use serde_json::json;

    let mut f = fixture(false).await;
    f.bind_session_launch().await;
    let size = f.recipe_size().await;
    let hosts_before = f.harness.store.list_hosts().await.unwrap().len();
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
        let response = f.session_launch_request(json!({
            "recipe": "test-recipe",
            "place": {"kind": "tensorlake_account"},
            "confirmed": true,
            "confirmed_size": size,
            "confirmed_scope": Fixture::session_scope(size),
            "request": {"cwd": "~", "title": title, "command": {"command": "true", "yolo": false}},
        })).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let refusal = String::from_utf8_lossy(&body);
        assert!(
            refusal.contains(expected),
            "expected {expected:?}, got {refusal:?}"
        );
    }
    assert_eq!(
        f.harness.store.list_hosts().await.unwrap().len(),
        hosts_before
    );
    assert!(f.service.runs().await.runs.is_empty());
    assert!(!f.root.path().join("api/events.jsonl").exists());
}

/// An environment launch whose first create would exceed the 64 KiB combined
/// create bound (R-D11RG) is refused by the REST route before it registers a
/// host or starts a run, even though every field is within its own limit.
///
/// Why it matters: the new host's supervisor refuses such a create, but only
/// after the sandbox exists and bills. The title and the command each fit;
/// only their sum is over, so the refusal must come from the combined check
/// and not a per-field one.
#[farhelm_testtrace::test]
async fn recipe_launch_over_the_combined_create_bound_is_refused_before_rest_provisioning() {
    use axum::http::StatusCode;
    use serde_json::json;

    let mut f = fixture(false).await;
    f.bind_session_launch().await;
    let size = f.recipe_size().await;
    let hosts_before = f.harness.store.list_hosts().await.unwrap().len();
    let title = "t".repeat(40 * 1024);
    let command = format!("true #{}", "c".repeat(30 * 1024));
    assert!(title.len() <= farhelm_proto::text::MAX_SESSION_TITLE_BYTES);
    assert!(title.len() + command.len() > farhelm_proto::CREATE_FIELD_CAP);
    let response = f
        .session_launch_request(json!({
            "recipe": "test-recipe",
            "place": {"kind": "tensorlake_account"},
            "confirmed": true,
            "confirmed_size": size,
            "confirmed_scope": Fixture::session_scope(size),
            "request": {"cwd": "~", "title": title, "command": {"command": command, "yolo": false}},
        }))
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = axum::body::to_bytes(response.into_body(), 4096)
        .await
        .unwrap();
    let refusal = String::from_utf8_lossy(&body);
    assert!(
        refusal.contains("exceeding the 65536-byte limit") && refusal.contains("fields together"),
        "the combined bound refuses it: {refusal:?}"
    );
    assert_eq!(
        f.harness.store.list_hosts().await.unwrap().len(),
        hosts_before
    );
    assert!(f.service.runs().await.runs.is_empty());
    assert!(!f.root.path().join("api/events.jsonl").exists());
}

/// A same-name edit can change what the answer would buy. The environment
/// route refuses a confirmation that names no size, and a size that no longer
/// matches the recipe (with the words the launcher shows), before reserving a
/// host or calling the provider.
#[farhelm_testtrace::test]
async fn recipe_session_consent_refuses_stale_size_before_allocating() {
    use axum::http::StatusCode;
    use serde_json::json;

    let mut f = fixture(false).await;
    f.bind_session_launch().await;
    let (displayed, _) = f
        .harness
        .store
        .tensorlake_recipe_row("test-recipe")
        .await
        .unwrap()
        .unwrap();
    let mut edit = crate::environment::recipes::tests_support::save();
    edit.base = displayed.base;
    edit.size = displayed.size;
    edit.size.as_mut().unwrap().cpus += 1;
    let revised_size = edit.size;
    f.harness
        .store
        .update_tensorlake_recipe("test-recipe".into(), edit)
        .await
        .unwrap()
        .unwrap();
    let (revised, build) = f
        .harness
        .store
        .tensorlake_recipe_row("test-recipe")
        .await
        .unwrap()
        .unwrap();
    assert!(
        build.snapshot.is_some(),
        "the edit keeps the built snapshot"
    );
    assert_eq!(revised.size, revised_size);
    assert_ne!(revised.size, displayed.size);
    let host_ids = || async {
        f.harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .map(|row| row.id)
            .collect::<Vec<_>>()
    };
    let hosts_before = host_ids().await;
    let api_events = f.root.path().join("api/events.jsonl");
    assert!(
        !api_events.exists(),
        "the fixture has not contacted Tensorlake"
    );
    assert!(f.model().sandboxes.is_empty());
    let mut unbound = json!({
        "recipe": "test-recipe", "confirmed": true,
        "confirmed_scope": Fixture::session_scope(displayed.size.unwrap()),
        "place": {"kind": "tensorlake_account"},
        "request": { "cwd": "~", "command": { "command": "true", "yolo": false } },
    });
    let response = f.session_launch_request(unbound.clone()).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let refusal = axum::body::to_bytes(response.into_body(), 4096)
        .await
        .unwrap();
    assert!(
        String::from_utf8_lossy(&refusal).contains("Review the recipe size"),
        "refused for the missing size: {refusal:?}"
    );
    unbound["confirmed_size"] = json!(displayed.size);
    let response = f.session_launch_request(unbound).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    let refusal = axum::body::to_bytes(response.into_body(), 4096)
        .await
        .unwrap();
    assert_eq!(
        refusal.as_ref(),
        b"The recipe's size or setup details changed. Review them before launching."
    );
    assert_eq!(host_ids().await, hosts_before);
    assert!(f.service.runs().await.runs.is_empty());
    assert!(f.model().sandboxes.is_empty());
    assert!(!api_events.exists(), "no provider calls happened");
    assert!(f.backend_events().is_empty(), "no setup ran");
}

/// The recipe is the only place to check the endpoint before there's a host.
/// Even a confirmed launch must fail without registration or a billed sandbox.
#[farhelm_testtrace::test]
async fn codex_direct_refuses_a_recipe_endpoint_before_registration() {
    let mut f = fixture(false).await;
    f.bind_session_launch().await;
    let store = &f.harness.store;
    let mut edit = crate::environment::recipes::tests_support::save();
    edit.base = store
        .tensorlake_recipe_row("test-recipe")
        .await
        .unwrap()
        .unwrap()
        .0
        .base;
    edit.codex = Some(farhelm_proto::tensorlake::recipes::EndpointSave {
        base_url: "https://codex.example/v1".into(),
        token_credential: None,
    });
    store
        .update_tensorlake_recipe("test-recipe".into(), edit)
        .await
        .unwrap()
        .unwrap();
    assert!(
        store
            .tensorlake_recipe_row("test-recipe")
            .await
            .unwrap()
            .unwrap()
            .0
            .codex
            .is_some()
    );
    let size = f.recipe_size().await;
    let before = store.list_hosts().await.unwrap().len();
    let response = f.session_launch_request(serde_json::json!({
        "recipe": "test-recipe", "place": farhelm_proto::Place::TensorlakeAccount,
        "confirmed": true, "confirmed_size": size, "confirmed_scope": Fixture::session_scope(size),
        "request": {"cwd": "~", "launch": {"harness": "codex-direct", "permissions": "guarded"}},
    })).await;
    let status = response.status();
    let reason = axum::body::to_bytes(response.into_body(), 4096)
        .await
        .unwrap();
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{reason:?}");
    assert!(
        String::from_utf8_lossy(&reason).contains("Codex API endpoint"),
        "{reason:?}"
    );
    assert_eq!(store.list_hosts().await.unwrap().len(), before);
    assert!(f.service.runs().await.runs.is_empty());
    assert!(!f.root.path().join("api/events.jsonl").exists());
    assert!(f.backend_events().is_empty());
}

/// A current answer cannot make a retained snapshot fit after a disk
/// shrink. Refuse both the answer and a permitted skip before registration
/// so the user gets the remedy immediately, without a failed setup run.
#[farhelm_testtrace::test]
async fn recipe_session_refuses_oversized_snapshot_before_registration() {
    let mut f = fixture(false).await;
    f.bind_session_launch().await;
    f.set_session_skip(true).await;
    let store = &f.harness.store;
    let mut edit = crate::environment::recipes::tests_support::save();
    edit.base = store
        .tensorlake_recipe_row("test-recipe")
        .await
        .unwrap()
        .unwrap()
        .0
        .base;
    edit.size.as_mut().unwrap().disk_gb = 10;
    store
        .update_tensorlake_recipe("test-recipe".into(), edit)
        .await
        .unwrap()
        .unwrap();
    let (recipe, saved) = store
        .tensorlake_recipe_row("test-recipe")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(recipe.size.unwrap().disk_gb, 10);
    assert_eq!(saved.snapshot.unwrap().disk_gb, 20);

    let before = store.list_hosts().await.unwrap().len();
    for confirmed in [true, false] {
        let response = f.session_launch(confirmed).await;
        assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
        let reason = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        assert!(
            String::from_utf8_lossy(&reason).contains("at least 20 GB"),
            "{reason:?}"
        );
    }
    assert_eq!(store.list_hosts().await.unwrap().len(), before);
    assert!(f.service.runs().await.runs.is_empty());
    assert!(!f.root.path().join("api/events.jsonl").exists());
}

/// Add host can build a missing snapshot but never replaces one, so a plan
/// for a recipe whose disk is now too small could only fail, after the host
/// was registered and with nothing useful to retry. Continue must say so
/// instead. Specified: once the recipe's disk is below its snapshot's, Add's
/// probe is refused with the size and the remedy, before Farhelm's SSH key is
/// made, a host is registered or the provider is called; the snapshot stays;
/// and restoring the disk size makes the same probe answer with a plan.
#[farhelm_testtrace::test]
async fn an_add_probe_refuses_a_snapshot_too_large_for_the_recipes_disk() {
    let f = fixture(false).await;
    let store = &f.harness.store;
    let resize = async |disk_gb: u32| {
        let mut edit = crate::environment::recipes::tests_support::save();
        let (recipe, _) = store
            .tensorlake_recipe_row("test-recipe")
            .await
            .unwrap()
            .unwrap();
        edit.base = recipe.base;
        edit.size.as_mut().unwrap().disk_gb = disk_gb;
        store
            .update_tensorlake_recipe("test-recipe".into(), edit)
            .await
            .unwrap()
            .unwrap();
    };
    let probe = || {
        f.service.probe_tensorlake(
            ProbeRequest {
                target: ProbeDestination::Tensorlake {
                    name: "Workspace".into(),
                    recipe: "test-recipe".into(),
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            },
            f.tensorlake.clone(),
        )
    };
    let hosts = store.list_hosts().await.unwrap().len();
    assert!(!f.host_key_path().exists(), "premise: no SSH key yet");

    resize(10).await;
    let refusal = probe().await.expect_err("the probe is refused");
    assert!(
        refusal.to_string().contains("at least 20 GB")
            && refusal.to_string().contains("rebuild the snapshot"),
        "{refusal:#}"
    );
    assert!(!f.host_key_path().exists(), "no key was made for it");
    assert_eq!(store.list_hosts().await.unwrap().len(), hosts);
    assert!(!f.root.path().join("api/events.jsonl").exists());
    let (_, state) = store
        .tensorlake_recipe_row("test-recipe")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(state.snapshot.unwrap().disk_gb, 20, "the snapshot stays");

    resize(20).await;
    assert!(matches!(
        probe().await.unwrap(),
        ProbeResponse::TensorlakeProvisionable { .. }
    ));
}

/// An offer freezes its sandbox's size, but a build can record a larger
/// snapshot while the question is open. Without a second check, Create would
/// register a host that setup then refuses, pinned to a size nothing can
/// change. Specified: with the snapshot grown past the offered disk, Create is
/// refused and points back to Continue; no host is registered, the provider is
/// not called and no setup runs. A snapshot that still fits is accepted, which
/// the ordinary Add tests cover.
#[farhelm_testtrace::test]
async fn a_snapshot_that_outgrew_an_offered_plan_refuses_before_registration() {
    let f = fixture(false).await;
    let store = &f.harness.store;
    let ProbeResponse::TensorlakeProvisionable {
        probe_id, scope, ..
    } = f
        .probe(ProbeDestination::Tensorlake {
            name: "Test host".into(),
            recipe: "test-recipe".into(),
        })
        .await
    else {
        panic!("expected a creation plan")
    };
    assert_eq!(
        scope.size.unwrap().disk_gb,
        20,
        "premise: the plan's disk fits the snapshot it was made with"
    );
    store
        .update_tensorlake_recipe_state("test-recipe", |_, state| {
            state.snapshot.as_mut().expect("premise: built").disk_gb = 30;
        })
        .await
        .unwrap()
        .unwrap();
    let hosts = store.list_hosts().await.unwrap().len();

    let refusal = f
        .service
        .start_add(answered(probe_id))
        .await
        .expect_err("the plan no longer fits");
    assert!(
        format!("{refusal:#}").contains("Press Continue again"),
        "{refusal:#}"
    );
    assert_eq!(store.list_hosts().await.unwrap().len(), hosts);
    assert!(f.model().sandboxes.is_empty(), "no sandbox was created");
    assert!(f.backend_events().is_empty(), "no setup ran");
}

/// A valid size alone cannot stand in for an answer, even when skipping
/// would be allowed. Each mutation changes one fact. The user route must
/// also reject a claim to have come through the agent approval path.
#[farhelm_testtrace::test]
async fn recipe_session_refuses_unbound_or_forged_consent() {
    use axum::http::StatusCode;
    use serde_json::json;

    let mut f = fixture(false).await;
    f.bind_session_launch().await;
    f.set_session_skip(true).await;
    let size = f.recipe_size().await;
    let valid = json!({
        "recipe": "test-recipe", "place": farhelm_proto::Place::TensorlakeAccount,
        "confirmed": true, "confirmed_size": size, "confirmed_scope": Fixture::session_scope(size),
        "request": {"cwd": "~", "command": {"command": "true", "yolo": false}},
    });
    let before = f.harness.store.list_hosts().await.unwrap().len();
    for (field, changed) in [
        ("recipe", json!("another")),
        ("place", json!(farhelm_proto::Place::PodmanHost(1))),
        ("ownership", json!("standalone")),
        ("billed", json!(false)),
        ("allow_prepare", json!(false)),
        ("allow_build", json!(true)),
        ("size", json!(null)),
    ] {
        let mut forged = valid.clone();
        assert_ne!(forged["confirmed_scope"][field], changed);
        forged["confirmed_scope"][field] = changed;
        assert_eq!(
            f.session_launch_request(forged).await.status(),
            StatusCode::CONFLICT,
            "{field}"
        );
    }
    let mut missing = valid.clone();
    missing.as_object_mut().unwrap().remove("confirmed_scope");
    assert_eq!(
        f.session_launch_request(missing).await.status(),
        StatusCode::BAD_REQUEST
    );
    let mut inconsistent = valid.clone();
    inconsistent["confirmed"] = json!(false);
    assert_eq!(
        f.session_launch_request(inconsistent).await.status(),
        StatusCode::BAD_REQUEST
    );
    let mut claimed = valid;
    claimed["origin"] = json!("agent_allowed");
    assert_eq!(
        f.session_launch_request(claimed).await.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(f.harness.store.list_hosts().await.unwrap().len(), before);
    assert!(f.service.runs().await.runs.is_empty());
    assert!(!f.root.path().join("api/events.jsonl").exists());
}

/// Replay the same unanswered request after revocation. The first launch
/// reaches the preparer, proving all its other prerequisites were met.
/// Revocation must stop the second before it registers another owner.
#[farhelm_testtrace::test]
async fn recipe_session_rechecks_skip_before_registration() {
    let mut f = fixture(false).await;
    f.bind_session_launch().await;
    f.set_session_skip(true).await;
    f.backend_config(serde_json::json!({"default": {"hold_actions": true}}));
    let (host, run) = f.admitted(false).await;
    f.wait_for_backend("prepare-sandbox").await;
    let before = f.harness.store.list_hosts().await.unwrap().len();
    f.set_session_skip(false).await;
    let response = f.session_launch(false).await;
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    let reason = axum::body::to_bytes(response.into_body(), 4096)
        .await
        .unwrap();
    assert!(
        String::from_utf8_lossy(&reason).contains("Confirm the charges"),
        "{reason:?}"
    );
    assert_eq!(f.harness.store.list_hosts().await.unwrap().len(), before);
    assert_eq!(f.service.runs().await.runs.len(), 1);
    f.backend_config(serde_json::json!({"default": {"fail_action": "prepare-sandbox"}}));
    assert_eq!(f.launch_outcome(host, &run).await.status, RunStatus::Failed);
}

/// Delete closes admission before cleaning resources. An otherwise valid
/// answer cannot add a host referencing the recipe in that interval.
#[farhelm_testtrace::test]
async fn recipe_session_refuses_registration_during_recipe_deletion() {
    let mut f = fixture(false).await;
    f.bind_session_launch().await;
    let builds = f.harness.state.recipe_builds();
    let _deletion = builds
        .begin_delete(
            "test-recipe",
            builds.import_generation(),
            f.harness.manager.events(),
        )
        .unwrap();
    assert!(builds.is_deleting("test-recipe"));
    let before = f.harness.store.list_hosts().await.unwrap().len();
    assert_eq!(
        f.session_launch(true).await.status(),
        axum::http::StatusCode::CONFLICT
    );
    assert_eq!(f.harness.store.list_hosts().await.unwrap().len(), before);
    assert!(f.service.runs().await.runs.is_empty());
    assert!(!f.root.path().join("api/events.jsonl").exists());
}

/// A fresh checkpoint skips preparation's SSH-access check, so protected
/// session admission must independently retain the local-key prerequisite.
/// Missing or unreadable keys cannot create a billed sandbox or regenerate a
/// key whose public half may already be registered with the account.
#[farhelm_testtrace::test]
async fn recipe_session_fresh_checkpoint_refuses_missing_or_unreadable_key_before_billing() {
    for unreadable in [false, true] {
        let mut f = fixture(false).await;
        f.seed_prepared().await;
        f.bind_session_launch().await;
        assert!(matches!(
            f.tensorlake.settings().await.unwrap().ssh_key,
            farhelm_proto::tensorlake::SshKeyStatus::Ready { .. }
        ));
        assert!(
            f.tensorlake
                .builds()
                .fresh_prepared_snapshot("test-recipe")
                .await
                .unwrap()
                .is_some(),
            "premise: preparation can return through its fresh-checkpoint shortcut"
        );
        let private = f.root.path().join("tensorlake/ssh-key/id_ed25519");
        std::fs::remove_file(&private).unwrap();
        if unreadable {
            // A directory is unreadable as key bytes on every supported host,
            // including test runners with permission to read mode-000 files.
            std::fs::create_dir(&private).unwrap();
        }
        assert!(!matches!(
            f.tensorlake.settings().await.unwrap().ssh_key,
            farhelm_proto::tensorlake::SshKeyStatus::Ready { .. }
        ));
        let (host, run) = f.admitted(true).await;
        let outcome = f.launch_outcome(host, &run).await;
        assert_eq!(outcome.status, RunStatus::Failed, "{outcome:?}");
        assert!(
            outcome
                .message
                .as_deref()
                .is_some_and(|reason| reason.contains("SSH key")),
            "{outcome:?}"
        );
        assert!(
            f.model().sandboxes.is_empty(),
            "the key refusal precedes billed creation"
        );
        assert!(
            f.backend_events().is_empty(),
            "no preparation or attachment was attempted"
        );
        assert_eq!(
            f.harness.store.list_hosts().await.unwrap().len(),
            1,
            "the failed fresh launch confirms removal of its never-created row"
        );
        assert!(
            !private.is_file(),
            "session admission cannot generate a replacement key"
        );
    }
}

/// The sandbox step counts a single CPU as "1 CPU", whether it creates the
/// sandbox or uses the one setup made earlier. Why: one CPU is an allowed
/// size, and people read this step before they agree to the setup.
#[test]
fn the_sandbox_step_names_one_cpu_in_the_singular() {
    for (cpus, recorded, expected) in [
        (
            1,
            false,
            "Create sandbox box with 1 CPU, 4 GB memory and 20 GB disk",
        ),
        (
            1,
            true,
            "Use existing sandbox box with 1 CPU, 4 GB memory and 20 GB disk",
        ),
        (
            2,
            true,
            "Use existing sandbox box with 2 CPUs, 4 GB memory and 20 GB disk",
        ),
    ] {
        let mut save = crate::environment::recipes::tests_support::save();
        save.size.as_mut().unwrap().cpus = cpus;
        let recipe = StoredRecipe::saved(save).unwrap();
        let plan = steps("box", "dev", &recipe, true, recorded, recorded).unwrap();
        let step = plan
            .steps
            .iter()
            .find(|step| step.id == "create-sandbox")
            .unwrap();
        assert_eq!(step.name, expected);
    }
}

/// A sandbox launch's progress says R-XVXMX's sandbox words: **Creating a
/// <recipe> sandbox…** and **Starting Farhelm in the sandbox…**, under the
/// step ids every provider shares. Why: the launcher's pill shows these names
/// as they are, and the shared launch used to show provider-neutral ones.
/// Specified on the run's listed steps once it ends; the missing local key
/// only ends the launch early (the names are fixed at admission), and the
/// fresh prepared source keeps preparation's step hidden. So **Preparing
/// <recipe> for sessions…** is not covered here; the container launch's test
/// covers the path that names a revealed preparation step.
#[farhelm_testtrace::test]
async fn recipe_session_progress_names_its_steps_in_sandbox_words() {
    let mut f = fixture(false).await;
    f.seed_prepared().await;
    f.bind_session_launch().await;
    assert!(
        f.tensorlake
            .builds()
            .fresh_prepared_snapshot("test-recipe")
            .await
            .unwrap()
            .is_some(),
        "premise: the fresh prepared source needs no preparation step"
    );
    std::fs::remove_file(f.root.path().join("tensorlake/ssh-key/id_ed25519")).unwrap();
    assert!(!matches!(
        f.tensorlake.settings().await.unwrap().ssh_key,
        farhelm_proto::tensorlake::SshKeyStatus::Ready { .. }
    ));
    let (host, run) = f.admitted(true).await;
    let outcome = f.launch_outcome(host, &run).await;
    assert_eq!(outcome.status, RunStatus::Failed, "{outcome:?}");
    assert!(
        outcome
            .message
            .as_deref()
            .is_some_and(|reason| reason.contains("SSH key")),
        "premise: the missing key ended the launch: {outcome:?}"
    );
    let names: Vec<_> = outcome
        .steps
        .iter()
        .map(|step| (step.step.as_str(), step.name.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            ("build-snapshot", "Select the recipe source"),
            ("create-sandbox", "Creating a test-recipe sandbox…"),
            (
                "configure-agents",
                "Configure credentials and agent endpoints"
            ),
            ("attach-supervisor", "Starting Farhelm in the sandbox…"),
            ("create-session", "Launch the session"),
        ]
    );
}

/// Once the provider starts preparation, the launcher must headline that
/// step with the same snapshot explanation as setup. Hold the preparer so
/// the test reads progress before it can advance.
#[farhelm_testtrace::test]
async fn recipe_session_progress_leaves_selection_when_preparation_begins() {
    let mut f = fixture(false).await;
    f.bind_session_launch().await;
    f.backend_config(serde_json::json!({"default": {"hold_actions": true}}));
    let (host, run) = f.admitted(true).await;
    f.wait_for_backend("prepare-sandbox").await;
    let view = f.service.view(host).await.unwrap();
    assert_eq!(view.steps[0].status, StepStatus::Completed);
    let running = view
        .steps
        .iter()
        .find(|step| step.status == StepStatus::Running)
        .unwrap();
    assert_eq!(running.name, "Preparing test-recipe for sessions…");
    assert_eq!(
        running.explanation.as_deref(),
        Some(PREPARATION_EXPLANATION)
    );

    f.backend_config(serde_json::json!({"default": {"fail_action": "prepare-sandbox"}}));
    assert_eq!(f.launch_outcome(host, &run).await.status, RunStatus::Failed);
}

/// Recipe launch must refuse before billing when its software has not been
/// built. The same fixture's ordinary Add path may build, so this distinguishes
/// the new launch contract from merely reusing Add without a preflight.
///
/// These refusals (a body the route cannot accept, an unconfirmed billed
/// create, a missing snapshot) come before admission, so they stay ordinary
/// error replies rather than a 202 whose run fails: nothing is registered for
/// a run to report on.
#[farhelm_testtrace::test]
async fn recipe_session_preflight_never_builds_a_missing_software_snapshot() {
    let mut f = fixture(true).await;
    f.bind_session_launch().await;
    let size = f.recipe_size().await;
    let invalid = f.session_launch_request(serde_json::json!({
        "recipe": "test-recipe", "confirmed": true, "confirmed_size": size,
        "confirmed_scope": Fixture::session_scope(size),
        "place": {"kind": "tensorlake_account"},
        "request": { "cwd": "~", "prompt": "not accepted by a command", "command": { "command": "true", "yolo": false } },
    })).await;
    assert_eq!(invalid.status(), axum::http::StatusCode::BAD_REQUEST);
    let reason = axum::body::to_bytes(invalid.into_body(), 1 << 20)
        .await
        .unwrap();
    assert!(
        String::from_utf8_lossy(&reason).contains("initial prompt"),
        "{reason:?}"
    );
    assert!(f.model().sandboxes.is_empty());
    assert!(f.backend_events().is_empty());
    for (confirmed, expected) in [(false, "Confirm the charges"), (true, "no built snapshot")] {
        let response = f.session_launch(confirmed).await;
        assert!(!response.status().is_success());
        assert_ne!(
            response.status(),
            axum::http::StatusCode::UNAUTHORIZED,
            "a user refusal must not sign the browser out"
        );
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        assert!(
            String::from_utf8_lossy(&bytes).contains(expected),
            "{bytes:?}"
        );
        assert!(
            f.model().sandboxes.is_empty(),
            "no billed build or session sandbox"
        );
        assert_eq!(f.harness.store.list_hosts().await.unwrap().len(), 1);
        assert!(f.backend_events().is_empty());
    }
    // A locally invalid checkout must answer with its own reason before the
    // missing snapshot can be mistaken for the cause of refusal.
    for (outer, inner, reason) in [
        (None, Some("!!!"), "the name contains no usable characters"),
        (
            Some("Review\nnotes"),
            None,
            "title must not contain control characters",
        ),
    ] {
        let response = f
            .session_launch_request(serde_json::json!({
                "recipe": "test-recipe", "confirmed": true, "confirmed_size": size,
                "confirmed_scope": Fixture::session_scope(size),
                "place": {"kind": "tensorlake_account"},
                "request": {
                    "cwd": "", "title": outer, "command": {"command": "true", "yolo": false},
                    "github_checkout": {"repo": "acme/project", "title": inner}
                }
            }))
            .await;
        assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
        let body = axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap();
        assert!(
            std::str::from_utf8(&body).unwrap().starts_with(reason),
            "{body:?}"
        );
    }
    assert_eq!(f.harness.store.list_hosts().await.unwrap().len(), 1);
    assert!(f.model().sandboxes.is_empty());
    assert!(f.backend_events().is_empty());
}

/// Drive the owned setup task through a live scripted supervisor, rather than
/// calling the session helper directly. Success retains its resource and clears
/// admission. A refusal and a lost create answer both use the same teardown
/// as explicit Delete. Only the latter leaves the session's fate open if the
/// sweep fails, even when the sandbox itself is already gone (R-0NTQR).
/// A snapshot the sweep deleted must be refused as a recipe base. Otherwise
/// cleanup can leave a recipe that can never build.
///
/// Success also leaves the environment's provisioning lock free by the time
/// the launch's end is published, while the task is parked right after it
/// (the run end gate): the launch used to keep the lock until its task ended,
/// so deleting the environment the moment its session appeared could be
/// refused as busy, the same gap `end_run` closes for ordinary setup.
#[farhelm_testtrace::test]
async fn recipe_session_task_publishes_success_and_cleans_a_connected_create_failure() {
    use farhelm_proto::ControlMsg;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    #[derive(Clone, Copy)]
    enum Answer {
        Created,
        Refused,
        Lost,
    }
    for (answer, sweep_fails) in [
        (Answer::Created, false),
        (Answer::Refused, false),
        (Answer::Lost, false),
        (Answer::Refused, true),
        (Answer::Lost, true),
    ] {
        let fails = !matches!(answer, Answer::Created);
        let mut f = fixture(false).await;
        f.seed_prepared().await;
        f.bind_session_launch().await;
        assert!(
            matches!(
                f.tensorlake.settings().await.unwrap().ssh_key,
                farhelm_proto::tensorlake::SshKeyStatus::Ready { .. }
            ),
            "premise: a readable local key admits this fresh prepared source"
        );
        let gate = Arc::new(TestBoundaryGate {
            reached: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        });
        if !fails {
            *f.service.run_end_gate.lock().unwrap() = Some(Arc::clone(&gate));
        }
        f.backend_config(serde_json::json!({"default": {"hold_actions": true}}));
        // A size matching the recipe must reach actual creation.
        let (host, run) = f.admitted(true).await;
        f.wait_for_backend("wait-tensorlake-ssh").await;
        assert!(
            f.model().live_sandboxes().len() == 1,
            "premise: one fresh resource waits for setup"
        );
        let sandbox = f.model().live_sandboxes()[0].name.clone().unwrap();
        let snapshot = if fails {
            use crate::tensorlake::api::{ApiKey, SnapshotType};
            let id = &f.model().live_sandboxes()[0].id;
            let created = f
                .tensorlake
                .api()
                .create_snapshot(
                    &ApiKey::new("fixture-key".into()),
                    id,
                    SnapshotType::Filesystem,
                )
                .await
                .unwrap();
            assert!(
                f.model()
                    .snapshots
                    .iter()
                    .any(|s| s.id == created.snapshot_id && &s.sandbox_id == id)
            );
            if sweep_fails {
                std::fs::write(
                    f.root.path().join("api/config.json"),
                    serde_json::json!({
                        "fail": {"delete_snapshot": {"status": 503, "message": "snapshot busy"}}
                    })
                    .to_string(),
                )
                .unwrap();
            }
            Some(created.snapshot_id)
        } else {
            None
        };
        let (client_side, peer) = tokio::io::duplex(64 * 1024);
        let (done, mut finished) = tokio::sync::oneshot::channel();
        let fleet = Arc::clone(&f.harness.fleet);
        let responder = tokio::spawn(async move {
            let (read, write) = tokio::io::split(peer);
            let mut reader = FrameReader::new(read);
            let mut writer = FrameWriter::new(write);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let mut creates = 0;
            loop {
                let frame = tokio::select! {
                    _ = &mut finished => break,
                    frame = reader.read_frame() => match frame.unwrap() { Some(frame) => frame, None => break },
                };
                let ControlMsg::CreateSession { req_id, .. } = parse_control(&frame).unwrap()
                else {
                    panic!("unexpected request after the setup connection attached");
                };
                creates += 1;
                let reply = match answer {
                    Answer::Lost => {
                        // Returning from a spliced peer leaves the host connected.
                        // Cut the actual connection only after seeing the create.
                        fleet.kill_connection(host);
                        break;
                    }
                    Answer::Refused => ControlMsg::Error {
                        req_id,
                        kind: farhelm_proto::ErrorKind::InvalidRequest,
                        create_unaccepted: true,
                        lasting_refusal: false,
                        message: "connected create refused by fixture".into(),
                    },
                    Answer::Created => ControlMsg::SessionCreated {
                        req_id,
                        session: crate::rest_harness::session("owned-child", 100),
                    },
                };
                writer.write_control(&reply).await.unwrap();
            }
            creates
        });
        f.harness.fleet.edit(host, |script| {
            *script = crate::rest_harness::HostScript {
                identity: Some("fresh-task-install".into()),
                peer: Some(client_side),
                ..crate::rest_harness::HostScript::default()
            }
        });
        f.backend_config(serde_json::json!({}));
        let outcome = f.launch_outcome(host, &run).await;
        let _ = done.send(());
        assert_eq!(
            responder.await.unwrap(),
            1,
            "one create dispatch per owned task"
        );
        assert!(!f.service.memory.lock().await.busy.contains(&host));
        if fails {
            assert_eq!(outcome.status, RunStatus::Failed, "{outcome:?}");
            let error = outcome.message.as_deref().unwrap_or_default();
            let unknown = matches!(answer, Answer::Lost) && sweep_fails;
            assert_eq!(outcome.outcome_unknown, unknown, "{error}");
            assert_eq!(error.starts_with("Not launched."), !unknown, "{error}");
            assert_eq!(outcome.steps.last().unwrap().message, outcome.message);
            let cause = if matches!(answer, Answer::Lost) {
                "the supervisor connection closed after the request was sent"
            } else {
                "connected create refused by fixture"
            };
            assert!(error.contains(cause), "{error}");
            assert!(f.model().live_sandboxes().is_empty());
            let snapshot_id = snapshot.unwrap();
            if sweep_fails {
                assert!(!error.contains(".."), "{error}");
                assert!(f.model().snapshots.iter().any(|s| s.id == snapshot_id));
                assert!(
                    error.contains(&format!("Cleaning up sandbox {sandbox} failed")),
                    "{error}"
                );
                assert!(
                    error.contains(&format!("could not delete its snapshot {snapshot_id}")),
                    "{error}"
                );
                assert!(error.contains("snapshot busy"), "{error}");
                assert_eq!(error.matches("Delete sandbox").count(), 1, "{error}");
                if unknown {
                    assert!(error.starts_with(
                        "The session may have started. Check Hosts before deleting anything or launching again."
                    ), "{error}");
                }
                assert_eq!(f.service.view(host).await.unwrap(), outcome);
                let row = crate::hosts::registry_row(&f.harness.state, host)
                    .await
                    .unwrap();
                assert_eq!(row.tensorlake.unwrap().sandbox, sandbox);
                continue;
            }
            assert!(!f.model().snapshots.iter().any(|s| s.id == snapshot_id));
            let mut save = crate::environment::recipes::tests_support::save();
            save.base = RecipeBase::TensorlakeSnapshot { snapshot_id };
            let response = crate::environment::recipes::update_recipe(
                axum::extract::State(f.harness.state.clone()),
                axum::extract::Path("test-recipe".into()),
                Ok(axum::Json(save)),
            )
            .await;
            assert_eq!(response.status(), axum::http::StatusCode::CONFLICT);
            let text = axum::body::to_bytes(response.into_body(), 1024)
                .await
                .unwrap();
            assert!(
                std::str::from_utf8(&text)
                    .unwrap()
                    .contains("deleted this snapshot"),
                "{text:?}"
            );
            assert!(
                !f.harness
                    .store
                    .list_hosts()
                    .await
                    .unwrap()
                    .iter()
                    .any(|row| row.id == host)
            );
        } else {
            assert_eq!(outcome.status, RunStatus::Completed, "{outcome:?}");
            // Read right after the run was seen completed: the session is
            // listed under the launch's host by the time its end is.
            let sessions = f.harness.store.cached_sessions(host).await.unwrap();
            assert!(
                sessions.len() == 1 && sessions[0].id.ends_with("owned-child"),
                "the created session is listed under the launch's host: {sessions:?}"
            );
            // The read R-F49YG names for finding the new session once the
            // run completed: the host-filtered listing, which serves the
            // helm's cache and holds exactly this launch's session.
            let listing = f.listed_sessions(host).await;
            let ids: Vec<&str> = listing["sessions"]
                .as_array()
                .unwrap_or_else(|| panic!("{listing}"))
                .iter()
                .map(|row| row["id"].as_str().unwrap_or_default())
                .collect();
            assert_eq!(
                ids,
                [f.harness.session_ref(host, "owned-child")],
                "{listing}"
            );
            assert_eq!(f.model().live_sandboxes().len(), 1);
            tokio::time::timeout(Duration::from_secs(10), gate.reached.notified())
                .await
                .expect("the launch's task reached the run end gate after publishing");
            assert!(
                f.harness.manager.try_host_provision_lock(host).is_some(),
                "the environment's provisioning lock is free once the launch's end is published"
            );
            gate.release.notify_one();
        }
    }
}

/// Injected attachment can complete while the real host actor is Connecting.
/// The task must wait for its actual verdict, preserve a settled refusal's
/// routing message, and clean up its fresh resource without a supervisor create.
#[farhelm_testtrace::test]
async fn recipe_session_task_reports_settled_connection_failures_before_cleanup() {
    for (reachable, protocol, phase, detail) in [
        (
            false,
            farhelm_proto::PROTOCOL_VERSION,
            "is unreachable",
            "scripted host",
        ),
        (
            true,
            farhelm_proto::PROTOCOL_VERSION + 1,
            "uses protocol",
            "this helm uses protocol",
        ),
    ] {
        let mut f = fixture(false).await;
        f.seed_prepared().await;
        f.bind_session_launch().await;
        f.backend_config(serde_json::json!({"default": {"hold_actions": true}}));
        let (host, run) = f.admitted(true).await;
        f.wait_for_backend("wait-tensorlake-ssh").await;
        assert_eq!(f.model().live_sandboxes().len(), 1);
        assert!(
            f.harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host && row.is_session_owned()),
            "premise: this launch owns the resource still waiting for setup"
        );
        f.harness.fleet.edit(host, |script| {
            *script = crate::rest_harness::HostScript {
                reachable,
                protocol,
                ..crate::rest_harness::HostScript::default()
            };
        });
        f.backend_config(serde_json::json!({}));
        let outcome = f.launch_outcome(host, &run).await;
        assert_eq!(outcome.status, RunStatus::Failed, "{phase}: {outcome:?}");
        let error = outcome.message.as_deref().unwrap_or_default();
        assert!(
            error.starts_with("Not launched.") && error.contains(phase) && error.contains(detail),
            "{error}"
        );
        assert!(!f.service.memory.lock().await.busy.contains(&host));
        assert!(f.model().live_sandboxes().is_empty());
        assert!(
            !f.harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == host)
        );
    }
}

/// Spec: when a launch is refused and deleting its new machine fails too, the message
/// calls the machine what Hosts calls it, and points at that host's own delete
/// button exactly once, whether or not the reason already does.
///
/// Why: sandboxes and containers share this message. A container called a
/// sandbox sends the user to look for a button its host does not have, and a
/// sandbox's reason already says where to delete it.
#[farhelm_testtrace::test]
fn a_failed_launch_names_its_own_machine_and_its_delete_button_once() {
    use crate::environment::launch_left_behind;
    use farhelm_proto::ProviderKind;

    assert_eq!(
        launch_left_behind(
            ProviderKind::Podman,
            "farhelm-sess-a",
            "Podman did not answer",
            false,
        ),
        "Cleaning up container farhelm-sess-a failed: Podman did not answer. \
         Open Hosts to retry Delete container, or to recover its files first."
    );
    assert_eq!(
        launch_left_behind(
            ProviderKind::Tensorlake,
            "farhelm-sess-a",
            "The database is locked.",
            false,
        ),
        "Cleaning up sandbox farhelm-sess-a failed: The database is locked. \
         Open Hosts to retry Delete sandbox, or to recover its files first."
    );
    assert_eq!(
        launch_left_behind(
            ProviderKind::Tensorlake,
            "farhelm-sess-a",
            "To try again, use Delete sandbox in Hosts.",
            false,
        ),
        "Cleaning up sandbox farhelm-sess-a failed: To try again, use Delete \
         sandbox in Hosts."
    );
}

/// Admission must publish progress before setup finishes, and its 202 ends the
/// client's request there: the owned launch's cleanup runs after it. A cleanup
/// that removes the host still leaves the "Not launched." reason on the run
/// the 202 named, the only place it is published; a failed cleanup instead
/// keeps the named resource and an explicit remedy on the host's own run.
/// While cleanup runs, the step stays active but must stop claiming that
/// Farhelm is connecting to the machine it is deleting.
#[farhelm_testtrace::test]
async fn recipe_session_failure_cleanup_runs_after_the_202_and_retains_failed_cleanup() {
    for cleanup_fails in [false, true] {
        let mut f = fixture(false).await;
        f.seed_prepared().await;
        f.bind_session_launch().await;
        f.backend_config(serde_json::json!({"default": {"hold_actions": true, "fail_action": "wait-tensorlake-ssh"}}));
        let config = f.root.path().join("api/config.json");
        std::fs::write(&config, r#"{"hold_operations":["terminate_sandbox"]}"#).unwrap();
        let (host, run) = f.admitted(true).await;
        assert!(uuid::Uuid::parse_str(&run).is_ok());
        assert!(
            f.service
                .runs()
                .await
                .runs
                .iter()
                .any(|view| view.run_id.as_deref() == Some(run.as_str())
                    && view.status == RunStatus::Running),
            "the 202's run is listed running while the launch waits"
        );
        assert!(
            listed_as_unfinished(&f, host).await,
            "a launch's host is marked too; only that run keeps Hosts from offering setup again (R-RHMWC)"
        );
        f.wait_for_backend("wait-tensorlake-ssh").await;
        let rows = f.harness.store.list_hosts().await.unwrap();
        let row = rows.iter().find(|row| row.id == host).unwrap();
        assert!(row.is_session_owned());
        let sandbox = row.tensorlake.as_ref().unwrap().sandbox.clone();
        assert!(sandbox.starts_with("farhelm-sess-"));
        let model = f.model();
        let created = model
            .sandboxes
            .iter()
            .find(|entry| entry.name.as_deref() == Some(&sandbox))
            .unwrap();
        assert_eq!(
            created.status, "running",
            "premise: cleanup has a real created resource to remove"
        );
        assert_eq!(created.timeout_secs, 1800);
        assert!(!created.auto_resume);
        assert!(
            f.harness
                .store
                .cached_sessions(host)
                .await
                .unwrap()
                .is_empty(),
            "no placeholder session"
        );
        let check_creation = |view: ProvisioningView, message: Option<&str>| {
            assert_eq!(view.status, RunStatus::Running);
            let step = view
                .steps
                .iter()
                .find(|step| step.status == StepStatus::Running)
                .unwrap();
            assert_eq!(step.step, "create-sandbox");
            assert_eq!(step.message.as_deref(), message);
        };
        check_creation(
            f.service.view(host).await.unwrap(),
            Some("Connecting to the sandbox."),
        );
        f.backend_config(serde_json::json!({"default": {"fail_action": "wait-tensorlake-ssh"}}));
        f.wait_for_event("api", "op", "terminate_sandbox").await;
        let listed = f
            .service
            .runs()
            .await
            .runs
            .into_iter()
            .find(|view| view.run_id.as_deref() == Some(run.as_str()))
            .unwrap();
        check_creation(listed, None);

        // Release the fake atomically so a partial config can't turn the
        // successful cleanup case into a provider error.
        let next = config.with_extension("next");
        let release = if cleanup_fails {
            serde_json::json!({
                "fail": {"terminate_sandbox": {"status": 503, "message": "keep this resource"}}
            })
        } else {
            serde_json::json!({})
        };
        std::fs::write(&next, release.to_string()).unwrap();
        std::fs::rename(next, config).unwrap();
        let outcome = f.launch_outcome(host, &run).await;
        assert_eq!(outcome.status, RunStatus::Failed, "{outcome:?}");
        let error = outcome.message.as_deref().unwrap_or_default();
        assert!(error.starts_with("Not launched."), "{error}");
        if cleanup_fails {
            // The user has to learn that the sandbox is left, why, and where to delete it.
            let left = format!(
                "Cleaning up sandbox {sandbox} failed: Farhelm could not terminate sandbox {sandbox}: \
                 Tensorlake answered HTTP 503: keep this resource. The host stays in the list until its sandbox \
                 is deleted. To try again, use Delete sandbox in Hosts."
            );
            assert!(error.ends_with(&left), "{error}");
            assert!(!error.contains(".."), "{error}");
            assert!(
                f.harness
                    .store
                    .list_hosts()
                    .await
                    .unwrap()
                    .iter()
                    .any(|row| row.id == host)
            );
            assert_eq!(
                f.service.view(host).await.unwrap().status,
                RunStatus::Failed
            );
        } else {
            assert!(
                !f.harness
                    .store
                    .list_hosts()
                    .await
                    .unwrap()
                    .iter()
                    .any(|row| row.id == host),
                "the failure is published once cleanup has removed the host"
            );
            assert!(f.model().live_sandboxes().is_empty());
        }
    }
}

/// Endpoint delivery shares setup's injected backend. A credential failure
/// remains a warning while connection completes, so a host whose managed
/// launch credentials cannot be written still becomes a usable Farhelm host.
/// A fresh host has no earlier settings write to clean up, so the failure is
/// injected where every endpoint delivery writes: the private credentials file.
#[farhelm_testtrace::test]
async fn credential_delivery_warning_does_not_abort_tensorlake_setup() {
    use farhelm_proto::credentials::{CreateCredential, CredentialKind};
    let f = fixture(false).await;
    f.harness
        .store
        .create_credential(CreateCredential {
            name: "endpoint".into(),
            kind: CredentialKind::EndpointToken,
            secret: "fictional-setup-token".into(),
        })
        .await
        .unwrap();
    let mut recipe = crate::environment::recipes::tests_support::save();
    recipe.base = RecipeBase::TensorlakeImage {
        image: "example/systemd".into(),
    };
    recipe.claude = Some(farhelm_proto::tensorlake::recipes::EndpointSave {
        base_url: "https://endpoint.example/v1".into(),
        token_credential: Some("endpoint".into()),
    });
    f.harness
        .store
        .update_tensorlake_recipe("test-recipe".into(), recipe)
        .await
        .unwrap()
        .unwrap();
    std::fs::write(f.root.path().join("backend/config.json"),
        r#"{"default":{"fail_action":"wrote-agent-credentials","message":"fictional-private-diagnostic"}}"#).unwrap();
    let accepted = f.add().await;
    let view = f.finish(accepted.host_id).await;
    assert_eq!(view.status, RunStatus::Completed);
    let configure = view
        .steps
        .iter()
        .find(|step| step.step == "configure-agents")
        .unwrap();
    assert_eq!(configure.status, StepStatus::Completed);
    assert_eq!(
        configure.message.as_deref(),
        Some("could not install the managed launch credentials")
    );
    assert_eq!(
        f.service
            .credential_delivery()
            .warning(accepted.host_id)
            .as_deref(),
        Some("could not install the managed launch credentials")
    );
    f.assert_host_delivery(accepted.host_id, "wrote-agent-credentials")
        .await;
    assert!(
        !serde_json::to_string(&view)
            .unwrap()
            .contains("fictional-private-diagnostic")
    );
    let host = accepted.host_id;
    let record: String = f
        .harness
        .store
        .conn()
        .call("inspect fixture delivery home", move |conn| {
            Ok(conn.query_row(
                "SELECT tensorlake_credential_delivery FROM hosts WHERE id = ?1",
                [host],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&record).unwrap()["home"],
        "/home/farhelm-e2e"
    );
}

/// Why it matters: Codex's None mode still needs setup's credential step even
/// without any API endpoint to trigger it, and a failure in that step must not
/// stop the host connecting.
/// Specified: with Claude and Codex both None, setup runs the configure-agents
/// step, which tries to remove the managed launch credentials and reports a
/// failed removal with its command diagnostic on a completed step. No legacy agent settings
/// are read (a new host has no stamp authorizing it), the Claude onboarding
/// file is still seeded, nothing private reaches the event log, and the Codex
/// legacy-cleanup stamp stays unset because reconciling it waits for a
/// compatible supervisor connection (protocol 87) that can receive the
/// extended launch-credential snapshot.
#[farhelm_testtrace::test]
async fn codex_none_enters_setup_without_an_endpoint() {
    let f = fixture(false).await;
    let mut recipe = crate::environment::recipes::tests_support::save();
    recipe.base = RecipeBase::TensorlakeImage {
        image: "example/systemd".into(),
    };
    std::fs::write(
        f.root.path().join("backend/config.json"),
        r#"{"default":{"fail_action":"remove-agent-credentials","message":"permission denied"}}"#,
    )
    .unwrap();
    f.harness
        .store
        .update_tensorlake_recipe("test-recipe".into(), recipe)
        .await
        .unwrap()
        .unwrap();
    // Setup's fake attachment can complete while the manager is already
    // dialing this new host. Keep it offline from registration onward
    // so post-connection reconciliation cannot change the setup record.
    f.harness.fleet.take_down_next_host();
    let host = f.add().await.host_id;
    let view = f.finish(host).await;
    assert_eq!(view.status, RunStatus::Completed);
    assert!(
        f.harness
            .manager
            .status(host)
            .is_some_and(|status| status.client.is_none()),
        "the registered host must still be offline"
    );
    let step = view
        .steps
        .iter()
        .find(|step| step.step == "configure-agents")
        .expect("Codex's None mode has a configuration step");
    assert_eq!(step.status, StepStatus::Completed);
    assert_eq!(
        step.message.as_deref(),
        Some(
            "could not remove the managed launch credentials — injected remove-agent-credentials failure — host stderr: permission denied"
        )
    );
    let events = std::fs::read_to_string(f.root.path().join("backend/events.jsonl")).unwrap();
    f.assert_host_delivery(host, "remove-agent-credentials")
        .await;
    f.assert_host_delivery(host, "read-claude-onboarding").await;
    f.assert_host_delivery(host, "write-claude-onboarding")
        .await;
    assert!(
        !f.backend_events()
            .iter()
            .any(|event| event["event"] == "read-agent-settings"),
        "legacy agent settings were read during Codex setup"
    );
    assert!(!events.contains("permission denied"));
    let json: String = f
        .harness
        .store
        .conn()
        .call("inspect fixture Codex stamp", move |conn| {
            Ok(conn.query_row(
                "SELECT tensorlake_credential_delivery FROM hosts WHERE id = ?1",
                [host],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap();
    let record: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(record["claude_onboarding_seeded"], true, "{record}");
    assert!(record["codex"].is_null(), "{record}");
}

/// Why it matters: the launch credentials file is the only way recipe
/// authentication reaches Claude Code, so setup must have delivered it before
/// the host connection becomes usable, and the token must stay on the host.
/// Specified: a recipe whose Claude uses an API endpoint with a named token
/// completes setup with a clean configure-agents step after writing the
/// managed launch credentials, records a nonsecret Endpoint stamp (base URL,
/// token name and revision) as the witness of completion, and keeps the token
/// out of the event log and the stored record; a new host has no legacy
/// Claude stamp, so its old settings file is never written.
#[farhelm_testtrace::test]
async fn claude_endpoint_setup_delivers_only_to_the_host_before_attach() {
    use farhelm_proto::credentials::{CreateCredential, CredentialKind};
    const TOKEN: &str = "fictional-setup-claude-endpoint-token";
    let f = fixture(false).await;
    let mut recipe = crate::environment::recipes::tests_support::save();
    recipe.base = RecipeBase::TensorlakeImage {
        image: "example/systemd".into(),
    };
    f.harness
        .store
        .create_credential(CreateCredential {
            name: "claude".into(),
            kind: CredentialKind::EndpointToken,
            secret: TOKEN.into(),
        })
        .await
        .unwrap();
    recipe.claude = Some(farhelm_proto::tensorlake::recipes::EndpointSave {
        base_url: "https://endpoint.example/v1".into(),
        token_credential: Some("claude".into()),
    });
    f.harness
        .store
        .update_tensorlake_recipe("test-recipe".into(), recipe)
        .await
        .unwrap()
        .unwrap();
    let accepted = f.add().await;
    let view = f.finish(accepted.host_id).await;
    assert_eq!(view.status, RunStatus::Completed);
    let step = view
        .steps
        .iter()
        .find(|step| step.step == "configure-agents")
        .unwrap();
    assert_eq!(step.status, StepStatus::Completed);
    assert!(step.message.is_none());
    let events = std::fs::read_to_string(f.root.path().join("backend/events.jsonl")).unwrap();
    f.assert_host_delivery(accepted.host_id, "wrote-agent-credentials")
        .await;
    assert!(!events.contains(TOKEN));
    assert!(
        !events.contains("wrote-claude-settings"),
        "a newly prepared host has no legacy Claude delivery stamp"
    );
    let host = accepted.host_id;
    let json: String = f
        .harness
        .store
        .conn()
        .call("inspect fixture Claude stamp", move |conn| {
            Ok(conn.query_row(
                "SELECT tensorlake_credential_delivery FROM hosts WHERE id = ?1",
                [host],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap();
    let record: serde_json::Value = serde_json::from_str(&json).unwrap();
    let stamp = &record["claude_environment"]["Endpoint"];
    assert_eq!(stamp["base_url"], "https://endpoint.example/v1", "{record}");
    assert_eq!(stamp["credential"][0], "claude", "{record}");
    assert_eq!(stamp["credential"][1], 1, "{record}");
    assert!(!json.contains(TOKEN));
}

/// GitHub-only recipes must enter setup's credential step without an agent
/// endpoint to trigger it. A host where gh can't configure its Git helper still
/// finishes connecting after the token upload, with a warning, and keeps the
/// unsuccessful delivery slot retryable.
#[farhelm_testtrace::test]
async fn github_only_setup_delivers_only_to_the_host_before_attach() {
    use farhelm_proto::credentials::{CreateCredential, CredentialKind};
    for gh_setup_fails in [false, true] {
        let f = fixture(false).await;
        f.harness
            .store
            .create_credential(CreateCredential {
                name: "github".into(),
                kind: CredentialKind::GithubToken,
                secret: "fictional-setup-github-token".into(),
            })
            .await
            .unwrap();
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.base = RecipeBase::TensorlakeImage {
            image: "example/systemd".into(),
        };
        recipe.github_token_credential = Some("github".into());
        f.harness
            .store
            .update_tensorlake_recipe("test-recipe".into(), recipe)
            .await
            .unwrap()
            .unwrap();
        std::fs::write(
            f.root.path().join("backend/config.json"),
            serde_json::to_vec(&serde_json::json!({"default": {
                "fail_action": gh_setup_fails.then_some("configure-github-helper"),
            }}))
            .unwrap(),
        )
        .unwrap();
        let accepted = f.add().await;
        let view = f.finish(accepted.host_id).await;
        assert_eq!(view.status, RunStatus::Completed);
        let step = view
            .steps
            .iter()
            .find(|step| step.step == "configure-agents")
            .expect("GitHub alone creates the credential step");
        assert_eq!(step.status, StepStatus::Completed);
        let warning = f.service.credential_delivery().warning(accepted.host_id);
        assert_eq!(warning.is_some(), gh_setup_fails);
        if let Some(warning) = warning {
            assert!(warning.contains("injected configure-github-helper failure"));
        }
        f.assert_host_delivery(accepted.host_id, "configure-github-helper")
            .await;
        let host = accepted.host_id;
        let record: String = f
            .harness
            .store
            .conn()
            .call("inspect GitHub setup stamp", move |conn| {
                Ok(conn.query_row(
                    "SELECT tensorlake_credential_delivery FROM hosts WHERE id = ?1",
                    [host],
                    |row| row.get(0),
                )?)
            })
            .await
            .unwrap();
        assert!(!record.contains("fictional-setup-github-token"));
        let record: serde_json::Value = serde_json::from_str(&record).unwrap();
        assert_eq!(record["github"].is_null(), gh_setup_fails);
        if !gh_setup_fails {
            assert_eq!(record["github"]["Token"]["name"], "github");
            assert_eq!(record["github"]["Token"]["revision"], 1);
        }
    }
}

/// Once Delete owns the recipe, even a still-present catalog row with a
/// ready snapshot must not let Add race cleanup and start billing.
#[farhelm_testtrace::test]
async fn recipe_cleanup_excludes_add_registration() {
    let f = fixture(false).await;
    let ProbeResponse::TensorlakeProvisionable { probe_id, .. } = f
        .probe(ProbeDestination::Tensorlake {
            name: "Workspace".into(),
            recipe: "test-recipe".into(),
        })
        .await
    else {
        panic!("expected setup offer")
    };
    let builds = f.tensorlake.builds();
    let _deleting = builds
        .begin_delete(
            "test-recipe",
            builds.import_generation(),
            f.harness.manager.events(),
        )
        .unwrap();
    assert!(
        f.harness
            .store
            .tensorlake_recipe_row("test-recipe")
            .await
            .unwrap()
            .unwrap()
            .1
            .snapshot
            .is_some()
    );
    let error = f.service.start_add(answered(probe_id)).await.unwrap_err();
    assert!(error.to_string().contains("being deleted"), "{error:#}");
    assert_eq!(f.harness.store.list_hosts().await.unwrap().len(), 1);
    assert!(!f.root.path().join("api/events.jsonl").exists());
}

/// Freshness estimates may expire while the dialog is open. The authorized
/// renewal and the new host both use the old offer's size after an edit.
#[farhelm_testtrace::test]
async fn expired_preparation_uses_the_offered_limits_after_a_recipe_edit() {
    let f = fixture(false).await;
    f.seed_prepared().await;
    let ProbeResponse::TensorlakeProvisionable {
        probe_id,
        resources,
        scope,
        steps,
        sandbox,
        ..
    } = f
        .probe(ProbeDestination::Tensorlake {
            name: "Workspace".into(),
            recipe: "test-recipe".into(),
        })
        .await
    else {
        panic!("expected setup offer")
    };
    assert!(scope.allow_prepare);
    assert!(!steps.steps.iter().any(|step| step.id == "prepare-snapshot"));
    let mut edited = crate::environment::recipes::tests_support::save();
    let size = edited.size.as_mut().unwrap();
    size.cpus = resources.cpus + 1;
    size.memory_gb = resources.memory_gb + 1;
    size.disk_gb = resources.disk_gb + 10;
    f.harness
        .store
        .update_tensorlake_recipe("test-recipe".into(), edited)
        .await
        .unwrap()
        .unwrap();
    f.harness
        .store
        .update_tensorlake_recipe_state("test-recipe", |_, state| {
            state.prepared.as_mut().unwrap().prepared_at = 0;
        })
        .await
        .unwrap()
        .unwrap();
    assert!(
        f.tensorlake
            .builds()
            .fresh_prepared_snapshot("test-recipe")
            .await
            .unwrap()
            .is_none()
    );
    let run = f.service.start_add(answered(probe_id)).await.unwrap();
    let view = f.finish(run.host_id).await;
    assert_eq!(view.status, RunStatus::Completed, "{:?}", view.message);
    assert!(
        view.steps
            .iter()
            .any(|step| step.step == "prepare-snapshot" && step.status == StepStatus::Completed)
    );
    let model = f.model();
    assert_eq!(model.sandboxes.len(), 2, "one preparer and one host");
    assert!(
        model
            .sandboxes
            .iter()
            .any(|s| s.name.as_ref() == Some(&sandbox))
    );
    for created in model.sandboxes {
        assert_eq!(created.resources.cpus, f64::from(resources.cpus));
        assert_eq!(
            created.resources.memory_mb,
            u64::from(resources.memory_gb) * 1024
        );
        assert_eq!(
            created.resources.disk_mb,
            u64::from(resources.disk_gb) * 1024
        );
    }
}

/// A saved skip can be revoked while an offer is in flight. The spent offer
/// must neither create a host nor replace a rerun, even on replay as answered.
#[farhelm_testtrace::test]
async fn setup_rechecks_skips_before_registration_or_rerun() {
    let f = fixture(false).await;
    let host = f.legacy_host().await;
    let before = f.harness.store.list_hosts().await.unwrap();
    for target in [
        ProbeDestination::Tensorlake {
            name: "Another host".into(),
            recipe: "test-recipe".into(),
        },
        ProbeDestination::TensorlakeHost { host },
    ] {
        f.harness
            .store
            .save_tensorlake_config(SaveSettings {
                create_without_asking: Some(true),
                ..Default::default()
            })
            .await
            .ok()
            .unwrap();
        let ProbeResponse::TensorlakeProvisionable {
            probe_id,
            skip_authorized,
            ..
        } = f.probe(target.clone()).await
        else {
            panic!("expected setup offer")
        };
        assert!(skip_authorized);
        f.harness
            .store
            .save_tensorlake_config(SaveSettings {
                create_without_asking: Some(false),
                ..Default::default()
            })
            .await
            .ok()
            .unwrap();
        let error = f
            .service
            .start_add(AddRequest {
                probe_id: probe_id.clone(),
                consent: Some(SetupConsent::Skipped),
            })
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("needs confirmation"),
            "{error:#}"
        );
        let replay = f.service.start_add(answered(probe_id)).await.unwrap_err();
        assert!(matches!(
            replay.downcast_ref(),
            Some(ProvisioningRequestError::UnknownPlan)
        ));
        let ProbeResponse::TensorlakeProvisionable {
            probe_id,
            skip_authorized,
            ..
        } = f.probe(target).await
        else {
            panic!("expected fresh setup offer")
        };
        assert!(!skip_authorized);
        let missing: AddRequest =
            serde_json::from_value(serde_json::json!({"probe_id": probe_id})).unwrap();
        let error = f.service.start_add(missing).await.unwrap_err();
        assert!(
            error.to_string().contains("needs confirmation"),
            "{error:#}"
        );
        assert_eq!(f.harness.store.list_hosts().await.unwrap(), before);
        assert!(f.service.runs().await.runs.is_empty());
        assert!(f.backend_events().is_empty());
        assert!(!f.root.path().join("api/events.jsonl").exists());
    }
}

/// A free probe can create the SSH key, but losing either key before the
/// answer must stop setup without registering a host or billing a builder.
#[farhelm_testtrace::test]
async fn setup_rechecks_the_key_before_registration() {
    for ssh in [false, true] {
        let f = fixture(true).await;
        let ProbeResponse::TensorlakeProvisionable { probe_id, .. } = f
            .probe(ProbeDestination::Tensorlake {
                name: "Workspace".into(),
                recipe: "test-recipe".into(),
            })
            .await
        else {
            panic!("expected setup offer")
        };
        assert!(f.host_key_path().is_file());
        let reason = if ssh {
            std::fs::remove_file(f.host_key_path()).unwrap();
            "SSH key"
        } else {
            f.harness
                .store
                .save_tensorlake_config(SaveSettings {
                    clear_api_key: true,
                    ..Default::default()
                })
                .await
                .ok()
                .unwrap();
            "API key"
        };
        let error = f.service.start_add(answered(probe_id)).await.unwrap_err();
        assert!(error.to_string().contains(reason), "{error:#}");
        assert_eq!(f.harness.store.list_hosts().await.unwrap().len(), 1);
        assert!(!f.root.path().join("api/events.jsonl").exists());
    }
}

/// A missing API key and malformed outer request fail before API work or
/// host registration. Continue is free but can already create the SSH key,
/// which is why Add discloses that before the probe. Copy plan must explain
/// what bills and who deletes the host even without the dialog's callout.
#[farhelm_testtrace::test]
async fn tensorlake_probe_is_free_and_validates_outer_fields() {
    let f = fixture(false).await;
    let key = f.host_key_path();
    assert!(!key.exists(), "the fixture starts without a host key");
    let ProbeResponse::TensorlakeProvisionable {
        sandbox,
        confirmation,
        scope,
        resources,
        ..
    } = f
        .probe(ProbeDestination::Tensorlake {
            name: "Workspace".into(),
            recipe: "test-recipe".into(),
        })
        .await
    else {
        panic!("expected plan")
    };
    assert!(
        key.is_file(),
        "Continue creates the key before confirmation"
    );
    assert!(sandbox.starts_with("farhelm-host-"));
    assert_eq!(scope.recipe, "test-recipe");
    assert_eq!(scope.ownership, CreationOwnership::Standalone);
    assert_eq!(scope.size, Some(resources));
    assert!(scope.allow_build && scope.allow_prepare && scope.billed);
    assert!(confirmation.contains("Tensorlake host · Recipe: test-recipe"));
    assert!(confirmation.contains(&format!("up to {} GB disk", resources.disk_gb)));
    assert!(confirmation.contains("bills while running"));
    assert!(confirmation.contains("https://www.tensorlake.ai/pricing"));
    assert!(confirmation.contains(
        "While Farhelm is connected, it suspends idle sandboxes after 30 minutes by default"
    ));
    assert!(confirmation.contains("turn auto-suspend off in Settings → Hosts"));
    assert!(confirmation.contains(
        "On Usage Credits, Tensorlake suspends the idle sandbox after 24 hours without a Farhelm connection"
    ));
    assert!(confirmation.contains("This sandbox stays until you delete it in Hosts"));
    assert!(!confirmation.contains("last session"));
    assert!(confirmation.contains("Snapshot storage still bills while suspended"));
    assert!(confirmation.contains("Farhelm never resumes a sandbox on its own"));
    assert!(!f.root.path().join("api/events.jsonl").exists());
    assert_eq!(f.harness.store.list_hosts().await.unwrap().len(), 1);
    for request in [
        ProbeRequest {
            target: ProbeDestination::Tensorlake {
                name: "".into(),
                recipe: "test-recipe".into(),
            },
            remote_farhelm: None,
            remote_state_dir: None,
            new_entry: None,
        },
        ProbeRequest {
            target: ProbeDestination::Tensorlake {
                name: "x".into(),
                recipe: "test-recipe".into(),
            },
            remote_farhelm: Some("/x".into()),
            remote_state_dir: None,
            new_entry: None,
        },
    ] {
        assert!(
            f.service
                .probe_tensorlake(request, f.tensorlake.clone())
                .await
                .is_err()
        );
    }
    f.harness
        .store
        .save_tensorlake_config(SaveSettings {
            clear_api_key: true,
            ..Default::default()
        })
        .await
        .ok()
        .unwrap();
    let error = f
        .service
        .probe_tensorlake(
            ProbeRequest {
                target: ProbeDestination::Tensorlake {
                    name: "x".into(),
                    recipe: "test-recipe".into(),
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            },
            f.tensorlake.clone(),
        )
        .await
        .unwrap_err();
    assert!(error.to_string().contains("API key"));
}

/// A fresh cached Tensorlake checkpoint must not bypass a shared recipe's
/// Podman-only base. Refusal happens before a host row, SSH key or provider
/// operation is created, even though the old checkpoint remains owned.
#[farhelm_testtrace::test]
async fn container_recipe_probe_refuses_a_retained_tensorlake_checkpoint() {
    let f = fixture(false).await;
    f.seed_prepared().await;
    let mut recipe = crate::environment::recipes::tests_support::save();
    recipe.base = RecipeBase::ContainerImage {
        reference: "example.test/team/dev:latest".into(),
        user: "dev".into(),
    };
    f.harness
        .store
        .update_tensorlake_recipe("test-recipe".into(), recipe)
        .await
        .unwrap()
        .unwrap();
    assert!(
        f.tensorlake
            .builds()
            .fresh_prepared_snapshot("test-recipe")
            .await
            .unwrap()
            .is_some()
    );
    assert!(!f.root.path().join("tensorlake/ssh-key/id_ed25519").exists());
    let error = f
        .service
        .probe_tensorlake(
            ProbeRequest {
                target: ProbeDestination::Tensorlake {
                    name: "Workspace".into(),
                    recipe: "test-recipe".into(),
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            },
            f.tensorlake.clone(),
        )
        .await
        .unwrap_err();
    assert!(error.to_string().contains("cannot run on Tensorlake"));
    assert!(!f.root.path().join("api/events.jsonl").exists());
    assert!(!f.root.path().join("tensorlake/ssh-key/id_ed25519").exists());
    assert_eq!(f.harness.store.list_hosts().await.unwrap().len(), 1);
}

/// A generated name is not proof that this helm created the sandbox. A
/// collision must fail before any host preparation or credential work, and
/// deleting the failed entry must reveal the untouched sandbox as a leftover.
#[farhelm_testtrace::test]
async fn an_unrequested_name_collision_refuses_setup_and_delete_leaves_it_alone() {
    let f = fixture(false).await;
    let ProbeResponse::TensorlakeProvisionable {
        probe_id, sandbox, ..
    } = f
        .probe(ProbeDestination::Tensorlake {
            name: "Test host".into(),
            recipe: "test-recipe".into(),
        })
        .await
    else {
        panic!("expected a creation plan")
    };
    let mut foreign = f.model();
    let created = foreign
        .create(&CreateSandbox {
            name: sandbox.clone(),
            source: SandboxSource::Image("example/systemd".into()),
            resources: Resources {
                cpus: 2.0,
                memory_mb: 4096,
                disk_mb: 20480,
            },
            timeout_secs: 0,
            auto_resume: false,
            max_pending_secs: 900,
        })
        .unwrap();
    foreign.plant_snapshot(&created.sandbox_id);
    std::fs::write(
        f.root.path().join("api/state.json"),
        serde_json::to_vec(&foreign).unwrap(),
    )
    .unwrap();
    assert_eq!(foreign.get(&sandbox).unwrap().id, created.sandbox_id);
    let backend_events = f.root.path().join("backend/events.jsonl");
    assert!(!backend_events.exists(), "premise: no backend work ran");

    let accepted = f.service.start_add(answered(probe_id)).await.unwrap();
    let failed = f.finish(accepted.host_id).await;
    assert_eq!(failed.status, RunStatus::Failed);
    // The whole text: no advice to run setup again, which would only find the
    // same sandbox.
    assert_eq!(
        failed.message.as_deref().unwrap(),
        format!(
            "A sandbox named {sandbox} already exists, but Farhelm has no record of asking for it. \
             Delete this host entry and add a new host. Deleting this entry leaves the existing sandbox untouched"
        )
    );
    assert!(
        !backend_events.exists(),
        "refusal precedes preparation and delivery"
    );
    let row = f
        .harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == accepted.host_id)
        .unwrap();
    let binding = row.tensorlake.as_ref().unwrap();
    assert!(binding.sandbox_id.is_none() && binding.pending_create_at.is_none());
    assert!(row.remote_farhelm.is_none() && row.remote_state_dir.is_none());
    assert_eq!(
        f.model(),
        foreign,
        "setup leaves foreign resources unchanged"
    );
    let OrphanDiscovery::Ok { sandboxes } = f.tensorlake.orphan_sandboxes().await.discovery else {
        panic!("expected successful discovery while the local row reserves the name");
    };
    assert!(
        !sandboxes
            .iter()
            .any(|leftover| leftover.id == created.sandbox_id)
    );

    let api_events = f.root.path().join("api/events.jsonl");
    let before_delete = std::fs::read(&api_events).unwrap();
    let proof = f.tensorlake.delete_sandbox(&row).await.unwrap();
    assert_eq!(
        std::fs::read(&api_events).unwrap(),
        before_delete,
        "a never-requested row must not even look the name up during deletion"
    );
    f.harness
        .store
        .remove_host_row(row.id, Some(&proof))
        .await
        .unwrap();
    assert_eq!(
        f.model(),
        foreign,
        "deletion leaves the sandbox and snapshots intact"
    );
    let OrphanDiscovery::Ok { sandboxes } = f.tensorlake.orphan_sandboxes().await.discovery else {
        panic!("expected successful discovery after removing the local row");
    };
    assert!(
        sandboxes
            .iter()
            .any(|leftover| leftover.id == created.sandbox_id)
    );
}

/// Every sandbox a session owns is created with the 30-minute idle timeout
/// (R-NV79D), so a forgotten one stops billing for compute. A session-owned
/// row can outlive its launch without a sandbox (the helm stopped before the
/// create, or cleanup failed), and Hosts still offers the ordinary setup retry
/// for it. That retry carries no session, so both the copied plan and the
/// actual create must get the timeout from the row's ownership. With no
/// last session to delete, the plan must also explain how to clean up.
#[farhelm_testtrace::test]
async fn setup_retry_on_a_leftover_session_owned_row_keeps_the_idle_timeout() {
    let f = fixture(true).await;
    let sandbox = "farhelm-sess-test-leftover";
    let size = f
        .harness
        .store
        .tensorlake_recipe_row("test-recipe")
        .await
        .unwrap()
        .unwrap()
        .0
        .size
        .unwrap();
    let host = f
        .harness
        .store
        .register_session_sandbox(NewTensorlakeHost {
            destination: crate::tensorlake::ssh::destination(sandbox),
            entry: NewHostEntry::new(Some("Leftover sandbox")).unwrap(),
            sandbox: sandbox.into(),
            recipe: "test-recipe".into(),
            resources: size,
        })
        .await
        .unwrap();
    f.harness.manager.sync_registry().await.unwrap();
    assert!(
        f.model()
            .sandboxes
            .iter()
            .all(|entry| entry.name.as_deref() != Some(sandbox)),
        "premise: the leftover row has no sandbox yet"
    );

    let ProbeResponse::TensorlakeProvisionable {
        probe_id,
        scope,
        confirmation,
        ..
    } = f.probe(ProbeDestination::TensorlakeHost { host }).await
    else {
        panic!("expected an offer to finish the session-owned host")
    };
    assert_eq!(scope.ownership, CreationOwnership::Session);
    assert!(scope.allow_build && scope.allow_prepare);
    assert!(confirmation.contains("Sandbox session · Recipe:"));
    assert!(confirmation.contains("build a missing snapshot"));
    assert!(confirmation.contains("after 30 minutes without a Farhelm connection"));
    assert!(confirmation.contains(
        "Deleting its last session irreversibly removes the sandbox, every process, its files and \
         snapshots, except any snapshot that a recipe on this helm uses as its base."
    ));
    assert!(confirmation.contains("If the sandbox has no sessions, delete it in Hosts."));
    assert!(!confirmation.contains("Usage Credits"));
    let accepted = f.service.start_add(answered(probe_id)).await.unwrap();
    let view = f.finish(accepted.host_id).await;
    assert_eq!(view.status, RunStatus::Completed, "{:?}", view.message);
    let model = f.model();
    let created = model
        .sandboxes
        .iter()
        .find(|entry| entry.name.as_deref() == Some(sandbox))
        .expect("the retry created the row's sandbox");
    assert_eq!(created.timeout_secs, 1800);
    assert!(!created.auto_resume);
}

/// Initial Add builds and prepares once, then boots a host without reinstalling.
/// Rerun retains ordinary installation on that same sandbox; otherwise recovery
/// would silently depend on the recipe's current prepared cache. A change
/// to a container base cannot replace the host's allocation on that rerun.
#[farhelm_testtrace::test]
async fn managed_add_uses_preparation_and_rerun_installs_on_the_same_sandbox() {
    let f = fixture(true).await;
    let accepted = f.add().await;
    assert!(
        f.harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .any(|row| row.id == accepted.host_id)
    );
    let view = f.finish(accepted.host_id).await;
    assert_eq!(view.status, RunStatus::Completed, "{:?}", view.message);
    assert_eq!(view.steps[0].step, "build-snapshot");
    assert!(view.steps.iter().any(|s| s.step == "attach-supervisor"));
    assert!(!view.steps.iter().any(|s| s.step == "set-up-farhelm"));
    let row = f
        .harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.id == accepted.host_id)
        .unwrap();
    assert!(row.yolo_without_asking);
    assert!(
        !row.commands_without_asking
            && !row.links_without_asking
            && !row.local_links_without_asking
    );
    let model = f.model();
    assert_eq!(model.live_sandboxes().len(), 1);
    assert_eq!(
        model.sandboxes.len(),
        3,
        "one builder, one preparer and one host"
    );
    let sandbox = model.live_sandboxes().pop().unwrap();
    let created = model.sandboxes.iter().find(|s| s.id == sandbox.id).unwrap();
    assert_eq!(created.timeout_secs, 0);
    assert!(!created.auto_resume);
    let host_target = format!("ssh:{}", row.destination.as_deref().unwrap());
    let events = f.backend_events();
    assert!(
        !events
            .iter()
            .any(|event| event["target"] == host_target && event["event"] == "install-farhelm")
    );
    let before_rerun = events.len();
    let allocated = row
        .environment_binding()
        .unwrap()
        .handle
        .allocated_size()
        .unwrap();
    let mut edit = crate::environment::recipes::tests_support::save();
    edit.base = RecipeBase::ContainerImage {
        reference: "example.test/team/dev".into(),
        user: "dev".into(),
    };
    edit.size.as_mut().unwrap().cpus = allocated.cpus + 1;
    f.harness
        .store
        .update_tensorlake_recipe("test-recipe".into(), edit)
        .await
        .unwrap()
        .unwrap();
    let ProbeResponse::TensorlakeProvisionable {
        probe_id,
        resources,
        ..
    } = f
        .probe(ProbeDestination::TensorlakeHost { host: row.id })
        .await
    else {
        panic!("expected rerun plan")
    };
    assert_eq!(resources, allocated);
    f.service
        .start_add(AddRequest {
            consent: Some(SetupConsent::Answered),
            probe_id: probe_id.clone(),
        })
        .await
        .unwrap();
    assert_eq!(f.finish(row.id).await.status, RunStatus::Completed);
    assert!(
        f.service.start_add(answered(probe_id)).await.is_err(),
        "one-use confirmation"
    );
    assert_eq!(
        f.model().sandboxes.len(),
        3,
        "rerun creates neither builder, preparer nor host"
    );
    assert!(
        f.backend_events()[before_rerun..]
            .iter()
            .any(|event| event["target"] == host_target && event["event"] == "install-farhelm"),
        "ordinary rerun still installs Farhelm"
    );
}

/// A held first preparation keeps its durable explanation visible while step
/// messages change. A second Add reuses the exact cache and performs no further
/// preparation or installation, so the optimization is observable at both the
/// confirmation and execution boundaries.
#[farhelm_testtrace::test]
async fn lazy_preparation_explains_its_wait_and_fresh_cache_skips_installation() {
    let f = fixture(false).await;
    f.backend_config(serde_json::json!({"default": {"hold_actions": true}}));
    let ProbeResponse::TensorlakeProvisionable {
        probe_id,
        confirmation,
        steps,
        ..
    } = f
        .probe(ProbeDestination::Tensorlake {
            name: "First host".into(),
            recipe: "test-recipe".into(),
        })
        .await
    else {
        panic!("first Add plan")
    };
    let explanation = "Farhelm prepares a snapshot on first use, after a rebuild or Farhelm update, \
                       or when the prepared snapshot is more than 24 hours old.";
    let prepare = steps
        .steps
        .iter()
        .find(|step| step.id == "prepare-snapshot")
        .unwrap();
    assert_eq!(prepare.explanation.as_deref(), Some(explanation));
    assert!(confirmation.contains(explanation));
    let first = f.service.start_add(answered(probe_id)).await.unwrap();
    f.wait_for_backend("prepare-sandbox").await;
    let waiting = f.service.view(first.host_id).await.unwrap();
    assert_eq!(waiting.status, RunStatus::Running);
    let prepare = waiting
        .steps
        .iter()
        .find(|step| step.step == "prepare-snapshot")
        .unwrap();
    assert_eq!(prepare.status, StepStatus::Running);
    assert_eq!(prepare.explanation.as_deref(), Some(explanation));
    assert!(
        listed_as_unfinished(&f, first.host_id).await,
        "a first setup is marked too; only its listed run keeps Hosts from offering setup again (R-RHMWC)"
    );
    assert!(
        f.model().sandboxes.iter().all(|sandbox| !sandbox
            .name
            .as_deref()
            .is_some_and(|name| name.starts_with("farhelm-host-"))),
        "the preparation gate precedes host creation"
    );
    f.backend_config(serde_json::json!({}));
    assert_eq!(f.finish(first.host_id).await.status, RunStatus::Completed);
    let state = f
        .harness
        .store
        .tensorlake_recipe_row("test-recipe")
        .await
        .unwrap()
        .unwrap()
        .1;
    let prepared = state.prepared.unwrap();
    let before_model = f.model();
    let before_events = f.backend_events();
    assert_eq!(
        before_model.sandboxes.len(),
        2,
        "built source was seeded; only preparer and first host are new"
    );
    assert_eq!(
        before_events
            .iter()
            .filter(|event| event["event"] == "finish-snapshot-install")
            .count(),
        1
    );
    let ProbeResponse::TensorlakeProvisionable {
        probe_id,
        confirmation,
        steps,
        ..
    } = f
        .probe(ProbeDestination::Tensorlake {
            name: "Second host".into(),
            recipe: "test-recipe".into(),
        })
        .await
    else {
        panic!("fresh Add plan")
    };
    assert!(!steps.steps.iter().any(|step| step.id == "prepare-snapshot"));
    assert!(!confirmation.contains("Prepare snapshot"));
    assert!(confirmation.contains("prepare a snapshot if needed"));
    let second = f.service.start_add(answered(probe_id)).await.unwrap();
    let completed = f.finish(second.host_id).await;
    assert_eq!(
        completed.status,
        RunStatus::Completed,
        "{:?}",
        completed.message
    );
    assert!(
        !completed
            .steps
            .iter()
            .any(|step| step.step == "prepare-snapshot")
    );
    let after = f.model();
    let added = after
        .sandboxes
        .iter()
        .filter(|sandbox| {
            !before_model
                .sandboxes
                .iter()
                .any(|old| old.id == sandbox.id)
        })
        .collect::<Vec<_>>();
    assert_eq!(added.len(), 1, "fresh cache creates only the second host");
    assert_eq!(added[0].snapshot_id.as_deref(), Some(prepared.id.as_str()));
    let later = &f.backend_events()[before_events.len()..];
    assert!(
        !later.iter().any(|event| matches!(
            event["event"].as_str(),
            Some(
                "prepare-sandbox"
                    | "inspect"
                    | "upload-farhelm"
                    | "install-farhelm"
                    | "enable-supervisor"
                    | "finish-snapshot-install"
            )
        )),
        "fresh Add must not reinstall: {later:?}"
    );
}

/// The API can report Running before SSH accepts a channel. A prepared clone
/// must stay unadmitted and receive no credential operations until that separate
/// transport boundary succeeds, without running setup on the clone itself.
/// The recipe lock ends at Running so snapshot work can proceed while SSH waits.
#[farhelm_testtrace::test]
async fn prepared_clone_waits_for_ssh_before_admission_and_delivery() {
    let f = fixture(false).await;
    f.seed_prepared().await;
    f.backend_config(serde_json::json!({"default": {"hold_actions": true}}));
    let host = f.add().await.host_id;
    f.wait_for_backend("wait-tensorlake-ssh").await;
    drop(
        tokio::time::timeout(
            Duration::from_secs(2),
            f.tensorlake.builds().lock_snapshot_use("test-recipe"),
        )
        .await
        .expect("the Running clone no longer holds its source")
        .unwrap(),
    );
    let row = f
        .harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == host)
        .unwrap();
    assert!(
        row.tensorlake.as_ref().unwrap().sandbox_id.is_some(),
        "the API already created the clone"
    );
    assert!(row.remote_farhelm.is_none() && row.remote_state_dir.is_none());
    assert_eq!(f.harness.fleet.dials(host), 0);
    assert!(
        f.backend_events()
            .iter()
            .all(|event| event["event"] == "wait-tensorlake-ssh"),
        "no installation or credential work starts while SSH is held"
    );
    f.backend_config(serde_json::json!({}));
    assert_eq!(f.finish(host).await.status, RunStatus::Completed);
    let events = f.backend_events();
    let ready = events
        .iter()
        .position(|event| event["event"] == "wait-tensorlake-ssh")
        .unwrap();
    let delivery = events
        .iter()
        .position(|event| event["event"] == "remove-agent-credentials")
        .unwrap();
    assert!(ready < delivery);
    assert!(
        !events
            .iter()
            .any(|event| event["event"] == "prepare-sandbox")
    );
}

/// The checkpoint-safety hook is an actual success boundary for the engine.
/// Refusing copied state or refusing final cleanup must stop before snapshot
/// creation and before allocating a host. The hook fake proves propagation;
/// filesystem removal and fresh clone identities have separate real proofs.
#[farhelm_testtrace::test]
async fn preparation_refusal_never_checkpoints_or_creates_a_host_clone() {
    for action in ["check-supervisor-state", "finish-snapshot-install"] {
        let f = fixture(false).await;
        f.backend_config(serde_json::json!({"default": {"fail_action": action, "message": "retained supervisor state"}}));
        let accepted = f.add().await;
        let failed = f.finish(accepted.host_id).await;
        assert_eq!(failed.status, RunStatus::Failed);
        assert!(
            failed
                .steps
                .iter()
                .any(|step| step.step == "prepare-snapshot" && step.status == StepStatus::Failed)
        );
        assert!(
            f.backend_events()
                .iter()
                .any(|event| event["event"] == action),
            "premise: refusal came from the intended hook"
        );
        let model = f.model();
        assert_eq!(model.sandboxes.len(), 1, "only the preparer was created");
        assert!(
            model.sandboxes[0]
                .name
                .as_deref()
                .is_some_and(|name| name.starts_with("farhelm-prepare-"))
        );
        assert_eq!(model.sandboxes[0].status, "terminated");
        let events = std::fs::read_to_string(f.root.path().join("api/events.jsonl")).unwrap();
        assert!(
            !events
                .lines()
                .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
                .any(|event| event["op"] == "create_snapshot"),
            "refusal must prevent checkpoint: {events}"
        );
        let row = f
            .harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == accepted.host_id)
            .unwrap();
        let binding = row.tensorlake.unwrap();
        assert!(binding.sandbox_id.is_none() && binding.pending_create_at.is_none());
        assert!(
            row.remote_farhelm.is_none()
                && row.remote_state_dir.is_none()
                && row.host_identity.is_none()
        );
        assert_eq!(f.harness.fleet.dials(row.id), 0);
        assert!(
            !f.backend_events().iter().any(|event| matches!(
                event["event"].as_str(),
                Some(
                    "read-agent-settings"
                        | "wrote-claude-settings"
                        | "wrote-agent-credentials"
                        | "sweep-agent-credentials-copies"
                        | "remove-agent-credentials"
                        | "configure-github-helper"
                        | "sweep-github-token-copies"
                        | "remove-github-token"
                )
            )),
            "preparer receives no credential delivery"
        );
    }
}

/// An uncertain create may become visible after a helm restart and after a
/// different prepared snapshot replaces its source. Its own saved facts must
/// survive both an outstanding request and an observed ID, without opening
/// dialing early or reinstalling from the later recipe's metadata.
#[farhelm_testtrace::test]
async fn prepared_create_recovers_its_exact_install_facts_after_restart() {
    for recorded_id in [false, true] {
        let f = fixture(false).await;
        let selected = f.seed_prepared().await;
        let original = f
            .harness
            .store
            .tensorlake_recipe_row("test-recipe")
            .await
            .unwrap()
            .unwrap()
            .1
            .prepared
            .unwrap();
        std::fs::write(
            f.root.path().join("api/config.json"),
            r#"{"fail":{"create_sandbox":{"status":500,"message":"reply lost"}}}"#,
        )
        .unwrap();
        let host = f.add().await.host_id;
        assert_eq!(f.finish(host).await.status, RunStatus::Failed);
        let row = f
            .harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert!(row.tensorlake.as_ref().unwrap().pending_create_at.is_some());
        assert!(row.remote_farhelm.is_none() && row.remote_state_dir.is_none());
        assert_eq!(
            f.harness
                .store
                .tensorlake_prepared_install(host)
                .await
                .unwrap(),
            Some(selected.clone())
        );
        let mut model = f.model();
        let created = model
            .create(&CreateSandbox {
                name: row.tensorlake.as_ref().unwrap().sandbox.clone(),
                source: SandboxSource::Snapshot(original.id),
                resources: Resources {
                    cpus: 2.0,
                    memory_mb: 4096,
                    disk_mb: 20480,
                },
                timeout_secs: 0,
                auto_resume: false,
                max_pending_secs: 900,
            })
            .unwrap();
        let latest_snapshot = model.plant_snapshot("laterpreparer");
        std::fs::write(
            f.root.path().join("api/state.json"),
            serde_json::to_vec(&model).unwrap(),
        )
        .unwrap();
        if recorded_id {
            assert!(
                f.harness
                    .store
                    .set_tensorlake_sandbox_id(
                        host,
                        &created.sandbox_id,
                        &crate::tensorlake::reach::fingerprint_of("fixture-key")
                    )
                    .await
                    .unwrap()
            );
        }
        f.harness
            .store
            .update_tensorlake_recipe_state("test-recipe", move |_, state| {
                let current = state.prepared.as_mut().unwrap();
                current.id = latest_snapshot;
                current.farhelm_version = "a-different-helm-build".into();
                current.facts.home = "/home/later-user".into();
                current.facts.farhelm_path = "/later/farhelm".into();
                current.facts.state_dir = "/later/state".into();
            })
            .await
            .unwrap()
            .unwrap();
        std::fs::write(f.root.path().join("api/config.json"), "{}").unwrap();
        let f = f.restart().await;
        assert_eq!(
            f.harness
                .store
                .tensorlake_prepared_install(host)
                .await
                .unwrap(),
            Some(selected.clone())
        );
        assert_eq!(
            f.harness.fleet.dials(host),
            0,
            "saved facts remain unadmitted across restart"
        );
        let ProbeResponse::TensorlakeProvisionable {
            probe_id,
            steps,
            confirmation,
            ..
        } = f.probe(ProbeDestination::TensorlakeHost { host }).await
        else {
            panic!("prepared recovery offer")
        };
        // The steps and the sentence about snapshots are read together, so
        // they must agree on whether anything new can be made (R-GD1VE).
        let promised = |id: &str| {
            let step = steps.steps.iter().find(|step| step.id == id).unwrap();
            assert!(confirmation.contains(&step.name), "{confirmation}");
            step.name.clone()
        };
        let (snapshot, create) = (promised("build-snapshot"), promised("create-sandbox"));
        let builds_nothing = confirmation.contains("Setup will not build or prepare a snapshot.");
        assert_eq!(builds_nothing, recorded_id, "{confirmation}");
        if recorded_id {
            assert_eq!(
                snapshot,
                "Skip snapshot build (this host's sandbox was already created)"
            );
            assert!(create.starts_with("Use existing sandbox"), "{create}");
            assert!(!create.contains("snapshot"), "{create}");
        } else {
            assert!(snapshot.contains("only if"), "{snapshot}");
            assert!(create.starts_with("Find or create sandbox"), "{create}");
            assert!(create.ends_with("from the prepared snapshot"), "{create}");
        }
        assert!(
            !steps.steps.iter().any(|step| step.id == "prepare-snapshot"),
            "recovering the chosen clone must not promise renewal of the now-stale recipe cache"
        );
        assert!(!steps.steps.iter().any(|step| step.id == "set-up-farhelm"));
        // This clean recovery bypasses the ordinary install plan. It still
        // has to retire advice from the previous installation.
        f.harness
            .store
            .save_provisioning_warning(
                host,
                ProvisioningOperation::Update,
                vec!["old command".into()],
            )
            .await
            .unwrap();
        assert!(
            f.harness
                .store
                .provisioning_warnings()
                .await
                .unwrap()
                .contains_key(&host)
        );
        f.service.start_add(answered(probe_id)).await.unwrap();
        let completed = f.finish(host).await;
        assert!(
            !f.harness
                .store
                .provisioning_warnings()
                .await
                .unwrap()
                .contains_key(&host)
        );
        assert_eq!(
            completed.status,
            RunStatus::Completed,
            "{:?}",
            completed.message
        );
        let row = f
            .harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(
            row.remote_farhelm.as_deref(),
            selected.farhelm_path.to_str()
        );
        assert_eq!(row.remote_state_dir.as_deref(), selected.state_dir.to_str());
        assert_eq!(
            row.tensorlake.unwrap().sandbox_id.as_deref(),
            Some(created.sandbox_id.as_str())
        );
        assert!(
            f.harness
                .store
                .tensorlake_prepared_install(host)
                .await
                .unwrap()
                .is_none(),
            "admission consumes the transient facts"
        );
        let stamp: String = f
            .harness
            .store
            .conn()
            .call("inspect recovered credential home", move |conn| {
                Ok(conn.query_row(
                    "SELECT tensorlake_credential_delivery FROM hosts WHERE id = ?1",
                    [host],
                    |row| row.get(0),
                )?)
            })
            .await
            .unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&stamp).unwrap()["home"],
            selected.home.to_str().unwrap()
        );
        assert_eq!(
            f.model().sandboxes.len(),
            1,
            "recovery adopts the one exact clone"
        );
        assert!(
            !f.backend_events().iter().any(|event| matches!(
                event["event"].as_str(),
                Some("prepare-sandbox" | "inspect" | "install-farhelm" | "enable-supervisor")
            )),
            "recovery must not reinstall or inspect a booted prepared clone"
        );
    }
}

/// Why: a sandbox whose Farhelm sealed it is being deleted, and setting it
/// up again would replace its deleting state, and with it a failed
/// deletion's reason and Retry, with the setup's own hold. Spec: a setup plan
/// captured for an existing sandbox is refused once the host is known
/// sealed, before any hold or provider work, and leaves no run behind.
#[farhelm_testtrace::test]
async fn setup_of_a_sealed_sandbox_is_refused_before_it_takes_the_host() {
    let f = fixture(false).await;
    let host = f.legacy_host().await;
    let ProbeResponse::TensorlakeProvisionable { probe_id, .. } =
        f.probe(ProbeDestination::TensorlakeHost { host }).await
    else {
        panic!("ordinary recovery offer")
    };
    f.harness.manager.note_sealed(host);
    let before = f
        .harness
        .manager
        .status(host)
        .expect("the legacy host has an actor");
    assert!(
        matches!(before.state, HostState::Deleting { .. }),
        "{:?}",
        before.state
    );
    let refusal = f
        .service
        .start_add(answered(probe_id))
        .await
        .expect_err("a sealed sandbox cannot be set up again");
    assert!(
        format!("{refusal:#}").contains("being deleted"),
        "{refusal:#}"
    );
    let after = f
        .harness
        .manager
        .status(host)
        .expect("the legacy host keeps its actor");
    assert_eq!(after.state, before.state, "the seal stays visible");
    // The seal overlays state, while a hold still advances the actor's incarnation.
    assert_eq!(
        after.incarnation, before.incarnation,
        "setup took a connection hold"
    );
    assert!(
        !retains_run(&f.service, host).await,
        "no run remains after refusal"
    );
    assert!(
        !f.service.memory.lock().await.busy.contains(&host),
        "setup took no claim"
    );
    assert!(
        f.backend_events().is_empty(),
        "no provider work started: {:?}",
        f.backend_events()
    );
}

/// Whether `host` has a run in the list the UI channel pushes as host progress.
async fn retains_run(service: &ProvisioningService, host: HostId) -> bool {
    let runs = service.runs().await.runs;
    runs.iter().any(|run| run.host_id == host)
}

/// The live state and the deletion seal each block a rerun. Test an active
/// deletion separately because it need not have reached the supervisor yet.
#[derive(Clone, Copy, Debug)]
enum SetupRerunBarrier {
    Suspended,
    Deleting,
    SealedWhileDeleting,
    SealedAfterFailedDelete,
}

impl SetupRerunBarrier {
    const ALL: [Self; 4] = [
        Self::Suspended,
        Self::Deleting,
        Self::SealedWhileDeleting,
        Self::SealedAfterFailedDelete,
    ];

    /// Park the fixture's actor before a probe or confirmation so a connector
    /// cannot replace the lifecycle state under test.
    async fn publish(self, fixture: &Fixture, host: HostId) -> &'static str {
        let manager = &fixture.harness.manager;
        let shown = match self {
            Self::Suspended => HostState::Suspended {
                observed_at: 1,
                suspension: Some(crate::store::EnvironmentSuspension {
                    at: 1,
                    cause: farhelm_proto::SuspendCause::User,
                }),
                resume_failed: None,
            },
            Self::Deleting | Self::SealedWhileDeleting | Self::SealedAfterFailedDelete => {
                HostState::Deleting { failure: None }
            }
        };
        assert!(manager.hold_connection(host, shown.clone()).await);
        assert_eq!(manager.state(host), Some(shown));
        assert!(!manager.is_sealed(host));

        match self {
            Self::Suspended => "suspended",
            Self::Deleting => "being deleted",
            Self::SealedWhileDeleting => {
                manager.note_sealed(host);
                assert!(manager.is_sealed(host));
                assert!(!manager.sealed_failed(host));
                "this sandbox is being deleted, so it cannot be set up again"
            }
            Self::SealedAfterFailedDelete => {
                manager.note_sealed(host);
                manager.sealed_outcome(host, Some("sandbox deletion timed out".into()));
                assert!(manager.sealed_failed(host));
                "use Retry to finish deleting it"
            }
        }
    }

    /// Retry applies only after destruction has failed and Hosts offers it.
    fn assert_refusal(self, error: anyhow::Error, reason: &str) {
        let text = format!("{error:#}");
        assert!(text.contains(reason), "{self:?}: {text}");
        assert_eq!(
            text.contains("use Retry"),
            matches!(self, Self::SealedAfterFailedDelete),
            "{self:?}: {text}"
        );
    }
}

/// A probe refuses while the sandbox is suspended or being deleted. A
/// refused click has no authority to generate a key or retain a setup offer.
#[farhelm_testtrace::test]
async fn a_setup_rerun_probe_refuses_before_creating_the_key_or_plan() {
    for barrier in SetupRerunBarrier::ALL {
        let f = fixture(false).await;
        let host = f.legacy_host().await;
        let reason = barrier.publish(&f, host).await;
        let shown = f.harness.manager.state(host);
        let key = f.host_key_path();
        assert!(!key.exists());
        assert!(f.service.memory.lock().await.tensorlake_plans.is_empty());

        let refusal = f
            .service
            .probe_tensorlake(
                ProbeRequest {
                    target: ProbeDestination::TensorlakeHost { host },
                    remote_farhelm: None,
                    remote_state_dir: None,
                    new_entry: None,
                },
                f.tensorlake.clone(),
            )
            .await
            .expect_err("this sandbox cannot offer setup now");

        barrier.assert_refusal(refusal, reason);
        assert!(!key.exists(), "{barrier:?} probe created a host key");
        assert!(f.service.memory.lock().await.tensorlake_plans.is_empty());
        assert_eq!(f.harness.manager.state(host), shown);
        assert!(f.backend_events().is_empty());
    }
}

/// A setup offer can remain open while the sandbox is suspended or deletion
/// starts. Refusal must preserve the old run, the lifecycle display and the
/// fleet revision so the Hosts row never observes a replacement run.
#[farhelm_testtrace::test]
async fn a_setup_confirmation_refuses_before_replacing_failed_progress() {
    for barrier in SetupRerunBarrier::ALL {
        let f = fixture(false).await;
        let host = f.legacy_host().await;
        let earlier = farhelm_proto::provisioning::ProvisioningView {
            host_id: host,
            run_id: Some("earlier-setup".into()),
            operation: Some(farhelm_proto::provisioning::ProvisioningOperation::Add),
            status: RunStatus::Failed,
            steps: Vec::new(),
            message: Some("earlier setup failed".into()),
            outcome_unknown: false,
            duplicate_identity: None,
        };
        f.service
            .memory
            .lock()
            .await
            .runs
            .insert(host, earlier.clone());
        let key = f.host_key_path();
        assert!(!key.exists(), "the fixture starts without a host key");
        let ProbeResponse::TensorlakeProvisionable { probe_id, .. } =
            f.probe(ProbeDestination::TensorlakeHost { host }).await
        else {
            panic!("ordinary recovery offer")
        };
        assert!(key.is_file(), "an accepted probe ensures the fixture's key");
        assert_eq!(
            f.service.runs().await.runs.as_slice(),
            std::slice::from_ref(&earlier)
        );
        let reason = barrier.publish(&f, host).await;
        let manager = &f.harness.manager;
        // The feed revision belongs to the whole fleet. Park the unrelated
        // local actor so its retries cannot publish during the confirmation.
        let local = crate::rest_harness::local_id(&f.harness.store).await;
        let local_state = manager.state(local).expect("local fixture actor");
        assert!(manager.hold_connection(local, local_state).await);
        let before = manager.status(host).unwrap();
        let revision = manager.events().revision();

        let refusal = f
            .service
            .start_add(answered(probe_id))
            .await
            .expect_err("this sandbox cannot accept the earlier offer");

        barrier.assert_refusal(refusal, reason);
        assert_eq!(f.service.runs().await.runs, [earlier]);
        assert!(!f.service.memory.lock().await.busy.contains(&host));
        let after = manager.status(host).unwrap();
        assert_eq!(after.state, before.state);
        assert_eq!(after.incarnation, before.incarnation);
        assert_eq!(manager.events().revision(), revision);
        assert!(f.backend_events().is_empty());
    }
}

/// Why: a Suspend, Resume or removal of a sandbox holds its provisioning lock
/// for minutes, and a setup run again waits holding the confirmations' lock
/// every Add host's confirmation shares, so waiting would stall every other
/// confirmation behind one host's lifecycle and keep the GUI's channel waiting
/// on this one. The refusal carries no busy marker: that marker promises that
/// sending the same request again after the wait can succeed, and this
/// confirmation's plan is already spent. The refusal comes before the run's
/// claim, so it leaves the sandbox's earlier failed setup (and the Re-run it
/// offers) listed as it was, rather than replacing it with a claim it then
/// withdraws. Spec: with a failed earlier setup's progress retained (the
/// boundary under test: seeded directly, as the run that failed would leave
/// it) and the sandbox's provisioning lock held throughout, the confirmation of
/// its setup's plan is refused at once with 409, no busy marker, and words
/// saying to run setup again once the other operation finishes; the earlier
/// run, by its run id and failed status, is still the sandbox's listed
/// progress, and no provider work started. With the lock free again, a fresh
/// plan for the same sandbox is accepted.
#[farhelm_testtrace::test]
async fn a_setup_run_again_on_a_busy_sandbox_is_refused_at_once() {
    let f = fixture(false).await;
    let host = f.legacy_host().await;
    let ProbeResponse::TensorlakeProvisionable { probe_id, .. } =
        f.probe(ProbeDestination::TensorlakeHost { host }).await
    else {
        panic!("ordinary recovery offer")
    };
    let earlier = farhelm_proto::provisioning::ProvisioningView {
        host_id: host,
        run_id: Some("earlier-setup".into()),
        operation: Some(farhelm_proto::provisioning::ProvisioningOperation::Add),
        status: RunStatus::Failed,
        steps: Vec::new(),
        message: None,
        outcome_unknown: false,
        duplicate_identity: None,
    };
    f.service
        .memory
        .lock()
        .await
        .runs
        .insert(host, earlier.clone());
    let held = f.harness.manager.host_provision_lock(host).await;
    // Bounded from outside: a confirmation that waited for the lock would wait for as long as this test holds it.
    let refusal = tokio::time::timeout(
        Duration::from_secs(15),
        f.service.start_add(answered(probe_id)),
    )
    .await
    .expect("the confirmation answers while the host's lock is still held")
    .expect_err("a busy sandbox is not set up");
    assert!(
        format!("{refusal:#}").contains("run setup again"),
        "{refusal:#}"
    );
    let response = crate::provisioning::provisioning_error(refusal);
    assert_eq!(response.status(), axum::http::StatusCode::CONFLICT);
    assert!(
        !response
            .headers()
            .contains_key(farhelm_proto::http::HOST_BUSY_HEADER),
        "no busy marker: the plan is spent, so waiting cannot make the same request succeed"
    );
    let listed: Vec<_> = f
        .service
        .runs()
        .await
        .runs
        .into_iter()
        .filter(|run| run.host_id == host)
        .collect();
    assert_eq!(
        listed,
        [earlier],
        "the earlier failed setup is still the sandbox's progress"
    );
    assert!(
        f.backend_events().is_empty(),
        "no provider work started: {:?}",
        f.backend_events()
    );

    drop(held);
    let ProbeResponse::TensorlakeProvisionable { probe_id, .. } =
        f.probe(ProbeDestination::TensorlakeHost { host }).await
    else {
        panic!("ordinary recovery offer")
    };
    f.service
        .start_add(answered(probe_id))
        .await
        .expect("with the lock free the setup starts");
}

/// Migrated image and snapshot recipes have no built snapshot, but their old
/// hosts already own a sandbox. Rerun must skip the builder by durable ID and
/// by name while the pending-create marker survives a lost ID write,
/// regardless of that empty recipe build state.
#[farhelm_testtrace::test]
async fn rerun_of_an_existing_sandbox_skips_building_even_without_a_recipe_snapshot() {
    for lost_id in [false, true] {
        let f = fixture(false).await;
        let host = f.legacy_host().await;
        let ProbeResponse::TensorlakeProvisionable {
            probe_id, steps, ..
        } = f.probe(ProbeDestination::TensorlakeHost { host }).await
        else {
            panic!("ordinary recovery offer")
        };
        assert!(
            steps.steps.iter().any(|step| step.id == "set-up-farhelm"),
            "a legacy unadmitted sandbox still authorizes ordinary installation"
        );
        assert!(!steps.steps.iter().any(|step| step.id == "prepare-snapshot"));
        f.service.start_add(answered(probe_id)).await.unwrap();
        assert_eq!(f.finish(host).await.status, RunStatus::Completed);
        let before = f.model();
        assert_eq!(before.live_sandboxes().len(), 1);
        let sandbox = before.live_sandboxes()[0].id.clone();
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.packages.clear();
        recipe.base = if lost_id {
            RecipeBase::TensorlakeSnapshot {
                snapshot_id: "oldusersnapshot".into(),
            }
        } else {
            RecipeBase::TensorlakeImage {
                image: "old/base".into(),
            }
        };
        f.harness
            .store
            .update_tensorlake_recipe("test-recipe".into(), recipe)
            .await
            .unwrap()
            .unwrap();
        f.harness
            .store
            .update_tensorlake_recipe_state("test-recipe", |_, state| *state = Default::default())
            .await
            .unwrap()
            .unwrap();
        if lost_id {
            f.harness
                .store
                .conn()
                .call("forget fixture sandbox id", move |conn| {
                    conn.execute(
                        "UPDATE hosts SET tensorlake_sandbox_id = NULL, tensorlake_pending_create_at = ?2 WHERE id = ?1",
                        rusqlite::params![host, crate::environment::recipes::now_secs()],
                    )?;
                    Ok(())
                })
                .await
                .unwrap();
        }
        assert!(
            f.harness
                .store
                .tensorlake_recipe_row("test-recipe")
                .await
                .unwrap()
                .unwrap()
                .1
                .snapshot
                .is_none()
        );
        let events_before_probe = std::fs::read(f.root.path().join("api/events.jsonl")).unwrap();
        let ProbeResponse::TensorlakeProvisionable {
            probe_id,
            steps,
            confirmation,
            ..
        } = f.probe(ProbeDestination::TensorlakeHost { host }).await
        else {
            panic!("rerun plan")
        };
        assert_eq!(
            std::fs::read(f.root.path().join("api/events.jsonl")).unwrap(),
            events_before_probe,
            "rerun probing must remain local"
        );
        if lost_id {
            assert!(
                steps.steps[0].name.contains("only if"),
                "a lookup by name may still need a settled create: {confirmation}"
            );
        } else {
            assert_eq!(
                steps.steps[0].name,
                "Skip snapshot build (this host's sandbox was already created)"
            );
            assert!(
                !confirmation.contains("Build the snapshot"),
                "{confirmation}"
            );
            assert!(steps.steps[1].name.starts_with("Use existing sandbox"));
        }
        f.service.start_add(answered(probe_id)).await.unwrap();
        let view = f.finish(host).await;
        assert_eq!(view.status, RunStatus::Completed, "{:?}", view.message);
        assert_eq!(view.steps[0].step, "build-snapshot");
        assert_eq!(view.steps[0].status, StepStatus::Skipped);
        let after = f.model();
        assert_eq!(after.sandboxes.len(), before.sandboxes.len());
        assert_eq!(after.live_sandboxes()[0].id, sandbox);
        assert!(
            f.harness
                .store
                .tensorlake_recipe_row("test-recipe")
                .await
                .unwrap()
                .unwrap()
                .1
                .snapshot
                .is_none()
        );
    }
}

/// Spec: setup run again on a host whose 20 GB disk is too small for the
/// recipe's 30 GB snapshot, built or prepared, fails with the disk's size, the
/// snapshot's size and both ways out. Nothing is created.
///
/// Why: the old advice, to give the recipe a larger disk or choose a larger
/// host, does nothing for a host that keeps the disk it was made with, so the
/// same error came back after every try.
#[farhelm_testtrace::test]
async fn a_rerun_on_a_disk_too_small_for_the_snapshot_says_what_works() {
    for prepared in [false, true] {
        let f = fixture(false).await;
        if prepared {
            f.seed_prepared().await;
        }
        let host = f.legacy_host().await;
        // As left by a setup that failed before it asked for a sandbox.
        f.harness
            .store
            .conn()
            .call("forget the fixture's sandbox", move |conn| {
                conn.execute(
                    "UPDATE hosts SET tensorlake_sandbox_id = NULL WHERE id = ?1",
                    [host],
                )?;
                Ok(())
            })
            .await
            .unwrap();
        let mut model = f.model();
        model.sandboxes.clear();
        std::fs::write(
            f.root.path().join("api/state.json"),
            serde_json::to_vec(&model).unwrap(),
        )
        .unwrap();
        f.harness
            .store
            .update_tensorlake_recipe_state("test-recipe", move |_, state| {
                if prepared {
                    state.prepared.as_mut().unwrap().disk_gb = 30;
                } else {
                    state.snapshot.as_mut().unwrap().disk_gb = 30;
                }
            })
            .await
            .unwrap()
            .unwrap();
        f.rerun(host).await;
        let view = f.finish(host).await;
        assert_eq!(view.status, RunStatus::Failed);
        assert_eq!(
            view.message.unwrap(),
            "This host's disk is 20 GB and can't change, but the recipe's snapshot needs 30 GB. \
             Rebuild the recipe's snapshot with a disk of at most 20 GB and run setup again, or \
             delete this host and add it again with a recipe disk of at least 30 GB"
        );
        assert!(f.model().sandboxes.is_empty(), "nothing was created");
    }
}

/// Spec: setup that fails for good on its sandbox says to delete the host, in
/// the run's message and on the host's own line, and nothing about running
/// setup again. That goes for a terminated sandbox and for an image that can't
/// run Farhelm. A refused SSH key says to register it. A failure that names no
/// step of its own, such as an outage, says to run setup again.
///
/// Why: setup used to add "run setup again" to every failure. After "Delete
/// this host" that contradicts the advice, and running it again fails the same
/// way every time.
#[farhelm_testtrace::test]
async fn setup_says_to_run_again_only_where_that_can_help() {
    enum Fault {
        Terminated,
        Outage,
        Backend(&'static str, &'static str),
    }
    let auth = crate::tensorlake::ssh::AUTH_REFUSED_MESSAGE;
    let delete = |what: &str| {
        format!(
            "{}. Delete this host and add a new one",
            what.trim_end_matches('.')
        )
    };
    for (fault, expected, final_) in [
        (
            Fault::Terminated,
            delete("Tensorlake terminated this sandbox: no reason given"),
            true,
        ),
        (
            Fault::Outage,
            "Tensorlake answered HTTP 503: busy; run setup again to continue".into(),
            false,
        ),
        (
            Fault::Backend("prepare-sandbox", NO_SYSTEMD),
            delete(NO_SYSTEMD),
            true,
        ),
        (
            Fault::Backend("check-supervisor-state", COPIED_STATE),
            delete(COPIED_STATE),
            true,
        ),
        (
            Fault::Backend("prepare-sandbox", auth),
            auth.to_string(),
            true,
        ),
        (
            Fault::Backend("prepare-sandbox", "Could not reach the sandbox"),
            "Could not reach the sandbox; run setup again to continue".into(),
            false,
        ),
    ] {
        let f = fixture(false).await;
        let host = f.legacy_host().await;
        match fault {
            Fault::Terminated => {
                let mut model = f.model();
                let id = model.sandboxes[0].id.clone();
                model.terminate(&id).unwrap();
                std::fs::write(
                    f.root.path().join("api/state.json"),
                    serde_json::to_vec(&model).unwrap(),
                )
                .unwrap();
            }
            Fault::Outage => std::fs::write(
                f.root.path().join("api/config.json"),
                r#"{"fail":{"get_sandbox":{"status":503,"message":"busy"}}}"#,
            )
            .unwrap(),
            Fault::Backend(action, message) => f.backend_config(serde_json::json!({"default": {
                "fail_action": action, "message": message, "fail_with_diagnosis": true,
            }})),
        }
        f.rerun(host).await;
        let view = f.finish(host).await;
        assert_eq!(view.status, RunStatus::Failed);
        assert_eq!(view.message.unwrap(), expected);
        let Some(HostState::Unreachable { last_error, .. }) = f.harness.manager.state(host) else {
            panic!("{expected}: {:?}", f.harness.manager.state(host));
        };
        if final_ {
            assert_eq!(last_error, expected);
        } else {
            assert!(last_error.contains("Run setup again"), "{last_error}");
        }
    }
}

/// The exact name may resolve just once on a rerun, before either setup
/// path reaches its create step. Save the ID for cleanup and report the
/// terminal answer there even though the provider now returns only 404.
#[farhelm_testtrace::test]
async fn rerun_keeps_the_first_termination_and_settles_the_pending_create() {
    use crate::tensorlake::reach::fingerprint_of;
    for prepared in [false, true] {
        let mut f = fixture(false).await;
        let store = &f.harness.store;
        let name = "farhelm-host-test-recovery";
        let host = store
            .register_tensorlake_host(NewTensorlakeHost {
                destination: crate::tensorlake::ssh::destination(name),
                entry: NewHostEntry::new(Some("Test host")).unwrap(),
                sandbox: name.into(),
                recipe: "test-recipe".into(),
                resources: f.recipe_size().await,
            })
            .await
            .unwrap();
        let sent = crate::environment::recipes::now_secs();
        let old = fingerprint_of("earlier-key");
        if prepared {
            let facts = f.seed_prepared().await;
            assert!(
                store
                    .set_tensorlake_prepared_create(host, sent, &old, &facts)
                    .await
                    .unwrap()
            );
        } else {
            assert!(
                store
                    .set_tensorlake_pending_create(host, Some((sent, old)))
                    .await
                    .unwrap()
            );
        }
        f.harness.manager.sync_registry().await.unwrap();
        let before = f.service.host_row(host).await.unwrap().tensorlake.unwrap();
        assert_eq!(before.sandbox_id, None);
        assert_eq!(before.pending_create_at, Some(sent));
        assert_eq!(
            store
                .tensorlake_prepared_install(host)
                .await
                .unwrap()
                .is_some(),
            prepared
        );
        assert!(f.model().sandboxes.is_empty());
        let api = Arc::new(E2eTensorlake::new(f.root.path().join("api"), f.root.path()).unwrap());
        *api.next_by_name.lock().unwrap() = Some(
            serde_json::from_value(serde_json::json!({
                "name": name, "id": "recovered", "status": "terminated",
                "termination_reason": "no_capacity", "error_details": "No free CPUs",
            }))
            .unwrap(),
        );
        f.tensorlake = f.tensorlake.with_api(api);

        f.rerun(host).await;
        let view = f.finish(host).await;
        assert_eq!(view.status, RunStatus::Failed);
        assert_eq!(view.steps[1].step, "create-sandbox");
        assert_eq!(view.steps[1].status, StepStatus::Failed);
        assert_eq!(
            view.message.unwrap(),
            "Tensorlake terminated this sandbox: no capacity available — No free CPUs. Delete this host and add a new one"
        );
        let after = f.service.host_row(host).await.unwrap().tensorlake.unwrap();
        assert_eq!(after.sandbox_id.as_deref(), Some("recovered"));
        assert_eq!(after.pending_create_at, None);
        assert_eq!(after.key, Some(fingerprint_of("fixture-key")));
        assert!(f.model().sandboxes.is_empty());
        assert!(f.backend_events().is_empty());
    }
}

/// A 404 is not permission to build while a host create may still settle, and
/// a recorded sandbox is never replaced even when it is gone. Empty migrated
/// recipe state must not turn either rerun into a billed builder request.
#[farhelm_testtrace::test]
async fn rerun_does_not_build_while_a_sandbox_is_unsettled_or_recorded_gone() {
    for recorded in [false, true] {
        let f = fixture(false).await;
        let host = f.legacy_host().await;
        f.rerun(host).await;
        assert_eq!(f.finish(host).await.status, RunStatus::Completed);
        let mut model = f.model();
        model.sandboxes.clear();
        std::fs::write(
            f.root.path().join("api/state.json"),
            serde_json::to_vec(&model).unwrap(),
        )
        .unwrap();
        f.harness
            .store
            .update_tensorlake_recipe_state("test-recipe", |_, state| *state = Default::default())
            .await
            .unwrap()
            .unwrap();
        if !recorded {
            f.harness.store.conn().call("plant unsettled fixture create", move |conn| {
                conn.execute("UPDATE hosts SET tensorlake_sandbox_id = NULL, tensorlake_pending_create_at = ?2 WHERE id = ?1", rusqlite::params![host, crate::environment::recipes::now_secs()])?;
                Ok(())
            }).await.unwrap();
        }
        let row = f
            .harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        let binding = row.tensorlake.unwrap();
        assert_eq!(binding.sandbox_id.is_some(), recorded);
        assert_eq!(binding.pending_create_at.is_some(), !recorded);
        assert!(
            f.model().live_sandboxes().is_empty(),
            "premise: sandbox lookup is 404"
        );
        assert!(
            f.harness
                .store
                .tensorlake_recipe_row("test-recipe")
                .await
                .unwrap()
                .unwrap()
                .1
                .snapshot
                .is_none(),
            "premise: a migrated recipe has no snapshot to reuse"
        );
        let before = std::fs::read_to_string(f.root.path().join("api/events.jsonl")).unwrap();
        let creates_before = before
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .filter(|event| event["op"] == "create_sandbox")
            .count();
        assert_eq!(
            creates_before, 0,
            "premise: the legacy sandbox was planted without a Farhelm create"
        );
        let ProbeResponse::TensorlakeProvisionable { probe_id, .. } =
            f.probe(ProbeDestination::TensorlakeHost { host }).await
        else {
            panic!("rerun plan")
        };
        f.service.start_add(answered(probe_id)).await.unwrap();
        let view = f.finish(host).await;
        assert_eq!(view.status, RunStatus::Failed);
        assert_eq!(view.steps[0].status, StepStatus::Skipped);
        let skip = view.steps[0].message.as_deref().unwrap();
        if recorded {
            assert!(skip.contains("sandbox was already created"), "{skip}");
            assert!(!skip.contains("already exists"), "{skip}");
        } else {
            assert!(skip.contains("may still be starting"), "{skip}");
        }
        // Setup can't bring a deleted sandbox back, so running it again would
        // fail the same way. While a create is unsettled it can still help,
        // but only later.
        assert_eq!(
            view.message.unwrap(),
            if recorded {
                format!(
                    "Tensorlake no longer has sandbox {} (it was terminated or deleted outside Farhelm). \
                     Delete this host to remove it from the list",
                    binding.sandbox
                )
            } else {
                "A sandbox Farhelm asked Tensorlake for may still be starting. \
                 Try running setup again or use Delete sandbox in a few minutes"
                    .to_string()
            }
        );
        assert_eq!(view.steps[1].step, "create-sandbox");
        assert_eq!(view.steps[1].status, StepStatus::Failed);
        let after = std::fs::read_to_string(f.root.path().join("api/events.jsonl")).unwrap();
        let creates_after = after
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .filter(|event| event["op"] == "create_sandbox")
            .count();
        assert_eq!(
            creates_after, creates_before,
            "neither a host nor a builder create may be sent"
        );
        assert!(f.model().sandboxes.is_empty());
        let state = f
            .harness
            .store
            .tensorlake_recipe_row("test-recipe")
            .await
            .unwrap()
            .unwrap()
            .1;
        assert!(
            state.snapshot.is_none()
                && state.builder_sandbox_id.is_none()
                && state.build_started_at.is_none()
                && state.prepared.is_none()
                && state.preparer_sandbox_id.is_none()
                && state.prepare_started_at.is_none()
                && state.prepare_pending_create_at.is_none()
        );
    }
}

/// Spec: when the saved key is not the one the host's sandbox was asked for
/// with, setup starts no build and creates nothing. It fails with advice to
/// save that key or delete the host. That holds for a create whose answer was
/// lost long ago and for a sandbox whose ID is known, with another key on
/// record or none.
///
/// Why: "not found" under another project's key says nothing about the sandbox,
/// which may still run. Setup used to take it as proof, and then paid for a
/// build and a second sandbox, or told the user that the first one was gone.
#[farhelm_testtrace::test]
async fn rerun_under_another_key_builds_nothing_and_asks_for_the_first_key() {
    for (recorded, first_key) in [
        (false, Some("another-key")),
        (false, None),
        (true, Some("another-key")),
        (true, None),
    ] {
        let case = format!("recorded: {recorded}, first key: {first_key:?}");
        let f = fixture(false).await;
        let host = f.legacy_host().await;
        f.rerun(host).await;
        assert_eq!(f.finish(host).await.status, RunStatus::Completed, "{case}");
        // The saved key's project has no such sandbox.
        let mut model = f.model();
        model.sandboxes.clear();
        std::fs::write(
            f.root.path().join("api/state.json"),
            serde_json::to_vec(&model).unwrap(),
        )
        .unwrap();
        f.harness
            .store
            .update_tensorlake_recipe_state("test-recipe", |_, state| *state = Default::default())
            .await
            .unwrap()
            .unwrap();
        let fingerprint = first_key.map(crate::tensorlake::reach::fingerprint_of);
        // Old enough that waiting for the create to settle is not the reason.
        let sent = (!recorded).then(|| {
            crate::environment::recipes::now_secs()
                - crate::environment::build::CREATE_SETTLE_SECS
                - 1
        });
        f.harness
            .store
            .conn()
            .call("plant a sandbox of another key", move |conn| {
                conn.execute(
                    "UPDATE hosts SET tensorlake_key_fingerprint = ?2, tensorlake_pending_create_at = ?3,
                         tensorlake_sandbox_id = CASE WHEN ?3 IS NULL THEN tensorlake_sandbox_id END
                     WHERE id = ?1",
                    rusqlite::params![host, fingerprint.as_ref().map(|key| key.as_str()), sent],
                )?;
                Ok(())
            })
            .await
            .unwrap();
        let binding = || async {
            f.harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .into_iter()
                .find(|row| row.id == host)
                .unwrap()
                .tensorlake
                .unwrap()
        };
        let before = binding().await;
        assert_eq!(before.sandbox_id.is_some(), recorded, "premise, {case}");

        let ProbeResponse::TensorlakeProvisionable { probe_id, .. } =
            f.probe(ProbeDestination::TensorlakeHost { host }).await
        else {
            panic!("rerun plan, {case}")
        };
        f.service.start_add(answered(probe_id)).await.unwrap();
        let view = f.finish(host).await;
        assert_eq!(view.status, RunStatus::Failed, "{case}");
        assert_eq!(
            view.message.unwrap(),
            format!(
                "The saved Tensorlake API key can't see sandbox {}. \
                 Save the key this sandbox was created with, or another key that can see it, in Settings → \
                 Tensorlake, or delete this host",
                before.sandbox
            ),
            "{case}"
        );
        let events = std::fs::read_to_string(f.root.path().join("api/events.jsonl")).unwrap();
        assert!(
            !events
                .lines()
                .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
                .any(|event| event["op"] == "create_sandbox"),
            "neither a host nor a builder create may be sent, {case}"
        );
        assert!(
            binding().await.same_creation(&before),
            "the record of the sandbox stays, {case}"
        );
    }
}

/// New hosts from a migrated image or snapshot definition need the same built
/// snapshot as Ubuntu recipes. The base starts the builder; only its result
/// starts the host, so agents and package layers cannot be bypassed.
#[farhelm_testtrace::test]
async fn new_hosts_from_image_and_snapshot_bases_build_before_create() {
    for snapshot_base in [false, true] {
        let f = fixture(false).await;
        let mut model = f.model();
        let users_snapshot = model.plant_snapshot("usersbuilder");
        std::fs::write(
            f.root.path().join("api/state.json"),
            serde_json::to_vec(&model).unwrap(),
        )
        .unwrap();
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.base = if snapshot_base {
            RecipeBase::TensorlakeSnapshot {
                snapshot_id: users_snapshot.clone(),
            }
        } else {
            RecipeBase::TensorlakeImage {
                image: "team/base".into(),
            }
        };
        f.harness
            .store
            .update_tensorlake_recipe("test-recipe".into(), recipe)
            .await
            .unwrap()
            .unwrap();
        f.harness
            .store
            .update_tensorlake_recipe_state("test-recipe", |_, state| *state = Default::default())
            .await
            .unwrap()
            .unwrap();
        let host = f.add().await.host_id;
        let view = f.finish(host).await;
        assert_eq!(view.status, RunStatus::Completed, "{:?}", view.message);
        assert_eq!(view.steps[0].status, StepStatus::Completed);
        let state = f
            .harness
            .store
            .tensorlake_recipe_row("test-recipe")
            .await
            .unwrap()
            .unwrap()
            .1;
        let built = state.snapshot.unwrap();
        let prepared = state.prepared.unwrap();
        assert_eq!(prepared.source_snapshot, built.id);
        let model = f.model();
        assert_eq!(model.sandboxes.len(), 3, "builder, preparer, then host");
        let builder = &model.sandboxes[0];
        assert_eq!(builder.status, "terminated");
        if snapshot_base {
            assert_eq!(
                builder.snapshot_id.as_deref(),
                Some(users_snapshot.as_str())
            );
        } else {
            assert_eq!(builder.image.as_deref(), Some("team/base"));
        }
        assert_eq!(
            model.sandboxes[1].snapshot_id.as_deref(),
            Some(built.id.as_str())
        );
        assert!(
            model.sandboxes[1]
                .name
                .as_deref()
                .is_some_and(|name| name.starts_with("farhelm-prepare-"))
        );
        assert_eq!(model.sandboxes[1].status, "terminated");
        assert_eq!(
            model.sandboxes[2].snapshot_id.as_deref(),
            Some(prepared.id.as_str())
        );
    }
}

/// What Hosts is told about `host`'s setup: whether it never finished.
async fn listed_as_unfinished(f: &Fixture, host: HostId) -> bool {
    crate::hosts::host_views(&f.harness.state)
        .await
        .unwrap()
        .into_iter()
        .find(|view| view.id == host)
        .expect("the host is listed")
        .environment
        .expect("a sandbox host")
        .setup_unfinished
}

/// R-RHMWC: a failed run lives only in the helm's memory, so what tells Hosts
/// to offer setup again must come from the stored host. It says so from the
/// failure on and after a restart, but no longer once the install locations
/// are recorded: a setup that fails after that is finished by Update, which
/// the helm would refuse to an unfinished host.
#[farhelm_testtrace::test]
async fn an_unfinished_setup_stays_marked_across_a_restart() {
    for (failing, unfinished) in [("check-supervisor-state", true), ("install-farhelm", false)] {
        let f = fixture(false).await;
        let host = f.legacy_host().await;
        f.backend_config(serde_json::json!({"default": {"fail_action": failing}}));
        let accepted = f.rerun(host).await;
        assert_eq!(f.finish(accepted.host_id).await.status, RunStatus::Failed);
        assert_eq!(
            listed_as_unfinished(&f, host).await,
            unfinished,
            "{failing}"
        );
        let f = f.restart().await;
        assert!(
            f.service.view(host).await.unwrap().run_id.is_none(),
            "the premise: no run survives the restart"
        );
        assert_eq!(
            listed_as_unfinished(&f, host).await,
            unfinished,
            "{failing}, after the restart"
        );
    }
}

/// Every other failed first setup keeps the host's connection held, and a held
/// connection asks for no status either. If a rerun that found the sandbox
/// suspending kept it too, Hosts would go on offering setup, which fails the
/// same way each time, and no Resume until Farhelm restarts (R-W601X).
///
/// Specified: a first setup fails for another reason, and the sandbox starts
/// suspending unnoticed. A rerun then fails and the host shows Suspending, then
/// Suspended, then, once the sandbox runs, that setup has to be run again. That
/// rerun completes. Until then the host stays marked as unfinished and is never
/// connected.
#[farhelm_testtrace::test]
async fn a_rerun_that_finds_the_sandbox_suspending_lets_hosts_follow_it() {
    let mut f = fixture(false).await;
    f.bind_session_launch().await;
    let host = f.legacy_host().await;
    // Replaced whole, because the host's status checks read the file meanwhile.
    let becomes = |status: &str| {
        let mut model = f.model();
        model.sandboxes.last_mut().unwrap().status = status.into();
        let state = f.root.path().join("api/state.json");
        let next = state.with_extension("next");
        std::fs::write(&next, serde_json::to_vec(&model).unwrap()).unwrap();
        std::fs::rename(next, state).unwrap();
    };
    let manager = &f.harness.manager;
    let shows = async |expected: fn(&HostState) -> bool| {
        manager.retry_now(host).await.unwrap();
        tokio::time::timeout(
            Duration::from_secs(15),
            manager.wait_for_state(host, expected),
        )
        .await
        .unwrap_or_else(|_| panic!("still {:?}", manager.state(host)))
        .unwrap()
    };
    // The failure keeps the connection held. Otherwise the host would notice the
    // suspension by itself, and the rerun would be refused before it starts.
    f.backend_config(serde_json::json!({"default": {"fail_action": "check-supervisor-state"}}));
    f.rerun(host).await;
    assert_eq!(f.finish(host).await.status, RunStatus::Failed);
    f.backend_config(serde_json::json!({}));
    becomes("suspending");
    f.rerun(host).await;
    assert_eq!(f.finish(host).await.status, RunStatus::Failed);
    shows(|state| matches!(state, HostState::EnvironmentChanging { .. })).await;
    becomes("suspended");
    shows(|state| matches!(state, HostState::Suspended { .. })).await;
    becomes("running");
    let state = shows(|state| matches!(state, HostState::Unreachable { .. })).await;
    assert!(
        matches!(&state, HostState::Unreachable { last_error, .. } if last_error.contains("Run setup again")),
        "{state:?}"
    );

    assert!(listed_as_unfinished(&f, host).await);
    assert_eq!(f.harness.fleet.dials(host), 0);
    f.rerun(host).await;
    assert_eq!(f.finish(host).await.status, RunStatus::Completed);
    assert!(!listed_as_unfinished(&f, host).await);
}

/// Failure after create must preserve the row and sandbox id, so Delete
/// sandbox can clean up and Rerun can continue without rebuilding its snapshot.
#[farhelm_testtrace::test]
async fn failed_prepare_keeps_ownership_and_rerun_continues_without_recreate() {
    let f = fixture(false).await;
    let host = f.legacy_host().await;
    std::fs::write(
        f.root.path().join("backend/config.json"),
        r#"{"default":{"fail_action":"prepare-sandbox","message":"image needs systemd"}}"#,
    )
    .unwrap();
    let accepted = f.rerun(host).await;
    let failed = f.finish(accepted.host_id).await;
    assert_eq!(failed.status, RunStatus::Failed);
    assert!(
        failed
            .steps
            .iter()
            .any(|s| s.step == "prepare-sandbox" && s.status == StepStatus::Failed)
    );
    assert_eq!(f.model().sandboxes.len(), 1);
    let row = f
        .harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.id == accepted.host_id)
        .unwrap();
    assert!(row.tensorlake.as_ref().unwrap().sandbox_id.is_some());
    // Stand in for a create whose sandbox exists but whose ID write was
    // lost while the earlier pending marker survived. That outstanding
    // request, rather than the name alone, authorizes recovery on rerun.
    let host = row.id;
    f.harness
        .store
        .conn()
        .call("clear fixture sandbox id", move |conn| {
            conn.execute(
                "UPDATE hosts SET tensorlake_sandbox_id = NULL, tensorlake_pending_create_at = ?2 WHERE id = ?1",
                rusqlite::params![host, crate::environment::recipes::now_secs()],
            )?;
            Ok(())
        })
        .await
        .unwrap();
    std::fs::write(f.root.path().join("backend/config.json"), "{}").unwrap();
    let ProbeResponse::TensorlakeProvisionable { probe_id, .. } = f
        .probe(ProbeDestination::TensorlakeHost { host: row.id })
        .await
    else {
        panic!("expected rerun")
    };
    f.service.start_add(answered(probe_id)).await.unwrap();
    assert_eq!(f.finish(row.id).await.status, RunStatus::Completed);
    assert_eq!(f.model().sandboxes.len(), 1);
    let deleted = f.tensorlake.delete_sandbox(&row).await.unwrap();
    f.harness
        .store
        .remove_host_row(row.id, Some(&deleted))
        .await
        .unwrap();
    assert!(f.model().live_sandboxes().is_empty());
}

/// Copied supervisor state is a refusal with its own explanation, before
/// installation paths are adopted. It must stay retryable without creating
/// a second sandbox or silently accepting the copied identity. The host itself
/// must stop claiming that setup is under way as soon as the failure shows,
/// and nothing may dial it.
#[farhelm_testtrace::test]
async fn copied_supervisor_state_refuses_before_installation() {
    let f = fixture(false).await;
    let host = f.legacy_host().await;
    std::fs::write(f.root.path().join("backend/config.json"), r#"{"default":{"fail_action":"check-supervisor-state","message":"image contains Farhelm supervisor state"}}"#).unwrap();
    let accepted = f.rerun(host).await;
    let failed = f.finish(accepted.host_id).await;
    assert_eq!(failed.status, RunStatus::Failed);
    assert!(failed.message.unwrap().contains("supervisor state"));
    // Read once, without waiting: the text must be right by the time the
    // failure can be seen, not only after something releases the hold.
    let shown = f.harness.manager.state(host);
    assert!(
        matches!(&shown, Some(HostState::Unreachable { last_error, .. })
            if last_error.contains("Run setup again") && !last_error.contains("is setting up")),
        "{shown:?}"
    );
    assert_eq!(f.harness.fleet.dials(host), 0, "nothing dialed the sandbox");
    let row = f
        .harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.id == accepted.host_id)
        .unwrap();
    assert!(row.remote_state_dir.is_none());
    assert!(row.host_identity.is_none());
    assert_eq!(f.model().live_sandboxes().len(), 1);
    // Naming the same sandbox through the generic SSH probe must not adopt
    // a copied supervisor and thereby write the coordinates that open dialing.
    let refused = f
        .service
        .probe(ProbeRequest {
            target: ProbeDestination::Ssh {
                destination: row.destination.clone().unwrap(),
                tailscale: None,
            },
            remote_farhelm: None,
            remote_state_dir: None,
            new_entry: None,
        })
        .await
        .unwrap_err();
    assert!(
        refused
            .to_string()
            .contains("Setup for this Tensorlake sandbox hasn't finished")
    );
    assert!(
        f.service
            .plan_update(row.id)
            .await
            .unwrap_err()
            .to_string()
            .contains("Setup for this Tensorlake sandbox hasn't finished")
    );
    f.harness.fleet.edit(row.id, |script| {
        script.reachable = true;
        script.identity = Some("copied-supervisor".into());
    });
    // Deliberately drop the in-memory hold, as a restart would. The durable
    // coordinates gate must still refuse before any transport/hello runs.
    f.harness.manager.release_hold(row.id, true);
    f.harness.await_state(row.id, |state| matches!(state, HostState::Unreachable { last_error, .. } if last_error.contains("hasn't finished"))).await;
    assert_eq!(f.harness.fleet.dials(row.id), 0);
    let Fixture {
        harness,
        service,
        tensorlake,
        root: _root,
    } = f;
    drop(service);
    drop(tensorlake);
    let harness = harness.restart_with(|_| {}).await;
    harness.await_state(row.id, |state| matches!(state, HostState::Unreachable { last_error, .. } if last_error.contains("hasn't finished"))).await;
    assert_eq!(
        harness.fleet.dials(row.id),
        0,
        "restart must not dial the copied supervisor"
    );
    let restarted = harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.id == row.id)
        .unwrap();
    assert!(restarted.host_identity.is_none());
    // Positive control: the very same peer answers with the copied identity
    // once this test explicitly admits it. A dead peer cannot make the
    // preceding zero-dial observations pass by accident.
    harness
        .store
        .admit_tensorlake_install(row.id, "/fixture/farhelm", "/fixture/state")
        .await
        .unwrap();
    harness.manager.sync_registry().await.unwrap();
    harness.manager.retry_now(row.id).await.unwrap();
    harness
        .await_refreshed_as(row.id, "copied-supervisor", 0)
        .await;
}

/// A create's failed reply and immediate 404s do not settle ownership. Delete
/// must retain the row across a restart, then adopt and terminate the sandbox
/// when that same outstanding request finally becomes visible by name.
#[farhelm_testtrace::test]
async fn unresolved_create_blocks_delete_across_restart_until_sandbox_appears() {
    let f = fixture(false).await;
    f.seed_prepared().await;
    std::fs::write(
        f.root.path().join("api/config.json"),
        r#"{"fail":{"create_sandbox":{"status":500,"message":"reply lost"}}}"#,
    )
    .unwrap();
    let accepted = f.add().await;
    assert_eq!(f.finish(accepted.host_id).await.status, RunStatus::Failed);
    let row = f
        .harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.id == accepted.host_id)
        .unwrap();
    let binding = row.tensorlake.as_ref().unwrap();
    assert!(binding.sandbox_id.is_none());
    let sent = binding
        .pending_create_at
        .expect("failed create is durably outstanding");
    assert!(
        f.model().live_sandboxes().is_empty(),
        "premise: lookups still answer 404"
    );
    let error = f.tensorlake.delete_sandbox(&row).await.unwrap_err();
    assert!(error.to_string().contains("may still be starting"));
    assert!(
        f.harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .any(|r| r.id == row.id)
    );
    let Fixture {
        harness,
        service,
        tensorlake,
        root,
    } = f;
    drop(service);
    drop(tensorlake);
    let harness = harness.restart_with(|_| {}).await;
    let row = harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.id == row.id)
        .unwrap();
    assert_eq!(
        row.tensorlake.as_ref().unwrap().pending_create_at,
        Some(sent)
    );
    let api = Arc::new(E2eTensorlake::new(root.path().join("api"), root.path()).unwrap());
    let tensorlake = Tensorlake::production(harness.store.clone(), root.path())
        .unwrap()
        .with_api(api);
    assert!(
        tensorlake
            .delete_sandbox(&row)
            .await
            .unwrap_err()
            .to_string()
            .contains("may still be starting")
    );
    std::fs::write(root.path().join("api/config.json"), "{}").unwrap();
    // Complete the outstanding request in Tensorlake's own model without
    // sending another create through Farhelm.
    let mut model: FakeModel =
        serde_json::from_slice(&std::fs::read(root.path().join("api/state.json")).unwrap())
            .unwrap();
    let created = model
        .create(&CreateSandbox {
            name: row.tensorlake.as_ref().unwrap().sandbox.clone(),
            source: SandboxSource::Image("example/systemd".into()),
            resources: Resources {
                cpus: 2.0,
                memory_mb: 4096,
                disk_mb: 20480,
            },
            timeout_secs: 0,
            auto_resume: false,
            max_pending_secs: 900,
        })
        .unwrap();
    std::fs::write(
        root.path().join("api/state.json"),
        serde_json::to_vec(&model).unwrap(),
    )
    .unwrap();
    let proof = tensorlake.delete_sandbox(&row).await.unwrap();
    let recorded = harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.id == row.id)
        .unwrap();
    assert_eq!(
        recorded.tensorlake.as_ref().unwrap().sandbox_id.as_deref(),
        Some(created.sandbox_id.as_str())
    );
    assert!(
        recorded
            .tensorlake
            .as_ref()
            .unwrap()
            .pending_create_at
            .is_none()
    );
    harness
        .store
        .remove_host_row(row.id, Some(&proof))
        .await
        .unwrap();
    let model: FakeModel =
        serde_json::from_slice(&std::fs::read(root.path().join("api/state.json")).unwrap())
            .unwrap();
    assert!(model.live_sandboxes().is_empty());
}

/// A missing name becomes conclusive only after the shared settle window.
/// Definite API refusals clear the marker immediately and need no such wait.
#[farhelm_testtrace::test]
async fn settled_absence_and_definite_refusal_allow_delete() {
    for status in [500, 401] {
        let f = fixture(false).await;
        f.seed_prepared().await;
        std::fs::write(
            f.root.path().join("api/config.json"),
            format!(r#"{{"fail":{{"create_sandbox":{{"status":{status}}}}}}}"#),
        )
        .unwrap();
        let accepted = f.add().await;
        assert_eq!(f.finish(accepted.host_id).await.status, RunStatus::Failed);
        let row = f
            .harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|r| r.id == accepted.host_id)
            .unwrap();
        assert_eq!(
            row.tensorlake.as_ref().unwrap().pending_create_at.is_some(),
            status == 500
        );
        if status == 500 {
            let settled = crate::environment::recipes::now_secs()
                - crate::environment::build::CREATE_SETTLE_SECS;
            f.harness
                .store
                .set_tensorlake_pending_create(
                    row.id,
                    Some((
                        settled,
                        crate::tensorlake::reach::fingerprint_of("fixture-key"),
                    )),
                )
                .await
                .unwrap();
        }
        let row = f
            .harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|r| r.id == accepted.host_id)
            .unwrap();
        let proof = f.tensorlake.delete_sandbox(&row).await.unwrap();
        f.harness
            .store
            .remove_host_row(row.id, Some(&proof))
            .await
            .unwrap();
    }
}

/// Recovery may have only the name. Both prefixes must retain the helm tag and all twelve
/// random digits even when the slug fills the remaining space (R-GHBEP). The same grammar
/// keeps session names valid for Podman and clear of the Tensorlake test harness's prefix.
#[test]
fn names_fit_tensorlake_grammar() {
    use crate::tensorlake::orphans::{HOST_PREFIX, SESSION_PREFIX};

    for (prefix, expected) in [
        (HOST_PREFIX, "farhelm-host-"),
        (SESSION_PREFIX, "farhelm-sess-"),
    ] {
        for (display, slug) in [
            ("", "host"),
            ("---", "host"),
            ("😀", "host"),
            ("GPU Dev / 1", "gpu-dev-1"),
            (&"a".repeat(300), &"a".repeat(32)),
            (&format!("{}-b", "a".repeat(31)), &"a".repeat(31)),
        ] {
            let name = sandbox_name(prefix, "k7q2", display);
            assert!(name.len() <= 63);
            let (stem, suffix) = name.rsplit_once('-').unwrap();
            assert_eq!(stem, format!("{expected}k7q2-{slug}"));
            assert_eq!(suffix.len(), 12);
            assert!(
                suffix
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            );
        }
        // One collision is possible. A constant suffix would repeat on every call.
        let first = sandbox_name(prefix, "k7q2", "gpu");
        assert!((0..3).any(|_| sandbox_name(prefix, "k7q2", "gpu") != first));
    }
}

/// A panicked launch's end touches only its own run while that run is still
/// running. Why: the run is the accepted environment create's only outcome, so
/// the panic handler must neither leave a step or a kept copy "running" for
/// good (a running copy is never evicted) nor overwrite an outcome the launch
/// already published, or clear a busy marker a later run owns. Specified, on
/// memory staged as the launch would leave it: a running run whose copy was
/// kept just before cleanup ends failed with the fixed words, its running step
/// failed with them, its pending step untouched, the copy dropped and the busy
/// marker gone, and the run marked `outcome_unknown`; a completed run of
/// another host keeps its outcome, its marker and its known outcome.
#[farhelm_testtrace::test]
async fn a_panicked_launch_ends_only_a_run_still_running() {
    let f = fixture(false).await;
    let step = |status: StepStatus| StepView {
        step: "create-sandbox".into(),
        name: "Create the environment".into(),
        paths: vec![],
        explanation: None,
        status,
        message: None,
    };
    let run = |host: HostId, run: &str, status: RunStatus| ProvisioningView {
        host_id: host,
        run_id: Some(run.into()),
        operation: Some(ProvisioningOperation::Add),
        status,
        steps: vec![step(StepStatus::Running), step(StepStatus::Pending)],
        message: None,
        outcome_unknown: false,
        duplicate_identity: None,
    };
    {
        let mut memory = f.service.memory.lock().await;
        let mid_cleanup = run(9001, "panicked", RunStatus::Running);
        memory.runs.insert(9001, mid_cleanup.clone());
        memory.keep_ended_launch(mid_cleanup);
        memory
            .runs
            .insert(9002, run(9002, "published", RunStatus::Completed));
        memory.busy.extend([9001, 9002]);
    }
    f.service.end_panicked_launch(9001, "panicked").await;
    f.service.end_panicked_launch(9002, "published").await;
    let memory = f.service.memory.lock().await;
    let ended = &memory.runs[&9001];
    assert_eq!(ended.status, RunStatus::Failed);
    assert_eq!(
        ended.message.as_deref(),
        Some(LAUNCH_ENDED_WITHOUT_A_RESULT)
    );
    assert!(ended.outcome_unknown);
    assert_eq!(
        (
            ended.steps[0].status.clone(),
            ended.steps[0].message.as_deref()
        ),
        (StepStatus::Failed, Some(LAUNCH_ENDED_WITHOUT_A_RESULT))
    );
    assert_eq!(ended.steps[1].status, StepStatus::Pending);
    assert!(
        memory.ended_launches.is_empty(),
        "the host's own run carries the end; no running copy is left behind"
    );
    let published = &memory.runs[&9002];
    assert_eq!(
        (
            published.status.clone(),
            published.message.clone(),
            published.outcome_unknown
        ),
        (RunStatus::Completed, None, false)
    );
    assert_eq!(
        memory.busy.iter().copied().collect::<Vec<_>>(),
        [9002],
        "only the panicked run's marker goes"
    );
}

/// The kept failed launches stay bounded without losing a launch still being
/// cleaned up, and a panic after cleanup removed the host still ends the kept
/// copy. Why: the kept copy is the only place such a launch's outcome is
/// published, so evicting a running one, or leaving one running after a panic,
/// would make that outcome vanish for the client waiting on it. Specified, on
/// memory staged directly: a running copy pushed first and then seventeen
/// ended ones leave the bound's sixteen, the running copy among them though it
/// is the oldest, and the two oldest ended copies gone; a panicked launch with
/// only its kept copy left (no host run) lists that copy failed with the fixed
/// words and `outcome_unknown`.
#[farhelm_testtrace::test]
async fn kept_launches_evict_only_ended_runs_and_a_panic_ends_a_kept_copy() {
    let f = fixture(false).await;
    let run = |host: HostId, status: RunStatus| ProvisioningView {
        host_id: host,
        run_id: Some(format!("run-{host}")),
        operation: Some(ProvisioningOperation::Add),
        status,
        steps: Vec::new(),
        message: None,
        outcome_unknown: false,
        duplicate_identity: None,
    };
    {
        let mut memory = f.service.memory.lock().await;
        memory.keep_ended_launch(run(100, RunStatus::Running));
        for host in 101..=117 {
            memory.keep_ended_launch(run(host, RunStatus::Failed));
        }
        let kept: Vec<HostId> = memory
            .ended_launches
            .iter()
            .map(|run| run.host_id)
            .collect();
        let expected: Vec<HostId> = std::iter::once(100).chain(103..=117).collect();
        assert_eq!(
            kept, expected,
            "the running copy stays; the two oldest ended ones go"
        );
    }
    f.service.end_panicked_launch(100, "run-100").await;
    let listed = f.service.runs().await.runs;
    let ended = listed
        .iter()
        .find(|run| run.host_id == 100)
        .unwrap_or_else(|| panic!("the kept copy is still listed: {listed:?}"));
    assert_eq!(ended.status, RunStatus::Failed);
    assert_eq!(
        ended.message.as_deref(),
        Some(LAUNCH_ENDED_WITHOUT_A_RESULT)
    );
    assert!(ended.outcome_unknown);
}

/// Which way a plain Tensorlake add reaches the end of its run, for
/// [`a_tensorlake_host_whose_setup_reads_as_ended_is_removed_at_once`].
#[derive(Clone, Copy, Debug)]
enum AddEnd {
    /// Add host cloning the recipe's prepared snapshot: the run ends at the
    /// attachment step, and the installer never runs.
    PreparedClone,
    /// Setup run again on a sandbox that has no prepared facts, which goes
    /// through the inner install plan to its end.
    InstallCompleted,
    /// The same, with the install plan failing at its install step.
    InstallFailed,
}

/// Why: a Tensorlake add used to publish its end (completed, or failed in its
/// inner install plan) while its task still held the host's provisioning
/// lock, and removal refuses at once with 409 while that lock is held. So
/// removing, or Delete sandbox on, a host the moment it read as set up could
/// be told the host was busy with a run that was over: the gap #3744 closed
/// for ordinary setup and recorded as still open here. The run end gate
/// parks the task right after it published its end, the scheduler delay that
/// opened the gap, so the test sees the order and not a timing.
///
/// Spec: for each way a plain add ends (a prepared clone completing, the
/// install plan completing, the install plan failing), once the run reads as
/// ended, `DELETE /api/hosts/{id}` answers 200 and the host is forgotten.
#[farhelm_testtrace::test]
async fn a_tensorlake_host_whose_setup_reads_as_ended_is_removed_at_once() {
    use tower::ServiceExt as _;
    for end in [
        AddEnd::PreparedClone,
        AddEnd::InstallCompleted,
        AddEnd::InstallFailed,
    ] {
        let mut f = fixture(false).await;
        // Removal deletes the sandbox, so the router's own account and
        // provider registry must be the fixture's fakes.
        f.bind_session_launch().await;
        let gate = Arc::new(TestBoundaryGate {
            reached: tokio::sync::Notify::new(),
            release: tokio::sync::Notify::new(),
        });
        let accepted = match end {
            AddEnd::PreparedClone => {
                f.seed_prepared().await;
                *f.service.run_end_gate.lock().unwrap() = Some(Arc::clone(&gate));
                f.add().await
            }
            AddEnd::InstallCompleted | AddEnd::InstallFailed => {
                if matches!(end, AddEnd::InstallFailed) {
                    f.backend_config(
                        serde_json::json!({"default": {"fail_action": "install-farhelm"}}),
                    );
                }
                let host = f.legacy_host().await;
                *f.service.run_end_gate.lock().unwrap() = Some(Arc::clone(&gate));
                f.rerun(host).await
            }
        };
        let host = accepted.host_id;
        let reached = tokio::time::timeout(Duration::from_secs(15), gate.reached.notified()).await;
        let view = f.service.view(host).await.unwrap();
        // A run that ended without going through `end_run` never reaches the
        // gate; say where it stands then, so the timeout shows whether it
        // ended some other way or is still running.
        assert!(
            reached.is_ok(),
            "{end:?}: the run did not reach the run end gate; it reads {:?} ({:?})",
            view.status,
            view.message
        );
        let ended = match end {
            AddEnd::PreparedClone | AddEnd::InstallCompleted => RunStatus::Completed,
            AddEnd::InstallFailed => RunStatus::Failed,
        };
        assert_eq!(
            (view.run_id.as_deref(), view.status),
            (Some(accepted.run_id.as_str()), ended),
            "{end:?}: test premise: this run's end is what a client reads ({:?})",
            view.message
        );
        let row = f
            .harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        let host_target = format!("ssh:{}", row.destination.as_deref().unwrap());
        let installed = f
            .backend_events()
            .iter()
            .any(|event| event["target"] == host_target && event["event"] == "install-farhelm");
        assert_eq!(
            installed,
            !matches!(end, AddEnd::PreparedClone),
            "{end:?}: test premise: the run took the path this case names"
        );

        let request = axum::http::Request::builder()
            .method("DELETE")
            .uri(format!("/api/hosts/{host}"))
            .header("host", "127.0.0.1:7433")
            .body(axum::body::Body::empty())
            .unwrap();
        let response = tokio::time::timeout(
            crate::sessions::HOST_REPLY_BOUND + Duration::from_secs(5),
            f.harness.router().oneshot(request),
        )
        .await
        .expect("the removal answered within the host reply bound")
        .unwrap();
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(
            status,
            axum::http::StatusCode::OK,
            "{end:?}: {}",
            String::from_utf8_lossy(&body)
        );
        assert!(
            f.harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .all(|row| row.id != host),
            "{end:?}: the removal forgot the host"
        );
        gate.release.notify_one();
    }
}

/// Why: the old browser suite's "a recipe deleted during confirmation refuses
/// without registering a host" was the only check that a creation plan offered
/// for a recipe cannot outlive the recipe, and it went with that suite. The
/// helm registers the new host before it checks the recipe again, so without
/// that check (or its rollback) Create sandbox would register a host whose
/// recipe is gone and go on to create a billed sandbox from it.
///
/// Spec: a recipe deleted after its creation plan was offered makes the plan's
/// confirmation refuse, saying the recipe was deleted while confirmation was
/// open; the registry is as it was, and nothing was created or run.
#[farhelm_testtrace::test]
async fn a_recipe_deleted_while_its_creation_plan_is_offered_refuses_and_registers_nothing() {
    let f = fixture(true).await;
    let hosts_before = f.harness.store.list_hosts().await.unwrap();
    let ProbeResponse::TensorlakeProvisionable { probe_id, .. } = f
        .probe(ProbeDestination::Tensorlake {
            name: "Test host".into(),
            recipe: "test-recipe".into(),
        })
        .await
    else {
        panic!("expected a creation plan")
    };
    assert!(
        matches!(
            f.harness
                .store
                .delete_tensorlake_recipe("test-recipe".into())
                .await,
            Ok(Ok(()))
        ),
        "test premise: the unbuilt recipe is deleted"
    );
    assert!(
        f.model().sandboxes.is_empty(),
        "test premise: the fixture's account starts with no sandbox"
    );

    let refusal = f
        .service
        .start_add(answered(probe_id))
        .await
        .expect_err("the plan's recipe is gone");
    assert!(
        format!("{refusal:#}").contains("This recipe was deleted while confirmation was open"),
        "{refusal:#}"
    );
    let hosts_after = f.harness.store.list_hosts().await.unwrap();
    assert_eq!(
        hosts_after.iter().map(|row| row.id).collect::<Vec<_>>(),
        hosts_before.iter().map(|row| row.id).collect::<Vec<_>>(),
        "no host was registered"
    );
    assert!(f.model().sandboxes.is_empty(), "no sandbox was created");
    assert!(
        f.backend_events().is_empty(),
        "no setup ran: {:?}",
        f.backend_events()
    );
}

/// Run a configuration import on the registry the Add's account uses. The
/// harness state has a registry of its own unless `bind_session_launch` ran.
/// `committed` false is an import that was refused after it had closed recipe
/// admission, which replaced nothing.
fn import_configuration(f: &Fixture, committed: bool) {
    let import = f
        .tensorlake
        .builds()
        .admit_config_import()
        .expect("premise: no recipe work is in flight");
    if committed {
        import.clear_unrecorded_failures();
    }
}

/// Answer or skip an Add offer that a configuration import overtook, and check
/// that it is refused as a conflict in the import's words with the registry as
/// it was and Tensorlake never called.
async fn assert_import_refuses_offer(f: &Fixture, probe_id: String, consent: SetupConsent) {
    let hosts_before = f.harness.store.list_hosts().await.unwrap();
    let refused = f
        .service
        .start_add(AddRequest {
            probe_id,
            consent: Some(consent),
        })
        .await
        .expect_err("the offer is from before the import");
    assert_eq!(
        crate::error_kind(&refused),
        farhelm_proto::ErrorKind::Conflict,
        "{refused:#}"
    );
    assert_eq!(
        refused.to_string(),
        crate::environment::build::CONFIG_IMPORT_OVERLAP
    );
    assert_eq!(f.harness.store.list_hosts().await.unwrap(), hosts_before);
    assert!(f.service.runs().await.runs.is_empty());
    assert!(!f.root.path().join("api/events.jsonl").exists());
}

/// Spec: an Add sandbox offer answered while a configuration import holds
/// recipe admission closed, or after one committed, is refused as a conflict,
/// registers no host and calls Tensorlake for nothing. Pressing Continue again
/// gives an offer that works, and an import that was refused while that offer
/// was open does not spoil it.
///
/// Why: the offer keeps the recipe it showed (R-E9DEE), and the import may
/// have put another installation's recipe under that name. The answer would
/// bill a sandbox built from the replaced recipe and record its snapshot on
/// the imported one. The question can stay open for minutes, so this needs no
/// close race.
#[farhelm_testtrace::test]
async fn an_import_committed_while_an_add_is_offered_refuses_the_answer() {
    let f = fixture(false).await;
    let target = ProbeDestination::Tensorlake {
        name: "Workspace".into(),
        recipe: "test-recipe".into(),
    };
    let offer = || async {
        match f.probe(target.clone()).await {
            ProbeResponse::TensorlakeProvisionable { probe_id, .. } => probe_id,
            _ => panic!("expected setup offer"),
        }
    };

    let probe_id = offer().await;
    let running = f
        .tensorlake
        .builds()
        .admit_config_import()
        .expect("premise: no recipe work is in flight");
    assert_import_refuses_offer(&f, probe_id, SetupConsent::Answered).await;
    drop(running);

    let probe_id = offer().await;
    import_configuration(&f, true);
    assert_import_refuses_offer(&f, probe_id, SetupConsent::Answered).await;

    let probe_id = offer().await;
    import_configuration(&f, false);
    let accepted = f.service.start_add(answered(probe_id)).await.unwrap();
    assert!(
        f.harness
            .store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .any(|row| row.id == accepted.host_id && row.tensorlake.is_some())
    );
    f.finish(accepted.host_id).await;
}

/// Spec: an offer is refused too when the import committed while its Continue
/// was still reading the API key and recipe, and a skipped question is refused
/// like an answered one.
///
/// Why: such an offer is stored after the import has ended, so discarding the
/// offers open at the commit would miss it. It is caught only because Continue
/// notes the import count before its first read.
#[farhelm_testtrace::test]
async fn an_import_committed_while_an_add_is_probed_refuses_the_skipped_answer() {
    let f = fixture(false).await;
    f.set_session_skip(true).await;
    let probe = f.service.probe_tensorlake_owned(
        ProbeRequest {
            target: ProbeDestination::Tensorlake {
                name: "Workspace".into(),
                recipe: "test-recipe".into(),
            },
            remote_farhelm: None,
            remote_state_dir: None,
            new_entry: None,
        },
        f.tensorlake.clone(),
    );
    let offer = crate::environment::build::with_import_during(f.tensorlake.builds(), true, probe)
        .await
        .unwrap();
    let ProbeResponse::TensorlakeProvisionable {
        probe_id,
        skip_authorized,
        ..
    } = offer
    else {
        panic!("expected setup offer")
    };
    assert!(skip_authorized, "premise: this offer may be skipped");
    assert_import_refuses_offer(&f, probe_id, SetupConsent::Skipped).await;
}

/// The connection check is shared with SSH setup. Neither a prepared
/// Add nor a session launch should inherit that host menu's remedy.
#[farhelm_testtrace::test]
async fn sandbox_attach_timeout_has_no_ssh_rerun_advice() {
    const TIMEOUT: &str = "timed out waiting for the supervisor to connect";
    for launch in [false, true] {
        let mut f = fixture(false).await;
        f.seed_prepared().await;
        if launch {
            f.bind_session_launch().await;
        }
        f.backend_config(serde_json::json!({"default": {
            "fail_action": "attach-supervisor", "message": TIMEOUT, "fail_with_diagnosis": true,
        }}));
        let view = if launch {
            let (host, run) = f.admitted(true).await;
            f.launch_outcome(host, &run).await
        } else {
            let accepted = f.add().await;
            f.finish(accepted.host_id).await
        };
        assert_eq!(view.status, RunStatus::Failed, "{view:?}");
        let message = view.message.as_deref().unwrap();
        assert!(
            message.contains(TIMEOUT) && !message.contains("Re-run"),
            "{view:?}"
        );
    }
}
