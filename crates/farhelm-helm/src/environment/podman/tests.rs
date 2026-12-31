//! Failure-boundary tests execute the real provider over bounded fake commands.
//! No process environment, container engine or user manager is changed.

use super::*;
use crate::environment::podman_probe::{
    CONTAINER_PLACE_UNVERIFIED, PlaceCommands, TEST_PLACE_IDENTITY, parse_place_identity,
    simulate_verified_place, ssh_place_unverified,
};
use std::sync::Mutex;

const ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const MOVED_ENDPOINT: &str = "fe001122aabbccddeeff001122aabbcc\n1001\n";

/// The valid initial probe identity, distinct from the image login account.
fn original_endpoint() -> PodmanPlaceIdentity {
    parse_place_identity(TEST_PLACE_IDENTITY).unwrap()
}

/// The command model distinguishes an absent resource from an unanswered
/// command and records actual mutators, so a refusal cannot pass merely by
/// returning the same error text as a destructive implementation.
#[derive(Default)]
struct Model {
    /// Fail the selected prerequisite with output meant only for the GUI.
    fail_probe_arg: Option<&'static str>,
    /// Change the host behind the same registry destination. The cached
    /// probe is deliberately free to retain its old observation.
    place_identity: Option<&'static str>,
    /// Move the alias after the initial lookup, when the create shell starts.
    move_on_scoped_run: bool,
    /// The first probe still sees the original endpoint before the alias moves.
    move_after_identity_read: bool,
    exists: bool,
    status: String,
    /// Inspection can omit the timestamp entirely. Podman returns an
    /// empty string when the selected recipe label is absent.
    created: Option<&'static str>,
    recipe: &'static str,
    helm: String,
    role: String,
    name: String,
    using_image: bool,
    image_exists: bool,
    /// An image name that is absent whatever `image_exists` says.
    absent_image: Option<&'static str>,
    /// Deployed images may be checkpoints, which cannot serve as base images.
    image_artifact: Option<&'static str>,
    /// An invalid listing must fail as a whole.
    invalid_listing: bool,
    lost_run: bool,
    helper_oracle: bool,
    /// A completed helper start can fail whether or not Podman created
    /// the container. The follow-up lookup still answers from `exists`.
    helper_failure: Option<CommandResult>,
    /// The session's selected image facts must already be durable at run.
    pending_session: Option<(HostId, PreparedImage)>,
    /// The Podman subcommand (`ps`, `rm`) whose reply waits for
    /// [`Commands::release`], standing in for a container host that has
    /// stopped answering. It is recorded before the wait, so a test can tell
    /// a command that reached the host from one never sent.
    hold: Option<&'static str>,
    /// How long every `podman ps` takes to answer, on the test's clock: a slow
    /// but healthy container host, which a paused clock lets a test measure.
    slow_listing: Option<Duration>,
    /// Limit `hold` and `invalid_listing` to the host at this destination, so
    /// a test can tell the host at fault from one that answers.
    fault_on: Option<&'static str>,
    commands: Vec<Vec<String>>,
}

/// The runner reads durable state at the send boundary, before returning its
/// scripted outcome. That oracle detects a name recorded after the send.
struct Commands {
    model: Mutex<Model>,
    store: HelmStore,
    place: HostId,
    /// Lets the held command (`Model::hold`) answer. A `Notify` keeps the
    /// permit if the release comes before the command reaches its wait.
    release: tokio::sync::Notify,
}

impl Commands {
    /// Start with an ordinary, already pulled base. Fail the helper run
    /// after checking its reservation and let the caller choose whether
    /// Podman left a container behind.
    fn refuse_helper(&self, code: i32, stderr: &str, exists: bool) {
        let mut model = self.model.lock().unwrap();
        model.helper_oracle = true;
        model.image_exists = true;
        model.image_artifact = Some("");
        model.exists = exists;
        model.helper_failure = Some(CommandResult {
            stderr: format!("{stderr}\n"),
            ..output(code, "private stdout")
        });
    }

    /// Read the registry at the requested boundary, including the pending
    /// binding before Podman has supplied a canonical container ID.
    async fn session_row(&self, host: HostId) -> crate::store::HostRow {
        let rows = self.store.list_hosts().await.unwrap();
        rows.into_iter()
            .find(|row| row.id == host)
            .expect("the session must still have its durable host row")
    }
}

#[async_trait::async_trait]
impl PlaceCommands for Commands {
    async fn run(&self, _: &BaseRoute, argv: &[String]) -> anyhow::Result<String> {
        use crate::environment::podman_probe::PLACE_IDENTITY_READ;

        if let Some(arg) = self.model.lock().unwrap().fail_probe_arg
            && argv.last().is_some_and(|last| last == arg)
        {
            anyhow::bail!("private-marker");
        }
        Ok(match argv[0].as_str() {
            "uname" if argv[1] == "-s" => "Linux".into(),
            "uname" => "x86_64".into(),
            "sh" if argv[2] == PLACE_IDENTITY_READ => {
                let mut model = self.model.lock().unwrap();
                let checked = model.place_identity.unwrap_or(TEST_PLACE_IDENTITY);
                if std::mem::take(&mut model.move_after_identity_read) {
                    model.place_identity = Some(MOVED_ENDPOINT);
                }
                checked.into()
            }
            "sh" => "/usr/bin/podman".into(),
            "/usr/bin/podman" => serde_json::json!({"version":{"Version":"4.9.3"},
                "host":{"security":{"rootless":true},"cgroupVersion":"v2","cgroupManager":"systemd"}}).to_string(),
            "busctl" => r#"{"type":"as","data":[]}"#.into(),
            "systemd-run" | "systemctl" => String::new(),
            other => panic!("unexpected probe program {other}"),
        })
    }

    async fn run_bounded(
        &self,
        route: &BaseRoute,
        argv: &[String],
        bound: Duration,
        proof: Option<&str>,
    ) -> anyhow::Result<CommandResult> {
        let faulty = self.model.lock().unwrap().fault_on.is_none_or(
            |at| matches!(route, BaseRoute::Ssh { destination, .. } if destination == at),
        );
        {
            let mut model = self.model.lock().unwrap();
            if model.move_on_scoped_run && argv.iter().any(|arg| arg == "systemd-run") {
                model.move_on_scoped_run = false;
                model.place_identity = Some(MOVED_ENDPOINT);
            }
        }
        simulate_verified_place(argv, self.endpoint_identity(), |argv| {
            self.engine(argv, bound, faulty, proof)
        })
        .await
    }

    /// Only the proxy-directory test sends a private script. Fail the
    /// login before the script runs, after a successful host check.
    async fn run_with_input(
        &self,
        route: &BaseRoute,
        argv: &[String],
        input: &[u8],
        timeout: Duration,
        mask_error: &(dyn for<'a> Fn(&'a str) -> String + Sync),
    ) -> anyhow::Result<CommandResult> {
        assert!(input.ends_with(b"systemctl --user show-environment"));
        crate::environment::podman_probe::interrupted_login()
            .run_with_input(route, argv, input, timeout, mask_error)
            .await
    }
}

impl Commands {
    /// The command reads the current endpoint independently of its probe.
    fn endpoint_identity(&self) -> &'static str {
        self.model
            .lock()
            .unwrap()
            .place_identity
            .unwrap_or(TEST_PLACE_IDENTITY)
    }

    /// Only commands that pass verification reach the modeled engine.
    /// `faulty` says whether the scripted host faults apply to this route.
    async fn engine(
        &self,
        argv: &[String],
        bound: Duration,
        faulty: bool,
        proof: Option<&str>,
    ) -> anyhow::Result<CommandResult> {
        assert!(!bound.is_zero(), "every real provider command is bounded");
        let (helper_oracle, lost_run, pending_session) = {
            let mut model = self.model.lock().unwrap();
            model.commands.push(argv.to_vec());
            (
                model.helper_oracle,
                model.lost_run,
                model.pending_session.clone(),
            )
        };
        if argv[0] == "systemd-run" {
            assert!(argv.iter().any(|arg| arg == "/usr/bin/podman"));
            assert!(argv.iter().any(|arg| arg == "--scope"));
            assert!(argv.iter().any(|arg| arg == "--collect"));
            if helper_oracle {
                let offset = argv
                    .iter()
                    .position(|arg| arg == "--name")
                    .expect("helper run");
                let (_, state) = self.store.tensorlake_recipe_row("dev").await?.unwrap();
                let state = &state.podman[&self.place];
                assert_eq!(
                    state.builder_container_id.as_deref(),
                    Some(argv[offset + 1].as_str()),
                    "the durable name must precede the first run send"
                );
                assert!(
                    state.build_started_at.is_some(),
                    "an interrupted send needs its settle marker"
                );
                if let Some(mut failure) = self.model.lock().unwrap().helper_failure.take() {
                    // A noisy shell can echo the proof. Only the command's
                    // own diagnosis should make it through intact.
                    failure
                        .stderr
                        .push_str(proof.expect("a helper runs at a verified place"));
                    return Ok(failure);
                }
            }
            if lost_run {
                // A lost reply can require recovery after a crash. Read the
                // session's facts from the store at send, before any reply.
                if let Some((host, image)) = pending_session {
                    let offset = argv.iter().position(|arg| arg == "--name").unwrap();
                    let binding = self.session_row(host).await.podman.unwrap();
                    assert_eq!(binding.name, argv[offset + 1]);
                    assert_eq!(binding.login_user().unwrap(), image.login);
                    assert!(binding.pending_create_at.is_some());
                    assert_eq!(binding.place_identity, Some(original_endpoint()));
                    assert_eq!(
                        self.store.podman_prepared_install(host).await.unwrap(),
                        Some(image.facts)
                    );
                }
                anyhow::bail!("scripted lost run reply");
            }
            return Ok(output(0, ID));
        }
        assert_eq!(
            argv[0], "/usr/bin/podman",
            "private absolute probe path is the only executable"
        );
        if argv[1] == "pull" {
            let (_, state) = self.store.tensorlake_recipe_row("dev").await?.unwrap();
            assert!(state.podman[&self.place].builder_container_id.is_some());
            return Ok(output(125, ""));
        }
        let (held, slow) = {
            let model = self.model.lock().unwrap();
            (model.hold, model.slow_listing)
        };
        if faulty && held.is_some() && argv.get(1).map(String::as_str) == held {
            self.release.notified().await;
        }
        if let Some(slow) = slow
            && argv.get(1).is_some_and(|arg| arg == "ps")
        {
            // sleep-ok: the scripted host's answer time is the measured quantity, on the test's paused clock.
            tokio::time::sleep(slow).await;
        }
        let mut model = self.model.lock().unwrap();
        let args = &argv[1..];
        let projected = args
            .get(2..4)
            .is_some_and(|flags| flags == ["--format", CONTAINER_INSPECTION]);
        Ok(match (args[0].as_str(), args.get(1).map(String::as_str)) {
            ("container", Some("exists")) => output(
                if model.place_identity.is_none() && model.exists {
                    0
                } else {
                    1
                },
                "",
            ),
            ("container", Some("inspect")) if projected => {
                let mut item = serde_json::json!({
                    "Id": ID, "Name": model.name, "Status": model.status,
                    "Labels":{"farhelm.helm":model.helm,"farhelm.role":model.role,"farhelm.recipe":model.recipe}
                });
                if let Some(created) = model.created {
                    assert!(CONTAINER_INSPECTION.contains("{{json .Created}}"));
                    item["Created"] = created.into();
                }
                output(0, &item.to_string())
            }
            ("rm", _) => {
                model.exists = false;
                output(0, ID)
            }
            ("pause" | "unpause", Some("--")) => {
                assert_eq!(args[2], ID);
                let pause = args[0] == "pause";
                assert_eq!(model.status, if pause { "running" } else { "paused" });
                model.status = if pause { "paused" } else { "running" }.into();
                output(0, ID)
            }
            ("image", Some("exists")) => output(
                if model.place_identity.is_none()
                    && model.image_exists
                    && model.absent_image != args.last().map(String::as_str)
                {
                    0
                } else {
                    1
                },
                "",
            ),
            ("image", Some("inspect")) => {
                assert_eq!(&args[2..5], ["--format", IMAGE_INSPECTION, "--"]);
                output(
                    0,
                    &serde_json::json!({"Id": ID, "Labels":{
                        "farhelm.helm":model.helm, "farhelm.recipe":"dev",
                        "farhelm.artifact": model.image_artifact.unwrap_or("software")
                    }})
                    .to_string(),
                )
            }
            ("image", Some("rm")) => {
                model.image_exists = false;
                output(0, ID)
            }
            ("ps", _)
                if args
                    .iter()
                    .any(|arg| arg.starts_with("label=farhelm.helm=")) =>
            {
                assert!(args.iter().any(|arg| arg == "--no-trunc"));
                assert!(args.ends_with(&["--format".into(), "{{.ID}}".into()]));
                let listed = if faulty && model.invalid_listing {
                    "unexpected header"
                } else if model.exists {
                    ID
                } else {
                    ""
                };
                output(0, listed)
            }
            ("ps", _) => {
                assert!(args.iter().any(|arg| arg.starts_with("ancestor=")));
                assert!(args.iter().any(|arg| arg == "--all"));
                assert!(args.iter().any(|arg| arg == "--no-trunc"));
                assert!(args.ends_with(&["--format".into(), "{{.ID}} {{.Names}}".into()]));
                if faulty && model.invalid_listing {
                    output(0, "aaaaaaaaaaaa short")
                } else if model.using_image {
                    output(0, &format!("{ID} {}", model.name))
                } else {
                    output(0, "")
                }
            }
            other => panic!("unexpected provider command {other:?}: {args:?}"),
        })
    }
}

/// Fake exits retain nonzero statuses so exists can distinguish absence.
fn output(code: i32, text: &str) -> CommandResult {
    CommandResult {
        code: Some(code),
        signal: None,
        stdout: text.as_bytes().to_vec(),
        stderr: String::new(),
    }
}

/// Installer work is outside these ownership tests. Calling it would mean
/// the tested boundary accidentally started an unrelated preparation engine.
struct NoInstaller;
#[async_trait::async_trait]
impl EnvironmentPreparer for NoInstaller {
    async fn prepare(
        &self,
        _: &RemoteRoute,
        _: std::path::PathBuf,
    ) -> anyhow::Result<crate::environment::recipes::PreparedInstallFacts> {
        panic!("this test must not install a supervisor")
    }
}

