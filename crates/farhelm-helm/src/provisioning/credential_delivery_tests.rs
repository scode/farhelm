//! Delivery contracts over an owned filesystem and the existing provisioning
//! fake. Counters include reads and home recovery, so an unchanged reconnect
//! proves absence of remote work rather than merely absence of a final write.
//!
//! The ordinary SSH host cases at the end swap the filesystem for a stand-in
//! supervisor connection, the only route those hosts are delivered over, and
//! keep the provisioning fake attached so its empty operation log proves no
//! provisioning work happened.

use super::*;
use crate::provisioning::tests::FakeBackend;
use farhelm_common::recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV;
use farhelm_proto::ControlMsg;
use farhelm_proto::credentials::{CreateCredential, CredentialKind, SaveCredential};
use farhelm_proto::tensorlake::recipes::EndpointSave;
use farhelm_proto::ui_channel::HostCredentialDelivery::{Confirmed, Failed, Offline, Unconfirmed};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::Ordering;
use std::task::{Context, Waker};

const FIRST: &str = "fictional-first-endpoint-token";
const SECOND: &str = "fictional-replacement-endpoint-token";
const THIRD: &str = "fictional-third-endpoint-token";

/// A saved endpoint can change during approval, before any delivery pass.
/// Admission must see that edit for both kinds of destination and must
/// leave a Claude endpoint and GitHub token usable with Codex (Farhelm).
#[farhelm_testtrace::test]
async fn saved_codex_endpoint_tracks_host_and_recipe_edits_before_delivery() {
    let recipe = Fixture::new(false).await;
    recipe.github_credential().await;
    let ssh = SshFixture::new().await;
    for configured in [false, true, false] {
        recipe.select_codex(configured, true).await;
        ssh.choose(Some("https://first.example/v1"), configured, true)
            .await;
        for (delivery, row) in [(&recipe.delivery, &recipe.row), (&ssh.delivery, &ssh.row)] {
            let selected = delivery.codex_endpoint_configured(row).await.unwrap();
            assert_eq!(selected, configured, "{:?}", row.kind);
        }
    }
}

/// A broken first-run document must leave the current credentials usable.
/// Reconnection retries the seed once the user repairs the file, then leaves later edits alone.
#[farhelm_testtrace::test]
async fn claude_onboarding_retries_without_interrupting_credentials() {
    let f = Fixture::new(false).await;
    assert!(
        !f.row.is_session_owned(),
        "premise: a persistent recipe host"
    );
    let config = f.home.join(".claude.json");
    let broken = br#"{"private-fixture-marker":"#;
    tokio::fs::write(&config, broken).await.unwrap();
    let _lease = f.delivery.enter(&f.row);

    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.snapshot().await.env["ANTHROPIC_AUTH_TOKEN"], FIRST);
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some(
            "Claude Code first-run setup is pending (~/.claude.json: unexpected end of JSON at line 1, column 26)"
        )
    );
    assert_eq!(tokio::fs::read(&config).await.unwrap(), broken);
    assert!(
        !f.delivery
            .read_record(&f.row)
            .await
            .unwrap()
            .claude_onboarding_seeded
    );

    tokio::fs::write(&config, br#"{"theme":"light","custom":{"keep":true}}"#)
        .await
        .unwrap();
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert!(
        f.delivery
            .read_record(&f.row)
            .await
            .unwrap()
            .claude_onboarding_seeded
    );
    let seeded =
        serde_json::from_slice::<serde_json::Value>(&tokio::fs::read(&config).await.unwrap())
            .unwrap();
    assert_eq!(
        seeded,
        serde_json::json!({"theme":"light","custom":{"keep":true},"hasCompletedOnboarding":true})
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            tokio::fs::metadata(&config)
                .await
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }

    let user_edit = br#"{"theme":"light","hasCompletedOnboarding":false}"#;
    tokio::fs::write(&config, user_edit).await.unwrap();
    let operations = f.operations();
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(
        f.operations(),
        operations,
        "a stamped host needs no settings I/O"
    );
    assert_eq!(tokio::fs::read(&config).await.unwrap(), user_edit);
}

/// A second merge cannot repair an image's symlink. Leave it and its
/// target intact and keep the seed pending for a later connection.
#[cfg(unix)]
#[farhelm_testtrace::test]
async fn linked_onboarding_warns_without_an_immediate_retry() {
    let f = Fixture::new(false).await;
    let path = f.home.join(".claude.json");
    let source = f.home.join("image.json");
    tokio::fs::write(&source, b"{}").await.unwrap();
    tokio::fs::symlink(&source, &path).await.unwrap();
    assert_eq!(tokio::fs::read(&path).await.unwrap(), b"{}");
    let _lease = f.delivery.enter(&f.row);
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some(
            "Claude Code first-run setup is pending (~/.claude.json is a symlink or not a regular file)"
        )
    );
    assert_eq!(
        f.operations()
            .iter()
            .filter(|op| *op == "read-claude-onboarding")
            .count(),
        1
    );
    assert_eq!(tokio::fs::read_link(path).await.unwrap(), source);
    assert_eq!(tokio::fs::read(source).await.unwrap(), b"{}");
    assert!(
        !f.delivery
            .read_record(&f.row)
            .await
            .unwrap()
            .claude_onboarding_seeded
    );
}

/// A real session-owned row gets inherited home trust even in Claude's None mode.
/// Other image projects and their recorded decisions must survive the one-time seed.
#[farhelm_testtrace::test]
async fn disposable_claude_onboarding_adds_only_the_home_trust_key() {
    let mut f = Fixture::new(false).await;
    f.select_claude(false).await;
    let sandbox = "sandbox-fixture";
    let id = f
        .store
        .register_session_sandbox(crate::store::NewTensorlakeHost {
            destination: crate::tensorlake::ssh::destination(sandbox),
            entry: crate::store::NewHostEntry::new(Some("Disposable fixture")).unwrap(),
            sandbox: sandbox.into(),
            recipe: "recipe".into(),
            resources: farhelm_proto::tensorlake::recipes::RecipeSize {
                cpus: 1,
                memory_gb: 1,
                disk_gb: 10,
            },
        })
        .await
        .unwrap();
    f.row = f
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == id)
        .unwrap();
    f.admit().await;
    assert!(
        f.row.is_session_owned(),
        "premise: the store registered a disposable sandbox"
    );
    let config = f.home.join(".claude.json");
    let home = f.home.to_str().unwrap();
    let mut image = serde_json::json!({
        "hasCompletedOnboarding": false,
        "projects": {
            (home): {"note":"keep"},
            "/fixture/another": {"hasTrustDialogAccepted":false}
        }
    });
    tokio::fs::write(&config, serde_json::to_vec(&image).unwrap())
        .await
        .unwrap();
    let _lease = f.delivery.enter(&f.row);

    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert!(
        f.delivery
            .read_record(&f.row)
            .await
            .unwrap()
            .claude_onboarding_seeded
    );
    image["projects"][home]["hasTrustDialogAccepted"] = true.into();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&tokio::fs::read(config).await.unwrap())
            .unwrap(),
        image
    );
}

/// Both providers resolve current named selections and retain home/stamps in
/// the same guarded record. A Podman row has no legacy Tensorlake binding,
/// which catches a hook that silently rejects containers before delivery.
#[farhelm_testtrace::test]
async fn container_connections_resolve_shared_recipe_selections_and_delivery_records() {
    let f = Fixture::new(false).await;
    let row = container_row(&f).await;
    assert!(f.delivery.read_bindings(&row).await.unwrap().uses("work"));
    f.delivery
        .remember_home(&row, "/home/image-user".into())
        .await
        .unwrap();
    assert_eq!(
        f.delivery.read_record(&row).await.unwrap().home.as_deref(),
        Some(Path::new("/home/image-user"))
    );
}

/// A real container row exercises the delivery record's environment guard
/// even when Podman itself is absent.
async fn container_row(f: &Fixture) -> HostRow {
    let place = f
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.kind.can_host_environments())
        .unwrap()
        .id;
    let host = f
        .store
        .register_session_container(crate::store::NewPodmanHost {
            name: "farhelm-sess-credential".into(),
            recipe: "recipe".into(),
            place_host: place,
            user: "image-user".into(),
            home: "/home/image-user".into(),
            uid: 1000,
        })
        .await
        .unwrap();
    f.store
        .set_podman_container_id(host, &"a".repeat(64))
        .await
        .unwrap();
    let row = f
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == host)
        .unwrap();
    assert!(
        row.tensorlake.is_none() && row.podman.is_some(),
        "premise: this is a real decoded container binding"
    );
    row
}

/// The one stamped Codex cleanup must keep edits saved while it is running. Two competing saves exhaust the retry
/// without enabling the new endpoint or stamping cleanup as complete.
#[farhelm_testtrace::test]
async fn concurrent_settings_edits_are_merged_once_then_warn_and_retry_on_connect() {
    for conflicts in [1, 2] {
        let f = Fixture::new(true).await;
        let path = f.home.join(".codex/config.toml");
        tokio::fs::create_dir(path.parent().unwrap()).await.unwrap();
        tokio::fs::write(&path, legacy_codex_config("old"))
            .await
            .unwrap();
        f.stamp_legacy_codex().await;
        let editor_path = path.clone();
        let backend = Arc::downgrade(&f.backend);
        *f.backend.on_operation.lock().unwrap() = Some((
            "write-unit",
            Box::new(move || {
                std::fs::write(&editor_path, legacy_codex_config("first")).unwrap();
                if conflicts == 2 {
                    *backend.upgrade().unwrap().on_operation.lock().unwrap() = Some((
                        "write-unit",
                        Box::new(move || {
                            std::fs::write(editor_path, legacy_codex_config("second")).unwrap();
                        }),
                    ));
                }
            }),
        ));
        let _lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        assert_eq!(
            f.operations()
                .iter()
                .filter(|op| *op == "write-unit")
                .count(),
            2
        );
        let record = f.delivery.read_record(&f.row).await.unwrap();
        if conflicts == 2 {
            assert_eq!(
                tokio::fs::read_to_string(&path).await.unwrap(),
                legacy_codex_config("second")
            );
            assert_eq!(
                f.delivery.warning(f.row.id).as_deref(),
                Some(
                    "Codex recipe credential cleanup is pending (could not install the agent settings)"
                )
            );
            assert!(matches!(record.codex, Some(EndpointStamp::Endpoint { .. })));
            assert!(record.codex_environment.is_none());
            f.delivery.connect(&f.row, &f.events).await;
        } else {
            assert_eq!(record.codex, Some(EndpointStamp::Cleared));
        }
        assert_eq!(f.delivery.warning(f.row.id), None);
        let settings: toml_edit::DocumentMut = tokio::fs::read_to_string(&path)
            .await
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(
            settings["editor"].as_str(),
            Some(if conflicts == 2 { "second" } else { "first" })
        );
        assert!(!settings.contains_key("model_provider"));
        assert!(
            settings["model_providers"]["farhelm"]
                .as_table_like()
                .unwrap()
                .get("experimental_bearer_token")
                .is_none()
        );
        assert_eq!(
            f.snapshot().await.env[recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV],
            FIRST
        );
    }
}

/// Model an older settings write that a concurrent user save still carries along with their own value.
fn legacy_codex_config(editor: &str) -> String {
    format!(
        "editor = '{editor}'\nmodel_provider = 'farhelm'\n[model_providers.farhelm]\nexperimental_bearer_token = 'fictional-legacy'\n"
    )
}

/// Own both sides of delivery until every file and durable stamp is inspected.
struct Fixture {
    _root: tempfile::TempDir,
    home: PathBuf,
    store: HelmStore,
    row: HostRow,
    backend: Arc<FakeBackend>,
    delivery: Arc<CredentialDelivery>,
    events: Arc<FleetEvents>,
}

impl Fixture {
    /// Exercise both routes through the same file assertions. The Podman
    /// probe uses the launch tests' stand-in, and only our fake backend sees
    /// the admitted paths, both under the fixture directory.
    async fn environment(container: bool) -> Self {
        let mut f = Self::new(true).await;
        if container {
            let row = container_row(&f).await;
            let place = row.podman.as_ref().unwrap().place_host;
            let commands = crate::environment::podman::failure_tests::Commands::new(
                f.store.clone(),
                place,
                "fixture".into(),
            );
            f.delivery = CredentialDelivery::with_places(
                f.store.clone(),
                f.backend.clone(),
                crate::environment::podman_probe::PodmanPlaces::with_commands(commands),
            );
            let state = f._root.path().join("container-state");
            assert!(
                f.store
                    .admit_podman_install(
                        crate::store::PodmanInstallGuard::of(&row).unwrap(),
                        "/fixture/farhelm",
                        state.to_str().unwrap(),
                    )
                    .await
                    .unwrap()
            );
            f.row = f
                .store
                .list_hosts()
                .await
                .unwrap()
                .into_iter()
                .find(|candidate| candidate.id == row.id)
                .unwrap();
            assert_eq!(f.row.remote_state_dir.as_deref(), state.to_str());
        }
        f.github_credential().await;
        f.select_codex(true, true).await;
        f
    }

    /// A durable stamp grants cleanup authority over the fixture's prior Codex write.
    async fn stamp_legacy_codex(&self) {
        let entry = self.delivery.entry(&self.row);
        let guard = entry.serial.clone().lock_owned().await;
        let mut record = self.delivery.read_record(&self.row).await.unwrap();
        record.codex = Some(EndpointStamp::Endpoint {
            base_url: "https://legacy.example/v1".into(),
            credential: Some(self.stamp("work", 1).await),
        });
        self.delivery
            .write_record(&self.row, &record, guard.into())
            .await
            .unwrap();
    }

    /// Plant what the upgrade leaves of a delivered Claude login, beside a settings file its cleanup cannot parse.
    async fn stamp_retired_claude(&self) {
        let entry = self.delivery.entry(&self.row);
        let guard = entry.serial.clone().lock_owned().await;
        let mut record = self.delivery.read_record(&self.row).await.unwrap();
        record.claude = Some(EndpointStamp::Absent);
        record.claude_environment = None;
        self.delivery
            .write_record(&self.row, &record, guard.into())
            .await
            .unwrap();
        let settings = self.home.join(".claude");
        tokio::fs::create_dir(&settings).await.unwrap();
        tokio::fs::write(settings.join("settings.json"), "{")
            .await
            .unwrap();
    }

    /// Whether the record leaves the Claude and the Codex launch slot unknown, in that order.
    async fn unknown_slots(&self) -> (bool, bool) {
        let record = self.delivery.read_record(&self.row).await.unwrap();
        (
            record.claude_environment.is_none(),
            record.codex_environment.is_none(),
        )
    }

    /// Decode the file delivered for the next spawn, so a token shared by Claude and Codex cannot mask a missing slot.
    async fn snapshot(&self) -> RecipeCredentials {
        let snapshot: RecipeCredentials =
            serde_json::from_slice(&tokio::fs::read(self.claude_path()).await.unwrap()).unwrap();
        // The supervisor rejects a Codex bearer with no matching endpoint flag, including when cleanup withheld it.
        let endpoint = snapshot.codex_endpoint.as_ref();
        let has_bearer = snapshot.env.contains_key(CODEX_ENDPOINT_TOKEN_ENV);
        assert_eq!(endpoint.is_some_and(|entry| entry.has_token), has_bearer);
        snapshot
    }

    /// Registration uses the real recipe/reference store; no supervisor or
    /// vendor service is needed to exercise serialized endpoint convergence.
    async fn new(codex: bool) -> Self {
        let root = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&root.path().join("helm.db")).await.unwrap();
        let mut fixture = Self::with_store(root, store, codex).await;
        fixture.admit().await;
        fixture
    }

    /// Run the real upgrade on a fixture from `new`. Keep the host's files and
    /// operation log, but discard the helm's live delivery state so the next
    /// connection has only the reopened database to tell it what to send.
    async fn reopen(mut self) -> Self {
        drop((self.store, self.delivery));
        self.store = HelmStore::open(&self._root.path().join("helm.db"))
            .await
            .unwrap();
        self.delivery = CredentialDelivery::new(self.store.clone(), self.backend.clone());
        self
    }

    /// Actor cases share the manager's store rather than planting a parallel
    /// database that the connection hook could never actually consult.
    async fn with_store(root: tempfile::TempDir, store: HelmStore, codex: bool) -> Self {
        let home = root.path().join("home");
        tokio::fs::create_dir(&home).await.unwrap();
        store
            .create_credential(CreateCredential {
                name: "work".into(),
                kind: CredentialKind::EndpointToken,
                secret: FIRST.into(),
            })
            .await
            .unwrap();
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.claude = Some(endpoint("https://first.example/v1", "work"));
        recipe.codex = codex.then(|| endpoint("https://codex.example/v1", "work"));
        store
            .create_tensorlake_recipe("recipe".into(), recipe)
            .await
            .unwrap()
            .unwrap();
        let id = crate::tensorlake::hosts::test_support::plant(
            &store,
            "fixture host",
            "sandbox",
            "recipe",
            Some("sandbox-id"),
        )
        .await;
        let row = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == id)
            .unwrap();
        let backend = FakeBackend::absent(home.clone());
        backend.stateful.store(true, Ordering::SeqCst);
        let delivery = CredentialDelivery::new(store.clone(), backend.clone());
        Self {
            _root: root,
            home,
            store,
            row,
            backend,
            delivery,
            events: Arc::new(FleetEvents::new()),
        }
    }

    /// Model real setup's copied-state admission before delivery can use the
    /// supervisor directory. Both file destinations stay under this fixture.
    async fn admit(&mut self) {
        let state = self._root.path().join("supervisor-state");
        assert!(
            self.store
                .admit_tensorlake_install(self.row.id, "/fixture/farhelm", state.to_str().unwrap())
                .await
                .unwrap()
        );
        self.row = self
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == self.row.id)
            .unwrap();
    }

    /// A connection lease is a fixture premise, not a consequence of connect:
    /// the actor owns it before the hook starts reading selected credentials.
    async fn connected(&self) -> ConnectionLease {
        let lease = self.connected_without_warning().await;
        assert!(self.claude().await.contains(FIRST));
        lease
    }

    /// Like [`Self::connected`], for a host whose choices may leave it with
    /// no launch file at all.
    async fn connected_without_warning(&self) -> ConnectionLease {
        let lease = self.delivery.enter(&self.row);
        self.delivery.connect(&self.row, &self.events).await;
        assert_eq!(self.delivery.warning(self.row.id), None);
        lease
    }

    /// Commit before push, matching the real replacement handler's contract.
    async fn replace(&self, name: &str, value: &str) {
        self.store
            .save_credential(
                name.into(),
                SaveCredential {
                    secret: Some(value.into()),
                },
            )
            .await
            .unwrap();
    }

    /// Inspect only the fixture-owned destination; no operator configuration
    /// is involved in the byte-level delivery assertions.
    async fn claude(&self) -> String {
        tokio::fs::read_to_string(self.claude_path()).await.unwrap()
    }

    /// Use the consumer's filename contract to observe the exact delivery.
    fn claude_path(&self) -> PathBuf {
        farhelm_common::recipe_credentials::host_file(Path::new(
            self.row.remote_state_dir.as_deref().unwrap(),
        ))
    }

    /// Every transport operation, including reads, participates in this oracle.
    fn operations(&self) -> Vec<String> {
        self.backend.operations.lock().unwrap().clone()
    }

    /// Read expected catalog identity independently of the delivery record.
    /// Name/revision alone cannot distinguish a recreated credential.
    async fn stamp(&self, name: &str, revision: u64) -> (String, u64, String) {
        let name = name.to_owned();
        self.store
            .conn()
            .call("fixture catalog identity", move |conn| {
                let incarnation = conn.query_row(
                    "SELECT incarnation FROM credentials WHERE name = ?1",
                    [&name],
                    |row| row.get(0),
                )?;
                Ok((name, revision, incarnation))
            })
            .await
            .unwrap()
    }

    /// Keep the endpoint constant while changing the GitHub selection, so a
    /// later failure cannot make already successful endpoint work run again.
    async fn select_github(&self, name: Option<&str>) {
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.claude = Some(endpoint("https://first.example/v1", "work"));
        recipe.github_token_credential = name.map(str::to_owned);
        self.store
            .update_tensorlake_recipe("recipe".into(), recipe)
            .await
            .unwrap()
            .unwrap();
    }

    /// Create one write-only GitHub identity with a marker distinct from the
    /// endpoint, allowing file and durable-record privacy assertions.
    async fn github_credential(&self) {
        self.store
            .create_credential(CreateCredential {
                name: "git-work".into(),
                kind: CredentialKind::GithubToken,
                secret: "fictional-github-first".into(),
            })
            .await
            .unwrap();
    }

    /// The same supervisor-owned destination used by real host spawning.
    fn github_path(&self) -> PathBuf {
        farhelm_common::github_token::host_file(Path::new(
            self.row.remote_state_dir.as_deref().unwrap(),
        ))
    }

    /// Change only Codex's endpoint selection, keeping Claude's endpoint and an
    /// optional GitHub slot available to exercise earlier/later partial successes.
    async fn select_codex(&self, api_endpoint: bool, github: bool) {
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.claude = Some(endpoint("https://first.example/v1", "work"));
        recipe.codex = api_endpoint.then(|| endpoint("https://codex.example/v1", "work"));
        recipe.github_token_credential = github.then(|| "git-work".into());
        self.store
            .update_tensorlake_recipe("recipe".into(), recipe)
            .await
            .unwrap()
            .unwrap();
    }

    /// Use real catalog admission and recipe writes so delivery's frozen
    /// binding can distinguish a pending mode edit from a value replacement.
    async fn select_claude(&self, api_endpoint: bool) {
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.claude = api_endpoint.then(|| endpoint("https://first.example/v1", "work"));
        self.store
            .update_tensorlake_recipe("recipe".into(), recipe)
            .await
            .unwrap()
            .unwrap();
    }
}

/// Why it matters: without a legacy stamp Farhelm never wrote the host's Claude
/// settings, so they belong to the image or the user and must survive every
/// credential mode, while the launch credentials file follows the recipe.
/// Specified: with no legacy stamp, `~/.claude/settings.json` keeps its exact
/// bytes through API endpoint and None modes, even when it carries the keys a
/// stamped cleanup would remove. A replacement of the selected endpoint token
/// reaches the current connection, the durable record never holds the value,
/// and an unchanged reconnect after a helm restart does no transport work.
/// Switching to None removes the launch credentials file on the next
/// connection, and switching back writes the endpoint again.
#[farhelm_testtrace::test]
async fn claude_modes_reconcile_without_touching_unstamped_settings() {
    let f = Fixture::new(false).await;
    let settings_path = f.home.join(".claude/settings.json");
    tokio::fs::create_dir(settings_path.parent().unwrap())
        .await
        .unwrap();
    let image_settings = br#"{"permissions":{"allow":["Read"]},"env":{"KEEP":"personal","ANTHROPIC_BASE_URL":"https://image.example","CLAUDE_CODE_OAUTH_TOKEN":"image-token"}}"#;
    tokio::fs::write(&settings_path, image_settings)
        .await
        .unwrap();
    assert!(
        f.delivery
            .read_record(&f.row)
            .await
            .unwrap()
            .claude
            .is_none(),
        "premise: no earlier Farhelm stamped this host's Claude settings"
    );
    let lease = f.connected().await;
    let endpoint_env = |token: &str| {
        serde_json::json!({
            "ANTHROPIC_BASE_URL": "https://first.example/v1",
            "ANTHROPIC_AUTH_TOKEN": token,
        })
    };
    let credentials: serde_json::Value = serde_json::from_str(&f.claude().await).unwrap();
    assert_eq!(credentials["env"], endpoint_env(FIRST));
    assert_eq!(
        tokio::fs::read(&settings_path).await.unwrap(),
        image_settings
    );
    let onboarding: serde_json::Value =
        serde_json::from_slice(&tokio::fs::read(f.home.join(".claude.json")).await.unwrap())
            .unwrap();
    assert_eq!(
        onboarding,
        serde_json::json!({"hasCompletedOnboarding": true})
    );
    assert_eq!(
        std::fs::metadata(f.claude_path())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    f.replace("work", SECOND).await;
    assert!(
        f.delivery
            .push("work", past_the_ssh_budget(), &f.events)
            .await
            .is_empty()
    );
    let credentials: serde_json::Value = serde_json::from_str(&f.claude().await).unwrap();
    assert_eq!(credentials["env"], endpoint_env(SECOND));
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert!(!serde_json::to_string(&record).unwrap().contains(SECOND));
    drop(lease);
    let restarted = CredentialDelivery::new(f.store.clone(), f.backend.clone());
    let lease = restarted.enter(&f.row);
    let before = f.operations();
    restarted.connect(&f.row, &f.events).await;
    assert_eq!(restarted.warning(f.row.id), None);
    assert_eq!(
        f.operations(),
        before,
        "unchanged reconnect performs no transport work"
    );
    drop(lease);
    for endpoint in [false, true] {
        f.select_claude(endpoint).await;
        let lease = restarted.enter(&f.row);
        restarted.connect(&f.row, &f.events).await;
        assert_eq!(restarted.warning(f.row.id), None);
        if endpoint {
            let credentials: serde_json::Value = serde_json::from_str(&f.claude().await).unwrap();
            assert_eq!(credentials["env"], endpoint_env(SECOND));
        } else {
            assert!(!f.claude_path().exists());
        }
        assert_eq!(
            tokio::fs::read(&settings_path).await.unwrap(),
            image_settings
        );
        drop(lease);
    }
}

/// Why it matters: upgrading removes subscription logins from the helm, but a
/// host that already received one still holds it; the upgrade promise is that
/// the next connection takes the Claude OAuth token out of Farhelm's own
/// files without touching the Codex login file that Codex now owns.
/// Specified: a schema 106 database whose host was delivered a Claude
/// subscription (launch and legacy stamps), a Codex login (`codex_auth`) and a
/// Codex API endpoint is reopened, which runs the schema 107 upgrade. The
/// recipe then selects no Claude credentials, the login catalog rows are gone,
/// and the record reads with the Claude launch stamp unknown and the legacy
/// stamp Absent. The next connection leaves no `CLAUDE_CODE_OAUTH_TOKEN` in
/// the launch credentials file while keeping the Codex endpoint and its token,
/// removes Farhelm's old keys from `~/.claude/settings.json` while keeping the
/// user's, leaves `~/.codex/auth.json` byte for byte, and records a settled
/// state that a further connection does no transport work for.
#[farhelm_testtrace::test]
async fn schema_107_upgrade_clears_subscription_delivery_on_next_connect() {
    const OAUTH: &str = "sk-ant-oat01-fictional-legacy-login";
    const CODEX_AUTH: &str = r#"{"tokens":{"refresh_token":"fictional-codex-refreshed"}}"#;
    let f = Fixture::new(true).await;

    // Plant what a schema 106 helm left behind: login rows, a recipe in Claude
    // Subscription mode beside a Codex endpoint, and the host's stamps.
    let work = f.stamp("work", 1).await;
    let record = serde_json::json!({
        "home": f.home,
        "claude": {"Subscription": {"name": "claude-work", "revision": 1, "incarnation": "fixture-claude"}},
        "claude_environment": {"Subscription": {"name": "claude-work", "revision": 1, "incarnation": "fixture-claude"}},
        "claude_onboarding_seeded": true,
        "codex": "Cleared",
        "codex_environment": {"Endpoint": {"base_url": "https://codex.example/v1", "credential": work}},
        "codex_auth": ["codex-work", 1, "fixture-codex"],
        "github": "Absent",
    })
    .to_string();
    let host = f.row.id;
    f.store
        .conn()
        .call("plant schema 106 subscription state", move |conn| {
            conn.execute_batch(
                r#"INSERT INTO credentials (name, kind, secret, created_at, updated_at, revision, incarnation)
                   VALUES ('claude-work', '"claude_login"', 'sk-ant-oat01-fictional-legacy-login', 1, 1, 1, 'fixture-claude'),
                          ('codex-work', '"codex_login"', '{"tokens":{}}', 1, 1, 1, 'fixture-codex');
                   UPDATE tensorlake_recipes
                   SET spec_json = json_set(spec_json, '$.claude', NULL,
                       '$.claude_login_credential', 'claude-work', '$.codex_login_credential', NULL)
                   WHERE name = 'recipe';"#,
            )?;
            conn.execute(
                "UPDATE hosts SET tensorlake_credential_delivery = ?1 WHERE id = ?2",
                rusqlite::params![record, host],
            )?;
            conn.execute_batch("PRAGMA user_version = 106;")?;
            Ok(())
        })
        .await
        .unwrap();
    let legacy_launch = serde_json::json!({
        "env": {"CLAUDE_CODE_OAUTH_TOKEN": OAUTH, (CODEX_ENDPOINT_TOKEN_ENV): FIRST},
        "codex_endpoint": {"base_url": "https://codex.example/v1", "has_token": true},
    });
    tokio::fs::create_dir_all(f.claude_path().parent().unwrap())
        .await
        .unwrap();
    tokio::fs::write(f.claude_path(), legacy_launch.to_string())
        .await
        .unwrap();
    let settings = f.home.join(".claude/settings.json");
    tokio::fs::create_dir(settings.parent().unwrap())
        .await
        .unwrap();
    tokio::fs::write(
        &settings,
        serde_json::json!({"theme": "dark", "env": {"KEEP": "yes", "CLAUDE_CODE_OAUTH_TOKEN": OAUTH}})
            .to_string(),
    )
    .await
    .unwrap();
    let auth = f.home.join(".codex/auth.json");
    tokio::fs::create_dir(auth.parent().unwrap()).await.unwrap();
    tokio::fs::write(&auth, CODEX_AUTH).await.unwrap();

    let f = f.reopen().await;
    let version: i64 = f
        .store
        .conn()
        .call("upgraded schema version", |conn| {
            Ok(conn.query_row("PRAGMA user_version", [], |row| row.get(0))?)
        })
        .await
        .unwrap();
    assert_eq!(version, crate::store::SCHEMA_VERSION);
    assert_eq!(
        f.store
            .credentials()
            .await
            .unwrap()
            .into_iter()
            .map(|credential| credential.name)
            .collect::<Vec<_>>(),
        vec!["work"]
    );
    let bindings = f.delivery.read_bindings(&f.row).await.unwrap();
    assert!(bindings.claude.is_none() && bindings.codex.is_some());
    let migrated = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(migrated.claude, Some(EndpointStamp::Absent));
    assert_eq!(migrated.claude_environment, None);
    assert!(
        serde_json::from_slice::<RecipeCredentials>(
            &tokio::fs::read(f.claude_path()).await.unwrap()
        )
        .unwrap()
        .env
        .contains_key("CLAUDE_CODE_OAUTH_TOKEN"),
        "premise: the host still holds the delivered Claude login"
    );

    let _lease = f.delivery.enter(&f.row);
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.delivery.warning(f.row.id), None);
    let snapshot = f.snapshot().await;
    assert_eq!(
        snapshot.env,
        [(CODEX_ENDPOINT_TOKEN_ENV.to_owned(), FIRST.to_owned())].into()
    );
    assert_eq!(
        snapshot.codex_endpoint.unwrap().base_url,
        "https://codex.example/v1"
    );
    let cleaned: serde_json::Value =
        serde_json::from_slice(&tokio::fs::read(&settings).await.unwrap()).unwrap();
    assert_eq!(
        cleaned,
        serde_json::json!({"theme": "dark", "env": {"KEEP": "yes"}})
    );
    assert_eq!(tokio::fs::read_to_string(&auth).await.unwrap(), CODEX_AUTH);
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(record.claude, Some(EndpointStamp::Cleared));
    assert_eq!(record.claude_environment, Some(EndpointStamp::Cleared));
    assert!(!serde_json::to_string(&record).unwrap().contains(OAUTH));
    let before = f.operations();
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.operations(), before, "the upgraded host has settled");
}