/// Creation-only tests consume an already selected artifact, so no preparation
/// may be revealed and no second progress engine is needed.
struct Progress;
#[async_trait::async_trait]
impl PreparationProgress for Progress {
    async fn needed(&self) {
        panic!("creation consumes its selected artifact without preparing another image")
    }
    async fn step(&self, _: String) {}
}

/// A complete catalog and warm route establish all local prerequisites. The
/// real shared registry is retained, so source/deletion admission is exercised.
async fn fixture() -> (tempfile::TempDir, Podman, Arc<Commands>, HostId) {
    let directory = tempfile::tempdir().unwrap();
    let store = HelmStore::open(&directory.path().join("helm.db"))
        .await
        .unwrap();
    let place = store
        .add_ssh_host("place.example", None, None)
        .await
        .unwrap();
    let (provider, commands) = fixture_on(store, place).await;
    provider
        .0
        .places
        .fresh(&provider.0.store, place)
        .await
        .unwrap();
    (directory, provider, commands, place)
}

/// Register a second container host and check it, so the leftover listing
/// asks it as well.
async fn second_place(provider: &Podman) -> HostId {
    let store = &provider.0.store;
    let second = store
        .add_ssh_host("second.example", None, None)
        .await
        .unwrap();
    provider
        .0
        .places
        .runtime(store, second, None)
        .await
        .unwrap();
    second
}

/// Build the command model without probing, so the caller can observe
/// first contact or warm the route before testing a later boundary.
async fn fixture_on(store: HelmStore, place: HostId) -> (Podman, Arc<Commands>) {
    crate::environment::recipes::tests_support::create(&store, "dev").await;
    let tag = crate::tensorlake::config::helm_tag(&store.registry_namespace().await.unwrap());
    let commands = Arc::new(Commands {
        store: store.clone(),
        place,
        model: Mutex::new(Model {
            helm: tag,
            role: "session".into(),
            recipe: "dev",
            status: "running".into(),
            name: "farhelm-sess-test".into(),
            ..Default::default()
        }),
        release: tokio::sync::Notify::new(),
    });
    let places = PodmanPlaces::with_commands(commands.clone());
    let delivery =
        crate::provisioning::credential_delivery::CredentialDelivery::detached(store.clone());
    let tensorlake = crate::tensorlake::Tensorlake::detached(store.clone());
    let provider = Podman::new(
        store,
        places,
        delivery,
        tensorlake.builds().clone(),
        Arc::new(NoInstaller),
    );
    (provider, commands)
}

/// A late startup failure can prevent the script that reads the
/// manager environment inside a container. Keep the advice through
/// script error handling, but discard both streams (R-Q0BDK).
#[farhelm_testtrace::test]
async fn a_noisy_proxy_directory_read_keeps_only_the_startup_advice() {
    let (_directory, provider, _, host) = fixture().await;
    let user = ContainerUser {
        name: "ubuntu".into(),
        uid: 1000,
        home: "/home/ubuntu".into(),
    };
    let error = provider
        .proxy_directory(PlaceTarget::claimed(host, &original_endpoint()), ID, &user)
        .await
        .unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        crate::ssh::startup_banner::StartupBannerError::Ended.to_string()
    );
    assert!(!format!("{error:#?}").contains("private-greeting"));
    assert!(!format!("{error:#?}").contains("refused"));
}

/// The reconnect log and an agent's launch refusal share the same
/// observation as the GUI. Both an early uname failure and the last,
/// optional identity read must keep the command detail local.
#[farhelm_testtrace::test]
async fn cached_probe_errors_keep_command_output_in_the_gui() {
    use crate::environment::podman_probe::PLACE_IDENTITY_READ;
    for arg in ["-s", PLACE_IDENTITY_READ] {
        let (_directory, provider, commands, host) = fixture().await;
        let row = commands.session_row(host).await;
        provider.0.places.ready(&row).unwrap();
        commands.model.lock().unwrap().fail_probe_arg = Some(arg);
        provider.0.places.invalidate_check(host);
        let expected = original_endpoint();
        let error = provider
            .place(PlaceTarget::claimed(host, &expected))
            .await
            .err()
            .unwrap();
        assert!(!format!("{error:#} {error:#?}").contains("private-marker"));
        assert!(
            error
                .downcast_ref::<crate::diagnostic::CommandFailure>()
                .unwrap()
                .detail()
                .contains("private-marker")
        );
        let reason = |places: Vec<EnvironmentPlace>| {
            places
                .into_iter()
                .find(|p| p.place == Place::PodmanHost(host))
                .unwrap()
                .reason
                .unwrap()
        };
        let desktop = reason(provider.places_for_gui().await.unwrap());
        assert!(desktop.contains("private-marker"), "{desktop}");
        assert_eq!(
            provider.0.places.view(&row, &[]).unwrap().reason.unwrap(),
            desktop
        );
        let admission = reason(provider.places().await.unwrap());
        assert_eq!(admission, error.to_string());
        assert_eq!(
            provider.0.places.ready(&row).err().unwrap().to_string(),
            admission
        );
    }
}

/// The entrypoint error can come after Podman has created the container.
/// Keep its reserved name for cleanup in that case. A confirmed absence
/// instead allows an immediate retry. Both paths must preserve the engine
/// diagnosis while masking the place proof.
#[farhelm_testtrace::test]
async fn missing_init_reports_systemd_and_settles_only_an_absent_helper() {
    for exists in [false, true] {
        let (_directory, provider, commands, place) = fixture().await;
        let (expected, _, ready) = provider.place(place).await.unwrap();
        commands.refuse_helper(127, "stat /sbin/init: no such file or directory", exists);
        let error = provider
            .helper(
                "dev",
                &expected,
                ready.identity.as_ref().unwrap(),
                "build",
                HelperBase::Pull("user/base"),
            )
            .await
            .unwrap_err();
        assert!(error.is::<CreateRefused>(), "{error:#}");
        assert_eq!(
            error.to_string(),
            "This image does not contain systemd (/sbin/init was not found). \
            Choose an image that boots systemd. Podman could not start the container (exit status 127): stat /sbin/init: no such file or directory\n<redacted>"
        );

        let saved = provider.state("dev", place).await.unwrap();
        let model = commands.model.lock().unwrap();
        let run = model
            .commands
            .iter()
            .find(|args| args[0] == "systemd-run")
            .unwrap();
        assert!(
            run.windows(2)
                .any(|pair| pair == ["--entrypoint", "/sbin/init"])
        );
        let name = &run[run.iter().position(|arg| arg == "--name").unwrap() + 1];
        assert!(
            model
                .commands
                .iter()
                .any(|args| args[1..] == ["container", "exists", "--", name.as_str()])
        );
        assert_eq!(saved.builder_container_id.as_ref(), exists.then_some(name));
        assert_eq!(saved.build_started_at.is_some(), exists);
    }
}

/// The wrapper, the transport and Podman can all fail before init runs.
/// Only an exit naming the missing entrypoint we requested warrants advice
/// to change the image. Bootstrap asks for a shell even if a diagnostic
/// happens to mention /sbin/init.
#[farhelm_testtrace::test]
async fn other_start_failures_do_not_blame_systemd() {
    for (base, code, stderr) in [
        (HelperBase::Pull("user/base"), 127, "systemd-run not found"),
        (
            HelperBase::Pull("user/base"),
            125,
            "error starting /sbin/init",
        ),
        (
            HelperBase::Pull("user/base"),
            126,
            "cannot invoke /sbin/init",
        ),
        (
            HelperBase::Pull("user/base"),
            255,
            "lost connection starting /sbin/init",
        ),
        (HelperBase::Bootstrap, 127, "cannot find /sbin/init"),
    ] {
        let (_directory, provider, commands, place) = fixture().await;
        let (expected, _, ready) = provider.place(place).await.unwrap();
        commands.refuse_helper(code, stderr, false);
        let error = provider
            .helper(
                "dev",
                &expected,
                ready.identity.as_ref().unwrap(),
                "build",
                base,
            )
            .await
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("the container could not start (exit status {code}): {stderr}\n<redacted>")
        );
    }
}

/// An unanswered helper send retains its pre-send name. Retrying cleanup
/// cannot erase that ownership on a recent absent lookup, or delete a name
/// collision whose labels belong to another helm.
#[farhelm_testtrace::test]
async fn interrupted_helper_send_retains_name_and_revalidates_collision_labels() {
    let (_directory, provider, commands, place) = fixture().await;
    {
        let mut model = commands.model.lock().unwrap();
        model.helper_oracle = true;
        model.lost_run = true;
    }
    let (expected, _, ready) = provider.place(place).await.unwrap();
    let identity = ready.identity.as_ref().unwrap();
    assert!(
        provider
            .helper(
                "dev",
                &expected,
                identity,
                "build",
                HelperBase::Built("user/base")
            )
            .await
            .is_err()
    );
    let saved = provider.state("dev", place).await.unwrap();
    assert!(
        saved
            .builder_container_id
            .as_deref()
            .unwrap()
            .starts_with("farhelm-build-")
    );
    assert!(provider.reconcile_helpers("dev", place).await.is_err());
    {
        let mut model = commands.model.lock().unwrap();
        model.exists = true;
        model.helm = "another-helm".into();
        model.role = "build".into();
        model.name = saved.builder_container_id.clone().unwrap();
    }
    assert!(provider.reconcile_helpers("dev", place).await.is_err());
    assert_eq!(
        provider
            .state("dev", place)
            .await
            .unwrap()
            .builder_container_id,
        saved.builder_container_id
    );
    assert!(
        !commands
            .model
            .lock()
            .unwrap()
            .commands
            .iter()
            .any(|argv| argv.get(1).is_some_and(|arg| arg == "rm"))
    );
}

/// A stop after removal can leave a recent, canonical helper on record.
/// Its absence settles it immediately. Waiting for a possible late create
/// makes sense only while the record still holds a reserved name.
#[farhelm_testtrace::test]
async fn retry_clears_a_recent_canonical_helper_after_confirming_absence() {
    let (_directory, provider, commands, place) = fixture().await;
    for preparing in [false, true] {
        provider
            .edit("dev", place, move |state| {
                if preparing {
                    state.preparer_container_id = Some(ID.into());
                    state.prepare_started_at = Some(now());
                } else {
                    state.builder_container_id = Some(ID.into());
                    state.build_started_at = Some(now());
                }
            })
            .await
            .unwrap();
        {
            let mut model = commands.model.lock().unwrap();
            assert!(!model.exists);
            model.commands.clear();
        }
        provider.reconcile_helpers("dev", place).await.unwrap();
        assert!(!provider.state("dev", place).await.unwrap().needs_cleanup());
        let model = commands.model.lock().unwrap();
        assert!(model.commands.iter().any(|argv| argv.ends_with(&[
            "exists".into(),
            "--".into(),
            ID.into()
        ])));
        assert!(!model.commands.iter().any(|argv| is_podman(argv, "rm")));
    }
}

/// The selected login and install facts become durable before run. A lost
/// reply can be retried without creating a second container or selecting a
/// newer checkpoint; recent absence retains the original pending outcome.
/// The early retry brings the prepared image, as every create the app sends
/// does. Without an image it would be refused for that instead, and the test
/// would pass even if nothing held back a second create.
#[farhelm_testtrace::test]
async fn lost_session_create_records_login_and_refuses_an_automatic_second_run() {
    let (_directory, provider, commands, place) = fixture().await;
    commands.model.lock().unwrap().lost_run = true;
    let host = provider
        .0
        .store
        .register_pending_session_container(
            "farhelm-sess-pending".into(),
            "dev".into(),
            place,
            None,
        )
        .await
        .unwrap();
    let row = commands.session_row(host).await;
    assert!(
        row.podman.as_ref().unwrap().login.is_none(),
        "pending registration invents no account"
    );
    let binding = row.environment_binding().unwrap();
    let facts = crate::environment::recipes::PreparedInstallFacts {
        home: "/home/ubuntu".into(),
        farhelm_path: "/home/ubuntu/.local/lib/farhelm/farhelm".into(),
        state_dir: "/home/ubuntu/.local/state/farhelm".into(),
        farhelm_version: farhelm_proto::BUILD_VERSION.into(),
    };
    let image = PreparedImage {
        id: ID.into(),
        prepared_at: now(),
        farhelm_version: farhelm_proto::BUILD_VERSION.into(),
        source_image: ID.into(),
        facts: facts.clone(),
        login: ContainerUser {
            name: "ubuntu".into(),
            home: "/home/ubuntu".into(),
            uid: 1000,
        },
    };
    commands.model.lock().unwrap().pending_session = Some((host, image.clone()));
    let guard = provider
        .0
        .builds
        .lock_podman_use("dev", place)
        .await
        .unwrap();
    assert!(
        provider
            .create(
                &binding,
                Some(PreparedArtifact::Podman(PreparedContainer {
                    image: image.clone(),
                    guard
                })),
                &Progress
            )
            .await
            .is_err()
    );
    let row = commands.session_row(host).await;
    assert_eq!(row.podman.as_ref().unwrap().login_user().unwrap().uid, 1000);
    assert!(row.podman.as_ref().unwrap().pending_create_at.is_some());
    assert_eq!(
        provider
            .0
            .store
            .podman_prepared_install(host)
            .await
            .unwrap(),
        Some(facts)
    );
    let guard = provider
        .0
        .builds
        .lock_podman_use("dev", place)
        .await
        .unwrap();
    let refusal = provider
        .create(
            &row.environment_binding().unwrap(),
            Some(PreparedArtifact::Podman(PreparedContainer {
                image: image.clone(),
                guard,
            })),
            &Progress,
        )
        .await
        .err()
        .expect("the first create may still be running");
    assert!(
        refusal
            .to_string()
            .contains("an unanswered container create may still be running"),
        "{refusal:#}"
    );
    // A retry past the uncertainty window can see absence at the original
    // endpoint. Move the alias only as the scoped create starts.
    assert!(
        provider
            .0
            .store
            .set_podman_pending_create(host, Some(0))
            .await
            .unwrap()
    );
    let row = commands.session_row(host).await;
    assert_eq!(row.podman.as_ref().unwrap().pending_create_at, Some(0));
    commands.model.lock().unwrap().move_on_scoped_run = true;
    let guard = provider
        .0
        .builds
        .lock_podman_use("dev", place)
        .await
        .unwrap();
    let error = provider
        .create(
            &row.environment_binding().unwrap(),
            Some(PreparedArtifact::Podman(PreparedContainer { image, guard })),
            &Progress,
        )
        .await
        .err()
        .expect("an explicit retry must not send the create to the new endpoint");
    assert_eq!(error.to_string(), ssh_place_unverified());
    assert_eq!(commands.endpoint_identity(), MOVED_ENDPOINT);
    let pending = commands.session_row(host).await.podman.unwrap();
    assert_eq!(pending.place_identity, Some(original_endpoint()));
    assert!(
        pending.pending_create_at.is_some_and(|at| at > 0),
        "the send intent must have reached the store before the shell refused"
    );
    assert_eq!(
        commands
            .model
            .lock()
            .unwrap()
            .commands
            .iter()
            .filter(|argv| argv[0] == "systemd-run")
            .count(),
        1
    );
}

/// Record the creation request at the point where the helm has committed
/// the login and endpoint but has yet to learn the container ID.
async fn pending_container(
    commands: &Commands,
    sent: i64,
) -> (HostId, crate::environment::recipes::PreparedInstallFacts) {
    let store = &commands.store;
    let place = commands.place;
    let host = store
        .register_pending_session_container("farhelm-sess-test".into(), "dev".into(), place, None)
        .await
        .unwrap();
    let row = commands.session_row(host).await;
    let facts = crate::environment::recipes::PreparedInstallFacts {
        home: "/home/ubuntu".into(),
        farhelm_path: "/home/ubuntu/farhelm".into(),
        state_dir: "/home/ubuntu/state".into(),
        farhelm_version: farhelm_proto::BUILD_VERSION.into(),
    };
    assert!(
        store
            .set_podman_prepared_create(
                crate::store::PodmanInstallGuard::of(&row).unwrap(),
                sent,
                &facts,
                &ContainerUser {
                    name: "ubuntu".into(),
                    home: facts.home.to_str().unwrap().to_owned(),
                    uid: 1000
                },
                Some(&original_endpoint()),
            )
            .await
            .unwrap()
    );
    (host, facts)
}

/// An empty lookup can miss a create still in progress. Delete must explain
/// when to retry and keep the original request time so each attempt leaves
/// the same deadline. After 15 minutes an empty lookup permits removal.
#[farhelm_testtrace::test]
async fn delete_waits_fifteen_minutes_from_the_unanswered_create() {
    let (_directory, provider, commands, _) = fixture().await;
    let sent = now() - 14 * 60;
    let (host, _) = pending_container(&commands, sent).await;
    let row = commands.session_row(host).await;
    let pending = row.podman.as_ref().unwrap();
    assert_eq!(pending.pending_create_at, Some(sent));
    assert!(pending.container_id.is_none());
    assert!(!commands.model.lock().unwrap().exists);

    let refusal = provider
        .destroy(&row.environment_binding().unwrap())
        .await
        .err()
        .expect("the original create may still finish");
    assert_eq!(
        refusal.to_string(),
        "The container may still be starting, so its entry stays in the list for now. Wait until 15 minutes after Farhelm asked to create it, then try Delete container in Hosts."
    );
    let retained = commands.session_row(host).await.podman.unwrap();
    assert_eq!(retained.pending_create_at, Some(sent));
    assert!(retained.container_id.is_none());

    // Age the stored request instead of waiting for the wall clock.
    let expired = now() - 15 * 60;
    assert!(
        commands
            .store
            .set_podman_pending_create(host, Some(expired))
            .await
            .unwrap()
    );
    let row = commands.session_row(host).await;
    assert_eq!(
        row.podman.as_ref().unwrap().pending_create_at,
        Some(expired)
    );
    let proof = provider
        .destroy(&row.environment_binding().unwrap())
        .await
        .unwrap();
    assert_eq!(proof.host(), host);
}

/// A connected container with an admitted install and cached session. Both
/// lifecycle and deletion need the real actor checking the modeled engine.
async fn connected_container() -> (crate::rest_harness::Harness, Podman, Arc<Commands>, HostId) {
    use crate::rest_harness::{FleetBuilder, HostScript, session};

    let (builder, place) = FleetBuilder::new()
        .await
        .ssh("container-place.test", HostScript::default())
        .await;
    let (provider, commands) = fixture_on(builder.store().clone(), place).await;
    provider
        .0
        .places
        .fresh(&provider.0.store, place)
        .await
        .unwrap();
    let harness = builder.podman(Arc::new(provider.clone())).start().await;
    let store = &harness.store;
    let (host, facts) = pending_container(&commands, now()).await;
    assert!(store.set_podman_container_id(host, ID).await.unwrap());
    let row = commands.session_row(host).await;
    assert!(
        store
            .admit_podman_install(
                crate::store::PodmanInstallGuard::of(&row).unwrap(),
                facts.farhelm_path.to_str().unwrap(),
                facts.state_dir.to_str().unwrap(),
            )
            .await
            .unwrap()
    );
    commands.model.lock().unwrap().exists = true;
    harness.fleet.edit(host, |script| {
        script.identity = Some("sandbox-install".into());
        script.sessions = vec![session("keep-me", 1_700_000_000)];
    });
    harness.manager.sync_registry().await.unwrap();
    harness.await_refreshed_as(host, "sandbox-install", 1).await;
    (harness, provider, commands, host)
}

/// A missing container and a place that moved can both produce an empty
/// lookup. Only verified absence should give the cached session deletion
/// advice. A later failed verification must withdraw it on the same phase.
#[farhelm_testtrace::test]
async fn only_a_verified_missing_container_is_reported_gone() {
    use crate::manager::HostState;
    let (harness, _, commands, host) = connected_container().await;
    let environment = async || {
        crate::hosts::host_views(&harness.state)
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap()
            .environment
            .unwrap()
    };
    let binding = commands.session_row(host).await.podman.unwrap();
    assert_eq!(binding.place_identity, Some(original_endpoint()));
    assert_eq!(binding.container_id.as_deref(), Some(ID));
    assert!(!environment().await.confirmed_missing);

    commands.model.lock().unwrap().exists = false;
    assert!(harness.manager.retry_now(host).await.unwrap());
    let state = harness
        .await_state(host, |state| matches!(state, HostState::Unreachable { .. }))
        .await;
    // The last failure can still be visible after the next status check.
    assert!(
        matches!(&state, HostState::Unreachable { last_error, .. }
        if last_error.contains("Delete this host only if Hosts still says")),
        "{state:?}"
    );
    assert!(environment().await.confirmed_missing);

    commands.model.lock().unwrap().place_identity = Some(MOVED_ENDPOINT);
    assert!(harness.manager.retry_now(host).await.unwrap());
    harness.await_state(host, |state| matches!(state, HostState::Unreachable { last_error, .. } if last_error.contains(CONTAINER_PLACE_UNVERIFIED))).await;
    assert!(!environment().await.confirmed_missing);
    assert_eq!(harness.store.cached_sessions(host).await.unwrap().len(), 1);

    {
        let mut model = commands.model.lock().unwrap();
        model.place_identity = None;
        model.exists = true;
    }
    assert!(harness.manager.retry_now(host).await.unwrap());
    harness.await_refreshed_as(host, "sandbox-install", 1).await;
    assert!(!environment().await.confirmed_missing);
}

/// A stopped container found on a later create stays registered. Resume
/// is still actionable there, so recovery should keep suggesting it.
#[farhelm_testtrace::test]
async fn an_existing_exited_container_still_offers_resume() {
    let (harness, provider, commands, host) = connected_container().await;
    let row = commands.session_row(host).await;
    assert_eq!(
        row.podman.as_ref().unwrap().container_id.as_deref(),
        Some(ID)
    );
    commands.model.lock().unwrap().status = "exited".into();
    let refusal = provider
        .create(&row.environment_binding().unwrap(), None, &Progress)
        .await
        .err()
        .expect("the existing container is stopped");
    assert!(
        refusal.to_string().contains("exited; use Resume"),
        "{refusal:#}"
    );
    assert!(commands.model.lock().unwrap().exists);
    assert!(harness.manager.state(host).is_some());
}

/// A connected actor makes no background Podman checks. Even inspection
/// here would mean a lifecycle request got past the container's seal.
#[farhelm_testtrace::test]
async fn sealed_container_refuses_lifecycle_before_inspection() {
    let (harness, _, commands, host) = connected_container().await;
    let calls = commands.model.lock().unwrap().commands.len();
    crate::environment::lifecycle::assert_sealed_refusals(&harness, host).await;
    assert_eq!(commands.model.lock().unwrap().commands.len(), calls);
}

/// A Podman pause must publish the same attribution the helm would recover
/// after restart. Repeating Suspend keeps that pair without another pause.
/// Only Resume unpauses the container and retires the pair.
#[farhelm_testtrace::test]
async fn podman_suspend_publishes_and_preserves_the_recorded_cause() {
    use crate::environment::lifecycle::{LifecycleOp, change};
    use crate::manager::HostState;
    use farhelm_proto::SuspendCause;

    let (harness, _, commands, host) = connected_container().await;
    let mut previous = None;
    for _ in 0..2 {
        change(
            &harness.state,
            host,
            LifecycleOp::Suspend(SuspendCause::User),
        )
        .await
        .unwrap();
        let saved = commands
            .session_row(host)
            .await
            .environment_suspension
            .unwrap();
        assert_eq!(saved.cause, SuspendCause::User);
        assert!(saved.at > 0);
        assert!(matches!(harness.manager.state(host),
            Some(HostState::Suspended { suspension: Some(shown), .. }) if shown == saved));
        if let Some(first) = previous.replace(saved) {
            assert_eq!(first, saved);
        }
    }
    change(&harness.state, host, LifecycleOp::Resume)
        .await
        .unwrap();
    harness.await_state(host, HostState::is_connected).await;
    assert_eq!(
        commands.session_row(host).await.environment_suspension,
        None
    );
    let model = commands.model.lock().unwrap();
    assert_eq!(model.status, "running");
    for verb in ["pause", "unpause"] {
        assert_eq!(
            model
                .commands
                .iter()
                .filter(|args| is_podman(args, verb))
                .count(),
            1,
            "{verb}"
        );
    }
}

/// The new endpoint would report absence even though the original container
/// still exists. Status and sealed Delete must keep both the binding and its
/// cached session, then Retry can finish deletion on the restored endpoint.
#[farhelm_testtrace::test]
async fn moved_container_place_keeps_the_session_and_offers_delete_retry() {
    let (harness, provider, commands, host) = connected_container().await;
    let store = &harness.store;
    let row = commands.session_row(host).await;
    let binding = row.environment_binding().unwrap();
    assert_eq!(
        provider.status(&binding).await.unwrap(),
        EnvironmentStatus::Running
    );
    assert_eq!(store.cached_sessions(host).await.unwrap().len(), 1);

    commands.model.lock().unwrap().place_identity = Some(MOVED_ENDPOINT);
    assert!(
        provider
            .status(&binding)
            .await
            .unwrap_err()
            .0
            .host
            .contains(CONTAINER_PLACE_UNVERIFIED),
        "the new route cannot report the original container missing"
    );
    let whole = crate::hosts::remove_host(
        axum::extract::State(Arc::clone(&harness.state)),
        axum::extract::Path(host),
        axum::extract::Query(Default::default()),
    )
    .await;
    assert!(!whole.status().is_success());
    let body = axum::body::to_bytes(whole.into_body(), 4096).await.unwrap();
    assert!(
        String::from_utf8_lossy(&body).contains(CONTAINER_PLACE_UNVERIFIED),
        "whole-container Delete must report the route issue and leave the entry available"
    );
    assert!(!harness.manager.sealed_failed(host));
    assert_eq!(
        commands
            .session_row(host)
            .await
            .podman
            .unwrap()
            .container_id
            .as_deref(),
        Some(ID)
    );
    assert_eq!(store.cached_sessions(host).await.unwrap().len(), 1);
    let provisioning = harness.manager.host_provision_lock(host).await;
    let error = crate::sessions::finish_seal_locked(
        &harness.state,
        host,
        provisioning,
        crate::environment::OnUnconfirmed::Keep,
    )
    .await
    .unwrap_err();
    assert_eq!(error.to_string(), ssh_place_unverified());
    assert!(matches!(
        harness.manager.state(host),
        Some(crate::manager::HostState::Deleting { failure: Some(reason) })
            if reason.contains(CONTAINER_PLACE_UNVERIFIED)
    ));
    assert_eq!(
        commands
            .session_row(host)
            .await
            .podman
            .unwrap()
            .container_id
            .as_deref(),
        Some(ID)
    );
    assert_eq!(store.cached_sessions(host).await.unwrap().len(), 1);
    assert!(
        commands.model.lock().unwrap().exists,
        "the original container is still present"
    );

    commands.model.lock().unwrap().place_identity = None;
    let retry = crate::sessions::retry_environment_delete(
        axum::extract::State(Arc::clone(&harness.state)),
        axum::extract::Path(host),
    )
    .await;
    assert!(
        retry.status().is_success(),
        "Retry failed: {}",
        retry.status()
    );
    assert!(
        store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .all(|row| row.id != host)
    );
    assert!(!commands.model.lock().unwrap().exists);
}