/// Why it matters: a schema 106 helm recorded a Claude launch stamp only after
/// it had settled the legacy settings stamp as Cleared, either by removing its
/// old keys from `~/.claude/settings.json` or, on a host it never wrote them
/// to, directly (R-CN0ND). So a host it gave a Claude subscription login
/// through the launch credentials file holds Cleared beside a Subscription
/// launch stamp, unlike the record the test above plants. The upgrade must
/// clear only the launch stamp, so the next connection drops the token
/// (R-VRQS8), while the Cleared legacy stamp keeps the one-time settings
/// cleanup from running again over settings that are now the user's (R-Q15H7).
/// Specified: before the upgrade, the planted schema 106 record does not decode
/// at all, because the Subscription stamp no longer exists. Reopening the store
/// runs schema 107. Afterwards the stored JSON holds `"claude": "Cleared"`
/// unchanged, a null `claude_environment` and no `codex_auth` key, and keeps
/// every other field exactly as planted, except the GitHub stamp that schema
/// 115 forgets on the way (R-FZTH7). Delivery's own reader decodes it with
/// the legacy stamp Cleared, those two unknown and every other sibling stamp
/// as planted. No connection runs: the test above covers what the next
/// connection does with an unknown launch stamp.
#[farhelm_testtrace::test]
async fn schema_107_clears_only_the_launch_stamp_of_a_cleaned_up_subscription_host() {
    let f = Fixture::new(true).await;
    assert!(
        f.delivery.read_record(&f.row).await.is_ok(),
        "premise: the host's record reads before anything is planted"
    );

    // The record a schema 106 helm left on a host after settling its legacy
    // Claude settings and delivering a Claude login. `codex_auth` is null because
    // a schema 106 helm wrote the key even for a host that never got a Codex login.
    let work = f.stamp("work", 1).await;
    let planted = serde_json::json!({
        "home": f.home,
        "claude": "Cleared",
        "claude_environment": {"Subscription": {"name": "claude-work", "revision": 2, "incarnation": "fixture-claude"}},
        "claude_onboarding_seeded": true,
        "codex": "Cleared",
        "codex_environment": {"Endpoint": {"base_url": "https://codex.example/v1", "credential": work}},
        "codex_auth": null,
        "github": {"Token": {"name": "git-work", "revision": 3, "incarnation": "fixture-github"}},
    });
    let host = f.row.id;
    let text = planted.to_string();
    f.store
        .conn()
        .call("plant the schema 106 combined record", move |conn| {
            conn.execute(
                "UPDATE hosts SET tensorlake_credential_delivery = ?1 WHERE id = ?2",
                rusqlite::params![text, host],
            )?;
            conn.execute_batch("PRAGMA user_version = 106;")?;
            Ok(())
        })
        .await
        .unwrap();
    assert!(
        f.delivery.read_record(&f.row).await.is_err(),
        "premise: a Subscription stamp no longer decodes, so only the upgrade can make this record readable"
    );

    let f = f.reopen().await;
    let (version, stored): (i64, String) = f
        .store
        .conn()
        .call("upgraded combined record", move |conn| {
            let version = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
            let stored = conn.query_row(
                "SELECT tensorlake_credential_delivery FROM hosts WHERE id = ?1",
                [host],
                |row| row.get(0),
            )?;
            Ok((version, stored))
        })
        .await
        .unwrap();
    assert_eq!(version, crate::store::SCHEMA_VERSION);

    let stored: serde_json::Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(
        stored["claude"], "Cleared",
        "a Cleared legacy stamp must survive, or the settings cleanup would run again"
    );
    assert_eq!(
        stored.get("claude_environment"),
        Some(&serde_json::Value::Null)
    );
    assert!(stored.get("codex_auth").is_none());
    let mut expected = planted.clone();
    expected["claude_environment"] = serde_json::Value::Null;
    // Schema 115's one-time check, which the same upgrade runs through.
    expected["github"] = serde_json::Value::Null;
    expected.as_object_mut().unwrap().remove("codex_auth");
    assert_eq!(
        stored, expected,
        "every other field keeps its planted value"
    );

    let migrated = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(migrated.claude, Some(EndpointStamp::Cleared));
    assert_eq!(migrated.claude_environment, None);
    assert_eq!(migrated.home.as_deref(), Some(f.home.as_path()));
    assert!(migrated.claude_onboarding_seeded);
    assert_eq!(migrated.codex, Some(EndpointStamp::Cleared));
    assert_eq!(
        migrated.codex_environment,
        Some(EndpointStamp::Endpoint {
            base_url: "https://codex.example/v1".into(),
            credential: Some(f.stamp("work", 1).await),
        })
    );
    assert_eq!(migrated.github, None);
}

/// The previous helm stamped the same endpoint after sending an empty token.
/// Keep that stamp and the other agent's real selection across the upgrade so
/// only the migration can explain a second delivery.
async fn model_empty_claude_token(
    store: &HelmStore,
    delivery: &CredentialDelivery,
    row: &HostRow,
    url: &str,
) {
    let prior = delivery.read_record(row).await.unwrap();
    assert_eq!(
        prior.claude_environment,
        Some(EndpointStamp::Endpoint {
            base_url: url.into(),
            credential: None,
        })
    );
    assert!(matches!(
        prior.codex_environment,
        Some(EndpointStamp::Endpoint {
            credential: Some(_),
            ..
        })
    ));
    store
        .conn()
        .call("model a tokenless endpoint before the upgrade", |conn| {
            conn.execute_batch("PRAGMA user_version = 110;")?;
            Ok(())
        })
        .await
        .unwrap();
}

/// The recipe hasn't changed, so the first reconnect has to replace the old
/// empty token without losing Codex's bearer. A second helm restart must
/// leave the newly delivered file alone.
#[farhelm_testtrace::test]
async fn schema_111_refreshes_tokenless_claude_on_recipe_hosts_once() {
    let f = Fixture::new(true).await;
    let url = "https://tokenless.example";
    let mut recipe = crate::environment::recipes::tests_support::save();
    recipe.claude = Some(EndpointSave {
        base_url: url.into(),
        token_credential: None,
    });
    recipe.codex = Some(endpoint("https://codex.example/v1", "work"));
    f.store
        .update_tensorlake_recipe("recipe".into(), recipe)
        .await
        .unwrap()
        .unwrap();
    drop(f.connected().await);
    let mut old = f.snapshot().await;
    old.env.get_mut("ANTHROPIC_AUTH_TOKEN").unwrap().clear();
    tokio::fs::write(f.claude_path(), serde_json::to_vec(&old).unwrap())
        .await
        .unwrap();
    model_empty_claude_token(&f.store, &f.delivery, &f.row, url).await;

    let f = f.reopen().await;
    assert_eq!(
        f.delivery
            .read_record(&f.row)
            .await
            .unwrap()
            .claude_environment,
        None
    );
    assert_eq!(f.snapshot().await.env["ANTHROPIC_AUTH_TOKEN"], "");
    drop(f.connected().await);
    assert_eq!(
        agent_document(Some(&f.claude().await)),
        tokenless_claude_document(url)
    );
    let after = f.operations();
    let f = f.reopen().await;
    drop(f.connected().await);
    assert_eq!(f.operations(), after);
}

/// A lost reply could leave a Claude login on the host while the helm still
/// recorded Cleared. Schema 107 kept that stamp, so by schema 108 both launch
/// stamps could match the recipe even with the token still in use. The upgrade
/// must force one refresh. A failed Codex lookup defers it to the next good
/// connection, which must keep the Codex endpoint, bearer and `auth.json`.
#[farhelm_testtrace::test]
async fn schema_109_clears_an_unrecorded_claude_login_once_lookup_recovers() {
    let f = Fixture::new(true).await;
    let mut recipe = crate::environment::recipes::tests_support::save();
    recipe.codex = Some(endpoint("https://codex.example/v1", "work"));
    f.store
        .update_tensorlake_recipe("recipe".into(), recipe)
        .await
        .unwrap()
        .unwrap();
    drop(f.connected().await);
    let prior = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(prior.claude_environment, Some(EndpointStamp::Cleared));
    assert_eq!(
        prior.codex_environment,
        Some(EndpointStamp::Endpoint {
            base_url: "https://codex.example/v1".into(),
            credential: Some(f.stamp("work", 1).await),
        })
    );

    // Only the host saw the last subscription delivery. Its previous
    // Codex-only snapshot is exactly what the recipe calls for again.
    let codex_only = f.claude().await;
    let mut legacy = f.snapshot().await;
    assert_eq!(
        legacy.env,
        [(CODEX_ENDPOINT_TOKEN_ENV.to_owned(), FIRST.to_owned())].into()
    );
    legacy
        .env
        .insert("CLAUDE_CODE_OAUTH_TOKEN".into(), "fictional-login".into());
    let legacy = serde_json::to_string(&legacy).unwrap();
    tokio::fs::write(f.claude_path(), &legacy).await.unwrap();
    let auth = f.home.join(".codex/auth.json");
    tokio::fs::create_dir(auth.parent().unwrap()).await.unwrap();
    let login = br#"{"tokens":{"refresh_token":"fictional-codex-refreshed"}}"#;
    tokio::fs::write(&auth, login).await.unwrap();
    f.store
        .conn()
        .call("model an already upgraded host", |conn| {
            conn.execute_batch("PRAGMA user_version = 108;")?;
            Ok(())
        })
        .await
        .unwrap();

    let f = f.reopen().await;
    let migrated = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(migrated.claude_environment, None);
    assert_eq!(migrated.codex_environment, prior.codex_environment);
    assert_eq!(f.claude().await, legacy);
    let before = f.operations();

    // Hide the catalog on the store's one connection. Deleting and
    // re-creating the token would change its UUID and force a rewrite
    // even if the migration had missed this host.
    f.store
        .conn()
        .call("hide the Codex credential", |conn| {
            conn.execute_batch(
                "CREATE TEMP VIEW credentials AS SELECT * FROM main.credentials WHERE 0;",
            )?;
            Ok(())
        })
        .await
        .unwrap();
    assert!(f.store.credentials().await.unwrap().is_empty());
    let lease = f.delivery.enter(&f.row);
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some("could not resolve the recipe's Codex endpoint credential")
    );
    // Schema 115 forgot the GitHub slot on the same upgrade, and its removal
    // does not wait for the launch file's lookup (R-NKVFJ).
    let blocked = f.operations();
    assert_eq!(
        &blocked[before.len()..],
        [
            "remove-github-token",
            "sweep-github-token-copies",
            "remove-github-token"
        ]
    );
    assert_eq!(f.claude().await, legacy);
    let pending = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(pending.claude_environment, None);
    assert_eq!(pending.codex_environment, prior.codex_environment);
    drop(lease);

    f.store
        .conn()
        .call("restore the Codex credential", |conn| {
            conn.execute_batch("DROP VIEW temp.credentials;")?;
            Ok(())
        })
        .await
        .unwrap();
    drop(f.connected().await);
    assert_eq!(f.claude().await, codex_only);
    assert_eq!(tokio::fs::read(&auth).await.unwrap(), login);
    let settled = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(settled.claude_environment, Some(EndpointStamp::Cleared));
    assert_eq!(settled.codex_environment, prior.codex_environment);
    let after = f.operations();
    assert_eq!(
        &after[blocked.len()..],
        [
            "create-directories",
            "wrote-agent-credentials",
            "sweep-agent-credentials-copies"
        ]
    );

    let f = f.reopen().await;
    drop(f.connected().await);
    assert_eq!(f.operations(), after, "the refresh survives a helm restart");
}

/// A legacy URL can override the launch environment, so a failed cleanup
/// must withhold the whole Claude snapshot while other deliveries proceed.
/// The old OAuth token stays in the stamped settings until the retry succeeds.
/// A later GitHub failure must leave the cleanup warning on the host and on a save that needs Claude.
/// Once cleanup succeeds, an upload retry must leave subsequent edits alone.
#[farhelm_testtrace::test]
async fn stamped_claude_cleanup_gates_only_its_launch_environment() {
    const PENDING: &str =
        "Claude recipe credential cleanup is pending (could not install the agent settings)";
    let both = format!("{PENDING}. planted gh setup failure");
    let f = Fixture::new(true).await;
    f.github_credential().await;
    f.select_codex(true, true).await;
    let settings = f.home.join(".claude/settings.json");
    tokio::fs::create_dir(settings.parent().unwrap())
        .await
        .unwrap();
    let legacy = br#"{"env":{
        "KEEP":"old",
        "ANTHROPIC_BASE_URL":"https://old.example",
        "CLAUDE_CODE_OAUTH_TOKEN":"fictional-login"
    }}"#;
    tokio::fs::write(&settings, legacy).await.unwrap();
    let entry = f.delivery.entry(&f.row);
    let guard = entry.serial.clone().lock_owned().await;
    let stamped = Record {
        home: Some(f.home.clone()),
        claude: Some(EndpointStamp::Absent),
        ..Record::default()
    };
    f.delivery
        .write_record(&f.row, &stamped, guard.into())
        .await
        .unwrap();
    let _lease = f.delivery.enter(&f.row);
    *f.backend.fail.lock().unwrap() = Some("write-legacy-claude-settings".into());
    f.backend.github_setup_fails.store(true, Ordering::SeqCst);
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(both.as_str()));
    let snapshot = f.snapshot().await;
    assert!(!snapshot.env.contains_key("ANTHROPIC_AUTH_TOKEN"));
    assert_eq!(
        snapshot.env[recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV],
        FIRST
    );
    assert_eq!(tokio::fs::read(&settings).await.unwrap(), legacy);
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert!(record.claude_environment.is_none());
    assert_eq!(record.claude, Some(EndpointStamp::Absent));
    assert!(record.codex.is_some() && record.github.is_none());

    f.replace("work", SECOND).await;
    let shared = f
        .delivery
        .push("work", past_the_ssh_budget(), &f.events)
        .await;
    assert_eq!(shared.len(), 1);
    assert_eq!(shared[0].reason, PENDING);
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(both.as_str()));
    let snapshot = f.snapshot().await;
    assert!(!snapshot.env.contains_key("ANTHROPIC_AUTH_TOKEN"));
    assert_eq!(
        snapshot.env[recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV],
        SECOND
    );
    assert!(!f.home.join(".codex/config.toml").exists());

    f.backend.github_setup_fails.store(false, Ordering::SeqCst);
    f.replace("git-work", "fictional-github-second").await;
    assert!(
        f.delivery
            .push("git-work", past_the_ssh_budget(), &f.events)
            .await
            .is_empty()
    );
    assert_eq!(
        tokio::fs::read_to_string(f.github_path()).await.unwrap(),
        "fictional-github-second"
    );
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(PENDING));

    *f.backend.fail.lock().unwrap() = Some("wrote-agent-credentials".into());
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some("could not install the managed launch credentials")
    );
    assert!(!f.snapshot().await.env.contains_key("ANTHROPIC_AUTH_TOKEN"));
    let actual: serde_json::Value =
        serde_json::from_slice(&tokio::fs::read(&settings).await.unwrap()).unwrap();
    assert_eq!(actual, serde_json::json!({"env":{"KEEP":"old"}}));
    assert_eq!(
        f.delivery.read_record(&f.row).await.unwrap().claude,
        Some(EndpointStamp::Cleared)
    );

    let user_edit = br#"{"env":{"CLAUDE_CODE_OAUTH_TOKEN":"personal-edit"}}"#;
    tokio::fs::write(&settings, user_edit).await.unwrap();
    *f.backend.fail.lock().unwrap() = None;
    f.replace("work", THIRD).await;
    assert!(
        f.delivery
            .push("work", past_the_ssh_budget(), &f.events)
            .await
            .is_empty()
    );
    assert_eq!(f.delivery.warning(f.row.id), None);
    let env = f.snapshot().await.env;
    assert_eq!(env["ANTHROPIC_AUTH_TOKEN"], THIRD);
    assert_eq!(env["ANTHROPIC_BASE_URL"], "https://first.example/v1");
    assert_eq!(env[CODEX_ENDPOINT_TOKEN_ENV], THIRD);
    assert_eq!(tokio::fs::read(&settings).await.unwrap(), user_edit);
}

/// Explicit None must clear previously delivered settings once, while preserving manually selected providers,
/// comments and unrelated table keys. A reconnect then needs no settings access.
#[farhelm_testtrace::test]
async fn codex_none_cleans_legacy_endpoint_once_without_touching_auth() {
    let f = Fixture::new(false).await;
    std::fs::create_dir(f.home.join(".codex")).unwrap();
    let config = f.home.join(".codex/config.toml");
    let auth = f.home.join(".codex/auth.json");
    std::fs::write(&config, "# personal comment\nmodel_provider = 'personal'\n[model_providers.farhelm]\nexperimental_bearer_token = 'fictional-old-token'\ncustom = true\n").unwrap();
    // A directory at auth.json makes any attempted read or replacement fail;
    // None has no authority over it, even when cleaning a legacy config.
    std::fs::create_dir(&auth).unwrap();
    f.stamp_legacy_codex().await;
    let _lease = f.connected().await;
    let text = std::fs::read_to_string(&config).unwrap();
    assert!(text.contains("# personal comment") && !text.contains("fictional-old-token"));
    let doc: toml_edit::DocumentMut = text.parse().unwrap();
    assert_eq!(doc["model_provider"].as_str(), Some("personal"));
    assert_eq!(
        doc["model_providers"]["farhelm"]["custom"].as_bool(),
        Some(true)
    );
    assert!(auth.is_dir());
    assert_eq!(
        f.delivery.read_record(&f.row).await.unwrap().codex,
        Some(EndpointStamp::Cleared)
    );
    let before = f.operations();
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.operations(), before);
}

/// An old None or Subscription delivery could record Absent without creating a settings file. A user who subsequently
/// chose the `farhelm` provider owns its settings and the upgrade must leave them alone.
#[farhelm_testtrace::test]
async fn codex_absent_stamp_preserves_later_user_settings() {
    let f = Fixture::new(false).await;
    let config = f.home.join(".codex/config.toml");
    tokio::fs::create_dir(config.parent().unwrap())
        .await
        .unwrap();
    let personal = legacy_codex_config("personal");
    tokio::fs::write(&config, &personal).await.unwrap();
    let entry = f.delivery.entry(&f.row);
    let guard = entry.serial.clone().lock_owned().await;
    let mut record = f.delivery.read_record(&f.row).await.unwrap();
    record.codex = Some(EndpointStamp::Absent);
    f.delivery
        .write_record(&f.row, &record, guard.into())
        .await
        .unwrap();

    let _lease = f.connected().await;
    assert_eq!(tokio::fs::read_to_string(config).await.unwrap(), personal);
    assert!(!f.operations().iter().any(|op| op == "read-agent-settings"));
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(record.codex, Some(EndpointStamp::Cleared));
}

/// Pending recipe edits do not update host stamps. Reusing an unreferenced
/// name at revision1 and restoring its endpoint URLs must still deliver the
/// newly created credential to both agents on their next connection.
#[farhelm_testtrace::test]
async fn recreated_endpoint_names_do_not_match_a_previous_delivery() {
    let f = Fixture::new(true).await;
    let _lease = f.connected().await;
    let first = f.stamp("work", 1).await;
    let empty = crate::environment::recipes::tests_support::save();
    f.store
        .update_tensorlake_recipe("recipe".into(), empty)
        .await
        .unwrap()
        .unwrap();
    f.store.delete_credential("work".into()).await.unwrap();
    let saved = f
        .store
        .create_credential(CreateCredential {
            name: "work".into(),
            kind: CredentialKind::EndpointToken,
            secret: SECOND.into(),
        })
        .await
        .unwrap();
    assert_eq!(saved.revision, 1);
    let next = f.stamp("work", 1).await;
    assert_ne!(first.2, next.2);
    let mut recipe = crate::environment::recipes::tests_support::save();
    recipe.claude = Some(endpoint("https://first.example/v1", "work"));
    recipe.codex = Some(endpoint("https://codex.example/v1", "work"));
    f.store
        .update_tensorlake_recipe("recipe".into(), recipe)
        .await
        .unwrap()
        .unwrap();
    assert!(
        f.claude().await.contains(FIRST),
        "pending recipe edits have not reconnected"
    );
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert!(f.claude().await.contains(SECOND));
    let snapshot = f.snapshot().await;
    assert_eq!(snapshot.env["ANTHROPIC_AUTH_TOKEN"], SECOND);
    assert_eq!(
        snapshot.env[recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV],
        SECOND
    );
    assert!(!f.home.join(".codex/config.toml").exists());
    let record = f.delivery.read_record(&f.row).await.unwrap();
    for stamp in [record.claude_environment, record.codex_environment] {
        let Some(EndpointStamp::Endpoint { credential, .. }) = stamp else {
            panic!("endpoint stamp missing")
        };
        assert_eq!(credential, Some(next.clone()));
    }
    let before = f.operations();
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.operations(), before);
}

/// First delivery configures Git's token-free helper; a connected replacement
/// rewrites only the private file. A reconstructed delivery object does no SSH
/// for unchanged state, and None deletes only that file on the next connection.
#[farhelm_testtrace::test]
async fn github_delivery_replaces_on_push_and_removes_on_reconnect() {
    let f = Fixture::new(false).await;
    f.github_credential().await;
    f.select_github(Some("git-work")).await;
    let lease = f.connected().await;
    let path = f.github_path();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "fictional-github-first"
    );
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        f.operations()
            .iter()
            .filter(|op| *op == "configure-github-helper")
            .count(),
        1
    );
    f.replace("git-work", "fictional-github-second").await;
    assert!(
        f.delivery
            .push("git-work", past_the_ssh_budget(), &f.events)
            .await
            .is_empty()
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "fictional-github-second"
    );
    assert_eq!(
        f.operations()
            .iter()
            .filter(|op| *op == "configure-github-helper")
            .count(),
        1
    );
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(
        record.github,
        Some(GithubStamp::Token {
            name: "git-work".into(),
            revision: 2,
            incarnation: f.stamp("git-work", 2).await.2,
        })
    );
    let json = serde_json::to_string(&record).unwrap();
    assert!(!json.contains("fictional-github") && !json.contains(FIRST));
    drop(lease);
    let delivery = CredentialDelivery::new(f.store.clone(), f.backend.clone());
    let lease = delivery.enter(&f.row);
    let before = f.operations();
    delivery.connect(&f.row, &f.events).await;
    assert_eq!(
        f.operations(),
        before,
        "unchanged persisted state makes no remote call"
    );
    f.select_github(None).await;
    f.replace("git-work", "fictional-github-third").await;
    assert!(
        delivery
            .push("git-work", past_the_ssh_budget(), &f.events)
            .await
            .is_empty()
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "fictional-github-third",
        "recipe edits wait for a connection"
    );
    let manual = path.parent().unwrap().join("manual-credential");
    std::fs::write(&manual, "owned-manual-marker").unwrap();
    drop(lease);
    let _lease = delivery.enter(&f.row);
    delivery.connect(&f.row, &f.events).await;
    assert!(!path.exists());
    assert_eq!(
        std::fs::read_to_string(manual).unwrap(),
        "owned-manual-marker"
    );
    assert_eq!(
        delivery.read_record(&f.row).await.unwrap().github,
        Some(GithubStamp::Absent)
    );
    assert_eq!(delivery.warning(f.row.id), None);
}

/// Recreating a deselected name before reconnect keeps the same public
/// revision. Its new creation identity must still replace the host's old
/// token; helper setup remains valid because it belongs to the host, not token.
#[farhelm_testtrace::test]
async fn recreated_github_names_do_not_match_a_previous_delivery() {
    let f = Fixture::new(false).await;
    f.github_credential().await;
    f.select_github(Some("git-work")).await;
    let _lease = f.connected().await;
    let first = f.stamp("git-work", 1).await;
    f.select_github(None).await;
    f.store.delete_credential("git-work".into()).await.unwrap();
    let saved = f
        .store
        .create_credential(CreateCredential {
            name: "git-work".into(),
            kind: CredentialKind::GithubToken,
            secret: "fictional-recreated-github".into(),
        })
        .await
        .unwrap();
    assert_eq!(saved.revision, 1);
    let next = f.stamp("git-work", 1).await;
    assert_ne!(first.2, next.2);
    f.select_github(Some("git-work")).await;
    assert_eq!(
        std::fs::read_to_string(f.github_path()).unwrap(),
        "fictional-github-first"
    );
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert_eq!(
        std::fs::read_to_string(f.github_path()).unwrap(),
        "fictional-recreated-github"
    );
    assert_eq!(
        f.delivery.read_record(&f.row).await.unwrap().github,
        Some(GithubStamp::Token {
            name: next.0,
            revision: next.1,
            incarnation: next.2
        })
    );
    assert_eq!(
        f.operations()
            .iter()
            .filter(|operation| *operation == "configure-github-helper")
            .count(),
        1
    );
    let before = f.operations();
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.operations(), before);
}

/// gh can refuse to configure its Git helper, for example when the host's Git
/// configuration can't be written. The token still reaches new children, the
/// host stays usable with a warning, and only the unsuccessful GitHub slot
/// retries at the next connection, sending the token file again before the
/// setup (R-GEKT5); successful endpoint writes remain durable.
#[farhelm_testtrace::test]
async fn a_failed_gh_setup_keeps_the_file_and_retries_only_the_unfinished_slot() {
    let f = Fixture::new(false).await;
    f.github_credential().await;
    f.select_github(Some("git-work")).await;
    f.backend.github_setup_fails.store(true, Ordering::SeqCst);
    let lease = f.delivery.enter(&f.row);
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some("planted gh setup failure")
    );
    assert_eq!(
        std::fs::read_to_string(f.github_path()).unwrap(),
        "fictional-github-first"
    );
    assert!(f.claude().await.contains(FIRST));
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert!(record.claude_environment.is_some() && record.github.is_none());
    let endpoint = std::fs::read(f.claude_path()).unwrap();
    f.backend.github_setup_fails.store(false, Ordering::SeqCst);
    drop(lease);
    let before = f.operations().len();
    let _lease = f.delivery.enter(&f.row);
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert_eq!(std::fs::read(f.claude_path()).unwrap(), endpoint);
    let retried = &f.operations()[before..];
    assert!(
        !retried.iter().any(|op| matches!(
            op.as_str(),
            "read-agent-settings" | "wrote-agent-credentials"
        )),
        "no completed endpoint delivery repeats: {retried:?}"
    );
    assert!(
        retried.ends_with(&[
            "write-unit".into(),
            "sweep-github-token-copies".into(),
            "configure-github-helper".into()
        ]),
        "the token file is sent again, then the setup runs once: {retried:?}"
    );
    assert!(matches!(
        f.delivery.read_record(&f.row).await.unwrap().github,
        Some(GithubStamp::Token { .. })
    ));
}

/// A user who chooses None must not leave a working token behind because gh's
/// setup failed after the token file had arrived. The record said "no token"
/// from before, and a matching record is what lets a delivery skip the host.
///
/// Specified: starting from a delivered None, a token whose gh setup fails
/// leaves the GitHub slot unknown with the file installed; choosing None again
/// removes the file at the next connection and records that.
#[farhelm_testtrace::test]
async fn none_removes_a_token_whose_gh_setup_failed() {
    let f = Fixture::new(false).await;
    f.github_credential().await;
    let lease = f.connected().await;
    assert_eq!(
        f.delivery.read_record(&f.row).await.unwrap().github,
        Some(GithubStamp::Absent),
        "premise: None was delivered and recorded first"
    );
    drop(lease);

    f.select_github(Some("git-work")).await;
    f.backend.github_setup_fails.store(true, Ordering::SeqCst);
    let lease = f.delivery.enter(&f.row);
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some("planted gh setup failure")
    );
    assert_eq!(
        std::fs::read_to_string(f.github_path()).unwrap(),
        "fictional-github-first",
        "premise: the token file arrived before the setup failed"
    );
    assert_eq!(f.delivery.read_record(&f.row).await.unwrap().github, None);
    drop(lease);

    f.select_github(None).await;
    let _lease = f.delivery.enter(&f.row);
    f.delivery.connect(&f.row, &f.events).await;
    assert!(
        !f.github_path().exists(),
        "the withdrawn token must be gone"
    );
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert_eq!(
        f.delivery.read_record(&f.row).await.unwrap().github,
        Some(GithubStamp::Absent)
    );
}

/// Why it matters: a connection can drop after a sandbox or container has
/// changed its credential file and before Farhelm hears of it. If the user
/// then goes back to the earlier choice, a record that still named that choice
/// would send nothing, and new sessions would keep a token the user withdrew,
/// or lack one they chose (R-0FYHC).
///
/// Specified, for the launch credentials file and the GitHub token file, with
/// the abandoned change adding, replacing or withdrawing a credential: after a
/// delivery that took effect but lost its reply, the host warns and the slot is
/// unknown; choosing the earlier value again and connecting puts the file back
/// as it was, clears the warning and records the slot.
#[farhelm_testtrace::test]
async fn a_change_whose_reply_was_lost_is_undone_when_the_earlier_choice_returns() {
    use CredentialFileSlot::{AgentCredentials, GithubToken};
    const URLS: [&str; 2] = ["https://first.example/v1", "https://second.example/v1"];
    const NAMES: [&str; 2] = ["git-work", "git-other"];
    for (slot, earlier, abandoned) in [
        (AgentCredentials, None, Some(0)),
        (AgentCredentials, Some(0), Some(1)),
        (AgentCredentials, Some(0), None),
        (GithubToken, None, Some(0)),
        (GithubToken, Some(0), Some(1)),
        (GithubToken, Some(0), None),
    ] {
        let case = format!("{slot:?} from {earlier:?} to {abandoned:?}");
        let f = Fixture::new(false).await;
        f.github_credential().await;
        f.store
            .create_credential(CreateCredential {
                name: NAMES[1].into(),
                kind: CredentialKind::GithubToken,
                secret: "fictional-github-other".into(),
            })
            .await
            .unwrap();
        // The slot that is not under test keeps one choice throughout.
        let choose = async |choice: Option<usize>| {
            let mut recipe = crate::environment::recipes::tests_support::save();
            match slot {
                AgentCredentials => recipe.claude = choice.map(|n| endpoint(URLS[n], "work")),
                GithubToken => {
                    recipe.claude = Some(endpoint(URLS[0], "work"));
                    recipe.github_token_credential = choice.map(|n| NAMES[n].to_owned());
                }
            }
            f.store
                .update_tensorlake_recipe("recipe".into(), recipe)
                .await
                .unwrap()
                .unwrap();
        };
        let path = match slot {
            AgentCredentials => f.claude_path(),
            GithubToken => f.github_path(),
        };
        let file = || std::fs::read_to_string(&path).ok();
        let known = async || {
            let record = f.delivery.read_record(&f.row).await.unwrap();
            match slot {
                AgentCredentials => record.claude_environment.is_some(),
                GithubToken => record.github.is_some(),
            }
        };

        choose(earlier).await;
        let lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        assert_eq!(f.delivery.warning(f.row.id), None, "{case}");
        let before = file();
        assert_eq!(before.is_some(), earlier.is_some(), "{case}: premise");
        assert!(known().await, "{case}: premise, the choice is recorded");
        drop(lease);

        choose(abandoned).await;
        f.backend.replies_lost.store(true, Ordering::SeqCst);
        let lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        assert!(f.delivery.warning(f.row.id).is_some(), "{case}");
        let changed = file();
        assert_eq!(
            changed.is_some(),
            abandoned.is_some(),
            "{case}: premise, the abandoned change took effect"
        );
        assert_ne!(changed, before, "{case}: premise");
        assert!(!known().await, "{case}: the slot is unknown");
        f.backend.replies_lost.store(false, Ordering::SeqCst);
        drop(lease);

        choose(earlier).await;
        let _lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        assert_eq!(file(), before, "{case}");
        assert_eq!(f.delivery.warning(f.row.id), None, "{case}");
        assert!(known().await, "{case}: the choice is recorded again");
    }
}

/// Why it matters: setup resolves only Claude's credentials, so writing the
/// launch file over an installed one would drop the Codex entry until the next
/// connection (R-WPGZ2). An interrupted delivery makes the file's content
/// unknown, which must not make setup take it over.
///
/// Specified, both for a host whose connection delivered both agents' launch
/// credentials before and for one that only Setup has written to: a delivery
/// of both took effect but lost its reply, so Codex's stamp is known and
/// Claude's is not. Setup with that recipe then leaves the launch file alone,
/// and the next connection writes it with both agents' entries.
#[farhelm_testtrace::test]
async fn setup_leaves_a_combined_launch_file_alone_after_a_lost_reply() {
    for delivered_before in [true, false] {
        let f = Fixture::new(true).await;
        if delivered_before {
            drop(f.connected().await);
        }
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.claude = Some(endpoint("https://second.example/v1", "work"));
        recipe.codex = Some(endpoint("https://codex.example/v1", "work"));
        let confirmed = f
            .store
            .update_tensorlake_recipe("recipe".into(), recipe)
            .await
            .unwrap()
            .unwrap();
        if !delivered_before {
            f.delivery
                .setup(&f.row, &confirmed, &f.home, &f.events)
                .await
                .unwrap();
        }
        assert_eq!(
            f.unknown_slots().await,
            (false, !delivered_before),
            "premise: only a connection records Codex's stamp"
        );
        f.backend.replies_lost.store(true, Ordering::SeqCst);
        let lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        drop(lease);
        f.backend.replies_lost.store(false, Ordering::SeqCst);
        assert!(
            f.snapshot().await.codex_endpoint.is_some()
                && f.claude().await.contains("https://second.example/v1"),
            "premise: this delivery's combined file arrived"
        );
        assert_eq!(f.unknown_slots().await, (true, false));

        // Any write by setup would replace this marker.
        tokio::fs::write(f.claude_path(), "{}").await.unwrap();
        f.delivery
            .setup(&f.row, &confirmed, &f.home, &f.events)
            .await
            .unwrap();
        assert_eq!(f.claude().await, "{}");
        assert_eq!(f.unknown_slots().await, (true, false));

        let _lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        assert_eq!(f.delivery.warning(f.row.id), None);
        assert!(f.claude().await.contains("https://second.example/v1"));
        assert_eq!(
            f.snapshot().await.codex_endpoint.unwrap().base_url,
            "https://codex.example/v1"
        );
        assert_eq!(f.unknown_slots().await, (false, false));
    }
}