/// A pre-upgrade binding on a twin remains usable for cleanup. Status
/// preserves stopped separately from paused, and repeating deletion after
/// absence performs no second rm.
#[farhelm_testtrace::test]
async fn status_and_deletion_preserve_stopped_paused_and_confirmed_absence() {
    let (_directory, provider, commands, _) = fixture().await;
    let place = provider
        .0
        .store
        .add_ssh_host("old-twin.example", None, None)
        .await
        .unwrap();
    assert!(
        provider
            .0
            .places
            .fresh(&provider.0.store, place)
            .await
            .err()
            .expect("twin must refuse new work")
            .to_string()
            .contains("same machine and account")
    );
    let host = provider
        .0
        .store
        .register_session_container(crate::store::NewPodmanHost {
            name: "farhelm-sess-test".into(),
            recipe: "dev".into(),
            place_host: place,
            user: "ubuntu".into(),
            home: "/home/ubuntu".into(),
            uid: 1000,
        })
        .await
        .unwrap();
    provider
        .0
        .store
        .set_podman_container_id(host, ID)
        .await
        .unwrap();
    let row = provider
        .0
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == host)
        .unwrap();
    assert!(row.podman.as_ref().unwrap().place_identity.is_none());
    let binding = row.environment_binding().unwrap();
    {
        let mut model = commands.model.lock().unwrap();
        model.exists = true;
        model.status = "exited".into();
    }
    assert_eq!(
        provider.status(&binding).await.unwrap(),
        EnvironmentStatus::Stopped
    );
    commands.model.lock().unwrap().status = "paused".into();
    assert!(matches!(
        provider.status(&binding).await.unwrap(),
        EnvironmentStatus::Suspended { .. }
    ));
    // No pre-upgrade endpoint evidence exists. The binding keeps its
    // previous absence behavior even when the alias points elsewhere.
    commands.model.lock().unwrap().place_identity = Some(MOVED_ENDPOINT);
    assert!(matches!(
        provider.status(&binding).await.unwrap(),
        EnvironmentStatus::Missing(_)
    ));
    assert!(provider.destroy(&binding).await.is_ok());
    assert!(commands.model.lock().unwrap().exists);
    commands.model.lock().unwrap().place_identity = None;
    let proof = provider.destroy(&binding).await.unwrap();
    provider
        .0
        .store
        .remove_host_row(host, Some(&proof))
        .await
        .unwrap();
    provider.destroy(&binding).await.unwrap();
    assert_eq!(
        commands
            .model
            .lock()
            .unwrap()
            .commands
            .iter()
            .filter(|argv| argv.get(1).is_some_and(|arg| arg == "rm"))
            .count(),
        1
    );
}

/// Even an owned superseded image stays recorded while any container uses it.
/// Once unused, cleanup verifies labels and removes the image without forcing.
#[farhelm_testtrace::test]
async fn retired_images_wait_for_users_and_never_force_user_storage() {
    let (_directory, provider, commands, place) = fixture().await;
    provider
        .edit("dev", place, |state| state.retired_images.push(ID.into()))
        .await
        .unwrap();
    {
        let mut model = commands.model.lock().unwrap();
        model.image_exists = true;
        model.using_image = true;
    }
    provider.retire_images("dev", place).await.unwrap();
    assert_eq!(
        provider.state("dev", place).await.unwrap().retired_images,
        vec![ID.to_owned()]
    );
    commands.model.lock().unwrap().using_image = false;
    provider.retire_images("dev", place).await.unwrap();
    assert!(
        provider
            .state("dev", place)
            .await
            .unwrap()
            .retired_images
            .is_empty()
    );
    let model = commands.model.lock().unwrap();
    let removal = model
        .commands
        .iter()
        .find(|argv| {
            argv.get(1).is_some_and(|arg| arg == "image")
                && argv.get(2).is_some_and(|arg| arg == "rm")
        })
        .unwrap();
    assert!(!removal.iter().any(|arg| arg == "--force" || arg == "-f"));
    assert_eq!(removal.last().unwrap(), ID);
}

/// A short ID can't identify a blocker. Delete must refuse the listing
/// and retain the image so a retry can ask Podman again.
#[farhelm_testtrace::test]
async fn recipe_delete_rejects_a_short_blocking_container_id() {
    let (_directory, provider, commands, place) = fixture().await;
    provider
        .edit("dev", place, |state| state.retired_images.push(ID.into()))
        .await
        .unwrap();
    {
        let mut model = commands.model.lock().unwrap();
        model.image_exists = true;
        model.invalid_listing = true;
    }
    let builds = &provider.0.builds;
    let guard = builds
        .begin_delete(
            "dev",
            builds.import_generation(),
            &crate::feed::FleetEvents::new(),
        )
        .unwrap();
    let reason = provider
        .clean_images("dev", &guard)
        .await
        .unwrap_err()
        .to_string();
    assert!(reason.contains("noncanonical container ID"), "{reason}");
    assert_eq!(
        provider.state("dev", place).await.unwrap().retired_images,
        [ID]
    );
    assert!(commands.model.lock().unwrap().image_exists);
}

/// Farhelm removes its own images once nothing uses them, so a recipe based
/// on one would later fail to build. Selecting an existing base uses the same
/// compact inspect contract as retirement: each kind of image Farhelm labels
/// is refused, and an image whose label is missing, which Podman renders as
/// an empty value, is an ordinary base.
#[farhelm_testtrace::test]
async fn projected_image_inspection_keeps_the_checkpoint_base_refusal() {
    let (_directory, provider, commands, place) = fixture().await;
    commands.model.lock().unwrap().image_exists = true;
    commands.model.lock().unwrap().image_artifact = Some("");
    provider.pull_base(place.into(), ID).await.unwrap();
    for artifact in ["prepared", "software", "managed-base"] {
        commands.model.lock().unwrap().image_artifact = Some(artifact);
        let refusal = provider
            .pull_base(place.into(), ID)
            .await
            .expect_err(artifact);
        assert!(
            refusal.to_string().contains("cannot be a recipe base"),
            "{artifact}: {refusal:#}"
        );
    }
}

/// An unreadable ID list cannot establish absence or authorize inspecting a name.
#[farhelm_testtrace::test]
async fn projected_container_listing_refuses_a_noncanonical_id() {
    let (_directory, provider, commands, place) = fixture().await;
    commands.model.lock().unwrap().invalid_listing = true;
    let refusal = provider
        .list_owned(Place::PodmanHost(place))
        .await
        .err()
        .expect("a malformed listing must fail");
    assert!(refusal.to_string().contains("noncanonical container ID"));
    assert!(
        !commands
            .model
            .lock()
            .unwrap()
            .commands
            .iter()
            .any(|argv| { argv.get(1).is_some_and(|arg| arg == "container") })
    );
}

/// Retiring an unused owned image must keep its dangling parents. An untagged
/// base selected by ID can lose its last reference when its child is removed.
#[farhelm_testtrace::test]
async fn retiring_owned_images_preserves_dangling_parents() {
    let (_directory, provider, commands, place) = fixture().await;
    provider
        .edit("dev", place, |state| state.retired_images.push(ID.into()))
        .await
        .unwrap();
    commands.model.lock().unwrap().image_exists = true;
    assert_eq!(
        provider.state("dev", place).await.unwrap().retired_images,
        [ID]
    );

    provider.retire_images("dev", place).await.unwrap();

    let model = commands.model.lock().unwrap();
    let removal = model
        .commands
        .iter()
        .find(|argv| argv[1..].starts_with(&["image".into(), "rm".into()]))
        .expect("the retired image must be removed");
    assert_eq!(&removal[1..], ["image", "rm", "--no-prune", "--", ID]);
}

/// An absent tag cannot settle a disconnected commit that may still publish.
/// Once the image appears, cleanup must pin its canonical ID and confirm its
/// removal before releasing the same retained ownership record.
/// Confirmed Delete still needs ownership and usage checks.
#[farhelm_testtrace::test]
async fn unresolved_commit_absence_retains_ownership_until_positive_identity() {
    let (_directory, provider, commands, place) = fixture().await;
    let pending = "localhost/farhelm-pending:commit";
    provider
        .edit("dev", place, move |state| {
            state.retired_images.push(pending.into())
        })
        .await
        .unwrap();
    assert!(
        !commands.model.lock().unwrap().image_exists,
        "premise: the commit has no observed image yet"
    );
    assert!(provider.retire_images("dev", place).await.is_err());
    assert_eq!(
        provider.state("dev", place).await.unwrap().retired_images,
        [pending]
    );
    let guard = provider
        .0
        .builds
        .begin_delete(
            "dev",
            provider.0.builds.import_generation(),
            &crate::feed::FleetEvents::new(),
        )
        .unwrap();
    let guard = guard.with_missing_capture_consent(true);
    let helm = provider.tag().await.unwrap();
    for (owner, using, retained) in [("foreign", false, pending), (helm.as_str(), true, ID)] {
        {
            let mut model = commands.model.lock().unwrap();
            model.image_exists = true;
            model.helm = owner.into();
            model.using_image = using;
        }
        provider.clean_images("dev", &guard).await.unwrap_err();
        let saved = provider.state("dev", place).await.unwrap();
        assert_eq!(saved.retired_images, [retained]);
        assert!(commands.model.lock().unwrap().image_exists);
    }
    commands.model.lock().unwrap().using_image = false;
    provider.clean_images("dev", &guard).await.unwrap();
    assert!(
        provider
            .state("dev", place)
            .await
            .unwrap()
            .retired_images
            .is_empty()
    );
    let model = commands.model.lock().unwrap();
    let removal = model
        .commands
        .iter()
        .find(|argv| {
            argv.get(1).is_some_and(|arg| arg == "image")
                && argv.get(2).is_some_and(|arg| arg == "rm")
        })
        .unwrap();
    assert_eq!(
        removal.last().unwrap(),
        ID,
        "the random tag is never destructive authority"
    );
    assert!(
        !model.image_exists,
        "the canonical image is confirmed absent"
    );
}

/// Farhelm may never learn whether an interrupted image save published, so
/// its tag can stay in the retirement list for good. Were cleanup to stop
/// there, each later refresh would leave another large image on the host.
/// Specified: with an unused image listed after an absent tag, cleanup removes
/// the image, keeps the tag, and still reports the unconfirmed save. When the
/// image cannot be removed either, the error is the image's, and the tag is
/// still recorded as absent, so that Delete can ask about it on the next try.
#[farhelm_testtrace::test]
async fn an_unconfirmed_save_does_not_keep_later_unused_images() {
    let (_directory, provider, commands, place) = fixture().await;
    let pending = "localhost/farhelm-pending:commit";
    provider
        .edit("dev", place, move |state| {
            state.retired_images = vec![pending.into(), ID.into()]
        })
        .await
        .unwrap();
    let helm = {
        let mut model = commands.model.lock().unwrap();
        model.image_exists = true;
        model.absent_image = Some(pending);
        std::mem::replace(&mut model.helm, "another helm".into())
    };
    let error = provider.retire_images("dev", place).await.unwrap_err();
    assert!(
        !error.is::<crate::environment::recipes::UnconfirmedImageCapture>(),
        "the image's own failure is reported"
    );
    let state = provider.state("dev", place).await.unwrap();
    assert_eq!(state.retired_images, [pending, ID]);
    assert_eq!(state.absent_capture.as_deref(), Some(pending));

    commands.model.lock().unwrap().helm = helm;
    let error = provider.retire_images("dev", place).await.unwrap_err();
    assert!(
        error.is::<crate::environment::recipes::UnconfirmedImageCapture>(),
        "{error:#}"
    );
    let state = provider.state("dev", place).await.unwrap();
    assert_eq!(state.retired_images, [pending]);
    assert_eq!(state.absent_capture.as_deref(), Some(pending));
    assert!(
        !commands.model.lock().unwrap().image_exists,
        "the unused image after the tag is removed"
    );
}

/// A failed build step must still say why it stopped: R-XSY62 has the build
/// name the base's missing requirement, and a failed package install is only
/// diagnosable from its last lines. The script runs with the container
/// host's proxies exported. The host and bypass list explain the routing
/// decision. Only the credentials should disappear from that explanation.
#[test]
fn a_failed_setup_script_shows_its_error_with_proxy_values_masked() {
    let proxies = BTreeMap::from([
        (
            "https_proxy".to_string(),
            "http://builder:hunter22@proxy.example:3128".to_string(),
        ),
        ("no_proxy".to_string(), "localhost,.example".into()),
        ("NO_PROXY".to_string(), "bypass@internal".into()),
        ("HTTP_PROXY".to_string(), "http://plain.example:9090".into()),
        (
            "ALL_PROXY".to_string(),
            "http://other:abc@short.example".into(),
        ),
    ]);
    let missing = super::super::script_failure_output("the base is missing curl\n", &proxies);
    assert_eq!(missing, "the base is missing curl");

    let echoed = super::super::script_failure_output(
        "E: Failed to fetch via http://builder:hunter22@proxy.example:3128\n\
         proxy auth builder:hunter22 refused; password hunter22\n\
         http://plain.example:9090 localhost,.example bypass@internal\n\
         other:abc@short.example abc\n",
        &proxies,
    );
    for secret in ["hunter22", "builder:", "other:abc"] {
        assert!(!echoed.contains(secret), "{secret:?} leaked: {echoed}");
    }
    assert!(echoed.contains("E: Failed to fetch via"), "{echoed}");
    assert!(echoed.contains("refused; password"), "{echoed}");
    assert!(echoed.contains("@proxy.example:3128"));
    assert!(echoed.contains("http://plain.example:9090 localhost,.example bypass@internal"));
    assert!(echoed.ends_with("@short.example abc"));
}

/// A password that holds `/`, `?` or `#` unencoded ends the URL's host part
/// early, and a tool then quotes the whole malformed address back (curl
/// does), so the password must be found although the address does not parse.
/// The proxy host stays readable, since it explains where the tool tried to
/// connect.
#[test]
fn proxy_passwords_with_url_delimiters_are_masked() {
    for password in [
        "hun#ter22",
        "hun?ter22",
        "hun/ter22",
        "hun@ter22",
        "hun://ter22",
        "a/b?c#d@e",
    ] {
        for scheme in ["http://", ""] {
            let url = format!("{scheme}builder:{password}@proxy.example:3128");
            let proxies = BTreeMap::from([("https_proxy".to_string(), url.clone())]);
            assert_eq!(
                super::super::script_failure_output(
                    &format!(
                        "curl: (5) Unsupported proxy syntax in '{url}'\n\
                         auth builder:{password} refused; password {password}\n"
                    ),
                    &proxies,
                ),
                format!(
                    "curl: (5) Unsupported proxy syntax in \
                     '{scheme}[proxy setting hidden]@proxy.example:3128'\n\
                     auth [proxy setting hidden] refused; password [proxy setting hidden]"
                ),
                "{url}"
            );
        }
    }
}