/// Why it matters: an install cut off halfway leaves the credential in a
/// temporary copy. If a removal reported success with that copy still on a
/// sandbox or container, the host would keep a secret the user withdrew and
/// Farhelm would never look again (R-42X20).
///
/// Specified, for the launch credentials file and the GitHub token file: with
/// a leftover copy of each beside the installed files, choosing None for a slot
/// while its sweep fails still removes the file, warns, and leaves the slot
/// unknown. The next connection removes the copy, clears the warning and
/// records the slot. The other slot's copy and an unrelated dotfile stay.
#[farhelm_testtrace::test]
async fn a_removal_is_not_done_while_a_leftover_copy_stays() {
    use CredentialFileSlot::{AgentCredentials, GithubToken};
    for (slot, sweep) in [
        (AgentCredentials, "sweep-agent-credentials-copies"),
        (GithubToken, "sweep-github-token-copies"),
    ] {
        let f = Fixture::new(true).await;
        f.github_credential().await;
        let choose = async |none: Option<CredentialFileSlot>| {
            let mut recipe = crate::environment::recipes::tests_support::save();
            if none != Some(AgentCredentials) {
                recipe.claude = Some(endpoint("https://first.example/v1", "work"));
            }
            if none != Some(GithubToken) {
                recipe.github_token_credential = Some("git-work".into());
            }
            f.store
                .update_tensorlake_recipe("recipe".into(), recipe)
                .await
                .unwrap()
                .unwrap();
        };
        choose(None).await;
        drop(f.connected().await);
        let unknown = f.unknown_slots().await;
        assert_eq!(unknown, (false, false), "premise: both are recorded");
        let copy_of = |path: PathBuf| {
            let name = path.file_name().unwrap().to_str().unwrap();
            path.with_file_name(format!(".{name}.farhelm-tmp-{}", uuid::Uuid::new_v4()))
        };
        let (path, copy, others) = match slot {
            AgentCredentials => (
                f.claude_path(),
                copy_of(f.claude_path()),
                copy_of(f.github_path()),
            ),
            GithubToken => (
                f.github_path(),
                copy_of(f.github_path()),
                copy_of(f.claude_path()),
            ),
        };
        let unrelated = path.with_file_name(".unrelated");
        for leftover in [&copy, &others, &unrelated] {
            tokio::fs::write(leftover, "fictional-interrupted")
                .await
                .unwrap();
        }
        assert!(path.is_file(), "premise: {slot:?} is installed");

        choose(Some(slot)).await;
        *f.backend.fail.lock().unwrap() = Some(sweep.into());
        let lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        let warning = f.delivery.warning(f.row.id).expect("the removal failed");
        assert!(
            warning.contains(FileWording::of(slot).remove) && warning.contains(sweep),
            "{warning}"
        );
        assert!(!path.exists(), "{slot:?}: new sessions must not get it");
        assert!(copy.is_file(), "premise: the copy could not be removed");
        assert_eq!(
            f.unknown_slots().await,
            (slot == AgentCredentials, false),
            "{slot:?}: only Claude's launch stamp and the GitHub stamp can be unknown here"
        );
        assert_eq!(
            f.delivery
                .read_record(&f.row)
                .await
                .unwrap()
                .github
                .is_none(),
            slot == GithubToken
        );
        drop(lease);

        *f.backend.fail.lock().unwrap() = None;
        let _lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        assert_eq!(f.delivery.warning(f.row.id), None);
        assert!(!copy.exists() && !path.exists(), "{slot:?}");
        assert!(others.is_file() && unrelated.is_file(), "{slot:?}");
        let record = f.delivery.read_record(&f.row).await.unwrap();
        assert!(record.claude_environment.is_some() && record.github.is_some());
    }
}

/// Why it matters: earlier releases could leave a withdrawn credential on a
/// sandbox or container while the record said it was gone, so nothing would
/// ever remove it. The upgrade's one-time check is what does (R-42X20,
/// R-FZTH7).
///
/// Specified: a host whose record says None for every credential holds a stale
/// token file and launch file, and a leftover copy of each. After the upgrade
/// to schema 115, one ordinary connection removes all four and records both
/// slots; reopening and connecting again does nothing on the host.
#[farhelm_testtrace::test]
async fn schema_115_removes_credentials_an_earlier_release_left_behind_once() {
    let f = Fixture::new(false).await;
    f.select_claude(false).await;
    drop(f.connected_without_warning().await);
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(record.claude_environment, Some(EndpointStamp::Cleared));
    assert_eq!(record.github, Some(GithubStamp::Absent));
    let state = f.github_path().parent().unwrap().to_owned();
    tokio::fs::create_dir_all(&state).await.unwrap();
    let id = uuid::Uuid::new_v4();
    let stale = [
        f.github_path(),
        f.claude_path(),
        state.join(format!(".github-token.farhelm-tmp-{id}")),
        state.join(format!(".agent-credentials.farhelm-tmp-{id}")),
    ];
    for path in &stale {
        tokio::fs::write(path, "fictional-withdrawn").await.unwrap();
    }
    let before = f.operations();
    drop(f.connected_without_warning().await);
    assert_eq!(f.operations(), before, "premise: the record hides them");
    f.store
        .conn()
        .call("model a host from before the check", |conn| {
            conn.execute_batch("PRAGMA user_version = 114;")?;
            Ok(())
        })
        .await
        .unwrap();

    let f = f.reopen().await;
    drop(f.connected_without_warning().await);
    for path in &stale {
        assert!(!path.exists(), "{} stayed", path.display());
    }
    let settled = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(settled.claude_environment, record.claude_environment);
    assert_eq!(settled.github, record.github);

    let after = f.operations();
    let f = f.reopen().await;
    drop(f.connected_without_warning().await);
    assert_eq!(f.operations(), after, "the check runs once");
}

/// Recipe edits may legally release a catalog name before the old connection
/// retires its binding. A missing later GitHub value must not withhold a valid
/// endpoint replacement or report it as undelivered. Hosts still show the GitHub failure.
#[farhelm_testtrace::test]
async fn a_deleted_github_selection_does_not_block_endpoint_replacement() {
    let f = Fixture::new(false).await;
    f.github_credential().await;
    f.select_github(Some("git-work")).await;
    let _lease = f.connected().await;
    f.select_github(None).await;
    f.store.delete_credential("git-work".into()).await.unwrap();
    f.replace("work", SECOND).await;
    let failures = f
        .delivery
        .push("work", past_the_ssh_budget(), &f.events)
        .await;
    assert!(failures.is_empty());
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some("could not resolve the recipe's GitHub credential")
    );
    assert!(f.claude().await.contains(SECOND));
    assert_eq!(
        f.delivery
            .read_record(&f.row)
            .await
            .unwrap()
            .claude_environment,
        Some(EndpointStamp::Endpoint {
            base_url: "https://first.example/v1".into(),
            credential: Some(f.stamp("work", 2).await),
        })
    );
    assert_eq!(
        std::fs::read_to_string(f.github_path()).unwrap(),
        "fictional-github-first"
    );
}

/// Before this behavior, a failed lookup for one agent rewrote the combined launch
/// file without that agent's entry, even during an unrelated GitHub push, which
/// silently took the agent's credentials off the host. Failed endpoint lookups
/// leave the last delivered snapshot intact. A push for either entry reports the
/// failed lookup, including when GitHub lookup also fails, because a rotation that
/// cannot reach the host must not be reported as delivered.
#[farhelm_testtrace::test]
async fn endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes() {
    for (lose_claude, lose_codex) in [(true, false), (false, true), (true, true)] {
        let f = Fixture::new(false).await;
        f.store
            .create_credential(CreateCredential {
                name: "codex-api".into(),
                kind: CredentialKind::EndpointToken,
                secret: SECOND.into(),
            })
            .await
            .unwrap();
        f.github_credential().await;
        let mut recipe = crate::environment::recipes::tests_support::save();
        recipe.claude = Some(endpoint("https://first.example/v1", "work"));
        recipe.codex = Some(endpoint("https://codex.example/v1", "codex-api"));
        recipe.github_token_credential = Some("git-work".into());
        f.store
            .update_tensorlake_recipe("recipe".into(), recipe.clone())
            .await
            .unwrap()
            .unwrap();
        let _lease = f.connected().await;
        assert_eq!(
            f.snapshot().await.env[recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV],
            SECOND
        );
        let prior = tokio::fs::read(f.claude_path()).await.unwrap();
        assert_eq!(
            tokio::fs::read_to_string(f.github_path()).await.unwrap(),
            "fictional-github-first"
        );

        // A stamped legacy file would authorize cleanup if delivery made it past the failed lookups.
        let config = f.home.join(".codex/config.toml");
        tokio::fs::create_dir(config.parent().unwrap())
            .await
            .unwrap();
        let legacy = legacy_codex_config("personal");
        tokio::fs::write(&config, &legacy).await.unwrap();
        f.stamp_legacy_codex().await;
        let before = f.delivery.read_record(&f.row).await.unwrap();
        assert!(before.claude_environment.is_some() && before.codex_environment.is_some());

        // An edit can release a name in the catalog while a connected host still uses that selection.
        if lose_claude {
            recipe.claude = None;
        }
        if lose_codex {
            recipe.codex = None;
        }
        f.store
            .update_tensorlake_recipe("recipe".into(), recipe.clone())
            .await
            .unwrap()
            .unwrap();
        if lose_claude {
            f.store.delete_credential("work".into()).await.unwrap();
        }
        if lose_codex {
            f.store.delete_credential("codex-api".into()).await.unwrap();
        }

        let warning = match (lose_claude, lose_codex) {
            (true, false) => "could not resolve the recipe's Claude endpoint credential",
            (false, true) => "could not resolve the recipe's Codex endpoint credential",
            (true, true) => {
                "could not resolve the recipe's Claude endpoint credential. could not resolve the recipe's Codex endpoint credential"
            }
            (false, false) => unreachable!(),
        };
        if let Some(name) = match (lose_claude, lose_codex) {
            (true, false) => Some("codex-api"),
            (false, true) => Some("work"),
            _ => None,
        } {
            f.replace(name, THIRD).await;
            let failures = f
                .delivery
                .push(name, past_the_ssh_budget(), &f.events)
                .await;
            assert_eq!(failures.len(), 1);
            assert_eq!(failures[0].reason, warning);
            assert_eq!(tokio::fs::read(f.claude_path()).await.unwrap(), prior);
        }

        f.replace("git-work", "fictional-github-second").await;
        let failures = f
            .delivery
            .push("git-work", past_the_ssh_budget(), &f.events)
            .await;
        assert!(failures.is_empty());
        assert_eq!(
            tokio::fs::read_to_string(f.github_path()).await.unwrap(),
            "fictional-github-second"
        );
        assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(warning));
        assert_eq!(tokio::fs::read(f.claude_path()).await.unwrap(), prior);
        assert_eq!(tokio::fs::read_to_string(&config).await.unwrap(), legacy);
        let after = f.delivery.read_record(&f.row).await.unwrap();
        assert_eq!(after.claude_environment, before.claude_environment);
        assert_eq!(after.codex_environment, before.codex_environment);
        assert_eq!(after.codex, before.codex);

        if lose_claude && !lose_codex {
            // The old connection also keeps the GitHub selection until it reconnects.
            recipe.github_token_credential = None;
            f.store
                .update_tensorlake_recipe("recipe".into(), recipe)
                .await
                .unwrap()
                .unwrap();
            f.store.delete_credential("git-work".into()).await.unwrap();
            f.replace("codex-api", "fictional-fourth-endpoint-token")
                .await;
            let failures = f
                .delivery
                .push("codex-api", past_the_ssh_budget(), &f.events)
                .await;
            let both = format!("{warning}. could not resolve the recipe's GitHub credential");
            assert_eq!(failures.len(), 1);
            assert_eq!(failures[0].reason, warning);
            assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(both.as_str()));
            assert_eq!(tokio::fs::read(f.claude_path()).await.unwrap(), prior);
        }
    }
}

/// Why it matters: a failed Claude lookup must not take Claude's credentials
/// off the host or hold back the separately stored GitHub token, and setup has
/// to surface the failure on its step instead of reporting success.
/// Specified: after the Claude endpoint token a live connection still selects
/// is deleted, a GitHub replacement is delivered and its save reports nothing,
/// while the host warning names the failed Claude lookup; setup with the
/// confirmed recipe fails with that same reason; the launch credentials file
/// and both launch stamps stay as last delivered.
#[farhelm_testtrace::test]
async fn claude_lookup_failure_leaves_github_available_and_reports_a_setup_notice() {
    const WARNING: &str = "could not resolve the recipe's Claude endpoint credential";
    let f = Fixture::new(false).await;
    f.github_credential().await;
    let mut recipe = crate::environment::recipes::tests_support::save();
    recipe.claude = Some(endpoint("https://first.example/v1", "work"));
    recipe.github_token_credential = Some("git-work".into());
    let confirmed = f
        .store
        .update_tensorlake_recipe("recipe".into(), recipe.clone())
        .await
        .unwrap()
        .unwrap();
    let _lease = f.connected().await;
    assert_eq!(f.snapshot().await.env["ANTHROPIC_AUTH_TOKEN"], FIRST);
    let prior = tokio::fs::read(f.claude_path()).await.unwrap();
    let before = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(
        tokio::fs::read_to_string(f.github_path()).await.unwrap(),
        "fictional-github-first"
    );

    // An edit can release a name in the catalog while a connected host still uses that selection.
    recipe.claude = None;
    f.store
        .update_tensorlake_recipe("recipe".into(), recipe)
        .await
        .unwrap()
        .unwrap();
    f.store.delete_credential("work".into()).await.unwrap();
    f.replace("git-work", "fictional-github-second").await;
    let failures = f
        .delivery
        .push("git-work", past_the_ssh_budget(), &f.events)
        .await;
    assert!(failures.is_empty());
    assert_eq!(
        tokio::fs::read_to_string(f.github_path()).await.unwrap(),
        "fictional-github-second"
    );
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(WARNING));

    assert_eq!(
        f.delivery
            .setup(&f.row, &confirmed, &f.home, &f.events)
            .await
            .unwrap_err(),
        WARNING
    );
    assert_eq!(tokio::fs::read(f.claude_path()).await.unwrap(), prior);
    let after = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(after.claude_environment, before.claude_environment);
    assert_eq!(after.codex_environment, before.codex_environment);
}

/// A broken launch file must not keep a withdrawn GitHub token in use. Its
/// replacement succeeds and sticks on both kinds of environment, while the
/// launch failure stays visible on the host alone.
#[farhelm_testtrace::test]
async fn a_github_save_succeeds_despite_a_failed_launch_write() {
    for container in [false, true] {
        let f = Fixture::environment(container).await;
        let _lease = f.connected().await;
        assert_eq!(
            std::fs::read_to_string(f.github_path()).unwrap(),
            "fictional-github-first"
        );

        // A committed endpoint replacement this host has not received yet makes
        // the next pass rewrite the launch credentials file before GitHub's turn.
        f.replace("work", SECOND).await;
        *f.backend.fail.lock().unwrap() = Some("wrote-agent-credentials".into());
        f.replace("git-work", "fictional-github-second").await;
        let failures = f
            .delivery
            .push("git-work", past_the_ssh_budget(), &f.events)
            .await;
        assert!(failures.is_empty(), "{failures:?}");
        assert_eq!(
            f.delivery.warning(f.row.id).as_deref(),
            Some("could not install the managed launch credentials")
        );
        assert_eq!(
            std::fs::read_to_string(f.github_path()).unwrap(),
            "fictional-github-second"
        );
        let record = f.delivery.read_record(&f.row).await.unwrap();
        assert!(record.claude_environment.is_none());
        assert!(matches!(
            record.github,
            Some(GithubStamp::Token { revision: 2, .. })
        ));
        assert!(f.claude().await.contains(FIRST));
    }
}

/// Removing one agent replaces the shared file. A failed sweep must neither
/// undo that removal nor leave a withdrawn GitHub token on the host. The next
/// connection retries the launch file alone.
#[farhelm_testtrace::test]
async fn a_launch_copy_left_behind_does_not_prevent_github_removal() {
    for container in [false, true] {
        let f = Fixture::environment(container).await;
        drop(f.connected().await);
        assert!(f.snapshot().await.codex_endpoint.is_some() && f.github_path().is_file());
        let copy = f.claude_path().with_file_name(format!(
            ".agent-credentials.farhelm-tmp-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::copy(f.claude_path(), &copy).unwrap();
        f.select_codex(false, false).await;
        *f.backend.fail.lock().unwrap() = Some("sweep-agent-credentials-copies".into());
        let lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        let warning = f.delivery.warning(f.row.id).unwrap();
        assert!(
            warning.contains("the new agent API credentials are in place, but Farhelm could not confirm that old temporary copies are gone")
                && warning.contains("sweep-agent-credentials-copies"),
            "{warning}"
        );
        let snapshot = f.snapshot().await;
        assert_eq!(snapshot.env["ANTHROPIC_AUTH_TOKEN"], FIRST);
        assert!(snapshot.codex_endpoint.is_none() && copy.is_file());
        assert!(!f.github_path().exists());
        let record = f.delivery.read_record(&f.row).await.unwrap();
        assert_eq!(record.github, Some(GithubStamp::Absent));
        assert!(record.claude_environment.is_none());
        drop(lease);
        *f.backend.fail.lock().unwrap() = None;
        let before = f.operations().len();
        drop(f.connected().await);
        assert!(!copy.exists());
        assert!(
            !f.operations()[before..]
                .iter()
                .any(|op| op.contains("github"))
        );
    }
}

/// An old copy must not silently survive an install. Neither a first token
/// nor a rotation should run gh while cleanup keeps failing. Once it works,
/// the unknown token stamp requires one helper setup, then no more work.
#[farhelm_testtrace::test]
async fn github_setup_waits_for_copy_cleanup_on_install_and_rotation() {
    for (container, rotation) in [(false, false), (false, true), (true, false), (true, true)] {
        let f = Fixture::environment(container).await;
        if rotation {
            drop(f.connected().await);
            assert_eq!(
                std::fs::read_to_string(f.github_path()).unwrap(),
                "fictional-github-first"
            );
        }
        let before = f.operations().len();
        let copy = f.github_path().with_file_name(format!(
            ".github-token.farhelm-tmp-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
        std::fs::write(&copy, "fictional-interrupted").unwrap();
        assert!(copy.is_file());
        *f.backend.fail.lock().unwrap() = Some("sweep-github-token-copies".into());
        let lease = f.delivery.enter(&f.row);
        if !rotation {
            f.delivery.connect(&f.row, &f.events).await;
            assert_eq!(
                std::fs::read_to_string(f.github_path()).unwrap(),
                "fictional-github-first"
            );
            assert!(
                f.delivery
                    .warning(f.row.id)
                    .unwrap()
                    .contains("the new GitHub token is in place")
            );
        } else {
            // Load the connection's selection before the catalog changes.
            f.delivery.connect(&f.row, &f.events).await;
            assert_eq!(f.delivery.warning(f.row.id), None);
        }
        f.replace("git-work", "fictional-github-next").await;
        let failures = f
            .delivery
            .push("git-work", past_the_ssh_budget(), &f.events)
            .await;
        assert_eq!(failures.len(), 1);
        let warning = f.delivery.warning(f.row.id).unwrap();
        assert_eq!(failures[0].reason, warning);
        assert!(
            warning.contains("the new GitHub token is in place, but Farhelm could not confirm that old temporary copies are gone")
                && warning.contains("sweep-github-token-copies"),
            "{warning}"
        );
        assert_eq!(
            std::fs::read_to_string(f.github_path()).unwrap(),
            "fictional-github-next"
        );
        drop(lease);
        let lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        assert_eq!(f.delivery.warning(f.row.id), Some(warning));
        assert!(copy.is_file());
        let record = f.delivery.read_record(&f.row).await.unwrap();
        assert!(record.github.is_none() && record.claude_environment.is_some());
        let helpers = || {
            f.operations()[before..]
                .iter()
                .filter(|op| *op == "configure-github-helper")
                .count()
        };
        assert_eq!(helpers(), 0);
        drop(lease);
        *f.backend.fail.lock().unwrap() = None;
        drop(f.connected().await);
        assert!(!copy.exists());
        assert_eq!(helpers(), 1);
        let settled = f.operations();
        drop(f.connected().await);
        assert_eq!(f.operations(), settled);
    }
}

/// A hung search for copies must not leave a withdrawn credential available
/// to new sessions. Only a successful retry can certify the removal.
#[farhelm_testtrace::test]
async fn a_stalled_sweep_leaves_only_the_copy_for_reconnect() {
    use CredentialFileSlot::{AgentCredentials, GithubToken};
    for container in [false, true] {
        for (slot, sweep) in [
            (AgentCredentials, "sweep-agent-credentials-copies"),
            (GithubToken, "sweep-github-token-copies"),
        ] {
            let f = Fixture::environment(container).await;
            drop(f.connected().await);
            let github = slot == GithubToken;
            let file = if github {
                f.github_path()
            } else {
                f.claude_path()
            };
            let copy = file.with_file_name(format!(
                "{}{}",
                FileWording::of(slot).temporary,
                uuid::Uuid::new_v4()
            ));
            assert!(std::fs::copy(&file, &copy).unwrap() > 0);
            f.select_claude(false).await;
            *f.backend.stall.lock().unwrap() = Some(sweep);
            let lease = f.delivery.enter(&f.row);
            tokio::time::pause();
            f.delivery.connect(&f.row, &f.events).await;
            tokio::time::resume();
            assert_eq!(
                f.delivery.warning(f.row.id).as_deref(),
                Some(FileWording::of(slot).timeout)
            );
            assert!(!file.try_exists().unwrap());
            assert!(copy.is_file());
            let record = f.delivery.read_record(&f.row).await.unwrap();
            assert_eq!(record.github.is_none(), github);
            assert_eq!(record.claude_environment.is_none(), !github);
            drop(lease);

            *f.backend.stall.lock().unwrap() = None;
            let _lease = f.connected_without_warning().await;
            assert!(!copy.try_exists().unwrap());
            assert!(!file.try_exists().unwrap());
            let record = f.delivery.read_record(&f.row).await.unwrap();
            assert!(record.github.is_some() && record.claude_environment.is_some());
        }
    }
}

/// The second unlink can succeed after the first failed, or fail after the
/// first succeeded. Neither result certifies removal. Still try all steps
/// so a transient error does not needlessly leave a credential available.
#[farhelm_testtrace::test]
async fn either_unlink_failure_keeps_the_slot_unknown() {
    for fail_first in [true, false] {
        let f = Fixture::environment(false).await;
        drop(f.connected().await);
        f.select_codex(true, false).await;
        let unlink = "remove-github-token";
        let sweep = "sweep-github-token-copies";
        *f.backend.fail.lock().unwrap() = fail_first.then(|| unlink.into());
        let backend = Arc::downgrade(&f.backend);
        *f.backend.on_operation.lock().unwrap() = Some((
            sweep,
            Box::new(move || {
                *backend.upgrade().unwrap().fail.lock().unwrap() =
                    (!fail_first).then(|| unlink.into());
            }),
        ));
        let before = f.operations().len();
        let _lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        assert_eq!(&f.operations()[before..], [unlink, sweep, unlink]);
        assert!(f.delivery.warning(f.row.id).unwrap().contains(unlink));
        assert!(
            f.delivery
                .read_record(&f.row)
                .await
                .unwrap()
                .github
                .is_none()
        );
    }
}

/// A previous upload can finish after the first unlink. The second unlink
/// must remove that file before the helm remembers a successful withdrawal.
#[farhelm_testtrace::test]
async fn removal_catches_an_upload_during_the_sweep() {
    for container in [false, true] {
        let f = Fixture::environment(container).await;
        drop(f.connected().await);
        let file = f.github_path();
        assert!(file.is_file());
        f.select_codex(true, false).await;
        *f.backend.on_operation.lock().unwrap() = Some((
            "sweep-github-token-copies",
            Box::new(move || {
                assert!(!file.try_exists().unwrap());
                std::fs::write(file, "fictional-late-upload").unwrap();
            }),
        ));
        let _lease = f.connected_without_warning().await;
        assert!(f.backend.on_operation.lock().unwrap().is_none());
        assert!(!f.github_path().try_exists().unwrap());
        assert!(
            f.delivery
                .read_record(&f.row)
                .await
                .unwrap()
                .github
                .is_some()
        );
    }
}

/// A timeout after install must tell the user the new file is in place.
/// Both providers leave the stamp unknown until reconnect removes the old
/// copy, and GitHub setup must wait for that confirmation too.
#[farhelm_testtrace::test]
async fn a_stalled_copy_check_reports_the_confirmed_install() {
    for container in [false, true] {
        for github in [false, true] {
            let f = Fixture::environment(container).await;
            let lease = f.connected().await;
            let (name, replacement, file, step, installed) = if github {
                (
                    "git-work",
                    "fictional-github-next",
                    f.github_path(),
                    "sweep-github-token-copies",
                    "the new GitHub token is in place",
                )
            } else {
                (
                    "work",
                    SECOND,
                    f.claude_path(),
                    "sweep-agent-credentials-copies",
                    "the new agent API credentials are in place",
                )
            };
            let copy = file.with_file_name(format!(
                ".{}.farhelm-tmp-{}",
                file.file_name().unwrap().to_str().unwrap(),
                uuid::Uuid::new_v4()
            ));
            std::fs::copy(&file, &copy).unwrap();
            assert!(
                !std::fs::read_to_string(&copy)
                    .unwrap()
                    .contains(replacement)
            );
            let before = f.operations().len();
            f.replace(name, replacement).await;
            *f.backend.stall.lock().unwrap() = Some(step);
            // Use the normal save reply bound for launch. GitHub's deadline
            // comes later, so wait for its own result in that case.
            tokio::time::pause();
            let reply_by = if github {
                past_the_ssh_budget()
            } else {
                Instant::now() + crate::sessions::HOST_REPLY_BOUND
            };
            let failures = f.delivery.push(name, reply_by, &f.events).await;
            tokio::time::resume();
            assert_eq!(failures.len(), 1);
            let expected = format!(
                "{installed}, but Farhelm could not confirm that old temporary copies are gone — the cleanup timed out"
            );
            assert_eq!(failures[0].reason, expected);
            assert_eq!(f.delivery.warning(f.row.id), Some(expected));
            assert!(std::fs::read_to_string(file).unwrap().contains(replacement));
            assert!(copy.is_file());
            let record = f.delivery.read_record(&f.row).await.unwrap();
            assert_eq!(record.github.is_none(), github);
            assert_eq!(record.claude_environment.is_none(), !github);
            let helpers = || {
                f.operations()[before..]
                    .iter()
                    .filter(|op| *op == "configure-github-helper")
                    .count()
            };
            assert_eq!(helpers(), 0);
            drop(lease);
            *f.backend.stall.lock().unwrap() = None;
            drop(f.connected_without_warning().await);
            assert!(!copy.exists());
            assert_eq!(helpers(), usize::from(github));
            let record = f.delivery.read_record(&f.row).await.unwrap();
            assert!(record.github.is_some() && record.claude_environment.is_some());
        }
    }
}

/// Both errors matter to the host operator. Only GitHub's belongs to the
/// GitHub save, even when the launch upload failed first.
#[farhelm_testtrace::test]
async fn host_details_keep_both_file_failures() {
    for container in [false, true] {
        let f = Fixture::environment(container).await;
        let _lease = f.connected().await;
        f.replace("work", SECOND).await;
        f.replace("git-work", "fictional-github-next").await;
        *f.backend.fail.lock().unwrap() = Some("create-directories".into());
        let failures = f
            .delivery
            .push("git-work", past_the_ssh_budget(), &f.events)
            .await;
        assert_eq!(failures.len(), 1);
        assert!(
            failures[0]
                .reason
                .starts_with("could not prepare the folder for the GitHub token")
        );
        let warning = f.delivery.warning(f.row.id).unwrap();
        assert!(
            warning.starts_with("could not prepare the folder for launch credentials")
                && warning.ends_with(&failures[0].reason),
            "{warning}"
        );
        assert!(f.claude().await.contains(FIRST));
        assert_eq!(
            std::fs::read_to_string(f.github_path()).unwrap(),
            "fictional-github-first"
        );
    }
}

/// When SQLite refuses both writes, the host warning must distinguish
/// the two failures. The GitHub save gets only the GitHub reason.
#[farhelm_testtrace::test]
async fn storage_failures_name_each_file() {
    let f = Fixture::environment(false).await;
    let _lease = f.connected().await;
    let before = f.operations();
    f.replace("work", SECOND).await;
    f.replace("git-work", "fictional-github-next").await;
    f.store.conn().call("refuse delivery stamps", |conn| {
        conn.execute_batch("CREATE TEMP TRIGGER refuse_delivery BEFORE UPDATE OF tensorlake_credential_delivery ON hosts
            BEGIN SELECT RAISE(ABORT, 'fixture refusal'); END;")?;
        Ok(())
    }).await.unwrap();
    let failures = f
        .delivery
        .push("git-work", past_the_ssh_budget(), &f.events)
        .await;
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].reason, GITHUB_STORAGE);
    assert_eq!(
        f.delivery.warning(f.row.id),
        Some(format!("{LAUNCH_STORAGE}. {GITHUB_STORAGE}"))
    );
    assert_eq!(f.operations(), before, "no send without a durable reset");
}

/// Waiting for another pass can use up the remote work budget. If we
/// already know we won't send, keep the stamp that prevents a routine
/// rotation from overwriting a Git helper the user configured since.
#[farhelm_testtrace::test]
async fn an_expired_github_slot_preserves_the_helper_stamp() {
    let f = Fixture::environment(false).await;
    let _lease = f.connected().await;
    let stamp = f.delivery.read_record(&f.row).await.unwrap().github;
    assert!(matches!(stamp, Some(GithubStamp::Token { .. })));
    let before = f.operations();
    f.replace("git-work", "fictional-github-next").await;
    let entry = f.delivery.entry(&f.row);
    let guard = entry.serial.clone().lock_owned().await;
    let report = f
        .delivery
        .apply(
            &f.row,
            &entry,
            f.delivery.read_bindings(&f.row).await,
            None,
            DeliveryPhase::Connected,
            Instant::now() + f.delivery.budget / 40,
            guard,
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(report.message().as_deref(), Some(GITHUB_TIMEOUT));
    assert_eq!(f.operations(), before);
    assert_eq!(f.delivery.read_record(&f.row).await.unwrap().github, stamp);
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert_eq!(
        std::fs::read_to_string(f.github_path()).unwrap(),
        "fictional-github-next"
    );
    assert!(
        !f.operations()[before.len()..]
            .iter()
            .any(|op| op == "configure-github-helper")
    );
}

/// A stalled upload after a failed cleanup must preserve the reason the
/// agent was withheld and leave time to replace the GitHub token.
#[farhelm_testtrace::test]
async fn a_stalled_launch_upload_leaves_time_for_github() {
    for container in [false, true] {
        let f = Fixture::environment(container).await;
        let _lease = f.connected().await;
        f.stamp_retired_claude().await;
        f.replace("git-work", "fictional-github-next").await;
        *f.backend.stall.lock().unwrap() = Some("wrote-agent-credentials");
        let before = f.operations().len();
        tokio::time::pause();
        f.delivery.connect(&f.row, &f.events).await;
        tokio::time::resume();
        assert!(
            f.operations()[before..]
                .iter()
                .any(|op| op == "wrote-agent-credentials")
        );
        let warning = f.delivery.warning(f.row.id).unwrap();
        assert!(
            warning.starts_with("Claude recipe credential cleanup is pending")
                && warning.ends_with(LAUNCH_TIMEOUT),
            "{warning}"
        );
        assert_eq!(
            std::fs::read_to_string(f.github_path()).unwrap(),
            "fictional-github-next"
        );
        assert!(f.unknown_slots().await.0);
    }
}

/// A settings read can use up launch's share before the upload even
/// starts. Its warning still identifies the agent, and GitHub proceeds.
#[farhelm_testtrace::test]
async fn a_stalled_cleanup_keeps_its_agent_warning_and_skips_launch() {
    for container in [false, true] {
        let f = Fixture::environment(container).await;
        let _lease = f.connected().await;
        f.stamp_legacy_codex().await;
        f.replace("work", SECOND).await;
        f.replace("git-work", "fictional-github-next").await;
        *f.backend.stall.lock().unwrap() = Some("read-agent-settings");
        let before = f.operations().len();
        tokio::time::pause();
        f.delivery.connect(&f.row, &f.events).await;
        tokio::time::resume();
        let warning = f.delivery.warning(f.row.id).unwrap();
        assert!(
            warning.contains(
                "Codex recipe credential cleanup is pending (clearing old settings timed out)"
            ) && warning.ends_with(LAUNCH_TIMEOUT),
            "{warning}"
        );
        assert!(
            !f.operations()[before..]
                .iter()
                .any(|op| op == "wrote-agent-credentials")
        );
        assert!(f.claude().await.contains(FIRST));
        assert_eq!(
            std::fs::read_to_string(f.github_path()).unwrap(),
            "fictional-github-next"
        );
    }
}

/// A timeout in the second upload must not erase the first upload's
/// refusal or turn a delivered Claude replacement into a failed one.
#[farhelm_testtrace::test]
async fn a_stalled_github_upload_preserves_the_launch_result() {
    for container in [false, true] {
        for refused in [false, true] {
            let f = Fixture::environment(container).await;
            f.select_github(Some("git-work")).await;
            let _lease = f.connected().await;
            f.replace("work", SECOND).await;
            f.replace("git-work", "fictional-github-next").await;
            if refused {
                *f.backend.fail.lock().unwrap() = Some("wrote-agent-credentials".into());
            }
            *f.backend.stall.lock().unwrap() = Some("write-unit");
            let before = f.operations().len();
            tokio::time::pause();
            let failures = f
                .delivery
                .push("work", past_the_ssh_budget(), &f.events)
                .await;
            tokio::time::resume();
            assert!(f.operations()[before..].iter().any(|op| op == "write-unit"));
            let warning = f.delivery.warning(f.row.id).unwrap();
            if refused {
                assert_eq!(failures.len(), 1);
                assert_eq!(
                    failures[0].reason,
                    "could not install the managed launch credentials"
                );
                assert_eq!(warning, format!("{}. {GITHUB_TIMEOUT}", failures[0].reason));
            } else {
                assert!(failures.is_empty(), "{failures:?}");
                assert_eq!(warning, GITHUB_TIMEOUT);
                assert!(f.claude().await.contains(SECOND));
            }
            let record = f.delivery.read_record(&f.row).await.unwrap();
            assert_eq!(record.claude_environment.is_none(), refused);
            assert!(record.github.is_none());
        }
    }
}

/// Codex can have legacy settings even after it was deselected. Its
/// cleanup warning must not count against Claude's successful save.
#[farhelm_testtrace::test]
async fn a_claude_save_does_not_report_a_codex_cleanup_failure() {
    let f = Fixture::new(false).await;
    let _lease = f.connected().await;
    f.stamp_legacy_codex().await;
    f.replace("work", SECOND).await;
    *f.backend.fail.lock().unwrap() = Some("read-agent-settings".into());
    assert!(
        f.delivery
            .push("work", past_the_ssh_budget(), &f.events)
            .await
            .is_empty()
    );
    assert!(
        f.delivery
            .warning(f.row.id)
            .unwrap()
            .starts_with("Codex recipe credential cleanup is pending")
    );
    assert!(f.claude().await.contains(SECOND));
}

/// Reject every write carrying a Codex stamp. GitHub can then commit
/// only if the failed launch write left that stamp out of the record.
async fn refuse_codex_stamps(store: &HelmStore) {
    store.conn().call("refuse Codex stamps", |conn| {
        conn.execute_batch("CREATE TEMP TRIGGER refuse_codex BEFORE UPDATE OF tensorlake_credential_delivery ON hosts
            WHEN json_extract(NEW.tensorlake_credential_delivery, '$.codex_environment') IS NOT NULL
            BEGIN SELECT RAISE(ABORT, 'fixture refusal'); END;")?;
        Ok(())
    }).await.unwrap();
}

/// The failed record write must keep the lock across the GitHub upload,
/// but must not stop that upload or make Setup skip a never-sent file.
#[farhelm_testtrace::test]
async fn a_failed_launch_record_write_leaves_no_codex_stamp_after_github() {
    for container in [false, true] {
        let f = Fixture::environment(container).await;
        assert_eq!(f.unknown_slots().await, (true, true));
        refuse_codex_stamps(&f.store).await;
        let entry = f.delivery.entry(&f.row);
        *f.backend.on_operation.lock().unwrap() = Some((
            "write-unit",
            Box::new(move || {
                assert!(
                    entry.serial.try_lock().is_err(),
                    "GitHub still owns the delivery lock"
                );
            }),
        ));
        let _lease = f.delivery.enter(&f.row);
        f.delivery.connect(&f.row, &f.events).await;
        assert_eq!(
            f.delivery.warning(f.row.id).as_deref(),
            Some(LAUNCH_STORAGE)
        );
        assert!(!f.claude_path().exists());
        assert!(f.backend.on_operation.lock().unwrap().is_none());
        assert_eq!(
            std::fs::read_to_string(f.github_path()).unwrap(),
            "fictional-github-first"
        );
        assert_eq!(f.unknown_slots().await, (true, true));
        assert!(matches!(
            f.delivery.read_record(&f.row).await.unwrap().github,
            Some(GithubStamp::Token { .. })
        ));
    }

    let f = SshFixture::new().await;
    f.choose(Some("https://first.example/v1"), true, true).await;
    refuse_codex_stamps(&f.store).await;
    let _lease = f.connect().await;
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some(LAUNCH_STORAGE)
    );
    assert_eq!(
        f.supervisor.take(),
        [(
            CredentialFileSlot::GithubToken,
            Some("fictional-github-first".into())
        )]
    );
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert!(record.claude_environment.is_none() && record.codex_environment.is_none());
    assert!(matches!(record.github, Some(GithubStamp::Token { .. })));
}

/// Distinct URLs and names let the edit-timing test distinguish a binding
/// snapshot from accidentally reloading the newest recipe during a push.
fn endpoint(url: &str, name: &str) -> EndpointSave {
    EndpointSave {
        base_url: url.into(),
        token_credential: Some(name.into()),
    }
}

/// Poll once to establish that the operation actually reached its held wait.
/// Its eventual await supplies a real waker; this observation schedules no work.
fn assert_pending(future: Pin<&mut impl Future>) {
    assert!(
        future
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending()
    );
}

/// Restarting the delivery object models a helm restart: unchanged persisted
/// stamps must avoid even a home probe while preserving unrelated host settings.
#[farhelm_testtrace::test]
async fn unchanged_reconnect_uses_durable_stamps_without_remote_work() {
    let f = Fixture::new(false).await;
    let lease = f.connected().await;
    let path = f.home.join(".claude/settings.json");
    let settings = br#"{"unrelated": true}"#;
    tokio::fs::create_dir(path.parent().unwrap()).await.unwrap();
    tokio::fs::write(&path, settings).await.unwrap();
    drop(lease);
    let before = f.operations();
    assert_eq!(
        before.iter().filter(|op| *op == "read-home").count(),
        1,
        "only first-run setup needs a home lookup"
    );
    let restarted = CredentialDelivery::new(f.store.clone(), f.backend.clone());
    let _lease = restarted.enter(&f.row);
    restarted.connect(&f.row, &f.events).await;
    assert_eq!(f.operations(), before);
    assert_eq!(restarted.warning(f.row.id), None);
    assert_eq!(tokio::fs::read(path).await.unwrap(), settings);
    let record = restarted.read_record(&f.row).await.unwrap();
    assert_eq!(record.home, None);
    assert_eq!(record.codex, Some(EndpointStamp::Cleared));
    assert_eq!(
        std::fs::metadata(f.claude_path())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
}

use std::os::unix::fs::PermissionsExt;

/// Credential replacement uses the active connection's URL/name selection;
/// editing a recipe cannot silently activate its pending changes on that host.
#[farhelm_testtrace::test]
async fn replacement_defers_recipe_edits_until_the_next_connection() {
    let f = Fixture::new(false).await;
    let lease = f.connected().await;
    f.store
        .create_credential(CreateCredential {
            name: "next".into(),
            kind: CredentialKind::EndpointToken,
            secret: "fictional-next-token".into(),
        })
        .await
        .unwrap();
    let mut changed = crate::environment::recipes::tests_support::save();
    changed.claude = Some(endpoint("https://next.example/v1", "next"));
    f.store
        .update_tensorlake_recipe("recipe".into(), changed)
        .await
        .unwrap()
        .unwrap();
    f.replace("work", SECOND).await;
    assert!(
        f.delivery
            .push("work", past_the_ssh_budget(), &f.events)
            .await
            .is_empty()
    );
    let bytes = f.claude().await;
    assert!(bytes.contains(SECOND) && bytes.contains("https://first.example/v1"));
    assert!(!bytes.contains("next.example"));
    let before = f.operations();
    f.replace("next", "fictional-newer-next-token").await;
    assert!(
        f.delivery
            .push("next", past_the_ssh_budget(), &f.events)
            .await
            .is_empty()
    );
    assert_eq!(f.operations(), before);
    drop(lease);
    let _lease = f.delivery.enter(&f.row);
    f.delivery.connect(&f.row, &f.events).await;
    let bytes = f.claude().await;
    assert!(
        bytes.contains("https://next.example/v1") && bytes.contains("fictional-newer-next-token")
    );
    assert!(!bytes.contains(SECOND));
}

/// A reply deadline later than the delivery's own SSH budget, for the tests of
/// the delivery itself: every host then reports its own outcome rather than
/// being cut off at the reply (see `CredentialDelivery::push`).
fn past_the_ssh_budget() -> Instant {
    Instant::now() + COMMAND_TIMEOUT * 2
}

impl Fixture {
    /// A second connected host on the fixture's recipe, with a home of its
    /// own so that its settings file can be told apart from the first host's.
    /// Returns its row, credential file and connection lease; the lease is the premise
    /// that makes a replacement select it.
    async fn second_host(&self) -> (HostRow, PathBuf, ConnectionLease) {
        let id = crate::tensorlake::hosts::test_support::plant(
            &self.store,
            "second host",
            "second-sandbox",
            "recipe",
            Some("second-sandbox-id"),
        )
        .await;
        let state = self._root.path().join("second-supervisor-state");
        assert!(
            self.store
                .admit_tensorlake_install(id, "/fixture/farhelm", state.to_str().unwrap())
                .await
                .unwrap()
        );
        let row = self
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == id)
            .unwrap();
        let home = self._root.path().join("second-home");
        tokio::fs::create_dir(&home).await.unwrap();
        self.delivery
            .remember_home(&row, home.clone())
            .await
            .unwrap();
        let lease = self.delivery.enter(&row);
        self.delivery.connect(&row, &self.events).await;
        assert_eq!(self.delivery.warning(row.id), None);
        let credentials = farhelm_common::recipe_credentials::host_file(&state);
        assert!(
            tokio::fs::read_to_string(&credentials)
                .await
                .unwrap()
                .contains(FIRST)
        );
        (row, credentials, lease)
    }
}

/// The save's reply is due at the helm's host reply bound, because the GUI's
/// channel admits one command at a time: one host that cannot take the value
/// must not hold the reply for the whole SSH budget, nor hide another host's
/// success, nor lose its own delivery. Specified: with one host's delivery
/// held at its host lock (as it is behind another delivery to that host) and
/// the clock paused, a push whose reply is due at `HOST_REPLY_BOUND` answers
/// then (to the timer's millisecond), naming only the held host, as not
/// delivered, with the reason that it did not answer in time; the quick host
/// already has the replacement and the saved revision stands. Released after
/// the reply, the held host's delivery finishes on its own: a late success
/// installs the replacement and leaves no warning, and a late failure (a
/// second replacement, whose held delivery meets a transport failure planted
/// after its reply) becomes the host's warning, the saved revision standing.
/// The late outcome's warning is the only place it shows, so both are checked.
#[farhelm_testtrace::test]
async fn a_stalled_host_is_reported_at_the_reply_bound_while_its_delivery_carries_on() {
    let f = Fixture::new(false).await;
    let _lease = f.connected().await;
    let (_second, second_credentials, _second_lease) = f.second_host().await;
    f.replace("work", SECOND).await;
    let entry = f.delivery.entry(&f.row);
    let held = entry.serial.clone().lock_owned().await;
    // Paused, the clock moves only when every task waits on a timer; the
    // quick host's database and file work runs on the blocking pool, which
    // holds the clock still until it is done.
    tokio::time::pause();
    let started = Instant::now();
    let failures = f
        .delivery
        .push(
            "work",
            started + crate::sessions::HOST_REPLY_BOUND,
            &f.events,
        )
        .await;
    let waited = started.elapsed();
    crate::rest_harness::assert_answered_at_reply_bound(waited, "the push");
    assert_eq!(
        failures,
        vec![DeliveryFailure {
            host: "fixture host".into(),
            reason: still_delivering(),
        }]
    );
    assert!(
        failures[0]
            .reason
            .contains("did not answer within 20 seconds")
    );
    assert!(
        tokio::fs::read_to_string(&second_credentials)
            .await
            .unwrap()
            .contains(SECOND)
    );
    assert!(f.claude().await.contains(FIRST));
    assert_eq!(f.store.credentials().await.unwrap()[0].revision, 2);

    // The mutex is fair, so the held delivery, queued first, finishes its
    // file work before this lock is granted. Its warning is set in the same
    // poll that releases the lock, so it is already in place here too.
    drop(held);
    let held = entry.serial.clone().lock_owned().await;
    assert!(f.claude().await.contains(SECOND));
    assert_eq!(
        f.delivery
            .read_record(&f.row)
            .await
            .unwrap()
            .claude_environment,
        Some(EndpointStamp::Endpoint {
            base_url: "https://first.example/v1".into(),
            credential: Some(f.stamp("work", 2).await),
        })
    );
    assert_eq!(f.delivery.warning(f.row.id), None);

    // A second replacement, held again (the lock that waited for the first
    // one's late success is kept as the hold). The failure is planted only
    // after the reply, when the quick host has already finished, so the held
    // host's late delivery is the only one that meets it.
    f.replace("work", THIRD).await;
    let started = Instant::now();
    let failures = f
        .delivery
        .push(
            "work",
            started + crate::sessions::HOST_REPLY_BOUND,
            &f.events,
        )
        .await;
    assert_eq!(
        failures,
        vec![DeliveryFailure {
            host: "fixture host".into(),
            reason: still_delivering(),
        }]
    );
    assert!(
        tokio::fs::read_to_string(&second_credentials)
            .await
            .unwrap()
            .contains(THIRD)
    );
    *f.backend.fail.lock().unwrap() = Some("wrote-agent-credentials".into());
    drop(held);
    let _settled = entry.serial.clone().lock_owned().await;
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some("could not install the managed launch credentials")
    );
    assert!(f.claude().await.contains(SECOND));
    assert_eq!(f.store.credentials().await.unwrap()[0].revision, 3);
}

/// A saved replacement cannot wait indefinitely behind another delivery. The
/// deadline includes the mutex wait, and the committed value survives failure.
#[farhelm_testtrace::test]
async fn replacement_deadline_includes_waiting_for_the_host_lock() {
    let f = Fixture::new(false).await;
    let _lease = f.connected().await;
    f.replace("work", SECOND).await;
    let before = f.operations();
    let entry = f.delivery.entry(&f.row);
    let _held = entry.serial.clone().lock_owned().await;
    tokio::time::pause();
    let mut push = Box::pin(f.delivery.push("work", past_the_ssh_budget(), &f.events));
    assert_pending(push.as_mut());
    tokio::time::advance(COMMAND_TIMEOUT + Duration::from_millis(1)).await;
    let failures = push.await;
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].host, "fixture host");
    assert_eq!(failures[0].reason, TIMED_OUT);
    assert_eq!(f.operations(), before);
    assert!(f.claude().await.contains(FIRST));
    assert_eq!(f.store.credentials().await.unwrap()[0].revision, 2);
}

/// A hook that has not selected credentials owns its own failure report. An
/// early replacement must not supersede that warning and then silently discard
/// its outcome because no active recipe binding ever became available.
#[farhelm_testtrace::test]
async fn an_early_replacement_does_not_hide_an_unready_connections_timeout() {
    let f = Fixture::new(false).await;
    let _lease = f.delivery.enter(&f.row);
    let entry = f.delivery.entry(&f.row);
    let _held = entry.serial.clone().lock_owned().await;
    let mut connect = Box::pin(f.delivery.connect(&f.row, &f.events));
    assert_pending(connect.as_mut());
    assert!(entry.live.lock().unwrap().binding.is_none());
    f.replace("work", SECOND).await;
    tokio::time::pause();
    let mut push = Box::pin(f.delivery.push("work", past_the_ssh_budget(), &f.events));
    let first_poll = push.as_mut().poll(&mut Context::from_waker(Waker::noop()));
    tokio::time::advance(COMMAND_TIMEOUT + Duration::from_millis(1)).await;
    connect.await;
    let failures = match first_poll {
        std::task::Poll::Ready(failures) => failures,
        std::task::Poll::Pending => push.await,
    };
    assert!(failures.is_empty());
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(TIMED_OUT));
    assert!(f.operations().is_empty());
    assert_eq!(f.store.credentials().await.unwrap()[0].revision, 2);
}

/// Suspension cancels a replacement already inside transport work. Opening the
/// gate afterwards must not resume it and overwrite the host's previous file.
/// Starting another lease on the same turn also cannot hide the retired lifetime.
/// The helm cannot tell how far the cancelled send got, so the slot stays
/// unknown and the next connection sends it again (R-0FYHC).
#[farhelm_testtrace::test]
async fn last_connection_lease_cancels_an_in_progress_push() {
    let f = Fixture::new(false).await;
    let lease = f.connected().await;
    f.replace("work", SECOND).await;
    f.backend.block_first.store(true, Ordering::SeqCst);
    let mut push = Box::pin(f.delivery.push("work", past_the_ssh_budget(), &f.events));
    tokio::select! {
        _ = f.backend.entered.notified() => {},
        result = &mut push => panic!("push finished before its transport gate: {} failures", result.len()),
    }
    let stopped_at = f.operations();
    drop(lease);
    let _new_lease = f.delivery.enter(&f.row);
    assert!(
        tokio::time::timeout(Duration::from_secs(5), push)
            .await
            .expect("the new lease must not keep the retired push in its held transport")
            .is_empty()
    );
    f.backend.release.notify_one();
    assert_eq!(f.operations(), stopped_at);
    assert!(f.claude().await.contains(FIRST));
    assert!(
        f.unknown_slots().await.0,
        "a cancelled push must not keep the earlier stamp"
    );
}

/// An older connection ending must not cancel a still-live newer incarnation;
/// cancellation belongs to the last resource bundle, not whichever drops first.
#[farhelm_testtrace::test]
async fn an_old_lease_cannot_cancel_a_second_live_connection() {
    let f = Fixture::new(false).await;
    let old = f.connected().await;
    let _new = f.delivery.enter(&f.row);
    drop(old);
    f.replace("work", SECOND).await;
    assert!(
        f.delivery
            .push("work", past_the_ssh_budget(), &f.events)
            .await
            .is_empty()
    );
    assert!(f.claude().await.contains(SECOND));
}

/// Why it matters: an upgrade forgets the launch stamp of a retired Claude login. A broken Claude settings file must
/// not keep the old token reaching new sessions (R-VRQS8).
/// Specified: with Codex settled and Claude's cleanup failing, a connection removes the old token from the launch file,
/// keeps the Codex entry, warns, and leaves Claude unknown for the retry.
#[farhelm_testtrace::test]
async fn failed_claude_cleanup_still_removes_a_retired_launch_token() {
    let f = Fixture::new(true).await;
    let _lease = f.connected().await;
    f.stamp_retired_claude().await;
    let ours = f.claude().await;
    let old = ours.replace("ANTHROPIC_AUTH_TOKEN", "CLAUDE_CODE_OAUTH_TOKEN");
    assert!(old.contains("CLAUDE_CODE_OAUTH_TOKEN"), "premise");
    tokio::fs::write(f.claude_path(), old).await.unwrap();
    assert_eq!(f.unknown_slots().await, (true, false), "premise");

    f.delivery.connect(&f.row, &f.events).await;
    let warning = f.delivery.warning(f.row.id).unwrap();
    assert!(warning.starts_with("Claude recipe credential cleanup is pending"));
    let snapshot = f.snapshot().await;
    assert!(snapshot.env.keys().eq([CODEX_ENDPOINT_TOKEN_ENV]));
    assert_eq!(f.unknown_slots().await, (true, false));
}

/// Why it matters: the user has to repair the named agent's settings whether or not the launch file could be written,
/// so a failed write must not hide that warning (R-5QXB1, R-RACCN).
/// Specified: with Codex settled, Claude's cleanup failing and the launch file's write failing in the same pass, host
/// details show both problems and so does a replacement of the token Claude uses. The launch file, Claude's settings
/// stamp and both launch stamps stay as they were.
#[farhelm_testtrace::test]
async fn a_failed_launch_write_keeps_the_cleanup_warning() {
    let both = "Claude recipe credential cleanup is pending (~/.claude/settings.json: unexpected end of JSON at \
        line 1, column 1). could not install the managed launch credentials";
    let f = Fixture::new(true).await;
    let _lease = f.connected().await;
    f.stamp_retired_claude().await;
    let file = f.claude().await;
    let before = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(before.claude, Some(EndpointStamp::Absent), "premise");
    assert_eq!(f.unknown_slots().await, (true, false), "premise");
    *f.backend.fail.lock().unwrap() = Some("wrote-agent-credentials".into());

    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(both));

    f.replace("work", SECOND).await;
    let failures = f
        .delivery
        .push("work", past_the_ssh_budget(), &f.events)
        .await;
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].reason, both);
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(both));

    assert_eq!(f.claude().await, file);
    let after = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(after.claude, before.claude);
    assert_eq!(after.claude_environment, before.claude_environment);
    assert_eq!(after.codex_environment, before.codex_environment);
}

/// Setup can only write Claude's credentials. If a take-over stalls after preparation, rerunning Setup must leave
/// the combined file intact until a compatible supervisor connects (R-WPGZ2). That connection must still replace
/// both agents' credentials or remove the file when neither is selected, even with unchanged choices (R-VFXDK).
#[farhelm_testtrace::test]
async fn setup_leaves_a_combined_launch_file_alone_after_a_failed_take_over() {
    for both_selected in [true, false] {
        let f = Fixture::new(both_selected).await;
        if !both_selected {
            f.select_claude(false).await;
        }
        // A known Absent stamp must protect the file during Setup just as a known endpoint does.
        let connect_and_check = async || {
            let _lease = f.connected_without_warning().await;
            if both_selected {
                assert_eq!(
                    agent_document(Some(&f.claude().await)),
                    both_agents("https://first.example/v1", FIRST)
                );
            } else {
                assert!(!f.claude_path().try_exists().unwrap());
            }
            assert_eq!(f.unknown_slots().await, (false, false));
        };
        connect_and_check().await;

        // Another helm can change both entries without this helm's stamps changing.
        let theirs = both_agents("https://other.example/v1", SECOND).to_string();
        tokio::fs::create_dir_all(f.claude_path().parent().unwrap())
            .await
            .unwrap();
        tokio::fs::write(f.claude_path(), &theirs).await.unwrap();
        f.delivery.prepare_take_over(&f.row).await.unwrap();
        assert_eq!(f.claude().await, theirs, "premise: only the note was saved");
        let (recipe, _) = f
            .store
            .tensorlake_recipe_row("recipe")
            .await
            .unwrap()
            .unwrap();
        f.delivery
            .setup(&f.row, &recipe, &f.home, &f.events)
            .await
            .unwrap();
        assert_eq!(f.claude().await, theirs);
        assert_eq!(f.unknown_slots().await, (true, false));

        connect_and_check().await;
    }
}

/// Why it matters: after a take-over the launch file may hold the other helm's credentials, which must not stay active
/// because this helm's settings cleanups fail (R-VFXDK).
/// Specified: even with Codex's stamp retained for Setup, a connection where both cleanups fail removes the file
/// and leaves both agents' stamps unknown for the retry.
#[farhelm_testtrace::test]
async fn failed_cleanups_after_a_take_over_still_remove_the_launch_file() {
    let f = Fixture::new(true).await;
    let _lease = f.connected().await;
    f.stamp_retired_claude().await;
    f.stamp_legacy_codex().await;
    tokio::fs::create_dir(f.home.join(".codex")).await.unwrap();
    tokio::fs::write(f.home.join(".codex/config.toml"), "=")
        .await
        .unwrap();
    f.delivery.prepare_take_over(&f.row).await.unwrap();
    assert!(f.claude_path().exists(), "premise");
    assert_eq!(f.unknown_slots().await, (true, false), "premise");

    f.delivery.connect(&f.row, &f.events).await;
    assert!(!f.claude_path().exists());
    assert_eq!(f.unknown_slots().await, (true, true));
}

/// A malformed stamped Codex document withholds Codex from the shared snapshot while Claude proceeds. While the Codex
/// slot stays unknown, every reconnect replaces whatever the launch file holds, but a setup rerun leaves it alone.
#[farhelm_testtrace::test]
async fn codex_cleanup_failure_preserves_the_claude_slot() {
    let f = Fixture::new(true).await;
    f.github_credential().await;
    f.select_codex(true, true).await;
    f.stamp_legacy_codex().await;
    tokio::fs::create_dir(f.home.join(".codex")).await.unwrap();
    let codex = f.home.join(".codex/config.toml");
    tokio::fs::write(&codex, b"key = !fictional-private-marker")
        .await
        .unwrap();
    let _lease = f.delivery.enter(&f.row);
    f.delivery.connect(&f.row, &f.events).await;
    let snapshot = f.snapshot().await;
    assert_eq!(snapshot.env["ANTHROPIC_AUTH_TOKEN"], FIRST);
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert!(record.claude_environment.is_some() && record.codex_environment.is_none());
    assert!(matches!(record.codex, Some(EndpointStamp::Endpoint { .. })));
    assert!(snapshot.codex_endpoint.is_none());
    let warning = f.delivery.warning(f.row.id).unwrap();
    assert!(!warning.contains("fictional-private-marker"));
    assert_eq!(
        warning,
        "Codex recipe credential cleanup is pending (~/.codex/config.toml: TOML syntax error at line 1, column 7)"
    );
    let ours = f.claude().await;
    tokio::fs::write(f.claude_path(), "{}").await.unwrap();
    let recipe = f.store.tensorlake_recipe_row("recipe").await;
    let (recipe, _) = recipe.unwrap().unwrap();
    let setup = f.delivery.setup(&f.row, &recipe, &f.home, &f.events);
    setup.await.unwrap();
    assert_eq!(f.claude().await, "{}", "setup must not act on Codex");
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.claude().await, ours);
    f.replace("git-work", "fictional-github-replacement").await;
    assert!(
        f.delivery
            .push("git-work", past_the_ssh_budget(), &f.events)
            .await
            .is_empty(),
        "the GitHub save does not inherit the Codex refusal"
    );
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some(warning.as_str())
    );
    let before = f.operations().len();
    tokio::fs::write(&codex, b"unrelated = true\n")
        .await
        .unwrap();
    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(
        &f.operations()[before..],
        [
            "read-agent-settings",
            "create-directories",
            "wrote-agent-credentials",
            "sweep-agent-credentials-copies",
        ]
    );
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert!(
        tokio::fs::read_to_string(codex)
            .await
            .unwrap()
            .contains("unrelated = true")
    );
    let snapshot = f.snapshot().await;
    assert_eq!(snapshot.env["ANTHROPIC_AUTH_TOKEN"], FIRST);
    assert_eq!(
        snapshot.env[recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV],
        FIRST
    );
}

/// A fresh host can carry its own Codex config. Preparation may write the old Claude-only file before hello,
/// but only an accepted connection can add a Codex descriptor, with or without a bearer.
#[farhelm_testtrace::test]
async fn tokenless_codex_waits_for_hello_and_keeps_unstamped_settings() {
    let f = Fixture::new(false).await;
    let config = f.home.join(".codex/config.toml");
    tokio::fs::create_dir(config.parent().unwrap())
        .await
        .unwrap();
    let personal = b"# Personal settings\nmodel = 'personal'\n";
    tokio::fs::write(&config, personal).await.unwrap();
    let mut recipe = crate::environment::recipes::tests_support::save();
    recipe.claude = Some(endpoint("https://first.example/v1", "work"));
    recipe.codex = Some(EndpointSave {
        base_url: "https://tokenless.example/v1".into(),
        token_credential: None,
    });
    f.store
        .update_tensorlake_recipe("recipe".into(), recipe)
        .await
        .unwrap()
        .unwrap();

    let bindings = f.delivery.read_bindings(&f.row).await.unwrap();
    assert!(
        bindings.codex.is_some(),
        "the test selected a tokenless Codex endpoint"
    );
    let entry = f.delivery.entry(&f.row);
    let guard = entry.serial.clone().lock_owned().await;
    f.delivery
        .apply(
            &f.row,
            &entry,
            Ok(bindings),
            Some(f.home.clone()),
            DeliveryPhase::Setup,
            Instant::now() + f.delivery.budget,
            guard,
        )
        .await
        .unwrap();
    assert!(f.snapshot().await.codex_endpoint.is_none());
    assert!(
        f.delivery
            .read_record(&f.row)
            .await
            .unwrap()
            .codex_environment
            .is_none()
    );

    let _lease = f.connected().await;
    let snapshot = f.snapshot().await;
    let codex = snapshot.codex_endpoint.unwrap();
    assert_eq!(codex.base_url, "https://tokenless.example/v1");
    assert!(!codex.has_token);
    assert!(
        !snapshot
            .env
            .contains_key(recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV)
    );
    assert_eq!(snapshot.env["ANTHROPIC_AUTH_TOKEN"], FIRST);
    assert_eq!(tokio::fs::read(config).await.unwrap(), personal);
    assert!(!f.operations().iter().any(|op| op == "read-agent-settings"));
}

/// Both the host warning and the save acknowledgement keep stderr on one
/// escaped line for reads and directory creation. Uploads can carry credentials on stdin,
/// so their failures must still omit both backend context and stderr.
/// The failed file stays absent or unchanged until retry. The repaired launch gets
/// both tokens from the managed launch file after legacy Codex cleanup succeeds.
#[farhelm_testtrace::test]
async fn backend_failures_leave_saved_values_and_safe_warnings() {
    let diagnostic = |operation: &str| {
        format!(
            r"planted failure in {operation} — host stderr: \u{{1b}}[31mhost said no\u{{a}}next"
        )
    };
    for (operation, reason) in [
        (
            "read-home",
            format!(
                "Codex recipe credential cleanup is pending ({})",
                diagnostic("read-home")
            ),
        ),
        (
            "read-agent-settings",
            format!(
                "Codex recipe credential cleanup is pending ({})",
                diagnostic("read-agent-settings")
            ),
        ),
        (
            "create-directories",
            format!(
                "Codex recipe credential cleanup is pending (could not prepare the agent settings folder — {0}). \
                 could not prepare the folder for launch credentials — {0}",
                diagnostic("create-directories")
            ),
        ),
        (
            "write-unit",
            "Codex recipe credential cleanup is pending (could not install the agent settings)"
                .to_owned(),
        ),
        (
            "wrote-agent-credentials",
            "could not install the managed launch credentials".to_owned(),
        ),
    ] {
        let f = Fixture::new(true).await;
        f.stamp_legacy_codex().await;
        let codex = f.home.join(".codex/config.toml");
        let legacy = legacy_codex_config("old");
        tokio::fs::create_dir(codex.parent().unwrap())
            .await
            .unwrap();
        tokio::fs::write(&codex, &legacy).await.unwrap();
        let _lease = f.delivery.enter(&f.row);
        *f.backend.fail.lock().unwrap() = Some(operation.into());
        f.delivery.connect(&f.row, &f.events).await;
        let host_warning = match operation {
            "read-home" => format!(
                "Claude Code first-run setup is pending ({}). {reason}",
                diagnostic(operation)
            ),
            "create-directories" => format!(
                "Claude Code first-run setup is pending (could not prepare the agent settings folder — {}). {reason}",
                diagnostic(operation)
            ),
            _ => reason.clone(),
        };
        assert_eq!(
            f.delivery.warning(f.row.id).as_deref(),
            Some(host_warning.as_str())
        );
        if operation == "read-home" {
            let snapshot = f.snapshot().await;
            assert_eq!(snapshot.env["ANTHROPIC_AUTH_TOKEN"], FIRST);
            assert!(snapshot.codex_endpoint.is_none());
        }
        f.replace("work", SECOND).await;
        let failures = f
            .delivery
            .push("work", past_the_ssh_budget(), &f.events)
            .await;
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].reason, reason);
        assert_eq!(
            serde_json::to_string(&failures)
                .unwrap()
                .contains("host said no"),
            !matches!(operation, "write-unit" | "wrote-agent-credentials")
        );
        assert_eq!(f.store.credentials().await.unwrap()[0].revision, 2);
        if matches!(operation, "create-directories" | "wrote-agent-credentials") {
            assert!(!f.claude_path().exists(), "{operation}");
        } else {
            let retained = tokio::fs::read_to_string(&codex).await.unwrap();
            assert_eq!(retained, legacy, "{operation}");
        }
        *f.backend.fail.lock().unwrap() = None;
        assert!(
            f.delivery
                .push("work", past_the_ssh_budget(), &f.events)
                .await
                .is_empty()
        );
        assert_eq!(f.delivery.warning(f.row.id), None);
        let cleaned = tokio::fs::read_to_string(&codex).await.unwrap();
        assert!(cleaned.contains("editor = 'old'"), "{operation}");
        assert!(
            !cleaned.contains("experimental_bearer_token"),
            "{operation}"
        );
        let env = f.snapshot().await.env;
        assert_eq!(env["ANTHROPIC_AUTH_TOKEN"], SECOND);
        assert_eq!(env[CODEX_ENDPOINT_TOKEN_ENV], SECOND);
    }
}