/// Looking past the URL's host part for a login must not hide more than it
/// has to: an address without an `@` has no login, whatever characters
/// follow its host, `no_proxy` is never a credential, and a login in an
/// ordinary host part is still masked on its own, with the host readable,
/// when there is another `@` later in the path.
#[test]
fn proxies_without_a_special_password_keep_their_hosts_readable() {
    let proxies = BTreeMap::from([
        (
            "http_proxy".to_string(),
            "http://plain.example:9090/path?query#part".to_string(),
        ),
        ("no_proxy".into(), "me:secret/x@internal,.example".into()),
        (
            "https_proxy".into(),
            "http://builder:hunter22@proxy.example:3128/route@site".into(),
        ),
    ]);
    assert_eq!(
        super::super::script_failure_output(
            "via http://plain.example:9090/path?query#part\n\
             bypass me:secret/x@internal,.example\n\
             proxy http://builder:hunter22@proxy.example:3128 refused\n",
            &proxies,
        ),
        "via http://plain.example:9090/path?query#part\n\
         bypass me:secret/x@internal,.example\n\
         proxy http://[proxy setting hidden]@proxy.example:3128 refused"
    );
}

/// A password containing a control must still match before escaping. The
/// same control in a path must survive, even when build bookkeeping applies
/// the display limit again to a setup error.
#[test]
fn setup_masks_before_escaping_and_bounds_the_rendered_tail() {
    let proxies = BTreeMap::from([(
        "https_proxy".into(),
        "http://builder:hunt\u{202e}er@proxy.example".into(),
    )]);
    let tail = super::super::script_failure_output(
        &format!(
            "{}auth hunt\u{202e}er\r\nbad\u{202e}file",
            "old\n".repeat(15)
        ),
        &proxies,
    );
    assert_eq!(
        tail,
        format!(
            "{}auth [proxy setting hidden]\nbad\\u{{202e}}file",
            "old\n".repeat(10)
        )
    );
    assert_eq!(shown_failure(&tail), tail);

    let long = format!("start{}\nend", "\x07".repeat(500));
    let tail = super::super::script_failure_output(&long, &proxies);
    assert_eq!(tail.chars().count(), 2000);
    assert!(tail.ends_with("\\u{7}\nend"));
}

/// environment.d expansion and shell parsing have different escaping rules.
/// Empty and absent proxies remain distinct, and literal dollars/newlines
/// must survive into the login manager rather than expand in the container.
#[test]
fn proxy_writers_preserve_literal_values_and_omit_absent_names() {
    let values = BTreeMap::from([
        ("HTTP_PROXY".into(), String::new()),
        (
            "https_proxy".into(),
            "https://u:p a'$x\\\"@proxy.example/\nline".into(),
        ),
    ]);
    let file = proxy_file(&values);
    assert_eq!(
        file,
        r#"HTTP_PROXY=""
https_proxy="https://u:p a'$$x\\\"@proxy.example/
line"
"#
    );
    assert!(file.contains("HTTP_PROXY=\"\"\n"));
    assert!(file.contains("$$x"));
    assert!(file.contains("\nline\""));
    assert!(!file.contains("no_proxy="));
    let exports = proxy_exports(&values);
    assert!(exports.starts_with("unset http_proxy https_proxy"));
    assert!(
        exports.contains("'\\''"),
        "single quotes require shell escaping"
    );
    assert!(
        exports.contains("$x"),
        "literal dollar data must not be expanded while writing the script"
    );
}

/// The production input runner and private-script wrapper must deliver exact
/// proxy bytes, preserve absent versus empty, and delete the sensitive script
/// on both successful and failed execution. No container or user manager is
/// needed to exercise that byte/cleanup boundary.
#[farhelm_testtrace::test]
async fn private_script_input_preserves_proxy_bytes_and_cleans_its_file() {
    let directory = tempfile::tempdir().unwrap();
    let secret = "https://u:stdin-private-marker a'$x\\\"@proxy.example/\nline";
    let values = BTreeMap::from([
        ("https_proxy".into(), secret.into()),
        ("HTTP_PROXY".into(), String::new()),
    ]);
    let argv = vec!["sh".into(), "-c".into(), PRIVATE_SCRIPT.into()];
    let description = crate::environment::podman_probe::lowered_command_for_test(
        directory.path(),
        &BaseRoute::Local,
        &argv,
    )
    .await
    .unwrap();
    assert!(
        description
            .args
            .iter()
            .all(|arg| !arg.contains("stdin-private-marker"))
    );
    for status in [0, 9] {
        let script = format!(
            "{}\nprintf '%s\\0' \"$https_proxy\" \"${{HTTP_PROXY+present}}\" \"$HTTP_PROXY\" \"${{no_proxy+present}}\" \"$0\"\nexit {status}\n",
            proxy_exports(&values),
        );
        let output = crate::environment::podman_probe::private_input_for_test(
            directory.path(),
            &argv,
            script.as_bytes(),
            |stderr| super::super::mask_proxy_credentials(stderr, &values),
        )
        .await
        .unwrap();
        assert_eq!(output.code, Some(status));
        assert_eq!(output.signal, None);
        let fields = output.stdout.split(|byte| *byte == 0).collect::<Vec<_>>();
        assert_eq!(
            fields.len(),
            6,
            "the script must reach its post-export observation"
        );
        assert_eq!(fields[0], secret.as_bytes());
        assert_eq!(fields[1], b"present");
        assert_eq!(fields[2], b"");
        assert_eq!(fields[3], b"");
        let temporary = std::path::Path::new(std::str::from_utf8(fields[4]).unwrap());
        assert!(
            temporary.is_absolute(),
            "the wrapper must have created its private file"
        );
        assert!(
            !temporary.exists(),
            "a completed wrapper must leave no sensitive script, even on failure"
        );
        assert!(output.stderr.is_empty());
    }
}

/// An overflowing stderr pipe returns a capture error before the script
/// caller sees an exit. A quote in the password makes escaping before
/// masking observable even if the caller masks the final message again.
#[farhelm_testtrace::test]
async fn capture_masks_private_input_before_rendering_the_error() {
    let directory = tempfile::tempdir().unwrap();
    let url = "https://builder:private\"marker@proxy.example";
    let values = BTreeMap::from([("https_proxy".into(), url.to_owned())]);
    // The 28-byte header leaves 36 bytes of the last 64-byte line.
    // The capture cap splits the password after `private"m`, before
    // exact matching runs. Earlier lines still have to be masked.
    assert_eq!(format!("failed via {url} (retry)\n").len(), 64);
    let script = r#"read -r proxy
printf '%027d\n' 0 >&2
i=0
while [ "$i" -lt 2048 ]; do
    printf 'failed via %s (retry)\n' "$proxy" >&2
    i=$((i+1))
done"#;
    let error = crate::environment::podman_probe::private_input_for_test(
        directory.path(),
        &["sh".into(), "-c".into(), script.into()],
        format!("{url}\n").as_bytes(),
        |stderr| super::super::mask_proxy_credentials(stderr, &values),
    )
    .await
    .expect_err("stderr must exceed the capture limit");
    let reason = error.to_string();
    assert!(reason.contains("exceeded"), "{reason}");
    assert!(
        reason.contains("failed via https://[proxy setting hidden]@proxy.example"),
        "{reason}"
    );
    assert!(
        !reason.contains("private") && !reason.contains("marker"),
        "{reason}"
    );
}

/// Pause and stop preserve different resources: Resume must continue a paused
/// command and start a stopped machine. Already-running Resume stays a no-op.
#[test]
fn lifecycle_commands_distinguish_frozen_processes_from_stopped_filesystems() {
    assert_eq!(lifecycle_verb("running", false).unwrap(), "pause");
    assert_eq!(lifecycle_verb("paused", true).unwrap(), "unpause");
    assert_eq!(lifecycle_verb("paused", false).unwrap(), "");
    assert_eq!(lifecycle_verb("running", true).unwrap(), "");
    for status in ["exited", "stopped", "created"] {
        assert_eq!(lifecycle_verb(status, true).unwrap(), "start");
        assert!(lifecycle_verb(status, false).is_err());
    }
    assert!(lifecycle_verb("removing", true).is_err());
}

/// A leftover can outlive its recipe. Show the label and last observed
/// state even when the creation time is missing or unreadable. A usable
/// timestamp carries its own offset and reaches the app in Unix seconds.
#[farhelm_testtrace::test]
async fn a_leftover_keeps_its_inspected_recipe_state_and_creation_time() {
    let (_directory, provider, commands, place) = fixture().await;
    for (recipe, created, expected) in [
        (
            "old",
            Some("2026-11-03T16:02:05.123456789+02:00"),
            Some(1_793_714_525),
        ),
        ("old", Some("unknown"), None),
        ("", None, None),
    ] {
        {
            let mut model = commands.model.lock().unwrap();
            model.exists = true;
            model.status = "exited".into();
            model.recipe = recipe;
            model.created = created;
        }
        let listed = provider
            .leftovers(std::future::ready(HashSet::new()), &Unanswered::default())
            .await
            .unwrap();
        assert_eq!(listed.containers.len(), 1);
        let row = &listed.containers[0];
        assert_eq!(row.id, ID);
        assert_eq!(row.place, Place::PodmanHost(place));
        assert_eq!(row.host, None);
        assert_eq!(
            row.recipe.as_deref(),
            (!recipe.is_empty()).then_some(recipe)
        );
        assert_eq!(row.status.as_deref(), Some("exited"));
        assert_eq!(row.created_at, expected);
    }
}

/// A helm interrupted before first session creation still has a real cleanup
/// owner. Listing includes that row; the rowless delete adapter cannot bypass
/// its normal actor hold and confirmed host-removal path.
#[farhelm_testtrace::test]
async fn incomplete_session_rows_are_listed_and_refuse_rowless_cleanup() {
    let (_directory, provider, commands, place) = fixture().await;
    let host = provider
        .0
        .store
        .register_session_container(crate::store::NewPodmanHost {
            name: "farhelm-sess-test".into(),
            recipe: "dev".into(),
            place_host: place,
            user: "ubuntu".into(),
            home: "/home/ubuntu".into(),
            uid: 1000,
        })
        .await
        .unwrap();
    provider
        .0
        .store
        .set_podman_container_id(host, ID)
        .await
        .unwrap();
    commands.model.lock().unwrap().exists = true;
    assert!(
        provider
            .0
            .store
            .cached_sessions(host)
            .await
            .unwrap()
            .is_empty()
    );
    let listed = provider
        .leftovers(std::future::ready(HashSet::new()), &Unanswered::default())
        .await
        .unwrap();
    assert_eq!(listed.containers.len(), 1);
    assert_eq!(listed.containers[0].host, Some(host));
    assert_eq!(listed.containers[0].id, ID);
    assert!(provider.delete_leftover(place, ID).await.is_err());
    assert!(
        !commands
            .model
            .lock()
            .unwrap()
            .commands
            .iter()
            .any(|argv| argv.get(1).is_some_and(|arg| arg == "rm"))
    );
}

/// Two SSH entries can reach the same Podman storage. The second route must
/// neither offer a recorded container as an orphan nor send `rm` for it, even
/// if the container now has a different name than the one reserved at create.
#[farhelm_testtrace::test]
async fn a_second_ssh_route_cannot_list_or_delete_a_recorded_container_as_an_orphan() {
    let (_directory, provider, commands, place) = fixture().await;
    let store = &provider.0.store;
    let second = store
        .add_ssh_host("second.example", None, None)
        .await
        .unwrap();
    let refusal = provider
        .0
        .places
        .fresh(store, second)
        .await
        .err()
        .expect("a twin refuses new work");
    assert!(refusal.to_string().contains("same machine and account"));
    let host = store
        .register_session_container(crate::store::NewPodmanHost {
            name: "farhelm-sess-original".into(),
            recipe: "dev".into(),
            place_host: place,
            user: "ubuntu".into(),
            home: "/home/ubuntu".into(),
            uid: 1000,
        })
        .await
        .unwrap();
    assert!(store.set_podman_container_id(host, ID).await.unwrap());
    commands.model.lock().unwrap().exists = true;
    for route in [place, second] {
        let owned = provider.list_owned(Place::PodmanHost(route)).await.unwrap();
        assert_eq!(owned.len(), 1);
        assert_eq!(owned[0].id, ID);
        assert_eq!(owned[0].name, "farhelm-sess-test");
    }

    let listed = provider
        .leftovers(std::future::ready(HashSet::new()), &Unanswered::default())
        .await
        .unwrap();
    // The first route still offers it once, as the host's own (row-backed) leftover, so hiding it from the twin does
    // not hide it everywhere.
    assert_eq!(listed.containers.len(), 1);
    assert_eq!(listed.containers[0].place, Place::PodmanHost(place));
    assert_eq!(listed.containers[0].host, Some(host));
    let deletion = provider.delete_leftover(second, ID).await;
    let sent_rm = commands
        .model
        .lock()
        .unwrap()
        .commands
        .iter()
        .any(|argv| is_podman(argv, "rm"));
    assert!(
        !listed
            .containers
            .iter()
            .any(|row| row.place == Place::PodmanHost(second)),
        "the second SSH place listed the container, delete returned {deletion:?}, rm sent: {sent_rm}"
    );
    assert!(!sent_rm, "orphan deletion must leave the container intact");
    assert_eq!(
        deletion.unwrap_err().to_string(),
        "this container belongs to a host or recipe on this helm; delete it there"
    );
}

/// Spec: at a container host, a Rebuild and a launch's own preparation are
/// both refused with a 409 when a configuration import commits after they
/// begin and before their job is registered, although the import has finished
/// by then. Neither registers a job or runs a Podman command. A Rebuild that
/// overlapped a refused import is admitted.
///
/// Why: the Rebuild carries the recipe it read before the import, and would
/// record its images in the imported recipe of the same name. The kind
/// matters too: without one the route answers 500, as if Farhelm had failed.
#[farhelm_testtrace::test]
async fn an_import_committed_before_place_work_is_admitted_refuses_it() {
    use crate::environment::build::with_import_during;
    let (_directory, provider, commands, place) = fixture().await;
    let builds = provider.0.builds.clone();
    let events = Arc::new(crate::feed::FleetEvents::new());
    let (recipe, _) = provider
        .0
        .store
        .tensorlake_recipe_row("dev")
        .await
        .unwrap()
        .unwrap();
    let at = Place::PodmanHost(place);
    let rebuild = provider.rebuild_recipe("dev", at, events.clone());
    let rebuild = with_import_during(&builds, true, rebuild).await;
    let progress = super::failure_tests::Progress::default();
    let launch = provider.ensure_prepared("dev", &recipe, at, events.clone(), &progress);
    let launch = with_import_during(&builds, true, launch).await.map(|_| ());
    for refused in [rebuild, launch] {
        let refused = refused.expect_err("the import committed first");
        assert_eq!(
            crate::http_error(refused).status(),
            axum::http::StatusCode::CONFLICT
        );
    }
    assert!(builds.podman_job("dev", place).is_none());
    assert_eq!(
        commands.model.lock().unwrap().commands,
        Vec::<Vec<String>>::new()
    );

    let rebuild = provider.rebuild_recipe("dev", at, events);
    with_import_during(&builds, false, rebuild)
        .await
        .expect("a refused import replaced nothing");
    assert!(builds.podman_job("dev", place).is_some());
}