/// Cancelling an await cannot release the host lock while its blocking SQLite
/// write is queued. A later delivery must observe that write before proceeding.
#[farhelm_testtrace::test]
async fn a_cancelled_record_write_keeps_serialization_until_sqlite_finishes() {
    let f = Fixture::new(false).await;
    let store = f.store.clone();
    let (entered, ready) = tokio::sync::oneshot::channel();
    let (release, held) = std::sync::mpsc::channel();
    // Dropping release also wakes recv if an assertion unwinds this fixture;
    // runtime teardown never depends on a forgotten blocking-thread gate.
    let blocker = tokio::spawn(async move {
        store
            .conn()
            .call("hold the fixture database", move |_| {
                let _ = entered.send(());
                let _ = held.recv();
                Ok(())
            })
            .await
            .unwrap();
    });
    ready.await.unwrap();
    let entry = f.delivery.entry(&f.row);
    let guard = entry.serial.clone().lock_owned().await;
    let wanted = Record {
        home: Some(f.home.clone()),
        ..Record::default()
    };
    let mut write = Box::pin(f.delivery.write_record(&f.row, &wanted, guard.into()));
    assert_pending(write.as_mut());
    drop(write);
    assert!(entry.serial.clone().try_lock_owned().is_err());
    let before = f.operations();
    let mut next = Box::pin(f.delivery.connect(&f.row, &f.events));
    assert_pending(next.as_mut());
    assert_eq!(f.operations(), before);
    release.send(()).unwrap();
    blocker.await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), next)
        .await
        .unwrap();
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(record.home, Some(f.home.clone()));
    assert!(record.claude_environment.is_some());
    assert!(
        !f.operations()
            .iter()
            .any(|operation| operation == "read-home")
    );
    assert!(f.claude().await.contains(FIRST));
}

use crate::environment::{
    ConnectedResources, Destroyed, EnvironmentBinding, EnvironmentProvider, EnvironmentStatus,
    StatusUnanswered,
};
use crate::manager::HostState;
use crate::rest_harness::{FleetBuilder, Harness};
use crate::tensorlake::Tensorlake;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use farhelm_proto::credentials::SavedCredential;
use std::sync::atomic::AtomicBool;
use tower::ServiceExt as _;

/// Hold the real hook's resources after acquisition but before the actor can
/// publish them. Late fixture assembly happens before any sandbox row exists.
#[derive(Default)]
struct HookGate {
    service: Mutex<Option<Tensorlake>>,
    hold: AtomicBool,
    entered: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl EnvironmentProvider for HookGate {
    /// This observation fixture must fail if production sends creation or Settings work here.
    async fn places(&self) -> anyhow::Result<Vec<crate::environment::EnvironmentPlace>> {
        unreachable!("observation fixture")
    }
    async fn rebuild_recipe(
        &self,
        _: &str,
        _: farhelm_proto::Place,
        _: std::sync::Arc<crate::feed::FleetEvents>,
    ) -> anyhow::Result<()> {
        unreachable!("observation fixture")
    }
    async fn clean_recipe(
        &self,
        _: &str,
        _: &crate::environment::build::DeleteGuard,
    ) -> anyhow::Result<()> {
        unreachable!("observation fixture")
    }
    async fn ensure_prepared(
        &self,
        _: &str,
        _: &crate::environment::recipes::Recipe,
        _: farhelm_proto::Place,
        _: std::sync::Arc<crate::feed::FleetEvents>,
        _: &dyn crate::environment::PreparationProgress,
    ) -> anyhow::Result<crate::environment::PreparedArtifact> {
        unreachable!("observation fixture")
    }
    async fn create(
        &self,
        _: &crate::environment::EnvironmentBinding,
        _: Option<crate::environment::PreparedArtifact>,
        _: &dyn crate::environment::PreparationProgress,
    ) -> anyhow::Result<crate::environment::CreatedEnvironment> {
        unreachable!("observation fixture")
    }
    async fn list_owned(
        &self,
        _: farhelm_proto::Place,
    ) -> anyhow::Result<Vec<crate::environment::OwnedEnvironment>> {
        unreachable!("observation fixture")
    }

    async fn status(
        &self,
        _binding: &EnvironmentBinding,
    ) -> Result<EnvironmentStatus, StatusUnanswered> {
        Err(StatusUnanswered(
            "fixture asks the supervisor directly".into(),
            None,
            crate::environment::AskAgain::Later,
        ))
    }

    async fn change_lifecycle(
        &self,
        _: crate::environment::lifecycle::Change<'_>,
    ) -> anyhow::Result<()> {
        unreachable!("the hook fixture exercises connection resources only")
    }

    async fn destroy(&self, _binding: &EnvironmentBinding) -> anyhow::Result<Destroyed> {
        unreachable!("the hook fixture exercises connection resources only")
    }

    async fn connected(
        &self,
        row: &HostRow,
        client: Arc<crate::client::SupervisorClient>,
        events: Arc<FleetEvents>,
    ) -> ConnectedResources {
        if row.tensorlake.is_none() {
            return ConnectedResources::default();
        }
        let service = self.service.lock().unwrap().clone().unwrap();
        let resources = EnvironmentProvider::connected(&service, row, client, events).await;
        if self.hold.swap(false, Ordering::SeqCst) {
            self.entered.notify_one();
            self.release.notified().await;
        }
        resources
    }
}

/// Use the ordinary protected router and real actor with the same injected
/// delivery backend. The planted sandbox is scripted before registry sync.
async fn actor_fixture(hold_hook: bool, hold_backend: bool) -> (Harness, Fixture, Arc<HookGate>) {
    let gate = Arc::new(HookGate::default());
    gate.hold.store(hold_hook, Ordering::SeqCst);
    let mut harness = FleetBuilder::new()
        .await
        .sandboxes(gate.clone())
        .start()
        .await;
    let root = tempfile::tempdir().unwrap();
    let mut f = Fixture::with_store(root, harness.store.clone(), false).await;
    f.backend.block_first.store(hold_backend, Ordering::SeqCst);
    let service = crate::provisioning::tests::service(&harness, f.backend.clone(), f._root.path());
    f.delivery = service.credential_delivery();
    harness.state = Arc::new(crate::AppState::with_provisioning(
        harness.manager.clone(),
        harness.store.clone(),
        service,
    ));
    *gate.service.lock().unwrap() = Some(harness.state.tensorlake.clone());
    f.admit().await;
    harness.fleet.edit(f.row.id, |_| {});
    harness.manager.sync_registry().await.unwrap();
    (harness, f, gate)
}

/// Exercise authentication, response decoding and host projection together;
/// no fixture-only route bypasses the save handler or connection actor.
fn request(method: &str, path: &str, body: String) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap()
}