/// Catalog deletion closes the same registry used by lazy preparation and
/// Rebuild. Cancellation waits for an admitted command boundary instead of
/// aborting a task while its provider mutation may still be running.
#[farhelm_testtrace::test]
async fn shared_admission_joins_lazy_work_and_deletion_waits_for_its_boundary() {
    let (_directory, provider, _commands, place) = fixture().await;
    let builds = provider.0.builds.clone();
    let events = Arc::new(crate::feed::FleetEvents::new());
    let (entered, at_boundary) = tokio::sync::oneshot::channel();
    let (release, released) = tokio::sync::oneshot::channel();
    let first = builds
        .start_podman(
            "dev",
            place,
            false,
            builds.import_generation(),
            events.clone(),
            move |_, cancel| async move {
                entered.send(cancel.clone()).unwrap();
                released.await.unwrap();
                check(&cancel)?;
                panic!("deletion must cancel before another command begins")
            },
        )
        .unwrap();
    let cancelled = at_boundary.await.unwrap();
    let joined = builds
        .start_podman(
            "dev",
            place,
            false,
            builds.import_generation(),
            events.clone(),
            |_, _| async { panic!("joined work must not start another task") },
        )
        .unwrap();
    assert!(
        first.same_channel(&joined),
        "both launches observe the admitted job"
    );
    assert!(
        builds
            .start_podman(
                "dev",
                place,
                true,
                builds.import_generation(),
                events.clone(),
                |_, _| async { panic!("Rebuild cannot join a lazy task") }
            )
            .is_err()
    );
    let guard = Arc::new(
        builds
            .begin_delete("dev", builds.import_generation(), &events)
            .unwrap(),
    );
    assert!(builds.lock_podman_use("dev", place).await.is_err());
    assert!(
        builds
            .start_podman(
                "dev",
                place,
                false,
                builds.import_generation(),
                events.clone(),
                |_, _| async { panic!("deletion excludes new work") }
            )
            .is_err()
    );
    let owner = builds.clone();
    let deletion = guard.clone();
    let cleanup = tokio::spawn(async move { owner.cancel_podman("dev", &deletion).await });
    tokio::time::timeout(Duration::from_secs(1), async {
        while !cancelled.load(std::sync::atomic::Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("cancellation admission is visible at the owned command boundary");
    assert!(
        !cleanup.is_finished(),
        "the owned command has not reached its next boundary"
    );
    release.send(()).unwrap();
    cleanup.await.unwrap().unwrap();
    assert!(builds.podman_job("dev", place).is_none());
    drop(guard);
    assert!(
        builds.lock_podman_use("dev", place).await.is_ok(),
        "failed cleanup does not permanently close future explicit retries"
    );
}

/// A place's saved images are ownership even with no session rows. Removing
/// that endpoint, or moving its entry to an address nobody confirmed, would
/// make confirmed cleanup impossible. Removal names the recipe to clean up; the
/// address refusal asks for another save, which checks the new address.
#[farhelm_testtrace::test]
async fn recipe_artifacts_keep_their_place_reachable_until_cleanup() {
    let (_directory, provider, _commands, place) = fixture().await;
    provider
        .edit("dev", place, |state| state.retired_images.push(ID.into()))
        .await
        .unwrap();
    assert_eq!(
        provider
            .0
            .store
            .remove_ssh_host(place)
            .await
            .unwrap_err()
            .to_string(),
        "This host still has recipe images or build containers for dev. Clean them up first."
    );
    let refusal = provider
        .0
        .store
        .update_ssh_destination(place, "replacement.example")
        .await
        .unwrap_err()
        .to_string();
    assert!(refusal.contains("confirm the new address"), "{refusal}");
    assert_eq!(
        provider
            .0
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == place)
            .unwrap()
            .destination
            .as_deref(),
        Some("place.example")
    );
}

/// Before a first helper exists, a place edit may legitimately win. The
/// ownership transaction must then reject the exact row paired with the
/// earlier probe, including replacement at the same destination or a twin
/// taking an unused claim, before run.
#[farhelm_testtrace::test]
async fn first_helper_write_refuses_removed_retargeted_or_replaced_probe_place() {
    for boundary in ["removed", "retargeted", "replaced", "claim transferred"] {
        let (_directory, provider, commands, place) = fixture().await;
        let (expected, _, ready) = provider.place(place).await.unwrap();
        let identity = ready.identity.as_ref().unwrap();
        assert!(
            provider
                .state("dev", place)
                .await
                .unwrap()
                .builder_container_id
                .is_none(),
            "premise: no ownership yet prevents this edit from winning"
        );
        match boundary {
            "removed" => {
                provider.0.store.remove_ssh_host(place).await.unwrap();
            }
            "retargeted" => {
                provider
                    .0
                    .store
                    .update_ssh_destination(place, "replacement.example")
                    .await
                    .unwrap();
            }
            "replaced" => {
                provider
                    .0
                    .store
                    .conn()
                    .call("replace fixture place identity", move |conn| {
                        conn.execute(
                            "UPDATE hosts SET entry_uuid = ?2 WHERE id = ?1",
                            rusqlite::params![place, uuid::Uuid::new_v4().to_string()],
                        )?;
                        Ok(())
                    })
                    .await
                    .unwrap();
            }
            "claim transferred" => {
                use crate::store::{DialedAs, PlaceClaim};

                let store = &provider.0.store;
                let twin = store
                    .add_ssh_host("twin.example", None, None)
                    .await
                    .unwrap();
                let row = store
                    .list_hosts()
                    .await
                    .unwrap()
                    .into_iter()
                    .find(|row| row.id == twin)
                    .unwrap();
                store
                    .record_first_contact(twin, &DialedAs::of(&row), "accepted-supervisor")
                    .await
                    .unwrap();
                let moved = store
                    .claim_podman_place(
                        &row,
                        identity.clone(),
                        Some("accepted-supervisor".into()),
                        None,
                    )
                    .await
                    .unwrap();
                assert_eq!(
                    moved,
                    Some(PlaceClaim::Owned {
                        displaced: Some(place)
                    })
                );
            }
            _ => unreachable!(),
        }
        assert!(
            provider
                .helper(
                    "dev",
                    &expected,
                    identity,
                    "build",
                    HelperBase::Pull("user/base")
                )
                .await
                .is_err(),
            "{boundary}"
        );
        assert!(
            provider
                .state("dev", place)
                .await
                .unwrap()
                .builder_container_id
                .is_none(),
            "{boundary}"
        );
        assert!(
            !commands
                .model
                .lock()
                .unwrap()
                .commands
                .iter()
                .any(|argv| argv[0] == "systemd-run" || argv[1] == "pull"),
            "{boundary}"
        );
    }
}

/// Why this matters: a Rebuild answers Accepted before its fresh Podman check
/// runs, so a refused check can only reach the user through Settings. It used
/// to do that by writing the failure into a new recipe entry for the place,
/// leaving an empty build record behind for a place that never owned
/// anything. Recipe Delete has to settle such records, and every later reader
/// has to tell them apart from real ownership.
///
/// Specification: a first Rebuild at a place whose machine and account cannot
/// be read is accepted, its job ends with the admission refusal, and that
/// reason is the place's Settings reason (and keeps the card visible) while
/// the recipe gains no entry for the place and no Podman command runs. Once
/// the host reads correctly, the next Rebuild is admitted, clears the
/// remembered failure, and its own failure after the first ownership write is
/// stored in the entry that write created, as before.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn a_first_rebuild_refused_at_admission_shows_its_reason_without_a_recipe_entry() {
    let directory = tempfile::tempdir().unwrap();
    let store = HelmStore::open(&directory.path().join("helm.db"))
        .await
        .unwrap();
    let place = store
        .add_ssh_host("place.example", None, None)
        .await
        .unwrap();
    let (provider, commands) = fixture_on(store.clone(), place).await;
    commands.model.lock().unwrap().place_identity = Some("not an identity\n");
    let builds = provider.0.builds.clone();
    let events = Arc::new(crate::feed::FleetEvents::new());

    /// Run one Rebuild through the provider's entry point to its result.
    async fn rebuild(
        provider: &Podman,
        builds: &crate::environment::build::RecipeBuilds,
        events: &Arc<crate::feed::FleetEvents>,
        place: HostId,
    ) -> String {
        provider
            .rebuild_recipe("dev", Place::PodmanHost(place), events.clone())
            .await
            .expect("Rebuild is accepted before its admission check runs");
        // The current-thread runtime has not run the job yet, so it is
        // still registered and its result cannot be missed.
        let mut job = builds
            .podman_job("dev", place)
            .expect("the accepted Rebuild is a registered job");
        loop {
            if let Some(result) = job.borrow().result.clone() {
                return result.expect_err("this Rebuild fails");
            }
            job.changed().await.expect("the job publishes its result");
        }
    }

    let refusal = rebuild(&provider, &builds, &events, place).await;
    assert!(
        refusal.contains("could not verify this container host's machine and account"),
        "{refusal}"
    );
    let (recipe, saved) = store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
    assert!(
        !saved.podman.contains_key(&place),
        "a refused admission must not create a recipe entry: {:?}",
        saved.podman
    );
    assert!(
        commands.model.lock().unwrap().commands.is_empty(),
        "no Podman command runs before admission"
    );
    let view = builds.place_view(
        "dev",
        &recipe,
        &saved,
        Place::PodmanHost(place),
        Some("this host needs a Podman check".into()),
    );
    assert_eq!(view.reason.as_deref(), Some(refusal.as_str()));
    assert!(!view.ready && !view.building && !view.cleanup_pending);
    assert!(builds.has_unrecorded_failure("dev", Place::PodmanHost(place)));

    commands.model.lock().unwrap().place_identity = None;
    let failure = rebuild(&provider, &builds, &events, place).await;
    assert!(!builds.has_unrecorded_failure("dev", Place::PodmanHost(place)));
    let (_, saved) = store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
    let entry = saved.podman.get(&place).expect(
        "premise: the second Rebuild passed admission and its first ownership write created the entry",
    );
    assert_eq!(
        entry.last_failure.as_deref(),
        Some(failure.as_str()),
        "a failure after the first ownership write is stored as before"
    );
    let view = builds.place_view("dev", &recipe, &saved, Place::PodmanHost(place), None);
    assert_eq!(view.reason.as_deref(), Some(failure.as_str()));
}

/// A software image built now from the `dev` recipe as [`fixture`] saves it,
/// and the prepared image made from it by this helm's own version.
fn image_pair() -> (BuiltImage, PreparedImage) {
    let image = BuiltImage {
        id: ID.into(),
        built_at: now(),
        base: RecipeBase::ManagedUbuntu,
        packages: vec!["git".into(), "ripgrep".into()],
        claude_version: None,
        codex_version: None,
    };
    let prepared = PreparedImage {
        id: ID.into(),
        prepared_at: now(),
        farhelm_version: farhelm_proto::BUILD_VERSION.into(),
        source_image: ID.into(),
        facts: crate::environment::recipes::PreparedInstallFacts {
            home: "/home/ubuntu".into(),
            farhelm_path: "/home/ubuntu/.local/lib/farhelm/farhelm".into(),
            state_dir: "/home/ubuntu/.local/state/farhelm".into(),
            farhelm_version: farhelm_proto::BUILD_VERSION.into(),
        },
        login: ContainerUser {
            name: "ubuntu".into(),
            home: "/home/ubuntu".into(),
            uid: 1000,
        },
    };
    (image, prepared)
}

/// No launch can happen at an unavailable container host, so its line must not
/// promise that the next one renews an old image. Specified: a prepared image
/// from another Farhelm version reads "Farhelm updated. Preparation runs at
/// next launch" while the host is available, and "Farhelm updated" alone with
/// the reason kept beside it while it is not.
#[farhelm_testtrace::test]
async fn an_unavailable_place_promises_no_renewal_of_an_old_image() {
    let (_directory, provider, _commands, place) = fixture().await;
    provider
        .edit("dev", place, |state| {
            let (image, prepared) = image_pair();
            state.image = Some(image);
            state.prepared = Some(PreparedImage {
                farhelm_version: "0.0.1".into(),
                ..prepared
            });
        })
        .await
        .unwrap();
    let (recipe, saved) = provider
        .0
        .store
        .tensorlake_recipe_row("dev")
        .await
        .unwrap()
        .unwrap();
    let view = |unavailable: Option<&str>| {
        provider.0.builds.place_view(
            "dev",
            &recipe,
            &saved,
            Place::PodmanHost(place),
            unavailable.map(str::to_owned),
        )
    };
    assert_eq!(
        view(None).reason.as_deref(),
        Some("Farhelm updated. Preparation runs at next launch")
    );
    let unavailable = view(Some("Podman is not installed"));
    assert_eq!(unavailable.reason.as_deref(), Some("Farhelm updated"));
    assert_eq!(
        unavailable.unavailable_reason.as_deref(),
        Some("Podman is not installed")
    );
    assert!(!unavailable.ready);
}

/// Rebuild publishes neither image until both are ready. The same durable
/// start can therefore mean a first build or a replacement. A replacement
/// leaves a fresh pair usable, but only a usable host can promise to use it.
/// A stale pair with a recent preparer reservation still explains its age
/// and cleanup. Renewal advice returns only after the reservation clears.
#[farhelm_testtrace::test]
async fn a_place_reports_unfinished_work_without_losing_the_previous_image() {
    let (_directory, provider, _commands, place) = fixture().await;
    let (mut recipe, mut saved) = provider
        .0
        .store
        .tensorlake_recipe_row("dev")
        .await
        .unwrap()
        .unwrap();
    recipe.packages.push("jq".into());
    let unsupported = Recipe {
        base: RecipeBase::TensorlakeImage {
            image: "team-base".into(),
        },
        ..recipe.clone()
    };
    let mut view =
        |images: &recipes::PodmanRecipeState, recipe: &Recipe, unavailable: Option<&str>| {
            saved.podman.insert(place, images.clone());
            provider.0.builds.place_view(
                "dev",
                recipe,
                &saved,
                Place::PodmanHost(place),
                unavailable.map(str::to_owned),
            )
        };
    let (image, prepared) = image_pair();
    let mut images = recipes::PodmanRecipeState {
        image: Some(image.clone()),
        ..Default::default()
    };
    assert_eq!(
        view(&images, &recipe, None).reason.as_deref(),
        Some("Preparation incomplete")
    );
    for preparing in [false, true] {
        images = recipes::PodmanRecipeState {
            build_started_at: (!preparing).then(now),
            prepare_started_at: preparing.then(now),
            ..Default::default()
        };
        let first = view(&images, &recipe, None);
        assert_eq!(first.reason.as_deref(), Some("Build interrupted"));
        assert!(!first.ready && first.cleanup_pending);
        assert_eq!(view(&images, &unsupported, None).reason, first.reason);

        images.image = Some(image.clone());
        let partial = view(&images, &recipe, None);
        assert_eq!(partial.reason.as_deref(), Some("Preparation incomplete"));
        assert!(!partial.ready && partial.cleanup_pending);
        assert_eq!(partial.built_at, Some(image.built_at));
        assert_eq!(view(&images, &unsupported, None).reason, partial.reason);

        images.prepared = Some(prepared.clone());
        let kept = view(&images, &recipe, None);
        assert!(kept.ready && kept.cleanup_pending);
        assert_eq!(
            kept.reason.as_deref(),
            Some("Rebuild interrupted. New sessions use the previous image")
        );
        assert_eq!(
            kept.details,
            farhelm_proto::RecipePlaceDetails::Podman {
                changed_since_built: true,
                claude_version: None,
                codex_version: None,
            }
        );
        for blocked in [
            view(&images, &recipe, Some("Podman is not installed")),
            view(&images, &unsupported, None),
        ] {
            assert_eq!(blocked.reason.as_deref(), Some("Rebuild interrupted"));
        }

        // A stale pair with only a preparation start could be an ordinary renewal.
        // The reserved name could still appear, so even that renewal can be refused.
        if preparing {
            images.preparer_container_id = Some("farhelm-prepare-pending".into());
        }
        images.prepared.as_mut().unwrap().prepared_at -= 25 * 60 * 60;
        let old = view(&images, &recipe, None);
        assert!(!old.ready && old.cleanup_pending);
        assert_eq!(old.details, kept.details);
        assert_eq!(old.prepared_at, Some(prepared.prepared_at - 25 * 60 * 60));
        assert_eq!(
            old.reason.as_deref(),
            Some(if preparing {
                "Preparation is more than 24 hours old"
            } else {
                "Rebuild interrupted"
            })
        );
        if preparing {
            let mut settled = images.clone();
            settled.preparer_container_id = None;
            settled.prepare_started_at = None;
            let renewal = view(&settled, &recipe, None);
            assert!(!renewal.cleanup_pending);
            assert_eq!(
                renewal.reason.as_deref(),
                Some("Preparation is more than 24 hours old. It runs again at next launch")
            );

            let mut updated = images.clone();
            updated.prepared.as_mut().unwrap().farhelm_version = "older".into();
            assert_eq!(
                view(&updated, &recipe, None).reason.as_deref(),
                Some("Farhelm updated")
            );
            let mut changed = images.clone();
            changed.prepared.as_mut().unwrap().source_image = "previous".into();
            assert_eq!(
                view(&changed, &recipe, None).reason.as_deref(),
                Some("The software image changed")
            );
        }
        images.last_failure = Some("no such package".into());
        assert_eq!(view(&images, &recipe, None).reason, images.last_failure);
    }
}

/// A preparation can be newer than the installed agents or still refer
/// to a previous build. In either case the versions and build time must
/// identify the software image the next preparation will use (R-Y8CT1).
#[farhelm_testtrace::test]
async fn a_place_reports_the_software_images_build_time_and_agent_versions() {
    let (_directory, provider, _commands, place) = fixture().await;
    let (recipe, mut saved) = provider
        .0
        .store
        .tensorlake_recipe_row("dev")
        .await
        .unwrap()
        .unwrap();
    let (mut image, prepared) = image_pair();
    image.built_at = prepared.prepared_at - 30 * 86_400;
    image.claude_version = Some("2.0.1 (Claude Code)".into());
    image.codex_version = Some("codex-cli 0.40.0".into());
    for previous in [false, true] {
        let mut prepared = prepared.clone();
        if previous {
            prepared.source_image = "previous".into();
            prepared.prepared_at = image.built_at - 60;
        }
        saved.podman.insert(
            place,
            recipes::PodmanRecipeState {
                image: Some(image.clone()),
                prepared: Some(prepared.clone()),
                ..Default::default()
            },
        );
        let view =
            provider
                .0
                .builds
                .place_view("dev", &recipe, &saved, Place::PodmanHost(place), None);
        assert_eq!(view.ready, !previous);
        assert_eq!(view.built_at, Some(image.built_at));
        assert_eq!(view.prepared_at, Some(prepared.prepared_at));
        assert_eq!(
            view.details,
            farhelm_proto::RecipePlaceDetails::Podman {
                changed_since_built: false,
                claude_version: image.claude_version.clone(),
                codex_version: image.codex_version.clone(),
            }
        );
    }
}

/// Saving a recipe rebuilds nothing, so a host's image can lack the packages
/// the user just added while new containers still start from it. Nothing else
/// tells the user that a rebuild is what their edit is waiting for.
///
/// Specified: the place carries the fact when the recipe's base or packages
/// differ from what its image was built with, and not when they are the same,
/// when only the packages' order changed, or when the new base cannot run in
/// containers, where no rebuild could apply it. The fact changes nothing else:
/// the place stays ready, an old image or a failed rebuild keeps its own words
/// beside it, and an unavailable host keeps the fact, since it is still true.
#[farhelm_testtrace::test]
async fn a_place_says_when_its_recipe_changed_since_the_image_was_built() {
    let (_directory, provider, _commands, place) = fixture().await;
    let (image, prepared) = image_pair();
    let save = async |change: fn(&mut recipes::PodmanRecipeState)| {
        let (image, prepared) = (image.clone(), prepared.clone());
        provider
            .edit("dev", place, move |state| {
                state.image = Some(image);
                state.prepared = Some(prepared);
                change(state);
            })
            .await
            .unwrap();
        provider
            .0
            .store
            .tensorlake_recipe_row("dev")
            .await
            .unwrap()
            .unwrap()
    };
    let (recipe, saved) = save(|_| {}).await;
    let view = |recipe: &Recipe, saved: &recipes::RecipeState, unavailable: Option<&str>| {
        provider.0.builds.place_view(
            "dev",
            recipe,
            saved,
            Place::PodmanHost(place),
            unavailable.map(str::to_owned),
        )
    };
    let details = |changed_since_built| farhelm_proto::RecipePlaceDetails::Podman {
        changed_since_built,
        claude_version: None,
        codex_version: None,
    };
    let with_packages = |packages: &[&str]| Recipe {
        packages: packages.iter().map(|word| (*word).to_owned()).collect(),
        ..recipe.clone()
    };
    let with_base = |base| Recipe {
        base,
        ..recipe.clone()
    };
    let added = with_packages(&["git", "ripgrep", "jq"]);
    for (why, edited, changed) in [
        ("nothing changed", recipe.clone(), false),
        ("reordered", with_packages(&["ripgrep", "git"]), false),
        ("a package added", added.clone(), true),
        ("a package removed", with_packages(&["git"]), true),
        (
            "another container base",
            with_base(RecipeBase::ContainerImage {
                reference: "example.test/team/dev:latest".into(),
                user: "dev".into(),
            }),
            true,
        ),
        (
            "a base containers cannot run",
            with_base(RecipeBase::TensorlakeImage {
                image: "team-base".into(),
            }),
            false,
        ),
    ] {
        let view = view(&edited, &saved, None);
        assert_eq!(view.details, details(changed), "{why}");
        assert!(view.ready, "{why}: the image still serves launches");
        assert_eq!(view.reason, None, "{why}");
    }

    let unavailable = view(&added, &saved, Some("Podman is not installed"));
    assert_eq!(unavailable.details, details(true));

    let (_, old) = save(|state| {
        state.prepared.as_mut().unwrap().prepared_at -= 25 * 60 * 60;
    })
    .await;
    let old = view(&added, &old, None);
    assert_eq!(old.details, details(true));
    assert_eq!(
        old.reason.as_deref(),
        Some("Preparation is more than 24 hours old. It runs again at next launch")
    );

    let (_, failed) = save(|state| {
        state.last_failure = Some("no such package".into());
        state.last_failure_from_rebuild = true;
    })
    .await;
    let failed = view(&added, &failed, None);
    assert_eq!(failed.details, details(true));
    assert_eq!(
        failed.reason.as_deref(),
        Some("Rebuild failed: no such package. New sessions use the previous image.")
    );
}

/// Why this matters: the check that admits a preparation confirms one
/// registry entry's settings and place claim. Looking the host up again by
/// its ID for the first ownership write can pick up different settings: a
/// retarget made in between already passes its own new check, and recording
/// the build helper under it would tie this preparation's resources to an
/// endpoint nobody admitted for it.
///
/// Specification: with a preparation admitted, a retarget of its host before
/// the build helper is reserved makes the software stage fail, even though a
/// fresh lookup of the host now succeeds; no helper name, entry or Podman
/// command results. (Nothing in production code pauses between admission and
/// that write, so the test drives the stage that makes it with the admission
/// the preparation would have passed.)
#[farhelm_testtrace::test]
async fn a_route_changed_after_admission_refuses_the_first_ownership_write() {
    let (_directory, provider, commands, place) = fixture().await;
    let (admitted_row, ready) = provider
        .0
        .places
        .fresh(&provider.0.store, place)
        .await
        .unwrap();
    let identity = ready.identity.unwrap();
    provider
        .0
        .places
        .retarget(&provider.0.store, place, "replacement.example")
        .await
        .unwrap();
    let (current, _, _) = provider.place(place).await.unwrap();
    assert_eq!(
        current.destination.as_deref(),
        Some("replacement.example"),
        "premise: a lookup by ID now accepts the retargeted settings"
    );
    commands.model.lock().unwrap().commands.clear();

    let (recipe, _) = provider
        .0
        .store
        .tensorlake_recipe_row("dev")
        .await
        .unwrap()
        .unwrap();
    let (progress, _view) = tokio::sync::watch::channel(PodmanProgress::default());
    let error = provider
        .software(
            "dev",
            &recipe,
            Admitted {
                row: &admitted_row,
                identity: &identity,
            },
            &progress,
            &crate::feed::FleetEvents::new(),
            &std::sync::atomic::AtomicBool::new(false),
            true,
        )
        .await
        .expect_err("the first ownership write is fenced to the admitted row");
    assert!(
        error
            .to_string()
            .contains("changed before its ownership could be recorded"),
        "{error:#}"
    );
    let (_, saved) = provider
        .0
        .store
        .tensorlake_recipe_row("dev")
        .await
        .unwrap()
        .unwrap();
    assert!(!saved.podman.contains_key(&place), "{:?}", saved.podman);
    let sent = commands.model.lock().unwrap().commands.clone();
    assert!(
        sent.is_empty(),
        "nothing ran under the unadmitted settings: {sent:?}"
    );
}

/// A rejected base pull has reached Podman under a durable reservation.
/// Releasing the unsent helper keeps a known failure from blocking retries.
#[farhelm_testtrace::test]
async fn failed_base_pull_releases_unsent_helper() {
    let (_directory, provider, commands, place) = fixture().await;
    let (expected, _, ready) = provider.place(place).await.unwrap();
    assert!(
        provider
            .helper(
                "dev",
                &expected,
                ready.identity.as_ref().unwrap(),
                "build",
                HelperBase::Pull("user/base"),
            )
            .await
            .is_err()
    );
    let saved = provider.state("dev", place).await.unwrap();
    assert!(saved.builder_container_id.is_none() && saved.build_started_at.is_none());
    let model = commands.model.lock().unwrap();
    assert!(model.commands.iter().any(|argv| argv[1] == "pull"));
    assert!(!model.commands.iter().any(|argv| argv[0] == "systemd-run"));
}

/// The durable place claim survives an external SSH edit. A build must
/// avoid the other account's store, and cleanup there cannot forget the
/// original account's helpers or images.
#[farhelm_testtrace::test]
async fn moved_place_refuses_build_and_preserves_recipe_artifacts() {
    let (_directory, provider, commands, place) = fixture().await;
    let (expected, _, ready) = provider.place(place).await.unwrap();
    assert_eq!(ready.identity.as_ref(), Ok(&original_endpoint()));
    commands.model.lock().unwrap().place_identity = Some(MOVED_ENDPOINT);
    let error = provider
        .helper(
            "dev",
            &expected,
            ready.identity.as_ref().unwrap(),
            "build",
            HelperBase::Pull("user/base"),
        )
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), ssh_place_unverified());
    assert!(
        provider
            .state("dev", place)
            .await
            .unwrap()
            .builder_container_id
            .is_none()
    );

    provider
        .edit("dev", place, |state| {
            state.builder_container_id = Some(ID.into());
            state.retired_images.push(ID.into());
        })
        .await
        .unwrap();
    assert_eq!(
        provider
            .reconcile_helpers("dev", place)
            .await
            .unwrap_err()
            .to_string(),
        ssh_place_unverified()
    );
    assert_eq!(
        provider
            .retire_images("dev", place)
            .await
            .unwrap_err()
            .to_string(),
        ssh_place_unverified()
    );
    let saved = provider.state("dev", place).await.unwrap();
    assert_eq!(saved.builder_container_id.as_deref(), Some(ID));
    assert_eq!(saved.retired_images, vec![ID]);
    assert!(commands.model.lock().unwrap().commands.is_empty());
}