/// Check the whole save response for both credentials before decoding.
/// Unknown fields carrying a secret could otherwise disappear in serde.
async fn replace_route(harness: &Harness, token: &str) -> SavedCredential {
    let response = harness
        .router()
        .oneshot(request(
            "PUT",
            "/api/credentials/work",
            serde_json::to_string(&SaveCredential {
                secret: Some(token.into()),
            })
            .unwrap(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    let text = std::str::from_utf8(&bytes).unwrap();
    assert!(!text.contains(token) && !text.contains(FIRST));
    serde_json::from_slice(&bytes).unwrap()
}

/// A save includes a connection whose real hook has read revision one but has
/// not published Connected yet. Failed subsequent pushes remain successful
/// saves, with a routable host and a matching sanitized host warning.
#[farhelm_testtrace::test]
async fn route_replacement_covers_the_hook_publication_gap_and_reports_failures() {
    let (harness, f, gate) = actor_fixture(true, false).await;
    tokio::time::timeout(Duration::from_secs(5), gate.entered.notified())
        .await
        .unwrap();
    assert!(f.claude().await.contains(FIRST));
    assert!(!matches!(
        harness.manager.state(f.row.id),
        Some(HostState::Connected { .. })
    ));
    assert!(harness.manager.status(f.row.id).unwrap().client.is_none());
    let ack = replace_route(&harness, SECOND).await;
    assert_eq!(ack.credential.revision, 2);
    assert!(ack.delivery_failures.is_empty());
    assert!(f.claude().await.contains(SECOND));
    assert!(harness.manager.status(f.row.id).unwrap().client.is_none());
    gate.release.notify_one();
    harness
        .await_state(f.row.id, |state| {
            matches!(state, HostState::Connected { .. })
        })
        .await;
    assert!(harness.manager.status(f.row.id).unwrap().client.is_some());
    *f.backend.fail.lock().unwrap() = Some("wrote-agent-credentials".into());
    let ack = replace_route(&harness, "fictional-third-token").await;
    assert_eq!(ack.credential.revision, 3);
    assert_eq!(ack.delivery_failures.len(), 1);
    assert_eq!(
        ack.delivery_failures[0].reason,
        "could not install the managed launch credentials"
    );
    assert_eq!(f.store.credentials().await.unwrap()[0].revision, 3);
    assert!(harness.manager.status(f.row.id).unwrap().client.is_some());
    let response = harness
        .router()
        .oneshot(request("GET", "/api/hosts", String::new()))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    let hosts: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let host = hosts["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|host| host["id"].as_i64() == Some(f.row.id))
        .unwrap();
    assert!(host.get("tensorlake").is_none());
    assert!(host["environment"].is_object());
    assert!(host["environment"].get("credential_warning").is_none());
    assert_eq!(
        host["credential_warning"],
        "could not install the managed launch credentials"
    );
    assert!(
        !std::str::from_utf8(&bytes)
            .unwrap()
            .contains("host said no")
    );
    *f.backend.fail.lock().unwrap() = None;
    assert!(
        replace_route(&harness, "fictional-fourth-token")
            .await
            .delivery_failures
            .is_empty()
    );
    assert_eq!(f.delivery.warning(f.row.id), None);

    // An accepted replacement owns its push even if the HTTP caller vanishes.
    f.backend.block_first.store(true, Ordering::SeqCst);
    let mut saving = Box::pin(
        harness.router().oneshot(request(
            "PUT",
            "/api/credentials/work",
            serde_json::to_string(&SaveCredential {
                secret: Some("fictional-disconnected-caller-token".into()),
            })
            .unwrap(),
        )),
    );
    tokio::select! {
        _ = f.backend.entered.notified() => {},
        result = &mut saving => panic!("save returned before its held push: {:?}", result.map(|response| response.status())),
    }
    drop(saving);
    f.backend.release.notify_one();
    let entry = f.delivery.entry(&f.row);
    let _settled = tokio::time::timeout(Duration::from_secs(5), entry.serial.clone().lock_owned())
        .await
        .unwrap();
    assert!(
        f.claude()
            .await
            .contains("fictional-disconnected-caller-token")
    );
    assert_eq!(f.store.credentials().await.unwrap()[0].revision, 5);
}

/// The reply bound is on the real save route, not only on the delivery: the
/// route is what the GUI's one-at-a-time channel waits on. Specified: against
/// a connected host whose delivery is held at its host lock, with the clock
/// paused, `PUT /api/credentials/{name}` answers 200 once `HOST_REPLY_BOUND`
/// has passed and before the SSH budget would have, acknowledging the new
/// revision and naming the host as not delivered because it did not answer
/// in time. The held delivery then completes after the reply.
#[farhelm_testtrace::test]
async fn the_save_route_answers_at_the_reply_bound_while_a_host_is_held() {
    let (harness, f, _gate) = actor_fixture(false, false).await;
    harness
        .await_state(f.row.id, |state| {
            matches!(state, HostState::Connected { .. })
        })
        .await;
    let entry = f.delivery.entry(&f.row);
    assert!(f.claude().await.contains(FIRST));
    assert_eq!(entry.active.borrow().count, 1);
    let held = entry.serial.clone().lock_owned().await;
    tokio::time::pause();
    let started = Instant::now();
    let ack = replace_route(&harness, SECOND).await;
    let waited = started.elapsed();
    assert!(
        waited >= crate::sessions::HOST_REPLY_BOUND && waited < COMMAND_TIMEOUT,
        "the save answered after {waited:?}"
    );
    assert_eq!(ack.credential.revision, 2);
    assert_eq!(
        ack.delivery_failures,
        vec![DeliveryFailure {
            host: "fixture host".into(),
            reason: still_delivering(),
        }]
    );
    drop(held);
    let _settled = entry.serial.clone().lock_owned().await;
    assert!(f.claude().await.contains(SECOND));
}

/// The bug this pins (R-SD8RV: a host's alias replaces its destination everywhere but host
/// details): a delivery failure named its host from the row its connection registered with,
/// and an alias edit renames a connected host without reconnecting it, so the save's report
/// kept naming the host as it was until it reconnected. Specified: on the real save route
/// and actor, a failing replacement names the host by its alias; after `POST
/// /api/hosts/{id}/alias` renames it, with the same connection still up, the next failing
/// replacement names it by the new alias. This is an environment host renamed from one
/// alias to another; the ordinary SSH case, a host given its first alias, is
/// `a_failed_replacement_names_an_ssh_host_by_the_alias_it_was_just_given` in `hosts.rs`.
#[farhelm_testtrace::test]
async fn a_failed_replacement_names_a_host_by_the_alias_it_was_just_given() {
    let (harness, f, _gate) = actor_fixture(false, false).await;
    harness
        .await_state(f.row.id, |state| {
            matches!(state, HostState::Connected { .. })
        })
        .await;
    *f.backend.fail.lock().unwrap() = Some("wrote-agent-credentials".into());
    let before = replace_route(&harness, SECOND).await;
    assert_eq!(
        before
            .delivery_failures
            .iter()
            .map(|failure| failure.host.as_str())
            .collect::<Vec<_>>(),
        ["fixture host"],
        "premise: the failure names the host by its first alias"
    );
    let connection = harness.manager.status(f.row.id).unwrap().incarnation;

    let response = harness
        .router()
        .oneshot(request(
            "POST",
            &format!("/api/hosts/{}/alias", f.row.id),
            serde_json::json!({ "alias": "Renamed box" }).to_string(),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        harness.manager.status(f.row.id).unwrap().incarnation,
        connection,
        "premise: the rename kept the connection the delivery registered"
    );

    let after = replace_route(&harness, "fictional-third-token").await;
    assert_eq!(
        after
            .delivery_failures
            .iter()
            .map(|failure| failure.host.as_str())
            .collect::<Vec<_>>(),
        ["Renamed box"]
    );
}

/// Parking an actual connection actor cancels its acquisition before replying.
/// Releasing the old backend gate cannot restart file delivery after the hold.
#[farhelm_testtrace::test]
async fn actor_hold_cancels_the_real_hook_before_acknowledging_parking() {
    let (harness, f, _gate) = actor_fixture(false, true).await;
    tokio::time::timeout(Duration::from_secs(5), f.backend.entered.notified())
        .await
        .unwrap();
    assert_eq!(f.delivery.entry(&f.row).active.borrow().count, 1);
    assert!(harness.manager.status(f.row.id).unwrap().client.is_none());
    let shown = harness.manager.state(f.row.id).unwrap();
    assert!(harness.manager.hold_connection(f.row.id, shown).await);
    assert_eq!(f.delivery.entry(&f.row).active.borrow().count, 0);
    let before = f.operations();
    f.backend.release.notify_one();
    assert_eq!(f.operations(), before);
    assert!(!f.claude_path().exists());
    harness.manager.release_hold(f.row.id, true);
    harness
        .await_state(f.row.id, |state| {
            matches!(state, HostState::Connected { .. })
        })
        .await;
    assert!(f.claude().await.contains(FIRST));
    assert_eq!(f.delivery.entry(&f.row).active.borrow().count, 1);
    let before = f.operations();
    let previous_dials = harness.fleet.dials(f.row.id);
    harness.fleet.kill_connection(f.row.id);
    // Connecting can begin and end between state polls. A new dial followed
    // by Connected proves a replacement without requiring that transient view.
    harness
        .await_state(f.row.id, |state| {
            harness.fleet.dials(f.row.id) > previous_dials
                && matches!(state, HostState::Connected { .. })
        })
        .await;
    assert_eq!(f.operations(), before);
}

// ---------------------------------------------------------------------------
// Ordinary SSH hosts: delivery over the supervisor connection
// ---------------------------------------------------------------------------

/// What [`StandInSupervisor`] answers each `SyncCredentialFile` with.
#[derive(Clone, Copy, Debug)]
enum Answer {
    /// The file is in place (or gone), as the real handler answers.
    Synced,
    /// A typed refusal, as the real handler gives for content it rejects.
    Refused,
    /// A hostile or noisy supervisor can send any text as a refusal.
    Diagnostic(&'static str, usize),
    /// No answer at all, as from a supervisor that is stuck. The request is
    /// still recorded, and the files are left as they were.
    Silent,
    /// The request is applied to the files but never answered, as the real
    /// handler's work goes on after the helm has given up on its reply
    /// (R-4FXJF): the file changes, and the helm never hears that it did.
    AppliedUnanswered,
    /// `CredentialFileBehind` with this `tried` order for every request,
    /// whatever its order, as from a supervisor to which some other helm
    /// keeps delivering above this one. The files are left as they were.
    Behind(u64),
    /// `CredentialFileReplaced`, as the real handler answers a request from a
    /// connection that a later-admitted connection's delivery has fenced out
    /// (R-4FXJF). The files are left as they were.
    Replaced,
}

/// One `SyncCredentialFile` as the stand-in supervisor saw it: the slot and
/// the content in the clear (`None` asks for the file's removal).
type FileSync = (CredentialFileSlot, Option<String>);

/// The supervisor end of an ordinary SSH host's connection, standing in for
/// the real credential file handler (whose own tests live with the
/// supervisor). It records every `SyncCredentialFile` it receives, with the
/// content in the clear so a test can compare bytes, before answering; any
/// other request is recorded separately so a test can prove delivery asked
/// for nothing else.
///
/// It also keeps the files a synced request leaves in its state directory
/// (`files`), which a test can seed to stand for files an earlier entry or
/// another helm delivered. A refused request leaves them as they were.
struct StandInSupervisor {
    client: Arc<SupervisorClient>,
    requests: Arc<Mutex<Vec<FileSync>>>,
    /// The order each file request carried, in the order they were read;
    /// never reset by [`Self::take`].
    orders: Arc<Mutex<Vec<(CredentialFileSlot, u64)>>>,
    others: Arc<Mutex<Vec<String>>>,
    answer: Arc<Mutex<Answer>>,
    files: Arc<Mutex<Vec<FileSync>>>,
    /// How many file requests the peer has read since it started, never
    /// reset by [`Self::take`]: the readiness oracle for a request whose
    /// sender does not wait for its answer.
    read: watch::Receiver<usize>,
    /// While `true`, the peer holds the answer to each file request it reads
    /// (the answer chosen when it read it) until this turns `false`, reading
    /// nothing else meanwhile ([`Self::hold`]).
    held: watch::Sender<bool>,
}

impl StandInSupervisor {
    /// A connected client whose peer answers [`Answer::Synced`] until told
    /// otherwise. The peer task ends when the client's connection closes.
    async fn start() -> Self {
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        let (client_side, peer_side) = tokio::io::duplex(4 * 1024 * 1024);
        let requests = Arc::new(Mutex::new(Vec::new()));
        let orders = Arc::new(Mutex::new(Vec::new()));
        let others = Arc::new(Mutex::new(Vec::new()));
        let answer = Arc::new(Mutex::new(Answer::Synced));
        let files = Arc::new(Mutex::new(Vec::<FileSync>::new()));
        let (read_tx, read) = watch::channel(0);
        let held = watch::channel(false).0;
        tokio::spawn({
            let (requests, orders, others, answer, files) = (
                Arc::clone(&requests),
                Arc::clone(&orders),
                Arc::clone(&others),
                Arc::clone(&answer),
                Arc::clone(&files),
            );
            let mut release = held.subscribe();
            async move {
                let (r, w) = tokio::io::split(peer_side);
                let (mut reader, mut writer) = (FrameReader::new(r), FrameWriter::new(w));
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                while let Ok(Some(frame)) = reader.read_frame().await {
                    let Ok(message) = parse_control(&frame) else {
                        continue;
                    };
                    let ControlMsg::SyncCredentialFile {
                        req_id,
                        slot,
                        order,
                        content,
                    } = message
                    else {
                        others.lock().unwrap().push(format!("{message:?}"));
                        continue;
                    };
                    let content = content.map(|content| content.0);
                    requests.lock().unwrap().push((slot, content.clone()));
                    orders.lock().unwrap().push((slot, order));
                    // Once await_read returns, a test can change the next
                    // reply without changing the one already on hold.
                    let answer = *answer.lock().unwrap();
                    read_tx.send_modify(|count| *count += 1);
                    if matches!(answer, Answer::Synced | Answer::AppliedUnanswered) {
                        let mut files = files.lock().unwrap();
                        files.retain(|(held, _)| *held != slot);
                        files.push((slot, content));
                    }
                    let reply = match answer {
                        Answer::Synced => ControlMsg::CredentialFileSynced { req_id },
                        Answer::Refused => ControlMsg::Error {
                            create_unaccepted: false,
                            lasting_refusal: false,
                            req_id,
                            kind: farhelm_proto::ErrorKind::InvalidRequest,
                            message: "fixture refusal".into(),
                        },
                        Answer::Diagnostic(text, copies) => ControlMsg::Error {
                            create_unaccepted: false,
                            lasting_refusal: false,
                            req_id,
                            kind: farhelm_proto::ErrorKind::Internal,
                            message: text.repeat(copies),
                        },
                        Answer::Behind(tried) => ControlMsg::CredentialFileBehind { req_id, tried },
                        Answer::Replaced => ControlMsg::CredentialFileReplaced { req_id },
                        Answer::Silent | Answer::AppliedUnanswered => continue,
                    };
                    if release.wait_for(|held| !*held).await.is_err() {
                        return;
                    }
                    if writer.write_control(&reply).await.is_err() {
                        return;
                    }
                }
            }
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        Self {
            client,
            requests,
            orders,
            others,
            answer,
            files,
            read,
            held,
        }
    }

    /// Wait, bounded, until the peer has read `total` file requests since it
    /// started.
    async fn await_read(&self, total: usize) {
        let mut read = self.read.clone();
        tokio::time::timeout(
            Duration::from_secs(10),
            read.wait_for(|count| *count >= total),
        )
        .await
        .expect("the stand-in supervisor should read the requests already sent")
        .expect("the stand-in supervisor is still running");
    }

    /// The file requests received since the last call, oldest first.
    fn take(&self) -> Vec<FileSync> {
        std::mem::take(&mut *self.requests.lock().unwrap())
    }

    /// Put `content` in `slot` as if something other than this test's
    /// delivery had written it there.
    fn seed(&self, slot: CredentialFileSlot, content: &str) {
        let mut files = self.files.lock().unwrap();
        files.retain(|(held, _)| *held != slot);
        files.push((slot, Some(content.into())));
    }

    /// The content `slot` holds now, or `None` when no file is there.
    fn file(&self, slot: CredentialFileSlot) -> Option<String> {
        self.files
            .lock()
            .unwrap()
            .iter()
            .find(|(held, _)| *held == slot)
            .and_then(|(_, content)| content.clone())
    }

    fn answer(&self, answer: Answer) {
        *self.answer.lock().unwrap() = answer;
    }

    /// Hold (`true`) or release (`false`) the peer's answers, so a test can
    /// change what the helm sees around a request after the peer has read it
    /// and before the helm hears back.
    fn hold(&self, held: bool) {
        self.held.send_replace(held);
    }
}

/// An ordinary SSH host with a real store and catalog, a delivery service
/// whose provisioning backend is the recording fake (so any provisioning work
/// at all shows in its operations), and a stand-in supervisor connection.
struct SshFixture {
    _root: tempfile::TempDir,
    store: HelmStore,
    row: HostRow,
    backend: Arc<FakeBackend>,
    delivery: Arc<CredentialDelivery>,
    events: Arc<FleetEvents>,
    supervisor: StandInSupervisor,
}

impl SshFixture {
    /// The catalog holds endpoint token `work` (value [`FIRST`]) and GitHub
    /// token `git-work`; the host selects nothing yet.
    async fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&root.path().join("helm.db")).await.unwrap();
        for (name, kind, secret) in [
            ("work", CredentialKind::EndpointToken, FIRST),
            (
                "git-work",
                CredentialKind::GithubToken,
                "fictional-github-first",
            ),
        ] {
            store
                .create_credential(CreateCredential {
                    name: name.into(),
                    kind,
                    secret: secret.into(),
                })
                .await
                .unwrap();
        }
        let id = store
            .add_ssh_host("user@build.example", None, None)
            .await
            .unwrap();
        let row = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == id)
            .unwrap();
        assert_eq!(
            row.kind.credential_source(),
            Some(CredentialSource::Host),
            "premise: an ordinary SSH host takes its own choices"
        );
        let backend = FakeBackend::absent(root.path().join("home"));
        let delivery = CredentialDelivery::new(store.clone(), backend.clone());
        Self {
            _root: root,
            store,
            row,
            backend,
            delivery,
            events: Arc::new(FleetEvents::new()),
            supervisor: StandInSupervisor::start().await,
        }
    }

    /// Replace the delivery service with a new one on the same store, which
    /// is all a restarted helm has to go by. The supervisor and its files
    /// keep running, as they do across a real helm restart.
    fn restart(&mut self) {
        self.delivery = CredentialDelivery::new(self.store.clone(), self.backend.clone());
    }

    /// The raw delivery record of the store's local row.
    async fn local_record(&self, local: &HostRow) -> Option<String> {
        let id = local.id;
        self.store
            .conn()
            .call("read the local record", move |conn| {
                Ok(conn.query_row(
                    "SELECT tensorlake_credential_delivery FROM hosts WHERE id = ?1",
                    [id],
                    |row| row.get(0),
                )?)
            })
            .await
            .unwrap()
    }

    /// Store `json` as the local row's delivery record, valid or not.
    async fn set_local_record(&self, local: &HostRow, json: Option<&'static str>) {
        let id = local.id;
        self.store
            .conn()
            .call("write the local record", move |conn| {
                conn.execute(
                    "UPDATE hosts SET tensorlake_credential_delivery = ?1 WHERE id = ?2",
                    params![json, id],
                )?;
                Ok(())
            })
            .await
            .unwrap();
        assert_eq!(self.local_record(local).await.as_deref(), json, "premise");
    }

    /// Commit against the identity seen at setup, leaving the connection's
    /// selection snapshot alone. Use [`Self::save`] to update both as the
    /// host route does before delivery. When selected, Claude and Codex use
    /// API endpoints with token `work` and GitHub uses `git-work`.
    async fn choose(&self, claude: Option<&str>, codex: bool, github: bool) {
        self.store
            .save_host_credentials(
                self.row.id,
                Self::choices(claude, codex, github),
                self.row.host_identity.clone(),
            )
            .await
            .unwrap();
    }

    /// Commit the host's choices and make them the connection's selection
    /// snapshot, as the host credentials route does under the host write lock
    /// before it starts the save's delivery pass (which this leaves to the
    /// test). Arguments as for [`Self::choose`].
    async fn save(&self, claude: Option<&str>, codex: bool, github: bool) {
        self.choose(claude, codex, github).await;
        self.delivery
            .record_saved_choices(self.row.id, Self::choices(claude, codex, github).into());
    }

    /// The stored form of the choices [`Self::choose`] describes.
    fn choices(
        claude: Option<&str>,
        codex: bool,
        github: bool,
    ) -> crate::credentials::StoredHostCredentials {
        let endpoint = |base_url: &str| StoredEndpoint {
            base_url: base_url.into(),
            token_credential: Some("work".into()),
        };
        crate::credentials::StoredHostCredentials {
            claude: claude.map(endpoint),
            codex: codex.then(|| endpoint("https://codex.example/v1")),
            github_token_credential: github.then(|| "git-work".into()),
        }
    }

    /// Run the connected hook as the manager does for this host.
    async fn connect(&self) -> ConnectionLease {
        self.delivery
            .connect_supervisor(&self.row, Arc::clone(&self.supervisor.client), &self.events)
            .await
            .expect("an ordinary SSH host holds a lease while connected")
    }

    /// The fixture commits through the store directly. Recover the choices
    /// the route would have at commit, before starting the delivery pass
    /// that has to check them against any intervening save.
    async fn push_host(&self) -> HostCredentialDelivery {
        let expected = self.delivery.read_bindings(&self.row).await.unwrap();
        self.delivery
            .push_host(
                self.row.id,
                expected,
                Instant::now() + crate::sessions::HOST_REPLY_BOUND,
                &self.events,
            )
            .await
    }

    /// Capture the selection before returning control to a test that can
    /// commit another one, end the connection or pause the clock.
    async fn spawn_push_host(&self) -> tokio::task::JoinHandle<HostCredentialDelivery> {
        let expected = self.delivery.read_bindings(&self.row).await.unwrap();
        tokio::spawn(self.delivery.push_host(
            self.row.id,
            expected,
            Instant::now() + crate::sessions::HOST_REPLY_BOUND,
            &self.events,
        ))
    }

    /// Every provisioning operation, including reads: none may happen here.
    fn operations(&self) -> Vec<String> {
        self.backend.operations.lock().unwrap().clone()
    }

    /// Wait until the host's published warning is `expected`, failing after
    /// two minutes.
    ///
    /// Woken by the host feed's bump, which every change of the published
    /// warning makes, so nothing polls. The bound is long so it also covers a
    /// delivery pass running out its whole command timeout under a paused
    /// clock, where that wait is virtual and costs nothing; in real time it
    /// is reached only by a test that is already failing.
    async fn await_warning(&self, expected: Option<&str>) {
        let mut bumps = self.events.subscribe();
        tokio::time::timeout(Duration::from_secs(120), async {
            // Checked before each wait, after subscribing, so a bump between
            // the check and the wait still wakes it.
            while self.delivery.warning(self.row.id).as_deref() != expected {
                bumps.changed().await.expect("the fixture holds the feed");
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!(
                "the host's warning should become {expected:?}, but is {:?}",
                self.delivery.warning(self.row.id)
            )
        });
    }

    /// Whether the host's delivery entry still holds a supervisor client.
    fn holds_client(&self) -> bool {
        self.delivery
            .entries
            .lock()
            .unwrap()
            .get(&self.row.id)
            .is_some_and(|entry| entry.live.lock().unwrap().supervisor().is_some())
    }
}

/// The launch credentials an ordinary SSH host receives for Claude Code at
/// `claude_url` and Codex at the fixture's Codex endpoint, both with `token`:
/// the same document an environment host's file holds.
fn both_agents(claude_url: &str, token: &str) -> serde_json::Value {
    serde_json::json!({
        "env": {
            "ANTHROPIC_BASE_URL": claude_url,
            "ANTHROPIC_AUTH_TOKEN": token,
            (CODEX_ENDPOINT_TOKEN_ENV): token,
        },
        "codex_endpoint": { "base_url": "https://codex.example/v1", "has_token": true },
    })
}

/// Both transports replace the whole file, including the unchanged Codex token.
fn tokenless_claude_document(url: &str) -> serde_json::Value {
    let mut expected = both_agents(url, FIRST);
    expected["env"]["ANTHROPIC_AUTH_TOKEN"] = "farhelm-tokenless".into();
    expected
}

/// Unlike the subscription cleanup, the tokenless upgrade must reach ordinary
/// SSH hosts too. The shared file gets the placeholder and keeps Codex's
/// bearer. Schema 119 also sends the unchanged GitHub token once.
///
/// Schema 119 alone would trigger both requests. The store test
/// `schema_111_invalidates_only_explicitly_tokenless_claude_stamps`
/// checks the write at 111 before the later migration can mask it.
#[farhelm_testtrace::test]
async fn schema_111_refreshes_tokenless_claude_on_ssh_hosts_once() {
    let mut f = SshFixture::new().await;
    let url = "https://tokenless.example";
    let mut choices = SshFixture::choices(Some(url), true, true);
    choices.claude.as_mut().unwrap().token_credential = None;
    assert!(
        f.store
            .save_host_credentials(f.row.id, choices, f.row.host_identity.clone())
            .await
            .unwrap()
    );
    drop(f.connect().await);
    assert_eq!(f.supervisor.take().len(), 2);
    model_empty_claude_token(&f.store, &f.delivery, &f.row, url).await;

    drop((f.store, f.delivery));
    f.store = HelmStore::open(&f._root.path().join("helm.db"))
        .await
        .unwrap();
    f.delivery = CredentialDelivery::new(f.store.clone(), f.backend.clone());
    assert_eq!(
        f.delivery
            .read_record(&f.row)
            .await
            .unwrap()
            .claude_environment,
        None
    );
    drop(f.connect().await);
    let requests = f.supervisor.take();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].0, CredentialFileSlot::AgentCredentials);
    assert_eq!(
        agent_document(requests[0].1.as_ref()),
        tokenless_claude_document(url)
    );
    assert_eq!(requests[1].0, CredentialFileSlot::GithubToken);
    assert_eq!(requests[1].1.as_deref(), Some("fictional-github-first"));
    drop(f.connect().await);
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert!(f.supervisor.take().is_empty());
    assert!(f.operations().is_empty());
}

/// A settled record can hide a leftover temporary copy. After the upgrade
/// the next ordinary connection must send both files again, even when that
/// means two removals. A failed cleanup retries on reconnect. Once both
/// succeed the host should see nothing more (R-42X20, R-FZTH7).
#[farhelm_testtrace::test]
async fn schema_119_reconciles_both_ssh_files_once_and_retries_failed_cleanup() {
    use CredentialFileSlot::{AgentCredentials, GithubToken};

    for configured in [true, false] {
        let mut f = SshFixture::new().await;
        let url = "https://first.example/v1";
        if configured {
            f.choose(Some(url), true, true).await;
        }
        drop(f.connect().await);
        let expected = f.supervisor.take();
        if configured {
            assert_eq!(expected.len(), 2);
            assert_eq!(expected[0].0, AgentCredentials);
            assert_eq!(
                agent_document(expected[0].1.as_ref()),
                both_agents(url, FIRST)
            );
            assert_eq!(expected[1].0, GithubToken);
            assert_eq!(expected[1].1.as_deref(), Some("fictional-github-first"));
        } else {
            assert_eq!(expected, [(AgentCredentials, None), (GithubToken, None)]);
        }
        drop(f.connect().await);
        assert_eq!(f.delivery.warning(f.row.id), None);
        assert!(f.supervisor.take().is_empty(), "premise: already settled");

        f.store
            .conn()
            .call("model an SSH host before the one-time check", |conn| {
                conn.execute_batch("PRAGMA user_version = 118;")?;
                Ok(())
            })
            .await
            .unwrap();
        drop((f.store, f.delivery));
        f.store = HelmStore::open(&f._root.path().join("helm.db"))
            .await
            .unwrap();
        f.delivery = CredentialDelivery::new(f.store.clone(), f.backend.clone());

        if configured {
            // The supervisor gives the same I/O reply for a failed cleanup
            // as for a failed install. Neither settles the slot (R-4FXJF).
            f.supervisor
                .answer(Answer::Diagnostic("permission denied", 1));
            drop(f.connect().await);
            assert_eq!(f.supervisor.take(), expected);
            assert!(
                f.delivery
                    .warning(f.row.id)
                    .unwrap()
                    .contains("permission denied")
            );
            f.supervisor.answer(Answer::Synced);
        }
        drop(f.connect().await);
        assert_eq!(f.supervisor.take(), expected);
        assert_eq!(f.delivery.warning(f.row.id), None);
        drop(f.connect().await);
        assert!(f.supervisor.take().is_empty());
        assert_eq!(f.delivery.warning(f.row.id), None);
        assert!(f.operations().is_empty());
        assert!(f.supervisor.others.lock().unwrap().is_empty());
    }
}

/// Decode a delivered launch credentials file.
fn agent_document(content: Option<&String>) -> serde_json::Value {
    serde_json::from_str(content.expect("the file has content")).unwrap()
}

/// Why it matters: on an ordinary SSH host everything outside Farhelm's own
/// state belongs to its user, so delivery must stay inside the two private
/// files and must not reach for the second SSH session the provisioning path
/// opens (which an interactively signed-in or one-session host cannot give).
///
/// Specified: connecting a host that selects Claude Code and Codex endpoints
/// and a GitHub token sends exactly two `SyncCredentialFile` requests over
/// the connection, the launch credentials (the same document an environment
/// host's file holds) and then the token, and nothing else; the provisioning
/// backend sees no operation at all (no settings read, no first-run seed, no
/// `gh auth setup-git`). The record stamps both legacy settings as cleared,
/// leaves Claude's first-run seed unmarked, and an unchanged reconnect sends
/// nothing.
#[farhelm_testtrace::test]
async fn ssh_hosts_receive_only_their_two_state_files_over_the_connection() {
    let f = SshFixture::new().await;
    f.choose(Some("https://first.example/v1"), true, true).await;

    let lease = f.connect().await;
    let requests = f.supervisor.take();
    assert_eq!(
        requests.iter().map(|(slot, _)| *slot).collect::<Vec<_>>(),
        [
            CredentialFileSlot::AgentCredentials,
            CredentialFileSlot::GithubToken
        ]
    );
    assert_eq!(
        agent_document(requests[0].1.as_ref()),
        both_agents("https://first.example/v1", FIRST)
    );
    assert_eq!(requests[1].1.as_deref(), Some("fictional-github-first"));
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert_eq!(f.operations(), Vec::<String>::new());
    assert_eq!(*f.supervisor.others.lock().unwrap(), Vec::<String>::new());
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert!(!record.claude_onboarding_seeded);
    assert_eq!(record.claude, Some(EndpointStamp::Cleared));
    assert_eq!(record.codex, Some(EndpointStamp::Cleared));
    assert!(matches!(record.github, Some(GithubStamp::Token { .. })));

    drop(lease);
    let _lease = f.connect().await;
    assert_eq!(
        f.supervisor.take(),
        Vec::new(),
        "unchanged stamps send nothing"
    );
    assert_eq!(f.operations(), Vec::<String>::new());
}

/// Wait until `done` holds, checking every 10 ms, and fail naming
/// `premise` if it still does not hold after five seconds.
///
/// For progress with no signal the test can subscribe to, such as a new
/// attempt waiting on the host's delivery lock. A published
/// warning has one, the host feed's bump; wait for it with
/// [`SshFixture::await_warning`] instead.
///
/// Call this with the clock running: the interval and the bound are meant as
/// wall-clock time. Under a paused clock tokio jumps virtual time to the next
/// timer whenever the runtime has no other work (it holds off only while a
/// `spawn_blocking` task, such as a store call, is outstanding), so the bound
/// would measure that virtual time rather than how long the test waited.
async fn wait_until(premise: &str, mut done: impl FnMut() -> bool) {
    tokio::time::timeout(Duration::from_secs(5), async {
        while !done() {
            // sleep-ok: polling interval for progress with no change signal, bounded by the timeout above.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("timed out waiting until {premise}"));
}

/// Why it matters: a NULL delivery record only says this helm never
/// reconciled the host, so the first connect has to establish the state
/// directory's contents rather than assume it is empty; after that, an
/// unconfigured host (the common case) must cost nothing per connect. The
/// user's first save must still reach it at once, which only works if the
/// connection registered.
///
/// Specified: connecting a host with no choices and no delivery record sends
/// exactly two requests, removing the launch credentials and then the GitHub
/// token, and records both legacy settings and all three state-file stamps
/// as settled. A reconnect sends nothing and does no provisioning work. A
/// save made while connected is delivered by `push_host` as the token alone
/// (the launch credentials are already stamped removed), and clearing every
/// choice removes it again. Saving the same token while already settled
/// gets no new receipt and must leave this save's delivery unconfirmed.
#[farhelm_testtrace::test]
async fn an_unconfigured_ssh_hosts_first_connect_removes_both_files_once() {
    let f = SshFixture::new().await;
    let lease = f.connect().await;
    assert_eq!(
        f.supervisor.take(),
        [
            (CredentialFileSlot::AgentCredentials, None),
            (CredentialFileSlot::GithubToken, None),
        ]
    );
    assert!(f.holds_client(), "the connection is registered");
    assert_eq!(f.delivery.warning(f.row.id), None);
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(record.claude_environment, Some(EndpointStamp::Cleared));
    assert_eq!(record.codex_environment, Some(EndpointStamp::Cleared));
    assert_eq!(record.github, Some(GithubStamp::Absent));
    assert_eq!(record.claude, Some(EndpointStamp::Cleared));
    assert_eq!(record.codex, Some(EndpointStamp::Cleared));

    drop(lease);
    let lease = f.connect().await;
    assert_eq!(
        f.supervisor.take(),
        Vec::new(),
        "settled stamps send nothing"
    );

    f.choose(None, false, true).await;
    assert_eq!(f.push_host().await, Confirmed);
    assert_eq!(
        f.supervisor.take(),
        [(
            CredentialFileSlot::GithubToken,
            Some("fictional-github-first".into())
        )]
    );
    assert_eq!(f.push_host().await, Unconfirmed);
    assert_eq!(f.supervisor.take(), [], "the token was already settled");
    f.choose(None, false, false).await;
    assert_eq!(f.push_host().await, Confirmed);
    assert_eq!(
        f.supervisor.take(),
        [(CredentialFileSlot::GithubToken, None)]
    );
    drop(lease);
    assert_eq!(f.operations(), Vec::<String>::new());
}

/// Why it matters: removing a host forgets it without touching its
/// supervisor (R-NJ35R), so re-adding the same machine starts a fresh row
/// whose supervisor may still hold the token the old entry delivered. Left
/// there, the re-added host's sessions would get credentials its Host
/// settings show as None.
///
/// Specified: after a host that received a GitHub token is removed and the
/// same destination is added again, the new row's first connect, with
/// nothing chosen, removes both files, and the supervisor holds neither
/// afterwards. A launch credentials file seeded beside the token (as another
/// helm could have left) goes too.
#[farhelm_testtrace::test]
async fn a_re_added_ssh_hosts_first_connect_removes_files_left_from_before() {
    let f = SshFixture::new().await;
    f.choose(None, false, true).await;
    drop(f.connect().await);
    assert_eq!(
        f.supervisor
            .file(CredentialFileSlot::GithubToken)
            .as_deref(),
        Some("fictional-github-first"),
        "premise: the first entry delivered its token"
    );
    f.supervisor
        .seed(CredentialFileSlot::AgentCredentials, "{\"env\":{}}");
    f.store.remove_ssh_host(f.row.id).await.unwrap();
    let id = f
        .store
        .add_ssh_host("user@build.example", None, None)
        .await
        .unwrap();
    let row = f
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == id)
        .unwrap();
    assert_ne!(row.entry_uuid, f.row.entry_uuid, "premise: a fresh row");
    f.supervisor.take();

    let _lease = f
        .delivery
        .connect_supervisor(&row, Arc::clone(&f.supervisor.client), &f.events)
        .await
        .expect("an ordinary SSH host holds a lease while connected");
    assert_eq!(
        f.supervisor.take(),
        [
            (CredentialFileSlot::AgentCredentials, None),
            (CredentialFileSlot::GithubToken, None),
        ]
    );
    assert_eq!(
        f.supervisor.file(CredentialFileSlot::AgentCredentials),
        None
    );
    assert_eq!(f.supervisor.file(CredentialFileSlot::GithubToken), None);
    assert_eq!(f.delivery.warning(row.id), None);
}

/// Why it matters: after this helm takes a supervisor over from another
/// helm, that helm may have replaced or removed the files this one
/// delivered. Stamps that still match would make every later connect skip
/// them, leaving the host's sessions on the other helm's credentials (or
/// none) while Host settings shows this helm's choices. The supervisor
/// records its new owner before it answers, so the helm can exit with the
/// take-over done and nothing but its database to remember the cleanup by.
///
/// Specified: with stamps matching unchanged choices (a reconnect sends
/// nothing, premise), preparing a take-over of the ordinary SSH host sends
/// nothing, clears only Claude's launch stamp and the GitHub token's,
/// keeps Codex's and the legacy settings stamps, and leaves a record that still
/// decodes. A new delivery service on the same store, standing for a helm
/// that stopped right after the hello and started again, then sends both
/// files with this helm's content on its first connect.
/// `forget_delivered_files` refuses the local host, which has no managed
/// credentials, with fixed text.
#[farhelm_testtrace::test]
async fn a_prepared_take_over_resends_both_files_even_after_a_restart() {
    let mut f = SshFixture::new().await;
    f.choose(Some("https://first.example/v1"), true, true).await;
    drop(f.connect().await);
    assert_eq!(f.supervisor.take().len(), 2, "premise: both were delivered");
    // What another helm owning the supervisor meanwhile could leave there.
    f.supervisor
        .seed(CredentialFileSlot::AgentCredentials, "{\"env\":{}}");
    f.supervisor.seed(
        CredentialFileSlot::GithubToken,
        "fictional-other-helm-token",
    );
    drop(f.connect().await);
    assert_eq!(
        f.supervisor.take(),
        Vec::new(),
        "premise: matching stamps alone would leave the other helm's files"
    );

    let before = f.delivery.read_record(&f.row).await.unwrap();
    assert!(before.codex_environment.is_some());
    f.delivery.prepare_take_over(&f.row).await.unwrap();
    assert_eq!(f.supervisor.take(), Vec::new());
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(record.claude_environment, None);
    assert_eq!(record.codex_environment, before.codex_environment);
    assert_eq!(record.github, None);
    assert_eq!(record.claude, Some(EndpointStamp::Cleared));
    assert_eq!(record.codex, Some(EndpointStamp::Cleared));

    f.restart();
    let _lease = f.connect().await;
    let requests = f.supervisor.take();
    assert_eq!(requests.len(), 2, "{requests:?}");
    assert_eq!(
        agent_document(requests[0].1.as_ref()),
        both_agents("https://first.example/v1", FIRST)
    );
    assert_eq!(
        f.supervisor
            .file(CredentialFileSlot::GithubToken)
            .as_deref(),
        Some("fictional-github-first")
    );
    assert_eq!(f.delivery.warning(f.row.id), None);

    let local = local_row(&f.store).await;
    let guard = Arc::clone(&f.delivery.entry(&local).serial)
        .lock_owned()
        .await;
    assert_eq!(
        f.delivery
            .forget_delivered_files(&local, guard)
            .await
            .unwrap_err(),
        "this host has no managed credentials"
    );
}

/// `requests` with the launch credentials' entries first: the take-over
/// removals run side by side, so the order they reach the wire in is not part
/// of what the tests specify.
fn by_slot(mut requests: Vec<FileSync>) -> Vec<FileSync> {
    requests.sort_by_key(|(slot, _)| *slot == CredentialFileSlot::GithubToken);
    requests
}

/// What a due take-over cleanup asks a local supervisor for, as [`by_slot`]
/// orders it.
fn both_removals() -> Vec<FileSync> {
    vec![
        (CredentialFileSlot::AgentCredentials, None),
        (CredentialFileSlot::GithubToken, None),
    ]
}

/// The local host row of the fixture's store.
async fn local_row(store: &HelmStore) -> HostRow {
    store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.kind == crate::store::HostKind::Local)
        .expect("every store has its local row")
}

/// Why it matters: this helm never delivers credential files to its local
/// host, so after it takes that supervisor over from another helm, a file
/// there can only be the other helm's delivery. Left in place, this helm's
/// local sessions would launch with credentials Host settings does not show.
/// The local host has no stamps, so only the mark in its record can carry
/// the job across a restart, and a record that got corrupted must not block
/// take-overs for good.
///
/// Specified: with no take-over prepared, a local connection sends nothing.
/// Preparing one sends nothing and replaces a malformed record. A new
/// delivery service on the same store then sends one removal per slot (in
/// either order) and nothing else, leaves neither file, and records no
/// warning. The connection after that sends nothing, and the record is empty
/// again.
#[farhelm_testtrace::test]
async fn a_prepared_local_take_over_removes_both_files_even_after_a_restart() {
    let mut f = SshFixture::new().await;
    let local = local_row(&f.store).await;
    assert_eq!(local.kind.credential_source(), None, "premise");
    f.supervisor
        .seed(CredentialFileSlot::AgentCredentials, "{\"env\":{}}");
    f.supervisor.seed(
        CredentialFileSlot::GithubToken,
        "fictional-other-helm-token",
    );
    f.set_local_record(&local, Some("{\"take_over")).await;
    f.delivery
        .clean_up_local_host(&local, &f.supervisor.client)
        .await;
    assert_eq!(f.supervisor.take(), Vec::new(), "no cleanup is due yet");

    f.delivery.prepare_take_over(&local).await.unwrap();
    assert_eq!(f.supervisor.take(), Vec::new());
    f.restart();
    f.delivery
        .clean_up_local_host(&local, &f.supervisor.client)
        .await;

    assert_eq!(by_slot(f.supervisor.take()), both_removals());
    assert_eq!(f.supervisor.others.lock().unwrap().len(), 0);
    assert_eq!(
        f.supervisor.file(CredentialFileSlot::AgentCredentials),
        None
    );
    assert_eq!(f.supervisor.file(CredentialFileSlot::GithubToken), None);
    assert_eq!(f.delivery.warning(local.id), None);

    f.delivery
        .clean_up_local_host(&local, &f.supervisor.client)
        .await;
    assert_eq!(
        f.supervisor.take(),
        Vec::new(),
        "confirmed removals settle the take-over"
    );
    assert_eq!(f.local_record(&local).await, None);
}

/// Why it matters: a removal counts only once the supervisor confirmed it
/// (R-YRX91), and take-over removals never reach host warnings, so what a
/// peer adds to a refusal must not reach the helm log either.
///
/// Specified: with both removals refused, both are still tried, exactly the
/// two fixed failures are logged without the refusal's text, no warning is
/// recorded, and the mark stays.
#[farhelm_testtrace::test]
async fn refused_local_removals_stay_due_and_omit_supervisor_diagnostics() {
    let f = SshFixture::new().await;
    let local = local_row(&f.store).await;
    f.supervisor.answer(Answer::Refused);
    f.delivery.prepare_take_over(&local).await.unwrap();
    f.delivery
        .clean_up_local_host(&local, &f.supervisor.client)
        .await;

    // A broken connection could produce the same fixed warnings without
    // the stand-in ever seeing a removal.
    assert_eq!(by_slot(f.supervisor.take()), both_removals());
    let events = crate::test_capture::current();
    let warnings =
        crate::test_capture::matching(&events, "could not remove a credential file another helm");
    assert_eq!(warnings.len(), 2);
    assert!(
        events
            .matching_events(|event| event
                .fields
                .values()
                .any(|value| value.contains("fixture refusal")))
            .unwrap()
            .is_empty()
    );
    assert_eq!(f.delivery.warning(local.id), None);
    assert!(f.delivery.local_cleanup_due(&local).await.unwrap());
}

/// Identity adoption must leave the local host's cleanup mark intact. The
/// previous owner's files can still be there even when the install changed.
#[farhelm_testtrace::test]
async fn forgetting_stamps_keeps_the_local_cleanup_mark() {
    let f = SshFixture::new().await;
    let local = local_row(&f.store).await;
    f.delivery.prepare_take_over(&local).await.unwrap();
    let id = local.id;
    f.store
        .conn()
        .call("forget stamps", move |conn| {
            let sql = format!(
                "UPDATE hosts SET tensorlake_credential_delivery = {} WHERE id = ?1",
                crate::store::FORGET_STATE_FILE_STAMPS_SQL
            );
            assert_eq!(conn.execute(&sql, [id])?, 1);
            Ok(())
        })
        .await
        .unwrap();
    assert!(f.delivery.local_cleanup_due(&local).await.unwrap());
}

/// Preserve actionable filesystem failures, but a peer must not use
/// refusal text to return a credential or inject more lines into a warning.
#[farhelm_testtrace::test]
async fn supervisor_refusals_are_bounded_escaped_and_checked_for_echoes() {
    let f = SshFixture::new().await;
    let slot = CredentialFileSlot::GithubToken;
    let sync = || {
        f.delivery.sync_over_connection(
            f.row.id,
            &f.supervisor.client,
            slot,
            Some(SecretText("fixture-token".into())),
            "failed",
        )
    };
    f.supervisor
        .answer(Answer::Diagnostic("permission denied\n\u{202e}", 200));
    let Err(StepError::Failed(reason)) = sync().await else {
        panic!("expected refusal")
    };
    assert!(
        reason.contains("permission denied")
            && reason.ends_with("(truncated)")
            && !reason
                .chars()
                .any(farhelm_proto::text::is_presentation_unsafe)
    );
    f.supervisor
        .answer(Answer::Diagnostic("peer echoed fixture-token", 1));
    let Err(StepError::Failed(reason)) = sync().await else {
        panic!("expected refusal")
    };
    assert_eq!(reason, "failed");
    let Err(StepError::Failed(reason)) = f
        .delivery
        .sync_over_connection(
            f.row.id,
            &f.supervisor.client,
            CredentialFileSlot::AgentCredentials,
            Some(SecretText(
                "{\"env\":{\"ANTHROPIC_AUTH_TOKEN\":\"fixture-token\"}}".into(),
            )),
            "failed",
        )
        .await
    else {
        panic!("expected refusal")
    };
    assert_eq!(reason, "failed");
}

/// Why it matters: the local host's removals run on the connect path before
/// the host can show connected (R-VFXDK), so a supervisor that never answers
/// must not hold the connection there, and one unanswered removal must not
/// keep the other from being tried.
///
/// Premise: the service's command timeout is shortened to keep the test
/// fast; the outer bound is far longer, so only the service's own bound can
/// end the wait in time. Specified: with the supervisor answering nothing,
/// the step tries both removals and returns within one command timeout for
/// the pair (measured on the paused clock, where two timeouts one after the
/// other would take twice as long), the files stay and the cleanup stays
/// due. A later connection to a supervisor that answers removes both and
/// settles it.
#[farhelm_testtrace::test]
async fn unanswered_local_removals_give_up_together_and_stay_due() {
    const OUTER: Duration = Duration::from_secs(60);
    let mut f = SshFixture::new().await;
    Arc::get_mut(&mut f.delivery)
        .expect("premise: the fixture holds the only reference to its service")
        .budget = Duration::from_millis(200);
    let local = local_row(&f.store).await;
    f.supervisor.seed(
        CredentialFileSlot::GithubToken,
        "fictional-other-helm-token",
    );
    f.supervisor.answer(Answer::Silent);
    f.delivery.prepare_take_over(&local).await.unwrap();
    let read_before = *f.supervisor.read.borrow();
    // Tokio does not advance a paused clock while a store call runs on the
    // blocking pool, so only the unanswered removals use up virtual time.
    tokio::time::pause();
    let started = Instant::now();
    tokio::time::timeout(
        OUTER,
        f.delivery.clean_up_local_host(&local, &f.supervisor.client),
    )
    .await
    .expect("the removals must give up when the supervisor does not answer");
    let elapsed = started.elapsed();
    tokio::time::resume();
    assert!(
        elapsed < f.delivery.budget * 2,
        "both removals share one timeout, but the step took {elapsed:?}"
    );
    f.supervisor.await_read(read_before + 2).await;
    assert_eq!(
        by_slot(f.supervisor.take()),
        both_removals(),
        "neither removal goes untried because the other could not finish"
    );
    assert_eq!(
        f.supervisor
            .file(CredentialFileSlot::GithubToken)
            .as_deref(),
        Some("fictional-other-helm-token")
    );
    assert_eq!(f.delivery.warning(local.id), None);
    assert!(f.delivery.local_cleanup_due(&local).await.unwrap());

    Arc::get_mut(&mut f.delivery).unwrap().budget = COMMAND_TIMEOUT;
    f.supervisor.answer(Answer::Synced);
    f.delivery
        .clean_up_local_host(&local, &f.supervisor.client)
        .await;
    assert_eq!(by_slot(f.supervisor.take()), both_removals());
    assert_eq!(f.supervisor.file(CredentialFileSlot::GithubToken), None);
    assert!(!f.delivery.local_cleanup_due(&local).await.unwrap());
}

/// Why it matters: two saves in quick succession, or a save racing the
/// host's reconnect, must never leave the older selection installed last.
/// `push_host` therefore reads the stored choices itself, under the host's
/// delivery lock, instead of taking them from the save that started it.
///
/// Specified: a push started for one save while the host's delivery lock is
/// held, and a second save committed before the lock is released, deliver the
/// second save's choices, in one launch credentials request. That receipt
/// cannot confirm the first selection even though the request succeeded.
#[farhelm_testtrace::test]
async fn push_host_delivers_the_newest_saved_choices() {
    let f = SshFixture::new().await;
    let _lease = f.connect().await;
    // The first connect's removals; the GitHub slot stays settled as absent.
    f.supervisor.take();
    let entry = f.delivery.entry(&f.row);
    let held = entry.serial.clone().lock_owned().await;
    f.choose(Some("https://first.example/v1"), true, false)
        .await;
    let started_with = entry.live.lock().unwrap().attempt;
    let push = f.spawn_push_host().await;
    // The pass takes its attempt number just before it waits for the lock.
    wait_until(
        "the push took its attempt and waits for the held lock",
        || entry.live.lock().unwrap().attempt != started_with,
    )
    .await;
    f.choose(Some("https://second.example/v1"), true, false)
        .await;
    drop(held);

    assert_eq!(push.await.unwrap(), Unconfirmed);
    let requests = f.supervisor.take();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].0, CredentialFileSlot::AgentCredentials);
    assert_eq!(
        agent_document(requests[0].1.as_ref()),
        both_agents("https://second.example/v1", FIRST)
    );
}

/// Dropping the last lease cancels a save's delivery even before the
/// first poll. Otherwise that pass could pick up the reconnect's lease,
/// retry its failed delivery and clear its warning. A fresh save on the
/// new connection can retry and confirm it.
#[farhelm_testtrace::test]
async fn a_delayed_save_cannot_use_a_reconnects_lease() {
    let f = SshFixture::new().await;
    let lease = f.connect().await;
    f.supervisor.take();
    f.choose(None, false, true).await;
    let delayed = f.delivery.push_host(
        f.row.id,
        SshFixture::choices(None, false, true).into(),
        Instant::now() + crate::sessions::HOST_REPLY_BOUND,
        &f.events,
    );
    assert!(f.delivery.snapshot_uses(f.row.id, "git-work"));
    drop(lease);
    assert!(!f.holds_client());

    f.supervisor.answer(Answer::Refused);
    let _reconnected = f.connect().await;
    let token: [FileSync; 1] = [(
        CredentialFileSlot::GithubToken,
        Some("fictional-github-first".into()),
    )];
    assert_eq!(f.supervisor.take(), token);
    let refused = "could not install the GitHub token: \"fixture refusal\"";
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(refused));

    f.supervisor.answer(Answer::Synced);
    assert_eq!(delayed.await, Unconfirmed);
    assert_eq!(f.supervisor.take(), []);
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(refused));
    assert_eq!(f.push_host().await, Confirmed);
    assert_eq!(f.supervisor.take(), token);
    assert_eq!(f.delivery.warning(f.row.id), None);
}

/// Why it matters: replacing a token in Settings → Credentials is how a user
/// rotates it; a connected SSH host using it must get the new value as an
/// environment host does, and a failure must be visible until delivery
/// succeeds, since the host keeps launching with the old value until then.
///
/// Specified: `push(name)` reaches a connected SSH host whose choices use the
/// name (and sends nothing for a name they do not use). A supervisor refusal
/// is reported for the save under the host's destination (it has no alias)
/// with its diagnostic, and stays as the host's warning; the next successful
/// push clears it and installs the newest value.
#[farhelm_testtrace::test]
async fn rotation_reaches_a_connected_ssh_host_and_failures_warn_until_fixed() {
    let f = SshFixture::new().await;
    f.choose(Some("https://first.example/v1"), true, false)
        .await;
    let _lease = f.connect().await;
    f.supervisor.take();
    let reply_by = || Instant::now() + crate::sessions::HOST_REPLY_BOUND;

    assert_eq!(f.delivery.push("git-work", reply_by(), &f.events).await, []);
    assert_eq!(f.supervisor.take(), Vec::new(), "the host does not use it");

    f.store
        .save_credential(
            "work".into(),
            SaveCredential {
                secret: Some(SECOND.into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(f.delivery.push("work", reply_by(), &f.events).await, []);
    let requests = f.supervisor.take();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(
        agent_document(requests[0].1.as_ref()),
        both_agents("https://first.example/v1", SECOND)
    );

    f.supervisor.answer(Answer::Refused);
    f.store
        .save_credential(
            "work".into(),
            SaveCredential {
                secret: Some(THIRD.into()),
            },
        )
        .await
        .unwrap();
    let failure = "could not install the managed launch credentials: \"fixture refusal\"";
    assert_eq!(
        f.delivery.push("work", reply_by(), &f.events).await,
        [DeliveryFailure {
            host: "user@build.example".into(),
            reason: failure.into(),
        }]
    );
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(failure));

    f.supervisor.answer(Answer::Synced);
    assert_eq!(f.delivery.push("work", reply_by(), &f.events).await, []);
    assert_eq!(f.delivery.warning(f.row.id), None);
    let requests = f.supervisor.take();
    assert_eq!(
        agent_document(requests.last().unwrap().1.as_ref()),
        both_agents("https://first.example/v1", THIRD)
    );
}

/// Replace credential `name` the way Settings does, on a task of its own, so
/// the test can act while the replacement waits for the host's lock.
fn spawn_push(f: &SshFixture, name: &'static str) -> tokio::task::JoinHandle<Vec<DeliveryFailure>> {
    let (delivery, events) = (Arc::clone(&f.delivery), Arc::clone(&f.events));
    tokio::spawn(async move {
        delivery
            .push(
                name,
                Instant::now() + crate::sessions::HOST_REPLY_BOUND,
                &events,
            )
            .await
    })
}

/// The newest delivery attempt number the fixture's host has handed out.
fn attempt(f: &SshFixture) -> u64 {
    f.delivery.entry(&f.row).live.lock().unwrap().attempt
}

/// Why it matters: a replacement selects hosts by their selection snapshot,
/// and an ordinary SSH host's own save pass can give up before it reads the
/// choices it was started for (here, its deadline passes while another pass
/// holds the host's lock). If only that pass refreshed the snapshot, a later
/// rotation of a token the host newly selects would pass the host by, and it
/// would keep launching without the token until its next connect or save.
///
/// Specified (R-VWMFB): a connected host that selects nothing has a save
/// selecting GitHub token `git-work` committed and recorded as the host route
/// does it; the snapshot then uses the token at once. The save's own pass,
/// held at the host's lock, times out with the timeout as the host's warning
/// and sends nothing. Replacing `git-work` afterwards sends exactly one
/// request, the new token value, reports no failure and clears the warning.
#[farhelm_testtrace::test]
async fn a_replacement_reaches_a_token_a_save_selected_even_when_the_saves_pass_gave_up() {
    let f = SshFixture::new().await;
    let _lease = f.connect().await;
    assert_eq!(
        f.supervisor.take(),
        [
            (CredentialFileSlot::AgentCredentials, None),
            (CredentialFileSlot::GithubToken, None),
        ],
        "premise: the connection settled a host that selects nothing"
    );
    let entry = f.delivery.entry(&f.row);
    let held = entry.serial.clone().lock_owned().await;
    f.save(None, false, true).await;
    assert!(
        f.delivery.snapshot_uses(f.row.id, "git-work"),
        "the save made its choices the snapshot before any pass read them"
    );
    let push = f.spawn_push_host().await;
    // Only the lock and the pass's timers are pending, so the paused clock
    // runs straight on to the reply bound and then the pass deadline.
    tokio::time::pause();
    f.await_warning(Some(TIMED_OUT)).await;
    assert_eq!(push.await.unwrap(), Failed(still_delivering()));
    tokio::time::resume();
    drop(held);
    assert_eq!(
        f.supervisor.take(),
        Vec::new(),
        "premise: the save's pass gave up before it sent anything"
    );

    f.store
        .save_credential(
            "git-work".into(),
            SaveCredential {
                secret: Some("fictional-github-second".into()),
            },
        )
        .await
        .unwrap();
    let reply_by = Instant::now() + crate::sessions::HOST_REPLY_BOUND;
    assert_eq!(f.delivery.push("git-work", reply_by, &f.events).await, []);
    assert_eq!(
        f.supervisor.take(),
        [(
            CredentialFileSlot::GithubToken,
            Some("fictional-github-second".into())
        )]
    );
    assert_eq!(f.delivery.warning(f.row.id), None);
}

/// Why it matters: a replacement takes a host by the snapshot it holds when
/// the replacement starts, then may wait for the host's lock. A save that
/// withdraws the token meanwhile must win: installing the new value would
/// hand the host a token the user has just taken away from it.
///
/// Specified (R-VWMFB): a connected host delivered GitHub token `git-work`.
/// With the host's lock held, a replacement of `git-work` takes the host and
/// waits; a save withdrawing the token is then committed and recorded as the
/// host route does it. Once the lock is free the replacement reports no
/// failure, sends nothing at all and leaves the file and the host's warning
/// as they were. The save's pass then removes the file.
#[farhelm_testtrace::test]
async fn a_replacement_waiting_while_a_save_withdraws_the_token_sends_nothing() {
    let f = SshFixture::new().await;
    f.choose(None, false, true).await;
    let _lease = f.connect().await;
    assert_eq!(
        f.supervisor.take(),
        [
            (CredentialFileSlot::AgentCredentials, None),
            (
                CredentialFileSlot::GithubToken,
                Some("fictional-github-first".into())
            ),
        ],
        "premise: the connection delivered the selected token"
    );
    f.store
        .save_credential(
            "git-work".into(),
            SaveCredential {
                secret: Some("fictional-github-second".into()),
            },
        )
        .await
        .unwrap();
    let entry = f.delivery.entry(&f.row);
    let held = entry.serial.clone().lock_owned().await;
    let started_with = attempt(&f);
    let replacement = spawn_push(&f, "git-work");
    wait_until(
        "the replacement took the host and waits for its lock",
        || attempt(&f) != started_with,
    )
    .await;
    f.save(None, false, false).await;
    drop(held);

    assert_eq!(
        replacement.await.unwrap(),
        [],
        "a host that no longer uses the token is not reported"
    );
    assert_eq!(
        f.supervisor.take(),
        Vec::new(),
        "the replacement sent nothing"
    );
    assert_eq!(
        f.supervisor
            .file(CredentialFileSlot::GithubToken)
            .as_deref(),
        Some("fictional-github-first")
    );
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert_eq!(f.push_host().await, Confirmed);
    assert_eq!(
        f.supervisor.take(),
        [(CredentialFileSlot::GithubToken, None)],
        "the save's pass removes the withdrawn token"
    );
}

/// Why it matters (R-MWEF5): taking a delivery attempt stops every older pass
/// on the host from publishing its warning. A replacement of a credential an
/// ordinary SSH host does not use must therefore leave the host alone
/// entirely; when it took an attempt anyway, a save or connect pass still
/// running there had its failure thrown away, and the host's details showed
/// nothing wrong while the host kept a token the user had withdrawn.
///
/// Specified: a connected host delivered GitHub token `git-work` and uses no
/// endpoint token. With the host's lock held and the supervisor refusing, a
/// save withdrawing the token is recorded and its pass waits for the lock;
/// endpoint token `work` is then replaced. The replacement reports nothing.
/// Once the lock is free, the only request sent is the save's removal, the
/// save reports its refusal, and that refusal is the host's warning.
#[farhelm_testtrace::test]
async fn an_unrelated_replacement_does_not_hide_an_ssh_save_passs_failure() {
    let f = SshFixture::new().await;
    f.choose(None, false, true).await;
    let _lease = f.connect().await;
    f.supervisor.take();
    assert!(
        f.delivery.snapshot_uses(f.row.id, "git-work")
            && !f.delivery.snapshot_uses(f.row.id, "work"),
        "premise: the host uses the GitHub token and not the endpoint token"
    );
    let entry = f.delivery.entry(&f.row);
    let held = entry.serial.clone().lock_owned().await;
    f.supervisor.answer(Answer::Refused);
    f.save(None, false, false).await;
    let started_with = attempt(&f);
    let save_pass = f.spawn_push_host().await;
    wait_until(
        "the save's pass took its attempt and waits for the lock",
        || attempt(&f) != started_with,
    )
    .await;
    let save_attempt = attempt(&f);
    f.store
        .save_credential(
            "work".into(),
            SaveCredential {
                secret: Some(SECOND.into()),
            },
        )
        .await
        .unwrap();
    let replacement = spawn_push(&f, "work");
    // Either it is done, or it took an attempt and now waits for the lock
    // too; both are the state the race needs before the lock is released.
    wait_until("the replacement has decided which hosts to visit", || {
        replacement.is_finished() || attempt(&f) != save_attempt
    })
    .await;
    drop(held);

    let refusal = "could not remove the managed GitHub token: \"fixture refusal\"";
    assert_eq!(save_pass.await.unwrap(), Failed(refusal.into()));
    assert_eq!(replacement.await.unwrap(), []);
    assert_eq!(
        f.supervisor.take(),
        [(CredentialFileSlot::GithubToken, None)],
        "only the save's removal is sent"
    );
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some(refusal),
        "the save's refusal is the host's warning"
    );
}

/// Why it matters: a save must answer within the host reply bound even when
/// the host is slow, without abandoning the delivery; and a host whose
/// connection ended must not be written through its dead client or keep a
/// warning that describes an install it no longer is (identity adoption).
///
/// Specified: with the host's delivery lock held, `push_host` answers at the
/// reply bound with the still-delivering text, and the delivery completes once
/// the lock is free, clearing the warning an earlier refused push left. A
/// failed push leaves a warning that `forget` removes.
/// Dropping the last lease cancels a waiting push, leaving its delivery
/// unconfirmed. A new save after that or after `forget` has no client to
/// push to, so it reports the host offline and sends nothing.
#[farhelm_testtrace::test]
async fn slow_ended_and_forgotten_ssh_connections_settle_cleanly() {
    let f = SshFixture::new().await;
    f.choose(None, false, true).await;
    let lease = f.connect().await;
    f.supervisor.take();
    f.store
        .save_credential(
            "git-work".into(),
            SaveCredential {
                secret: Some("fictional-github-second".into()),
            },
        )
        .await
        .unwrap();
    // A refused first attempt leaves a warning, so the late delivery below
    // has something to clear: its success is visible only that way.
    f.supervisor.answer(Answer::Refused);
    let refused = "could not install the GitHub token: \"fixture refusal\"";
    assert_eq!(f.push_host().await, Failed(refused.into()));
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(refused));
    f.supervisor.take();
    f.supervisor.answer(Answer::Synced);

    let entry = f.delivery.entry(&f.row);
    let held = entry.serial.clone().lock_owned().await;
    tokio::time::pause();
    let started = Instant::now();
    let reply = f
        .delivery
        .push_host(
            f.row.id,
            SshFixture::choices(None, false, true).into(),
            started + crate::sessions::HOST_REPLY_BOUND,
            &f.events,
        )
        .await;
    crate::rest_harness::assert_answered_at_reply_bound(started.elapsed(), "the host push");
    assert_eq!(reply, Failed(still_delivering()));
    tokio::time::resume();
    drop(held);
    // The mutex is fair: the late delivery, queued first, has sent its file
    // by the time this lock is granted. Its warning is published only after
    // it releases the lock, so that is waited for separately.
    let held = entry.serial.clone().lock_owned().await;
    assert_eq!(
        f.supervisor.take(),
        [(
            CredentialFileSlot::GithubToken,
            Some("fictional-github-second".into())
        )]
    );
    f.await_warning(None).await;

    // A push waiting behind the lock when the connection ends is cancelled.
    f.store
        .save_credential(
            "git-work".into(),
            SaveCredential {
                secret: Some("fictional-github-third".into()),
            },
        )
        .await
        .unwrap();
    let started_with = entry.live.lock().unwrap().attempt;
    let push = f.spawn_push_host().await;
    wait_until(
        "the push took its attempt and waits for the held lock",
        || entry.live.lock().unwrap().attempt != started_with,
    )
    .await;
    drop(lease);
    assert_eq!(push.await.unwrap(), Unconfirmed);
    drop(held);
    assert!(!f.holds_client(), "the last lease took its client with it");
    assert_eq!(f.push_host().await, Offline);
    assert_eq!(f.supervisor.take(), Vec::new());

    // A failure's warning outlives the connection, but not `forget`.
    let _lease = f.connect().await;
    f.supervisor.take();
    f.supervisor.answer(Answer::Refused);
    f.choose(None, false, false).await;
    assert_eq!(
        f.push_host().await,
        Failed("could not remove the managed GitHub token: \"fixture refusal\"".into())
    );
    assert!(f.delivery.warning(f.row.id).is_some());
    f.delivery.forget(f.row.id);
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert!(!f.holds_client());
    assert_eq!(f.push_host().await, Offline);
}

/// Why it matters: the helm gives up on a request at the slot deadline, but
/// the supervisor may still apply it (R-4FXJF). Had the slot kept the stamp of
/// what was there before, a save back to that value would compare equal and
/// send nothing, and the host would keep launching with the abandoned
/// content while the host's details show the saved choice.
///
/// Specified: a host connected with Claude Code at the first URL has its
/// launch credentials stamped. A save of a second URL is sent, applied and
/// never answered. With the clock paused once the request is read, the launch
/// slot reaches its deadline, the host warns that delivery timed out, the
/// launch credentials are unknown (Claude's stamp, which is enough for the
/// file both agents share) and the other stamps are as they were. Saving the
/// first URL again sends the launch credentials once more, and the file holds
/// the first URL's document.
#[farhelm_testtrace::test]
async fn a_delivery_abandoned_at_the_deadline_is_resent_when_the_save_returns() {
    let f = SshFixture::new().await;
    f.choose(Some("https://first.example/v1"), true, false)
        .await;
    let _lease = f.connect().await;
    f.supervisor.take();
    let stamped = f.delivery.read_record(&f.row).await.unwrap();
    assert!(
        stamped.claude_environment.is_some(),
        "premise: the launch credentials are stamped"
    );

    f.supervisor.answer(Answer::AppliedUnanswered);
    f.choose(Some("https://second.example/v1"), true, false)
        .await;
    let read_before = *f.supervisor.read.borrow();
    let push = f.spawn_push_host().await;
    f.supervisor.await_read(read_before + 1).await;
    // The request is applied and the pass now only waits for its answer,
    // with nothing on the blocking pool, so the paused clock can run
    // straight on to the reply bound and then the launch deadline.
    tokio::time::pause();
    f.await_warning(Some(LAUNCH_TIMEOUT)).await;
    assert_eq!(push.await.unwrap(), Failed(still_delivering()));
    tokio::time::resume();
    assert_eq!(
        agent_document(
            f.supervisor
                .file(CredentialFileSlot::AgentCredentials)
                .as_ref()
        ),
        both_agents("https://second.example/v1", FIRST),
        "premise: the abandoned request took effect"
    );
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(
        record.claude_environment, None,
        "the abandoned slot is unknown"
    );
    assert_eq!(
        (record.codex_environment, record.github),
        (stamped.codex_environment, stamped.github),
        "Codex's stamp and the other slot's stay"
    );

    f.supervisor.take();
    f.supervisor.answer(Answer::Synced);
    f.choose(Some("https://first.example/v1"), true, false)
        .await;
    assert_eq!(f.push_host().await, Confirmed);
    let requests = f.supervisor.take();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert_eq!(requests[0].0, CredentialFileSlot::AgentCredentials);
    assert_eq!(
        agent_document(
            f.supervisor
                .file(CredentialFileSlot::AgentCredentials)
                .as_ref()
        ),
        both_agents("https://first.example/v1", FIRST)
    );
    assert_eq!(f.delivery.warning(f.row.id), None);
}

/// Why it matters: a connection ending abandons a request the same way the
/// deadline does (its push is cancelled with the lease) while the supervisor
/// may still apply it. Here the abandoned request withdrew a GitHub token, so
/// without the unknown stamp, choosing the token again and reconnecting
/// would send nothing and the host's sessions would lack it.
///
/// Specified: a host connected with GitHub token `git-work` has the token
/// stamped. Withdrawing it while the supervisor applies requests without
/// answering sends the removal; ending the connection then cancels the push,
/// which reports unconfirmed delivery even though the file is gone.
/// The GitHub stamp is unknown.
/// Choosing the token again and reconnecting sends the token alone (the
/// launch credentials' stamp was never touched), and the file holds it.
#[farhelm_testtrace::test]
async fn a_delivery_abandoned_with_its_connection_is_resent_on_reconnect() {
    let f = SshFixture::new().await;
    f.choose(None, false, true).await;
    let lease = f.connect().await;
    assert_eq!(
        f.supervisor.take().len(),
        2,
        "premise: the first connect settled both files"
    );
    assert_eq!(
        f.supervisor
            .file(CredentialFileSlot::GithubToken)
            .as_deref(),
        Some("fictional-github-first")
    );

    f.supervisor.answer(Answer::AppliedUnanswered);
    f.choose(None, false, false).await;
    let read_before = *f.supervisor.read.borrow();
    let push = f.spawn_push_host().await;
    f.supervisor.await_read(read_before + 1).await;
    drop(lease);
    assert_eq!(push.await.unwrap(), Unconfirmed);
    assert_eq!(
        f.supervisor.take(),
        [(CredentialFileSlot::GithubToken, None)]
    );
    assert_eq!(
        f.supervisor.file(CredentialFileSlot::GithubToken),
        None,
        "premise: the abandoned removal took effect"
    );
    assert_eq!(f.delivery.read_record(&f.row).await.unwrap().github, None);

    f.supervisor.answer(Answer::Synced);
    f.choose(None, false, true).await;
    let _lease = f.connect().await;
    assert_eq!(
        f.supervisor.take(),
        [(
            CredentialFileSlot::GithubToken,
            Some("fictional-github-first".into())
        )]
    );
    assert_eq!(
        f.supervisor
            .file(CredentialFileSlot::GithubToken)
            .as_deref(),
        Some("fictional-github-first")
    );
}

/// A real supervisor on a temporary state directory, for tests that need its
/// own credential file fence across several connections (R-4FXJF) rather
/// than a stand-in's scripted answers.
struct RealSupervisor {
    _state: tempfile::TempDir,
    supervisor: Arc<farhelm_supervisor::service::Supervisor>,
    token_file: PathBuf,
}

impl RealSupervisor {
    async fn start() -> Self {
        let state = tempfile::tempdir().unwrap();
        let supervisor = farhelm_supervisor::service::Supervisor::new_with_exe(
            state.path(),
            std::env::current_exe().unwrap(),
        )
        .await
        .unwrap();
        let token_file = farhelm_common::github_token::host_file(state.path());
        Self {
            _state: state,
            supervisor,
            token_file,
        }
    }

    /// A new connection from one helm, served by the supervisor's own
    /// connection handler and declared as the helm's host connection the way
    /// the connection manager's hello declares it, so the supervisor admits
    /// it with the next admission number. The returned [`Sent`] records what
    /// the helm wrote on it.
    async fn connect(&self, host: HostId) -> (Arc<SupervisorClient>, Sent) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let (ours, relay_helm) = tokio::io::duplex(64 * 1024);
        let (relay_supervisor, theirs) = tokio::io::duplex(64 * 1024);
        tokio::spawn(farhelm_supervisor::service::handle_connection(
            Arc::clone(&self.supervisor),
            theirs,
        ));
        // A relay between the two pipes, so the helm's side can be recorded:
        // the supervisor's answers pass straight through, and the helm's
        // bytes are copied into `sent` on their way. A close passes both
        // ways, as on a real connection: the helm side ending shuts the
        // supervisor's pipe, and the supervisor side ending shuts the
        // helm's. Without the shutdown a split half would keep the pipe
        // open and the reader would never see EOF.
        let sent = Sent::default();
        let (mut from_helm, mut to_helm) = tokio::io::split(relay_helm);
        let (mut from_supervisor, mut to_supervisor) = tokio::io::split(relay_supervisor);
        tokio::spawn(async move {
            let _ = tokio::io::copy(&mut from_supervisor, &mut to_helm).await;
            let _ = to_helm.shutdown().await;
        });
        tokio::spawn({
            let sent = sent.clone();
            async move {
                let mut buf = vec![0; 16 * 1024];
                while let Ok(n @ 1..) = from_helm.read(&mut buf).await {
                    sent.0.lock().unwrap().extend_from_slice(&buf[..n]);
                    if to_supervisor.write_all(&buf[..n]).await.is_err() {
                        break;
                    }
                }
                let _ = to_supervisor.shutdown().await;
            }
        });
        let (r, w) = tokio::io::split(ours);
        let hello = farhelm_proto::HelmHello {
            identity: farhelm_proto::HelmIdentity {
                id: "a".repeat(64),
                tag: "ab12".into(),
            },
            answers_agent_requests: true,
            expected_host_identity: None,
            take_over: None,
        };
        let client = SupervisorClient::start_for_host(r, w, Arc::default(), host, hello)
            .await
            .expect("the supervisor admits the helm");
        (client, sent)
    }

    /// The token file's content in the supervisor's state directory, or
    /// `None` when there is none.
    fn token(&self) -> Option<String> {
        std::fs::read_to_string(&self.token_file).ok()
    }
}

/// Every byte one helm connection to a [`RealSupervisor`] wrote towards it,
/// so a test can establish whether that connection ever sent a credential
/// file request rather than infer it from the outcome it is testing.
#[derive(Clone, Default)]
struct Sent(Arc<Mutex<Vec<u8>>>);

impl Sent {
    /// Whether a `SyncCredentialFile` request has crossed the connection.
    /// Control messages travel as JSON, so the request's snake_case type tag
    /// is in the bytes whenever one was sent. Nothing else these tests send
    /// carries it, so its absence means no request crossed.
    fn credential_request(&self) -> bool {
        let tag = br#""sync_credential_file""#;
        self.0
            .lock()
            .unwrap()
            .windows(tag.len())
            .any(|window| window == tag)
    }
}

/// Why it matters: during a reconnect the old connection's lease and the new
/// one's overlap, and either can end first (R-XVWGW). When the newer one ends
/// while the older is still live, saves go back to the older connection. The
/// supervisor takes them there only if the newer connection never delivered:
/// once it has, the supervisor's fence stays on it after it ends (R-4FXJF),
/// so the older connection's delivery is refused as Replaced. With no newer
/// lease to deliver instead, that refusal must be reported as a failed save,
/// or the host would keep a withdrawn credential while Farhelm showed
/// nothing wrong (R-0FYHC). Two stand-in supervisors could not show this:
/// the fence spans connections.
///
/// Specified, against one real supervisor: an older connection connects (its
/// pass settles both files), then a newer one connects and ends without
/// having sent a credential file request; a save of GitHub token `git-work`
/// then goes over the older connection, reports no failure and installs the
/// token. A second newer connection connects; withdrawing the token goes over
/// it (a credential file request is seen on that connection), reports no
/// failure and removes the file. Once that connection ends, choosing the
/// token again goes over the older connection, and the save reports the
/// GitHub token's install failure, the host's warning shows it, the GitHub
/// stamp is unknown and the file is still gone. Once the older lease ends
/// too, the host holds no client.
#[farhelm_testtrace::test]
async fn a_newer_connection_ending_hands_delivery_back_to_the_older_one() {
    let f = SshFixture::new().await;
    let supervisor = RealSupervisor::start().await;
    let (fixture, real) = (&f, &supervisor);
    let connect = move || async move {
        let (client, sent) = real.connect(fixture.row.id).await;
        let lease = fixture
            .delivery
            .connect_supervisor(&fixture.row, client, &fixture.events)
            .await
            .expect("an ordinary SSH host holds a lease while connected");
        (lease, sent)
    };
    let (older, _) = connect().await;

    let (idle, idle_sent) = connect().await;
    drop(idle);
    assert!(
        !idle_sent.credential_request(),
        "premise: the idle connection's pass found both slots settled and sent nothing"
    );
    assert!(f.holds_client(), "the older connection is still live");
    f.choose(None, false, true).await;
    assert_eq!(
        f.push_host().await,
        Confirmed,
        "a newer connection that never delivered leaves the older one usable"
    );
    assert_eq!(
        supervisor.token().as_deref(),
        Some("fictional-github-first")
    );

    let (newer, newer_sent) = connect().await;
    f.choose(None, false, false).await;
    assert_eq!(f.push_host().await, Confirmed);
    assert!(
        newer_sent.credential_request(),
        "the newer connection delivered, so the recording sees a request when one is sent"
    );
    assert_eq!(
        supervisor.token(),
        None,
        "the newest connection is the route"
    );

    drop(newer);
    assert!(f.holds_client(), "the older connection is still live");
    f.choose(None, false, true).await;
    let failure = "could not install the GitHub token";
    assert_eq!(f.push_host().await, Failed(failure.into()));
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(failure));
    assert_eq!(f.delivery.read_record(&f.row).await.unwrap().github, None);
    assert_eq!(supervisor.token(), None);

    drop(older);
    assert!(!f.holds_client());
}

/// Why it matters: a pass that finds no route to the host delivers nothing,
/// so it has nothing to say about the files there. When such a pass
/// published its empty result as the host's warning, an earlier delivery
/// failure vanished from the host's details although the host still held
/// the content the failure was about.
///
/// After a refused delivery, the lease carrying the supervisor client can
/// end while another lease stays current. With no route left, a save skips
/// delivery and reports the host offline. The save, a connect pass and a
/// credential replacement must all leave the earlier warning in place.
#[farhelm_testtrace::test]
async fn a_pass_with_no_route_leaves_an_earlier_warning_in_place() {
    let f = SshFixture::new().await;
    f.choose(Some("https://first.example/v1"), false, false)
        .await;
    f.supervisor.answer(Answer::Refused);
    let lease = f.connect().await;
    let failure = concat!(
        "could not install the managed launch credentials: \"fixture refusal\". ",
        "could not remove the managed GitHub token: \"fixture refusal\""
    );
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(failure));
    drop(lease);
    f.supervisor.take();

    let _routeless = f.delivery.enter(&f.row);
    assert!(
        !f.holds_client(),
        "premise: the current lease carries no route"
    );
    assert_eq!(f.push_host().await, Offline);
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(failure));

    f.delivery.connect(&f.row, &f.events).await;
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(failure));

    assert!(
        f.delivery
            .entries
            .lock()
            .unwrap()
            .get(&f.row.id)
            .is_some_and(|entry| entry
                .live
                .lock()
                .unwrap()
                .binding
                .as_ref()
                .is_some_and(|(_, binding)| binding.uses("work"))),
        "premise: the connect pass recorded a selection the replacement's push picks up"
    );
    let reply_by = Instant::now() + crate::sessions::HOST_REPLY_BOUND;
    assert_eq!(f.delivery.push("work", reply_by, &f.events).await, []);
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(failure));
    assert_eq!(f.supervisor.take(), Vec::new());
}

/// A clock for [`DeliveryOrders`] that reads `micros`, so a test can hold it
/// still, move it on or set it back.
fn test_clock(micros: &Arc<std::sync::atomic::AtomicU64>) -> OrderClock {
    let micros = Arc::clone(micros);
    Arc::new(move || micros.load(Ordering::SeqCst))
}

/// Why it matters: on one connection the supervisor applies a delivery only
/// when its order is above the last one tried on its slot (R-4FXJF), so this
/// helm's orders for one host and slot must keep growing, even when its clock
/// stands still or steps back. They must also never wrap or follow a Behind
/// to `u64::MAX`, since no order is above that one and a hostile supervisor
/// could otherwise park the slot there (R-0FYHC).
///
/// Specified: with the clock at 1000, a host slot's first order is 1000 and
/// the next 1001; the other slot and another host each start at 1000 on their
/// own. The clock moving on to 5000 makes the next order 5000; the clock
/// stepping back to 10 still gives 5001. Raising a slot to 9000 (a
/// supervisor's Behind) makes its next order 9001, and raising it to 3 does
/// not lower it (9002 next). With the clock at 0, a fresh slot's first order
/// is 1, never 0. Raising to `u64::MAX` is refused and changes nothing (9003
/// next); raising to `u64::MAX - 1` is taken, the next order is `u64::MAX`,
/// and the one after that is refused without changing the slot. Forgetting a
/// host starts its slots from the clock again and leaves other hosts alone.
#[farhelm_testtrace::test]
fn delivery_orders_grow_per_host_and_slot_from_the_clock() {
    use CredentialFileSlot::{AgentCredentials as Agent, GithubToken as Github};
    let micros = Arc::new(std::sync::atomic::AtomicU64::new(1000));
    let orders = DeliveryOrders::new(test_clock(&micros));
    assert_eq!(orders.next(1, Agent), Some(1000));
    assert_eq!(orders.next(1, Agent), Some(1001), "a still clock");
    assert_eq!(orders.next(1, Github), Some(1000), "per slot");
    assert_eq!(orders.next(2, Agent), Some(1000), "per host");
    micros.store(5000, Ordering::SeqCst);
    assert_eq!(orders.next(1, Agent), Some(5000), "the clock moved on");
    micros.store(10, Ordering::SeqCst);
    assert_eq!(orders.next(1, Agent), Some(5001), "the clock stepped back");
    assert!(orders.raise(1, Agent, 9000));
    assert_eq!(
        orders.next(1, Agent),
        Some(9001),
        "above the supervisor's order"
    );
    assert!(orders.raise(1, Agent, 3));
    assert_eq!(
        orders.next(1, Agent),
        Some(9002),
        "a lower order never lowers it"
    );
    micros.store(0, Ordering::SeqCst);
    assert_eq!(orders.next(3, Github), Some(1), "never 0");

    assert!(
        !orders.raise(1, Agent, u64::MAX),
        "no order is above u64::MAX"
    );
    assert_eq!(
        orders.next(1, Agent),
        Some(9003),
        "a refused raise changes nothing"
    );
    assert!(orders.raise(1, Agent, u64::MAX - 1));
    assert_eq!(orders.next(1, Agent), Some(u64::MAX));
    assert_eq!(orders.next(1, Agent), None, "orders never wrap");
    assert_eq!(
        orders.next(1, Agent),
        None,
        "a refused order changes nothing"
    );

    micros.store(70, Ordering::SeqCst);
    orders.forget(1);
    assert_eq!(
        orders.next(1, Agent),
        Some(70),
        "a forgotten host starts over"
    );
    assert_eq!(orders.next(2, Agent), Some(1001), "other hosts keep theirs");
}

/// Why it matters: after a Behind answer the helm resends above the
/// supervisor's order, and that resend is answered Behind again only when
/// something else keeps delivering above this helm. Resending without limit
/// would hold the host's delivery lock against such a peer, and treating it
/// as delivered would record content that is not on the host. So the second
/// Behind in a row is a failure, reported like any refused push (R-0FYHC).
///
/// Specified: with the stand-in answering every request Behind with an order
/// far above the clock, saving a GitHub token for a connected host sends the
/// token twice, first below that order and then above it, and nothing more.
/// The save reports the GitHub token's install failure, the host's warning
/// shows it and the GitHub stamp is unknown. Once the stand-in answers Synced
/// again, the next save delivers the token and clears the warning.
#[farhelm_testtrace::test]
async fn a_second_behind_answer_is_reported_as_a_failed_delivery() {
    const AHEAD: u64 = 1 << 62;
    let f = SshFixture::new().await;
    let _lease = f.connect().await;
    f.supervisor.take();
    let read_before = f.supervisor.orders.lock().unwrap().len();
    assert_eq!(
        f.delivery.warning(f.row.id),
        None,
        "premise: no warning yet"
    );
    assert!(
        wall_clock_micros() < AHEAD,
        "premise: the stand-in's order is above anything the clock gives"
    );

    f.supervisor.answer(Answer::Behind(AHEAD));
    f.save(None, false, true).await;
    let failure = "could not install the GitHub token";
    assert_eq!(f.push_host().await, Failed(failure.into()));
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(failure));
    assert_eq!(
        f.supervisor.take(),
        [
            (
                CredentialFileSlot::GithubToken,
                Some("fictional-github-first".into())
            ),
            (
                CredentialFileSlot::GithubToken,
                Some("fictional-github-first".into())
            ),
        ],
        "one send and one resend, no more"
    );
    let orders = f.supervisor.orders.lock().unwrap()[read_before..].to_vec();
    assert!(
        orders[0].1 < AHEAD && orders[1].1 > AHEAD,
        "the resend goes out above the supervisor's order: {orders:?}"
    );
    assert_eq!(f.delivery.read_record(&f.row).await.unwrap().github, None);

    f.supervisor.answer(Answer::Synced);
    f.save(None, false, true).await;
    assert_eq!(f.push_host().await, Confirmed);
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert_eq!(
        f.supervisor
            .file(CredentialFileSlot::GithubToken)
            .as_deref(),
        Some("fictional-github-first")
    );
}

/// Why it matters: a Behind answer raises this helm's orders to the
/// supervisor's, and no order is above `u64::MAX`. Following a Behind there
/// would leave the slot with no order left to send, and the answer comes from
/// the supervisor, which the helm does not trust that far (R-KT45S); wrapping
/// would send an order the supervisor takes as stale. So such an answer fails
/// the delivery the way any refusal does and raises nothing (R-0FYHC).
///
/// Specified: with the stand-in answering Behind with `u64::MAX`, saving a
/// GitHub token for a connected host sends the token once, with no resend;
/// the save reports the GitHub token's install failure, the host's warning
/// shows it and the GitHub stamp is unknown. Once the stand-in answers Synced
/// again, the next save delivers the token under an order the clock gives
/// (far below `u64::MAX`) and clears the warning.
#[farhelm_testtrace::test]
async fn a_behind_at_the_largest_order_fails_without_raising() {
    let f = SshFixture::new().await;
    let _lease = f.connect().await;
    f.supervisor.take();
    assert_eq!(
        f.delivery.warning(f.row.id),
        None,
        "premise: no warning yet"
    );

    f.supervisor.answer(Answer::Behind(u64::MAX));
    f.save(None, false, true).await;
    let failure = "could not install the GitHub token";
    assert_eq!(f.push_host().await, Failed(failure.into()));
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(failure));
    assert_eq!(
        f.supervisor.take(),
        [(
            CredentialFileSlot::GithubToken,
            Some("fictional-github-first".into())
        )],
        "no resend: no order is above the supervisor's"
    );
    assert_eq!(f.delivery.read_record(&f.row).await.unwrap().github, None);

    f.supervisor.answer(Answer::Synced);
    let read_before = f.supervisor.orders.lock().unwrap().len();
    f.save(None, false, true).await;
    assert_eq!(f.push_host().await, Confirmed);
    assert_eq!(f.delivery.warning(f.row.id), None);
    let orders = f.supervisor.orders.lock().unwrap()[read_before..].to_vec();
    assert_eq!(orders.len(), 1, "{orders:?}");
    assert!(
        orders[0].1 < 1 << 62,
        "the Behind answer must not have raised the order: {orders:?}"
    );
    assert_eq!(
        f.supervisor
            .file(CredentialFileSlot::GithubToken)
            .as_deref(),
        Some("fictional-github-first")
    );
}

/// Why it matters: a Replaced answer on the host's newest live lease means a
/// connection that has ended since (or another helm's, after a take-over)
/// has fenced this one out (R-4FXJF), and no newer pass is coming to deliver
/// the slot. Reporting nothing there would leave the host with whatever the
/// supervisor last applied, a withdrawn credential included, while Farhelm
/// showed nothing wrong (R-42X20). So it is a failed delivery like any
/// refusal (R-0FYHC).
///
/// Specified: with one live lease and the stand-in answering every request
/// Replaced, a save of GitHub token `git-work` sends the token once (no
/// resend), reports the GitHub token's install failure, the host's warning
/// shows it and the GitHub stamp is unknown. A replacement of the endpoint
/// token `work`, which the host's saved Claude choice uses, reports the
/// launch credentials' failure too. Once the stand-in answers Synced again,
/// the next save delivers both files and clears the warning.
#[farhelm_testtrace::test]
async fn a_replaced_answer_on_the_newest_lease_is_a_failed_push() {
    let f = SshFixture::new().await;
    let _lease = f.connect().await;
    f.supervisor.take();
    assert_eq!(
        f.delivery.warning(f.row.id),
        None,
        "premise: no warning yet"
    );

    f.supervisor.answer(Answer::Replaced);
    f.save(None, false, true).await;
    let failure = "could not install the GitHub token";
    assert_eq!(f.push_host().await, Failed(failure.into()));
    assert_eq!(f.delivery.warning(f.row.id).as_deref(), Some(failure));
    assert_eq!(
        f.supervisor.take(),
        [(
            CredentialFileSlot::GithubToken,
            Some("fictional-github-first".into())
        )],
        "no resend after Replaced"
    );
    assert_eq!(f.delivery.read_record(&f.row).await.unwrap().github, None);

    f.save(Some("https://first.example/v1"), false, true).await;
    let reply_by = Instant::now() + crate::sessions::HOST_REPLY_BOUND;
    let failures = f.delivery.push("work", reply_by, &f.events).await;
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some("could not install the managed launch credentials")
    );
    f.supervisor.take();

    f.supervisor.answer(Answer::Synced);
    assert_eq!(f.push_host().await, Confirmed);
    assert_eq!(f.delivery.warning(f.row.id), None);
    assert_eq!(
        by_slot(f.supervisor.take())
            .iter()
            .map(|(slot, _)| *slot)
            .collect::<Vec<_>>(),
        [
            CredentialFileSlot::AgentCredentials,
            CredentialFileSlot::GithubToken
        ]
    );
}

/// A refusal over an ordinary host's supervisor link still leaves the
/// connection usable. Verify removal of the old GitHub token on that same
/// link, while the host settings save reports the failed launch upload.
#[farhelm_testtrace::test]
async fn a_refused_launch_does_not_prevent_github_removal_on_ssh() {
    let f = SshFixture::new().await;
    f.choose(None, false, true).await;
    let _lease = f.connect().await;
    assert!(f.supervisor.file(CredentialFileSlot::GithubToken).is_some());
    f.supervisor.take();
    f.save(Some("https://first.example/v1"), false, false).await;
    f.supervisor.answer(Answer::Refused);
    f.supervisor.hold(true);
    let next = *f.supervisor.read.borrow() + 1;
    let push = f.spawn_push_host().await;
    f.supervisor.await_read(next).await;
    f.supervisor.answer(Answer::Synced);
    f.supervisor.hold(false);
    assert_eq!(
        push.await.unwrap(),
        Failed("could not install the managed launch credentials: \"fixture refusal\"".into())
    );
    let sent = f.supervisor.take();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].0, CredentialFileSlot::AgentCredentials);
    assert_eq!(sent[1], (CredentialFileSlot::GithubToken, None));
    assert_eq!(f.supervisor.file(CredentialFileSlot::GithubToken), None);
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(record.github, Some(GithubStamp::Absent));
    assert!(record.claude_environment.is_none());
}