/// Why this matters: Containers' leftover listing and Delete are often the
/// first thing to touch a place after the helm restarts. If they looked the
/// place up before reading its stored claim, a cold probe of an alias that
/// now reaches another machine or account could take the place for that
/// account first, and the cleanup would list, and remove, that account's
/// containers.
///
/// Specification: with the place's claim stored by an earlier helm process,
/// this one's cache cold, and the route now answering as another account,
/// discovery refuses with the changed-destination reason, and so does Delete
/// of a leftover, each as the first operation of its process; no Podman
/// command reaches the engine. (Each operation starts cold on its own: the
/// refused operation's probe may replace the unused claim, which pinning
/// within one operation does not prevent, by the plan's narrowed scope.)
#[farhelm_testtrace::test]
async fn leftover_cleanup_is_bound_to_the_claim_stored_before_the_route_moved() {
    for operation in ["discovery", "Delete"] {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let place = store
            .add_ssh_host("place.example", None, None)
            .await
            .unwrap();
        let row = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == place)
            .unwrap();
        store
            .try_claim_podman_place(&row, original_endpoint(), None)
            .await
            .unwrap();
        assert_eq!(
            store.podman_place_identity(place).await.unwrap(),
            Some(original_endpoint()),
            "the premise: an earlier process stored the place's claim"
        );
        let (provider, commands) = fixture_on(store.clone(), place).await;
        {
            let mut model = commands.model.lock().unwrap();
            model.place_identity = Some(MOVED_ENDPOINT);
            model.exists = true;
        }

        let refusal = match operation {
            "discovery" => provider.list_owned(Place::PodmanHost(place)).await.err(),
            _ => provider.delete_leftover(place, ID).await.err(),
        };
        assert_eq!(
            refusal.map(|error| error.to_string()).as_deref(),
            Some(ssh_place_unverified().as_str()),
            "{operation}"
        );
        assert!(
            commands.model.lock().unwrap().commands.is_empty(),
            "{operation}: no Podman command reached the moved place"
        );
    }
}

/// The cleanup that triggers the first probe after an upgrade must use
/// the claim that probe establishes, even if the alias then moves.
#[farhelm_testtrace::test]
async fn cold_recipe_cleanup_uses_the_place_claim_it_establishes() {
    use crate::rest_harness::{FleetBuilder, HostScript};

    let (builder, place) = FleetBuilder::new()
        .await
        .ssh("cold-place.test", HostScript::default())
        .await;
    let store = builder.store();
    let (provider, commands) = fixture_on(store.clone(), place).await;
    provider
        .edit("dev", place, |state| state.retired_images.push(ID.into()))
        .await
        .unwrap();
    assert!(store.podman_place_identity(place).await.unwrap().is_none());
    {
        let mut model = commands.model.lock().unwrap();
        model.move_after_identity_read = true;
        model.image_exists = true;
    }

    let error = provider.retire_images("dev", place).await.unwrap_err();
    assert_eq!(error.to_string(), ssh_place_unverified());
    assert_eq!(
        store.podman_place_identity(place).await.unwrap(),
        Some(original_endpoint())
    );
    assert_eq!(commands.endpoint_identity(), MOVED_ENDPOINT);
    assert_eq!(
        provider.state("dev", place).await.unwrap().retired_images,
        vec![ID]
    );
    assert!(commands.model.lock().unwrap().commands.is_empty());
}

// ---------------------------------------------------------------------------
// Settings → Containers' routes answer within the host reply bound
// ---------------------------------------------------------------------------

/// Whether `argv` is the Podman subcommand `subcommand` (`ps`, `rm`, or
/// `container` for `container exists` and `container inspect`).
fn is_podman(argv: &[String], subcommand: &str) -> bool {
    argv.first()
        .is_some_and(|program| program == "/usr/bin/podman")
        && argv.get(1).is_some_and(|arg| arg == subcommand)
}

/// The body of a reply, as text.
async fn body_text(response: axum::response::Response) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// How many `podman ps` commands were sent, one for each host that a leftover
/// listing asked.
fn listings_sent(commands: &Commands) -> usize {
    let model = commands.model.lock().unwrap();
    let sent = model.commands.iter().filter(|argv| is_podman(argv, "ps"));
    sent.count()
}

/// The GUI resets the window when a command stays unanswered for 30 seconds
/// (R-JC44E), so the leftover listing must give up on a container host that
/// stopped answering instead of waiting out Podman's own 30-second command
/// bound. Specified: with the host's `podman ps` held
/// and the clock paused, the listing answers 504 at `HOST_REPLY_BOUND` (to the
/// timer's millisecond) naming the held host, and only that one although a
/// second host was asked and answered, since the user has to know which
/// machine to look at. The held `ps` was really sent, so the reply is the
/// bound's and not an earlier refusal.
#[farhelm_testtrace::test]
async fn a_leftover_listing_answers_at_the_reply_bound_when_its_host_stalls() {
    let (_directory, provider, commands, _place) = fixture().await;
    second_place(&provider).await;
    {
        let mut model = commands.model.lock().unwrap();
        model.hold = Some("ps");
        model.fault_on = Some("place.example");
    }
    // Paused, the clock moves only when every task waits on a timer; the
    // store's work on the blocking pool holds it still until it is done.
    tokio::time::pause();
    let started = tokio::time::Instant::now();
    let response = crate::rest_harness::within_reply_bound(listing(
        Some(provider),
        std::future::ready(HashSet::new()),
    ))
    .await;
    let waited = started.elapsed();
    crate::rest_harness::assert_answered_at_reply_bound(waited, "the listing");
    assert_eq!(
        listings_sent(&commands),
        2,
        "premise: the held host and the answering one were both asked"
    );
    assert_eq!(response.status(), axum::http::StatusCode::GATEWAY_TIMEOUT);
    assert_eq!(
        body_text(response).await,
        "place.example did not answer within 20 seconds"
    );
}

/// One failing container host fails the whole leftover listing, so the reply
/// has to say which one: the user can fix or remove only a host they can
/// identify. Specified: with two hosts that a listing asks and only the
/// second's `podman ps` failing, the reply is a 502 that names the second and
/// not the first.
#[farhelm_testtrace::test]
async fn a_failed_leftover_listing_names_the_host_that_failed() {
    let (_directory, provider, commands, _place) = fixture().await;
    second_place(&provider).await;
    let healthy = listing(Some(provider.clone()), std::future::ready(HashSet::new())).await;
    assert_eq!(healthy.status(), axum::http::StatusCode::OK);
    assert_eq!(
        listings_sent(&commands),
        2,
        "premise: a listing asks both hosts, and both can answer"
    );
    {
        let mut model = commands.model.lock().unwrap();
        model.invalid_listing = true;
        model.fault_on = Some("second.example");
    }
    let response = listing(Some(provider), std::future::ready(HashSet::new())).await;
    assert_eq!(response.status(), axum::http::StatusCode::BAD_GATEWAY);
    let text = body_text(response).await;
    assert!(
        text.contains("second.example: ") && !text.contains("place.example"),
        "{text}"
    );
}

/// A leftover's Delete must answer within the bound too, and answering must
/// abandon only the wait: the user confirmed the removal, so it has to finish
/// on its own once the host answers, and the list's next read must find the
/// container gone. Specified: with an owned, unregistered container's
/// `podman rm` held and the clock paused, the Delete answers 504 at
/// `HOST_REPLY_BOUND` saying the cleanup carries on, while nothing has been
/// removed and the feed has not moved. Released, the removal runs `rm`, then
/// confirms the container's absence, and only then bumps the feed, which is
/// what makes the GUI's pushed state and a later read catch up.
#[farhelm_testtrace::test]
async fn a_leftover_delete_answers_at_the_reply_bound_and_its_removal_finishes_after() {
    let (_directory, provider, commands, place) = fixture().await;
    {
        let mut model = commands.model.lock().unwrap();
        model.exists = true;
        model.hold = Some("rm");
    }
    let events = Arc::new(FleetEvents::new());
    let before = events.revision();
    tokio::time::pause();
    let started = tokio::time::Instant::now();
    let response = crate::rest_harness::within_reply_bound(deleting(
        Some(provider),
        Arc::clone(&events),
        DeleteLeftover {
            place: Place::PodmanHost(place),
            id: ID.into(),
        },
    ))
    .await;
    let waited = started.elapsed();
    crate::rest_harness::assert_answered_at_reply_bound(waited, "the delete");
    assert_eq!(response.status(), axum::http::StatusCode::GATEWAY_TIMEOUT);
    assert!(body_text(response).await.contains("the cleanup carries on"));
    {
        let model = commands.model.lock().unwrap();
        assert!(
            model.commands.iter().any(|argv| is_podman(argv, "rm")),
            "premise: the removal reached the held host"
        );
        assert!(model.exists, "nothing is removed while the host is held");
    }
    assert_eq!(events.revision(), before, "no bump before the removal ends");

    let mut bumped = events.subscribe();
    commands.release.notify_one();
    tokio::time::timeout(Duration::from_secs(5), bumped.changed())
        .await
        .expect("the removal finished and bumped the feed after its reply")
        .unwrap();
    let model = commands.model.lock().unwrap();
    assert!(!model.exists, "the container is gone");
    let removed = model
        .commands
        .iter()
        .position(|argv| is_podman(argv, "rm"))
        .unwrap();
    assert!(
        model.commands[removed + 1..]
            .iter()
            .any(|argv| is_podman(argv, "container") && argv[2] == "exists"),
        "absence was confirmed after the removal"
    );
}

/// "None found" is only true if every container host was asked, so the listing
/// must name each one it skipped. Specified: a host whose check has not run,
/// one whose check got no answer and one whose Podman does not work are named,
/// in the hosts list's order, by ID and by the name the user gave them, and none of
/// them is sent a command. A host whose check found Podman working is asked and
/// not named, until its check is dropped: having recorded its machine earlier
/// does not make it asked. A host that a recipe's recorded image or a container
/// refers to is asked and not named, whether its check never ran, failed or was
/// dropped.
#[farhelm_testtrace::test]
async fn a_leftover_listing_names_every_container_host_it_did_not_ask() {
    let (_directory, provider, commands, place) = fixture().await;
    let store = &provider.0.store;
    let mut skipped = Vec::new();
    for (destination, fault) in [
        ("unchecked.example", None),
        ("silent.example", Some("-s")),
        ("bare.example", Some("--format=json")),
    ] {
        let host = store.add_ssh_host(destination, None, None).await.unwrap();
        if fault.is_some() {
            commands.model.lock().unwrap().fail_probe_arg = fault;
            assert!(
                provider.0.places.runtime(store, host, None).await.is_err(),
                "premise: the check of {destination} fails"
            );
            commands.model.lock().unwrap().fail_probe_arg = None;
        }
        skipped.push(host);
    }
    store
        .update_alias(skipped[1], Some("quiet box"))
        .await
        .unwrap();
    let list = || async {
        provider
            .leftovers(std::future::ready(HashSet::new()), &Unanswered::default())
            .await
            .unwrap()
    };
    let asked = || {
        let model = commands.model.lock().unwrap();
        let listings = model.commands.iter().filter(|argv| is_podman(argv, "ps"));
        listings.count()
    };

    let names = |listed: farhelm_proto::environment::ContainerLeftoversView| -> Vec<String> {
        listed.not_asked.into_iter().map(|host| host.name).collect()
    };

    let listed = list().await;
    assert!(listed.containers.is_empty());
    let ids: Vec<HostId> = listed.not_asked.iter().map(|host| host.id).collect();
    assert_eq!(ids[1..], skipped, "each name comes with its host's ID");
    assert_eq!(
        names(listed),
        [
            "this machine",
            "unchecked.example",
            "quiet box",
            "bare.example"
        ]
    );
    assert_eq!(asked(), 1, "only the checked host was asked");

    provider
        .edit("dev", skipped[0], |state| {
            state.retired_images.push(ID.into())
        })
        .await
        .unwrap();
    assert!(
        store.podman_place_identity(place).await.unwrap().is_some(),
        "premise: the checked host's machine is on record"
    );
    provider.0.places.invalidate_check(place);
    assert_eq!(
        names(list().await),
        ["this machine", "place.example", "quiet box", "bare.example"]
    );
    assert_eq!(asked(), 2, "only the host the recipe refers to was asked");

    provider
        .edit("dev", skipped[1], |state| {
            state.retired_images.push(ID.into())
        })
        .await
        .unwrap();
    store
        .register_session_container(crate::store::NewPodmanHost {
            name: "farhelm-sess-test".into(),
            recipe: "dev".into(),
            place_host: place,
            user: "ubuntu".into(),
            home: "/home/ubuntu".into(),
            uid: 1000,
        })
        .await
        .unwrap();
    assert_eq!(names(list().await), ["this machine", "bare.example"]);
    assert_eq!(asked(), 5, "each of the three hosts referred to was asked");
}

/// The listing is bounded as a whole, so asking the container hosts one after another would make the bound cover the
/// sum of their answer times: a fleet of slow but healthy hosts would get a 504 on every read, and "Containers not on
/// this helm" could never show. Specified: with two container hosts whose `podman ps` each takes 15 seconds (together
/// longer than `HOST_REPLY_BOUND`) and the clock paused, the listing answers 200 after 15 seconds, the slowest host's
/// time, listing the owned container on both hosts.
#[farhelm_testtrace::test]
async fn the_listing_asks_its_container_hosts_concurrently() {
    let (_directory, provider, commands, place) = fixture().await;
    let second = second_place(&provider).await;
    let slow = Duration::from_secs(15);
    {
        let mut model = commands.model.lock().unwrap();
        model.exists = true;
        model.slow_listing = Some(slow);
    }
    assert!(
        slow < crate::sessions::HOST_REPLY_BOUND && slow * 2 > crate::sessions::HOST_REPLY_BOUND,
        "premise: each host answers within the bound, and the two together take longer"
    );
    tokio::time::pause();
    let started = tokio::time::Instant::now();
    let response = crate::rest_harness::within_reply_bound(listing(
        Some(provider),
        std::future::ready(HashSet::new()),
    ))
    .await;
    let waited = started.elapsed();
    assert_eq!(
        response.status(),
        axum::http::StatusCode::OK,
        "answered in {waited:?}"
    );
    assert!(
        waited >= slow && waited < slow + Duration::from_secs(1),
        "the slowest host's time, not the sum: {waited:?}"
    );
    let listed: farhelm_proto::environment::ContainerLeftoversView =
        serde_json::from_str(&body_text(response).await).unwrap();
    let mut places: Vec<_> = listed.containers.iter().map(|row| row.place).collect();
    places.sort_by_key(|place| place.container_host());
    assert_eq!(
        places,
        [Place::PodmanHost(place), Place::PodmanHost(second)]
    );
}