/// An unanswered request still occupies the supervisor connection.
/// The GitHub removal must use that same connection before the whole
/// pass expires, without a reply to the launch request.
#[farhelm_testtrace::test]
async fn an_unanswered_launch_still_allows_github_removal_on_ssh() {
    let f = SshFixture::new().await;
    f.choose(None, false, true).await;
    let _lease = f.connect().await;
    assert!(f.supervisor.file(CredentialFileSlot::GithubToken).is_some());
    f.supervisor.take();
    f.save(Some("https://first.example/v1"), false, false).await;
    f.supervisor.answer(Answer::Silent);
    let next = *f.supervisor.read.borrow() + 1;
    let push = f.delivery.push_host(
        f.row.id,
        f.delivery.read_bindings(&f.row).await.unwrap(),
        past_the_ssh_budget(),
        &f.events,
    );
    tokio::pin!(push);
    tokio::select! {
        _ = &mut push => panic!("save ended before the launch request"),
        _ = f.supervisor.await_read(next) => {}
    }
    let sent = f.supervisor.take();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, CredentialFileSlot::AgentCredentials);
    f.supervisor.answer(Answer::Synced);
    // Cross launch's half of the budget only. Let SQLite commit the
    // removal on a running clock before checking the published result.
    tokio::time::pause();
    tokio::time::advance(f.delivery.budget / 2).await;
    tokio::time::resume();
    assert_eq!(push.await, Failed(LAUNCH_TIMEOUT.into()));
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some(LAUNCH_TIMEOUT)
    );
    assert_eq!(
        f.supervisor.take(),
        [(CredentialFileSlot::GithubToken, None)]
    );
    assert_eq!(f.supervisor.file(CredentialFileSlot::GithubToken), None);
    let record = f.delivery.read_record(&f.row).await.unwrap();
    assert_eq!(record.github, Some(GithubStamp::Absent));
    assert!(record.claude_environment.is_none());
}

/// A newer supervisor connection can fence this one out between files.
/// The host must warn about GitHub, but Claude's replacement already
/// succeeded. An earlier launch refusal would still belong to that save.
#[farhelm_testtrace::test]
async fn a_github_replaced_answer_preserves_the_launch_result_on_ssh() {
    for launch in [Answer::Synced, Answer::Refused] {
        let f = SshFixture::new().await;
        let _lease = f.connect().await;
        f.supervisor.take();
        f.save(Some("https://first.example/v1"), false, true).await;
        f.supervisor.answer(launch);
        f.supervisor.hold(true);
        let next = *f.supervisor.read.borrow() + 1;
        let push = f.delivery.push("work", past_the_ssh_budget(), &f.events);
        tokio::pin!(push);
        tokio::select! {
            _ = &mut push => panic!("save ended before the launch reply"),
            _ = f.supervisor.await_read(next) => {}
        }
        f.supervisor.answer(Answer::Replaced);
        f.supervisor.hold(false);
        let failures = push.await;
        let sent = f.supervisor.take();
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[0].0, CredentialFileSlot::AgentCredentials);
        assert_eq!(sent[1].0, CredentialFileSlot::GithubToken);
        let record = f.delivery.read_record(&f.row).await.unwrap();
        assert!(record.github.is_none());
        let warning = f.delivery.warning(f.row.id).unwrap();
        let github = "could not install the GitHub token";
        if matches!(launch, Answer::Synced) {
            assert!(record.claude_environment.is_some());
            assert_eq!(
                f.supervisor.file(CredentialFileSlot::AgentCredentials),
                sent[0].1
            );
            assert!(failures.is_empty(), "{failures:?}");
            assert_eq!(warning, github);
        } else {
            assert!(record.claude_environment.is_none());
            assert_eq!(failures.len(), 1);
            assert_eq!(
                failures[0].reason,
                "could not install the managed launch credentials: \"fixture refusal\""
            );
            assert_eq!(warning, format!("{}. {github}", failures[0].reason));
        }
    }
}

/// A removed host is no longer a delivery target. Leave its lease live so
/// only a guarded row check can prevent sending the GitHub token, even if
/// its stamp was already unknown and the launch upload failed too.
#[farhelm_testtrace::test]
async fn a_host_removed_during_launch_gets_no_github_request() {
    for answer in [Answer::Synced, Answer::Refused] {
        let f = SshFixture::new().await;
        f.choose(Some("https://first.example/v1"), false, true)
            .await;
        f.supervisor.answer(answer);
        f.supervisor.hold(true);
        let connect = f.connect();
        tokio::pin!(connect);
        tokio::select! {
            _ = &mut connect => panic!("connection ended before the launch reply"),
            _ = f.supervisor.await_read(1) => {}
        }
        assert_eq!(
            f.supervisor.take()[0].0,
            CredentialFileSlot::AgentCredentials
        );
        assert_eq!(f.delivery.read_record(&f.row).await.unwrap().github, None);
        f.store.remove_ssh_host(f.row.id).await.unwrap();
        assert!(f.delivery.read_record(&f.row).await.is_err());
        f.supervisor.hold(false);
        let _lease = connect.await;
        assert!(f.supervisor.take().is_empty());
        let warning = f.delivery.warning(f.row.id).unwrap();
        match answer {
            Answer::Synced => assert_eq!(warning, STORAGE),
            Answer::Refused => assert!(warning.ends_with(GITHUB_STORAGE), "{warning}"),
            _ => unreachable!(),
        }
    }
}

/// A refusal of this connection ends both slots. A GitHub replacement
/// must report why it never ran when there's no newer lease to deliver it.
#[farhelm_testtrace::test]
async fn a_github_save_reports_a_pass_stopped_by_replaced() {
    let f = SshFixture::new().await;
    let _lease = f.connect().await;
    f.supervisor.take();
    f.save(Some("https://first.example/v1"), false, true).await;
    f.supervisor.answer(Answer::Replaced);
    let failures = f
        .delivery
        .push("git-work", past_the_ssh_budget(), &f.events)
        .await;
    assert_eq!(failures.len(), 1);
    assert_eq!(
        failures[0].reason,
        "could not install the managed launch credentials"
    );
    assert_eq!(
        f.delivery.warning(f.row.id).as_deref(),
        Some(failures[0].reason.as_str())
    );
    let sent = f.supervisor.take();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, CredentialFileSlot::AgentCredentials);
}

/// Why it matters: a Replaced answer can reach a pass while a newer lease of
/// the host is live. A real supervisor produces it after a hand-back: a newer
/// connection delivered and then ended, so deliveries went back to the older
/// connection (R-XVWGW), which the supervisor's fence refuses (R-4FXJF); a
/// third connection's lease then registers before the older pass's answer
/// arrives. That third lease's own pass, which waits for this one to release
/// the host, delivers the slot this pass left unknown, so reporting the
/// refusal as well would show the user a failure that is being repaired as
/// it shows (R-0FYHC). The stand-in answers Replaced in place of the fenced
/// supervisor, and the second stand-in is the third connection.
///
/// Specified: with the older lease the only one, a save of Claude's endpoint
/// and GitHub token `git-work` starts its push, and the stand-in reads the
/// launch credentials and holds its Replaced answer. A newer lease over a
/// second stand-in registers while the push is held. Once the answer is
/// released, the push is unconfirmed, publishes no warning and sends
/// nothing more over the older connection (the pass stops at the first
/// slot). The newer lease's connect pass then sends both files over the newer
/// connection, and the host still shows no warning.
#[farhelm_testtrace::test]
async fn a_replaced_answer_on_an_older_lease_leaves_the_slot_to_the_newer_one() {
    let f = SshFixture::new().await;
    let _older = f.connect().await;
    f.supervisor.take();

    f.supervisor.answer(Answer::Replaced);
    f.supervisor.hold(true);
    f.save(Some("https://first.example/v1"), false, true).await;
    let read_before = *f.supervisor.read.borrow();
    let push = f.spawn_push_host().await;
    f.supervisor.await_read(read_before + 1).await;

    let newer_supervisor = StandInSupervisor::start().await;
    let connecting = tokio::spawn({
        let (delivery, row, events, client) = (
            Arc::clone(&f.delivery),
            f.row.clone(),
            Arc::clone(&f.events),
            Arc::clone(&newer_supervisor.client),
        );
        async move { delivery.connect_supervisor(&row, client, &events).await }
    });
    wait_until("the newer lease has registered", || {
        f.delivery
            .entries
            .lock()
            .unwrap()
            .get(&f.row.id)
            .is_some_and(|entry| entry.live.lock().unwrap().supervisors.len() == 2)
    })
    .await;
    f.supervisor.hold(false);

    assert_eq!(push.await.unwrap(), Unconfirmed);
    assert_eq!(
        f.supervisor
            .take()
            .iter()
            .map(|(slot, _)| *slot)
            .collect::<Vec<_>>(),
        [CredentialFileSlot::AgentCredentials],
        "the pass stops at the Replaced answer"
    );
    let _newer = connecting
        .await
        .unwrap()
        .expect("an ordinary SSH host holds a lease while connected");
    assert_eq!(
        by_slot(newer_supervisor.take())
            .iter()
            .map(|(slot, _)| *slot)
            .collect::<Vec<_>>(),
        [
            CredentialFileSlot::AgentCredentials,
            CredentialFileSlot::GithubToken
        ],
        "the newer lease's pass delivers what the older one left"
    );
    assert_eq!(f.delivery.warning(f.row.id), None);
}

/// Why it matters: removing a host and adopting another identity forget the
/// host's runtime delivery state through [`CredentialDelivery::forget`]
/// (R-GNCXH), and its delivery orders are part of it. Keeping them would let
/// a hostile supervisor's Behind answer, given to the install being replaced,
/// follow the host to its successor (R-KT45S). Dropping them is safe because
/// the next delivery goes out on a newer connection, whose first request
/// fences out anything still sent on an older one (R-0FYHC, R-4FXJF). This
/// pins what `forget` does to the orders; that adoption calls it is pinned by
/// the host routes' adoption test, and removal's call is checked by review.
///
/// Specified: with the clock at 1000, a connected host's GitHub token goes out
/// at an order of at least 1000. After the clock is set back to 10 and the
/// host is forgotten, the next connection's removal of the token goes out at
/// order 10, the clock's, not above the orders issued before.
#[farhelm_testtrace::test]
async fn forgetting_a_host_starts_its_delivery_orders_from_the_clock() {
    let mut f = SshFixture::new().await;
    let micros = Arc::new(std::sync::atomic::AtomicU64::new(1000));
    Arc::get_mut(&mut f.delivery)
        .expect("premise: the fixture holds the only handle on its delivery")
        .orders = DeliveryOrders::new(test_clock(&micros));
    let lease = f.connect().await;
    f.save(None, false, true).await;
    assert_eq!(f.push_host().await, Confirmed);
    let &(slot, before) = f
        .supervisor
        .orders
        .lock()
        .unwrap()
        .last()
        .expect("premise: the token was sent");
    assert_eq!(slot, CredentialFileSlot::GithubToken);
    assert!(before >= 1000, "premise: ordered from the clock: {before}");
    drop(lease);

    micros.store(10, Ordering::SeqCst);
    f.delivery.forget(f.row.id);
    let _lease = f.connect().await;
    f.supervisor.take();
    f.save(None, false, false).await;
    assert_eq!(f.push_host().await, Confirmed);
    assert_eq!(
        f.supervisor.orders.lock().unwrap().last(),
        Some(&(CredentialFileSlot::GithubToken, 10)),
        "a forgotten host's orders start from the clock again"
    );
    assert_eq!(f.supervisor.file(CredentialFileSlot::GithubToken), None);
}

// ---------------------------------------------------------------------------
// Cross-helm take-overs against one real supervisor (R-VFXDK)
// ---------------------------------------------------------------------------

/// Dials one real supervisor for `host` only and counts the dials, so a test
/// can tell when the host's connection actor has begun its next connection
/// (the actor dials only from the top of its loop, after the previous pass
/// and everything it was awaiting have been dropped). Other rows fail to
/// dial, so no second row of the same helm can reach the supervisor and no
/// second row can record its identity as a duplicate.
struct CountingSocket {
    supervisor: Arc<farhelm_supervisor::service::Supervisor>,
    host: HostId,
    /// Take-over can wait on the delivery lock before the dial counter
    /// moves. Each attempt runs the preflight once, before it can wait.
    preflights: std::sync::atomic::AtomicUsize,
    dials: watch::Sender<usize>,
}

impl CountingSocket {
    fn new(supervisor: Arc<farhelm_supervisor::service::Supervisor>, host: HostId) -> Arc<Self> {
        Arc::new(Self {
            supervisor,
            host,
            preflights: Default::default(),
            dials: watch::channel(0).0,
        })
    }

    /// Retry can start from Connected. Wait for a new dial first so a check
    /// of Connected cannot mistake the old connection for the one being tested.
    async fn reconnect(&self, manager: &crate::manager::ConnectionManager) {
        let mut dials = self.dials.subscribe();
        assert!(manager.retry_now(self.host).await.unwrap());
        tokio::time::timeout(Duration::from_secs(5), dials.changed())
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "no new dial after Retry ({} dials, state {:?})",
                    *dials.borrow(),
                    manager.state(self.host)
                )
            })
            .expect("the fixture holds the transport");
        connected(manager, self.host, "the reconnect should finish").await;
    }
}

impl crate::transport::HostTransport for CountingSocket {
    fn sign_in<'a>(
        &'a self,
        row: &'a HostRow,
        _deadline: Duration,
        _startup: bool,
        _on_question: &'a mut (dyn FnMut(bool) + Send),
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
        if row.id == self.host {
            self.preflights.fetch_add(1, Ordering::Relaxed);
        }
        Box::pin(std::future::ready(Ok(())))
    }

    /// Model the batch-only SSH path. Its explanation belongs on a failed
    /// dial, never on a failed write in the helm before the dial.
    fn sign_in_unavailable(&self, row: &HostRow) -> Option<String> {
        row.ssh_access()?;
        crate::ssh::sign_in_unavailable(
            Path::new(&"x".repeat(256)),
            crate::ssh::SharedConnection::Supervisor,
        )
    }

    fn connect<'a>(
        &'a self,
        row: &'a HostRow,
    ) -> Pin<
        Box<dyn Future<Output = anyhow::Result<crate::transport::TransportConnection>> + Send + 'a>,
    > {
        Box::pin(async move {
            anyhow::ensure!(row.id == self.host, "not this test's host");
            self.dials.send_modify(|dials| *dials += 1);
            let (ours, theirs) = tokio::io::duplex(64 * 1024);
            tokio::spawn(farhelm_supervisor::service::handle_connection(
                Arc::clone(&self.supervisor),
                theirs,
            ));
            let (r, w) = tokio::io::split(ours);
            Ok(crate::transport::TransportConnection::plain((
                Box::new(r),
                Box::new(w),
            )))
        })
    }
}

/// Wait, bounded, until `host` reports another helm as its owner, and return
/// what Take over needs: the host identity and the owner's revision.
async fn owned_elsewhere(
    manager: &crate::manager::ConnectionManager,
    host: HostId,
) -> (String, String) {
    use crate::manager::HostState;
    let state = tokio::time::timeout(
        Duration::from_secs(5),
        manager.wait_for_state(host, |state| {
            matches!(state, HostState::OwnedElsewhere { .. })
        }),
    )
    .await
    .expect("the host should report the other helm as its owner")
    .expect("the host's actor is running");
    let HostState::OwnedElsewhere {
        host_identity,
        owner,
        ..
    } = state
    else {
        unreachable!("wait_for_state checks the phase");
    };
    (host_identity, owner.owner_revision)
}

/// Wait, bounded, until `host` shows connected, failing with `why`.
async fn connected(manager: &crate::manager::ConnectionManager, host: HostId, why: &str) {
    tokio::time::timeout(
        Duration::from_secs(5),
        manager.wait_for_state(host, crate::manager::HostState::is_connected),
    )
    .await
    .unwrap_or_else(|_| panic!("{why} (state {:?})", manager.state(host)))
    .expect("the host's actor is running");
}

/// Two helms and one real supervisor, at the point every cross-helm
/// take-over test starts from: helm "ours" has an ordinary SSH host that
/// selects GitHub token `git-work` and delivered it to the supervisor; helm
/// "other" then took the supervisor over as its local host, which removed
/// the token file (both asserted as premises). "Ours" now sees the host
/// owned elsewhere, with its choices and stamps unchanged.
///
/// Both helms have a delivery service, as every production helm does; the
/// local-host removal belongs to it. `ours_delivery` is the very instance
/// "ours" uses, so a test can hold the host's delivery lock.
struct TakeOverFixture {
    _root: tempfile::TempDir,
    token_file: PathBuf,
    socket: Arc<CountingSocket>,
    ours: Arc<crate::manager::ConnectionManager>,
    ours_store: HelmStore,
    ours_delivery: Arc<CredentialDelivery>,
    host: HostId,
    other: Arc<crate::manager::ConnectionManager>,
    other_socket: Arc<CountingSocket>,
}

impl TakeOverFixture {
    async fn new() -> Self {
        Self::with_ours_clock(None).await
    }

    /// [`Self::new`], with helm "ours" ordering its deliveries from `clock`
    /// instead of the wall clock when one is given.
    async fn with_ours_clock(clock: Option<OrderClock>) -> Self {
        use crate::manager::{Cadence, ConnectionManager};
        let root = tempfile::tempdir().unwrap();
        let state_dir = root.path().join("supervisor");
        let supervisor = farhelm_supervisor::service::Supervisor::new_with_exe(
            &state_dir,
            std::env::current_exe().unwrap(),
        )
        .await
        .unwrap();
        let cadence = Cadence {
            connect_backoff: Vec::new(),
            reprobe: Duration::from_secs(60),
            ..Cadence::default()
        };

        let ours_store = HelmStore::open(&root.path().join("ours.db")).await.unwrap();
        ours_store
            .create_credential(CreateCredential {
                name: "git-work".into(),
                kind: CredentialKind::GithubToken,
                secret: "fictional-github-token".into(),
            })
            .await
            .unwrap();
        let host = ours_store
            .add_ssh_host("user@build.example", None, None)
            .await
            .unwrap();
        ours_store
            .save_host_credentials(
                host,
                crate::credentials::StoredHostCredentials {
                    github_token_credential: Some("git-work".into()),
                    ..Default::default()
                },
                None,
            )
            .await
            .unwrap();
        let mut ours_delivery = CredentialDelivery::detached(ours_store.clone());
        if let Some(clock) = clock {
            Arc::get_mut(&mut ours_delivery)
                .expect("premise: nothing else holds the new service yet")
                .orders = DeliveryOrders::new(clock);
        }
        let socket = CountingSocket::new(Arc::clone(&supervisor), host);
        let ours = ConnectionManager::start_with_providers(
            ours_store.clone(),
            Arc::clone(&socket) as Arc<dyn crate::transport::HostTransport>,
            cadence.clone(),
            crate::environment::Providers::default(),
            Some(Arc::clone(&ours_delivery)),
        )
        .await
        .unwrap();
        let token_file = farhelm_common::github_token::host_file(&state_dir);
        connected(&ours, host, "the first helm should claim the supervisor").await;

        let other_store = HelmStore::open(&root.path().join("other.db"))
            .await
            .unwrap();
        let other_host = local_row(&other_store).await.id;
        let other_socket = CountingSocket::new(supervisor, other_host);
        let other = ConnectionManager::start_with_providers(
            other_store.clone(),
            other_socket.clone(),
            cadence,
            crate::environment::Providers::default(),
            Some(CredentialDelivery::detached(other_store)),
        )
        .await
        .unwrap();
        let fixture = Self {
            _root: root,
            token_file,
            socket,
            ours,
            ours_store,
            ours_delivery,
            host,
            other,
            other_socket,
        };
        assert_eq!(
            fixture.token().as_deref(),
            Some("fictional-github-token"),
            "premise: the first connect delivered the token"
        );
        let (identity, revision) = owned_elsewhere(&fixture.other, other_host).await;
        fixture
            .other
            .take_over(other_host, &identity, &revision)
            .unwrap();
        connected(
            &fixture.other,
            other_host,
            "the other helm should take over",
        )
        .await;
        assert_eq!(
            fixture.token(),
            None,
            "premise: taking over its local host removes the file the first helm delivered"
        );
        fixture
    }

    /// The token file's content in the supervisor's state directory, or
    /// `None` when there is none.
    fn token(&self) -> Option<String> {
        std::fs::read_to_string(&self.token_file).ok()
    }

    /// The host's delivery lock in `ours_delivery`, held, and the lock's
    /// reference count while nothing else of the host's delivery runs:
    /// every waiter holds a clone while it waits, so a count above it shows
    /// a pass waiting.
    async fn hold_delivery_lock(
        &self,
    ) -> (
        Arc<tokio::sync::Mutex<()>>,
        tokio::sync::OwnedMutexGuard<()>,
        usize,
    ) {
        let row = self
            .ours_store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == self.host)
            .unwrap();
        let lock = Arc::clone(&self.ours_delivery.entry(&row).serial);
        let held = Arc::clone(&lock).lock_owned().await;
        let idle = Arc::strong_count(&lock);
        (lock, held, idle)
    }

    async fn shutdown(self) {
        self.other.shutdown_and_wait().await;
        self.ours.shutdown_and_wait().await;
    }
}

/// Why it matters: a take-over means another helm owned the supervisor
/// until now and may have written or removed Farhelm's credential files
/// in its state directory. This helm's delivery stamps would still match
/// its unchanged choices, so without forgetting them the host would keep
/// whatever the other helm left (here, nothing) while Host settings shows
/// this helm's token. The other helm's side matters too: it manages no
/// credentials for its local host, so a file it finds there after taking
/// over can only be another helm's delivery, and must go.
///
/// Specified, against one real supervisor: helm "ours" delivers an
/// ordinary SSH host's GitHub token to it. Helm "other" takes the
/// supervisor over as its local host, and by the time it shows the host
/// connected the token file is gone (the fixture's premise). "Ours" then
/// takes it back with its choices and stamps unchanged, and by the time it
/// shows the host connected the file holds its token again.
#[farhelm_testtrace::test]
async fn a_take_over_settles_credential_files_whatever_the_stamps_say() {
    let f = TakeOverFixture::new().await;
    let (identity, revision) = owned_elsewhere(&f.ours, f.host).await;
    f.ours.take_over(f.host, &identity, &revision).unwrap();
    connected(
        &f.ours,
        f.host,
        "the first helm should take the supervisor back",
    )
    .await;
    assert_eq!(
        f.token().as_deref(),
        Some("fictional-github-token"),
        "taking back over redelivers although the stamps still matched"
    );
    f.shutdown().await;
}

/// The ownership refusal stays visible throughout Take over. Wait for
/// its new attempt number before reading the diagnostic Hosts receives.
async fn take_over_failure(
    manager: &crate::manager::ConnectionManager,
    host: HostId,
    attempt: u64,
) -> String {
    wait_until("the approved attempt fails", || {
        manager.status(host).unwrap().refusal_attempt > attempt
    })
    .await;
    owned_elsewhere(manager, host).await;
    manager
        .snapshots()
        .into_iter()
        .find(|row| row.id == host)
        .unwrap()
        .connection_failure
        .expect("Hosts must explain why this attempt stopped")
        .detail
}

/// Refuse the local write on either helm. The two host kinds record
/// cleanup differently but both have to stop before dialing and explain
/// what Retry will do with the user's existing confirmation.
async fn refuse_take_over_note(
    manager: &crate::manager::ConnectionManager,
    socket: &CountingSocket,
) {
    let host = socket.host;
    let (identity, revision) = owned_elsewhere(manager, host).await;
    let store = &manager.credential_delivery().unwrap().store;
    store
        .conn()
        .call("refuse delivery record writes", move |conn| {
            conn.execute_batch(
                "CREATE TRIGGER refuse_reset BEFORE UPDATE OF tensorlake_credential_delivery
                 ON hosts BEGIN SELECT RAISE(ABORT, 'fixture refusal'); END;",
            )?;
            let refused = conn
                .execute(
                    "UPDATE hosts SET tensorlake_credential_delivery = NULL WHERE id = ?1",
                    [host],
                )
                .unwrap_err();
            assert!(refused.to_string().contains("fixture refusal"));
            Ok(())
        })
        .await
        .unwrap();
    let attempt = manager.status(host).unwrap().refusal_attempt;
    let dials = *socket.dials.borrow();
    manager.take_over(host, &identity, &revision).unwrap();
    let detail = take_over_failure(manager, host, attempt).await;
    assert_eq!(*socket.dials.borrow(), dials, "no supervisor connection");
    for expected in [
        "Recording credential cleanup · SSH started: no",
        "couldn't record locally that credentials need cleanup",
        "this take-over attempt stopped before contacting this host's supervisor",
        "Retry or the next connection attempt will continue the take-over",
        "without asking you again",
        "unless Farhelm restarts or this host's connection settings change",
    ] {
        assert!(detail.contains(expected), "{detail}");
    }
    assert!(!detail.contains("SSH socket"), "{detail}");
    assert!(!detail.contains("fixture refusal"), "{detail}");
    store
        .conn()
        .call("allow delivery record writes", |conn| {
            conn.execute_batch("DROP TRIGGER refuse_reset")?;
            Ok(())
        })
        .await
        .unwrap();
}

/// Taking over without remembering cleanup could leave the other helm's
/// credentials in place after a restart. A failed save leaves the owner
/// connected and the confirmation good for Retry, both for an ordinary SSH
/// host and when the other helm takes it back as its local host (R-VFXDK).
#[farhelm_testtrace::test]
async fn no_take_over_is_sent_while_its_cleanup_cannot_be_recorded() {
    use crate::transport::HostTransport;
    let f = TakeOverFixture::new().await;
    let row = f
        .ours_store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == f.host)
        .unwrap();
    assert!(
        f.socket
            .sign_in_unavailable(&row)
            .expect("the SSH row's socket path must be too long")
            .contains("SSH socket")
    );
    let local = f.other_socket.host;
    let other_client = f.other.status(local).unwrap().client.expect("premise");
    refuse_take_over_note(&f.ours, &f.socket).await;
    let still = f
        .other
        .status(local)
        .unwrap()
        .client
        .expect("the other helm must still be connected");
    assert!(
        Arc::ptr_eq(&other_client, &still),
        "the owner's connection must not have been replaced"
    );
    assert_eq!(f.token(), None);

    f.socket.reconnect(&f.ours).await;
    assert_eq!(
        f.token().as_deref(),
        Some("fictional-github-token"),
        "Retry uses the approval that the failed attempt kept"
    );
    refuse_take_over_note(&f.other, &f.other_socket).await;
    assert_eq!(f.token().as_deref(), Some("fictional-github-token"));
    f.other_socket.reconnect(&f.other).await;
    assert!(!f.token_file.try_exists().unwrap());
    f.shutdown().await;
}

/// Waiting for the delivery lock spends the connection budget. No write
/// has failed and no dial has started, so neither is a truthful diagnosis.
#[farhelm_testtrace::test]
async fn a_take_over_deadline_reports_the_unfinished_cleanup_note() {
    let f = TakeOverFixture::new().await;
    let (identity, revision) = owned_elsewhere(&f.ours, f.host).await;
    let (lock, held, idle) = f.hold_delivery_lock().await;
    let attempt = f.ours.status(f.host).unwrap().refusal_attempt;
    let dials = *f.socket.dials.borrow();
    f.ours.take_over(f.host, &identity, &revision).unwrap();
    wait_until("the take-over waits for the delivery lock", || {
        Arc::strong_count(&lock) > idle
    })
    .await;
    tokio::time::pause();
    tokio::time::advance(crate::manager::Cadence::default().attempt_timeout).await;
    tokio::time::resume();
    let detail = take_over_failure(&f.ours, f.host, attempt).await;
    assert!(
        detail.contains("Recording credential cleanup · SSH started: no"),
        "{detail}"
    );
    assert!(detail.contains("did not complete"), "{detail}");
    assert!(
        detail.contains("waiting to record credential cleanup before taking over"),
        "{detail}"
    );
    assert!(!detail.contains("couldn't record"), "{detail}");
    assert!(!detail.contains("SSH socket"), "{detail}");
    assert_eq!(*f.socket.dials.borrow(), dials);
    drop(held);
    f.shutdown().await;
}

/// A local host runs no ordinary delivery pass. If only one removal
/// succeeds, the next connection still has to remove the other file,
/// without another approval or a host warning.
#[farhelm_testtrace::test]
async fn a_failed_take_over_removal_retries_locally_without_a_warning() {
    let f = TakeOverFixture::new().await;
    let (identity, revision) = owned_elsewhere(&f.ours, f.host).await;
    f.ours.take_over(f.host, &identity, &revision).unwrap();
    connected(&f.ours, f.host, "the SSH host should be ours again").await;
    assert_eq!(f.token().as_deref(), Some("fictional-github-token"));

    let local = f.other_socket.host;
    let (identity, revision) = owned_elsewhere(&f.other, local).await;
    // A directory at the launch file path makes unlink fail even as root.
    let path = recipe_credentials::host_file(f.token_file.parent().unwrap());
    std::fs::create_dir(&path).unwrap();
    f.other.take_over(local, &identity, &revision).unwrap();
    connected(
        &f.other,
        local,
        "a failed removal must not fail the connection",
    )
    .await;
    assert!(path.is_dir());
    assert!(!f.token_file.try_exists().unwrap(), "the other removal ran");
    assert_eq!(f.other.credential_delivery().unwrap().warning(local), None);

    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, b"{}").unwrap();
    assert!(path.is_file());
    f.other_socket.reconnect(&f.other).await;
    assert!(
        !path.try_exists().unwrap(),
        "the retry must remove the file"
    );
    assert_eq!(f.other.credential_delivery().unwrap().warning(local), None);
    f.shutdown().await;
}

/// Why it matters: recording the cleanup can have to wait for the host's
/// delivery lock, and a Retry or an edit can end the
/// attempt meanwhile. If the attempt had already asked for the take-over, or
/// had spent the approval, the user would get either stale stamps on a host
/// that is theirs or a confirmation they have to give again.
///
/// Specified, from the take-over fixture: "ours" takes the host back while
/// its delivery lock is held, so the attempt is seen waiting for the lock
/// (premise), with the other helm still the owner. A Retry then ends that
/// attempt, and its replacement waits on the same lock before dialing.
/// That next attempt still has the approval. By the time the host
/// shows connected, the token file holds this helm's token again.
#[farhelm_testtrace::test]
async fn a_take_over_attempt_cut_short_before_its_hello_keeps_the_approval() {
    let f = TakeOverFixture::new().await;
    let (identity, revision) = owned_elsewhere(&f.ours, f.host).await;
    let (lock, held, idle) = f.hold_delivery_lock().await;
    let dials = *f.socket.dials.borrow();
    f.ours.take_over(f.host, &identity, &revision).unwrap();
    wait_until("the take-over's attempt waits for the host's lock", || {
        Arc::strong_count(&lock) > idle
    })
    .await;
    assert!(
        f.other
            .state(f.other_socket.host)
            .is_some_and(|state| state.is_connected()),
        "no take-over may be sent before its cleanup is recorded"
    );
    let preflights = f.socket.preflights.load(Ordering::Relaxed);
    assert!(
        f.ours.retry_now(f.host).await.unwrap(),
        "premise: Retry reached the actor"
    );
    // The actor drops the first waiter before running the next preflight.
    // A lock reference alone could still belong to the first attempt.
    wait_until("Retry waits on the same delivery lock", || {
        f.socket.preflights.load(Ordering::Relaxed) > preflights && Arc::strong_count(&lock) > idle
    })
    .await;
    assert_eq!(*f.socket.dials.borrow(), dials);
    drop(held);

    connected(&f.ours, f.host, "the next connection should come up").await;
    assert_eq!(
        f.token().as_deref(),
        Some("fictional-github-token"),
        "the next attempt takes the host over and redelivers the token"
    );
    f.shutdown().await;
}

/// Why it matters: a helm's orders for a host start from its own clock and
/// its own delivery record, neither of which knows another helm's orders, so
/// one that takes a supervisor over from another helm can start below the
/// order the supervisor last applied. The supervisor then answers Behind rather than
/// writing, and unless the helm resends above that order, its choices never
/// reach the host after taking it back: the other helm's removal stays while
/// Host settings shows this helm's token.
///
/// Specified, from the take-over fixture with helm "ours" ordering from a
/// clock stuck at 1, far behind the wall clock that helm "other" orders its
/// removal from (premise: ours' last GitHub order is below the wall clock
/// read before the fixture started). "Ours" takes the host back, and by the
/// time it shows connected the token file holds its token again, the host
/// has no delivery warning, and ours' last GitHub order is above that wall
/// clock reading: it resent above the supervisor's order.
#[farhelm_testtrace::test]
async fn a_helm_whose_orders_start_below_the_supervisors_resends_above_them() {
    let started = wall_clock_micros();
    let f = TakeOverFixture::with_ours_clock(Some(Arc::new(|| 1))).await;
    let github_order = || {
        f.ours_delivery
            .orders
            .issued
            .lock()
            .unwrap()
            .get(&f.host)
            .map_or(0, |issued| issued.github_token)
    };
    assert!(
        github_order() < started,
        "premise: ours ordered its first delivery below the other helm's clock"
    );

    let (identity, revision) = owned_elsewhere(&f.ours, f.host).await;
    f.ours.take_over(f.host, &identity, &revision).unwrap();
    connected(
        &f.ours,
        f.host,
        "the first helm should take the supervisor back",
    )
    .await;
    assert_eq!(
        f.token().as_deref(),
        Some("fictional-github-token"),
        "the token is delivered although ours' first order was behind"
    );
    assert_eq!(f.ours_delivery.warning(f.host), None);
    assert!(
        github_order() > started,
        "ours resent above the supervisor's order, but its last order is {}",
        github_order()
    );
    f.shutdown().await;
}
