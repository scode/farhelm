//! Cold launches exercise the real provider and common installer over owned
//! command/backend fakes. Faults describe command boundaries, not alternate
//! implementations of preparation, creation, admission or cleanup.

use super::*;
use crate::environment::podman_probe::PlaceCommands;
use crate::provisioning::session_launch_failure_tests::Fixture;
use std::collections::HashMap;
use std::sync::Mutex;
use tokio::sync::{Notify, watch};

/// Include shell metacharacters and a newline so a passing privacy test also
/// proves that exact inheritance was not replaced with lossy sanitization.
const PROXY_SECRET: &str = "https://u:private-proxy-marker a'$x\\\"@proxy.example/\nline";

/// These all leave the model absent, but only an own completed refusal can
/// settle that fact immediately. The other outcomes may still publish later.
#[derive(Clone, Copy, Debug)]
pub(crate) enum AbsentRun {
    Refused,
    SshDisconnected,
    Signalled,
    LostReply,
    InvalidReply,
    AbsenceUnanswered,
}

/// The same phase set is exercised directly and through the normal accepted
/// launch task, which additionally owns row rollback and the session result.
pub(crate) const COMMAND_PHASES: &[&str] = &[
    "pull-base",
    "bootstrap-run",
    "bootstrap",
    "bootstrap-stop",
    "bootstrap-commit",
    "software-run",
    "software-login",
    "readiness",
    "packages",
    "claude",
    "codex",
    "software-finalize",
    "software-proxy-read",
    "software-proxy-scrub",
    "software-stop",
    "software-commit",
    "prepare-run",
    "prepare-login",
    "prepare-proxy-write",
    "prepare-proxy-read",
    "prepare-proxy-scrub",
    "prepare-stop",
    "prepare-commit",
];
/// Target identity separates software logind from preparer logind and proves
/// an injected installer failure did not merely hit an earlier same-name call.
pub(crate) const BACKEND_PHASES: &[(u64, &str)] = &[
    (2, "prepare-sandbox"),
    (3, "prepare-sandbox"),
    (3, "inspect"),
    (3, "check-supervisor-state"),
    (3, "create-directories"),
    (3, "upload-farhelm"),
    (3, "install-farhelm"),
    (3, "write-unit"),
    (3, "daemon-reload"),
    (3, "enable-supervisor"),
    (3, "finish-snapshot-install"),
];

/// Each container has its own canonical identity. Reusing one fixture ID
/// would hide a cleanup that accidentally removes a prior or foreign resource.
#[derive(Clone)]
struct Container {
    id: String,
    name: String,
    role: String,
    stage: String,
    image: String,
    status: String,
    /// Whether the container's filesystem holds the user manager's boot proxy
    /// file. It comes from the image the container was run from, only a
    /// successful scrub removes it, and a commit carries it into the image:
    /// enough to show whether a capture can keep build-time proxies.
    boot_proxy: bool,
}

/// Committed images inherit the helper's ownership labels. Pulled bases have
/// no helm ownership and must survive every cleanup and retry.
#[derive(Clone)]
struct Image {
    id: String,
    artifact: String,
    owned: bool,
    /// The captured boot proxy file, as [`Container::boot_proxy`] describes.
    boot_proxy: bool,
}

/// Command inputs and fault controls are independent of resource state. Cleanup
/// refusal arms only after the requested command failure, so a session fault
/// cannot accidentally fail an earlier successful helper's removal.
#[derive(Default)]
struct State {
    containers: HashMap<String, Container>,
    images: HashMap<String, Image>,
    image_tags: HashMap<String, String>,
    next_container: u64,
    next_image: u64,
    fail: Option<String>,
    failed: Option<String>,
    /// Override one software login with either a passwd lookup result
    /// or a transport failure that prevented the lookup from answering.
    login_reply: Option<anyhow::Result<CommandResult>>,
    lost_absent_run: bool,
    lost_created_run: bool,
    /// Podman reports success, but the container exits before inspection.
    exit_on_launch: bool,
    cleanup_fails: bool,
    session_gate: bool,
    removal_gate: bool,
    lost_commit: Option<String>,
    invalid_commit_reply: bool,
    absent_run: Option<(String, AbsentRun)>,
    fail_absence: bool,
    fail_image_absence: bool,
    /// Damage an unrelated row after resolving the command's route. This
    /// lets the command fail before cleanup tries to name its host.
    corrupt_on_image_lookup: Option<HostId>,
    /// A container can match several ancestors. The ordinary fake only
    /// knows its immediate image, so allow explicit listings per ancestor.
    ancestor_listings: HashMap<String, String>,
    hold_image_absence: bool,
    proxy: Option<BTreeMap<String, String>>,
    calls: Vec<Vec<String>>,
    inputs: Vec<(Vec<String>, Vec<u8>)>,
    removed_containers: Vec<String>,
    removed_images: Vec<String>,
}

/// Observe the named phase before the fake replies, and gate only a session
/// run when a test needs to install its supervisor peer after row registration.
/// No sleep or guessed actor timing establishes that boundary.
pub(crate) struct Commands {
    state: Mutex<State>,
    phases: watch::Sender<Vec<String>>,
    session_release: Notify,
    removal_release: Notify,
    image_absence_release: Notify,
    helm: String,
    store: HelmStore,
    place: HostId,
}

impl Commands {
    /// Bind the same real store/place as the selected provisioning backend.
    pub(crate) fn new(store: HelmStore, place: HostId, helm: String) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::default(),
            phases: watch::Sender::new(vec![]),
            session_release: Notify::new(),
            removal_release: Notify::new(),
            image_absence_release: Notify::new(),
            helm,
            store,
            place,
        })
    }

    /// Fault only once, so recovery and explicit cleanup exercise their real
    /// commands after the original failed operation has ended.
    pub(crate) fn fail(&self, phase: &str) {
        self.state.lock().unwrap().fail = Some(phase.into());
    }
    /// Select an absent outcome at one actual run boundary. Other phases keep
    /// their successful behavior, including the initial pre-send absence read.
    pub(crate) fn absent_run(&self, phase: &str, outcome: AbsentRun) {
        self.state.lock().unwrap().absent_run = Some((phase.into(), outcome));
    }
    /// Distinguish an early exit with a valid ID from a failed run command,
    /// whose stderr would take a different path through launch cleanup.
    pub(crate) fn exit_on_launch(&self) {
        self.state.lock().unwrap().exit_on_launch = true;
    }

    /// Change the running session container between Attach attempts. A
    /// missing status models an external removal, so even cleanup sees it gone.
    pub(crate) fn change_session_status(&self, status: Option<&str>) {
        let [id]: [String; 1] = self
            .session_ids()
            .try_into()
            .expect("one session container");
        let mut state = self.state.lock().unwrap();
        let container = state.containers.get_mut(&id).unwrap();
        assert_eq!(container.status, "running");
        if let Some(status) = status {
            container.status = status.into();
        } else {
            state.containers.remove(&id);
        }
    }
    /// Delay only session run; preparation still establishes its full premise.
    pub(crate) fn gate_session(&self) {
        self.state.lock().unwrap().session_gate = true;
    }
    /// Notify retains a permit when setup has not yet reached the gate await.
    pub(crate) fn release_session(&self) {
        self.session_release.notify_one();
    }
    /// Hold every `podman rm` until [`Commands::release_removal`], standing
    /// in for a container host that stops answering while a container is
    /// deleted. The call is recorded first, so it shows as sent.
    pub(crate) fn gate_removal(&self) {
        self.state.lock().unwrap().removal_gate = true;
    }
    /// Notify retains a permit when the removal has not reached its gate yet.
    pub(crate) fn release_removal(&self) {
        self.removal_release.notify_one();
    }
    /// Put a running session container owned by this helm in the model, as
    /// a launch would have left it, without running a launch: for tests of
    /// what happens to an existing container, such as its host's removal.
    pub(crate) fn plant_session(&self, id: &str, name: &str) {
        self.state.lock().unwrap().containers.insert(
            id.into(),
            Container {
                id: id.into(),
                name: name.into(),
                role: "session".into(),
                stage: "session".into(),
                image: String::new(),
                status: "running".into(),
                boot_proxy: false,
            },
        );
    }
    /// Give an existing image the boot proxy file, the way a software image an
    /// earlier release captured still carries the one its build wrote.
    fn plant_boot_proxy(&self, image: &str) {
        let id = self.image(image).expect("plant into an existing image").id;
        self.state
            .lock()
            .unwrap()
            .images
            .get_mut(&id)
            .unwrap()
            .boot_proxy = true;
    }
    /// Whether a `podman rm` has been sent, held or not.
    pub(crate) fn removal_sent(&self) -> bool {
        self.state
            .lock()
            .unwrap()
            .calls
            .iter()
            .any(|argv| argv.get(1).is_some_and(|arg| arg == "rm"))
    }
    /// Refuse helper removal and image lookup during cleanup. Earlier
    /// commands must still succeed so the selected phase can fail first.
    pub(crate) fn fail_cleanup(&self) {
        self.state.lock().unwrap().cleanup_fails = true;
    }
    /// Refuse container removal from now on, though no command failed. A
    /// launch can also fail after its commands have all succeeded, and
    /// [`Self::fail_cleanup`] alone never refuses there.
    pub(crate) fn refuse_removal(&self) {
        let mut state = self.state.lock().unwrap();
        state.cleanup_fails = true;
        state.failed = Some("refused-removal".into());
    }
    /// Model both unanswered outcomes, keeping visible and absent creation
    /// distinct so recovery cannot use one as proof of the other.
    pub(crate) fn lost_run(&self, created: bool) {
        let mut state = self.state.lock().unwrap();
        state.lost_created_run = created;
        state.lost_absent_run = !created;
    }
    // Observation snapshots never retain the model mutex across an await.
    pub(crate) fn phases(&self) -> Vec<String> {
        self.phases.borrow().clone()
    }
    pub(crate) fn failed(&self) -> Option<String> {
        self.state.lock().unwrap().failed.clone()
    }
    pub(crate) fn container_ids(&self) -> Vec<String> {
        self.state
            .lock()
            .unwrap()
            .containers
            .keys()
            .cloned()
            .collect()
    }
    pub(crate) fn session_ids(&self) -> Vec<String> {
        self.state
            .lock()
            .unwrap()
            .containers
            .values()
            .filter(|item| item.role == "session")
            .map(|item| item.id.clone())
            .collect()
    }
    pub(crate) fn removed_containers(&self) -> Vec<String> {
        self.state.lock().unwrap().removed_containers.clone()
    }
    pub(crate) fn run_count(&self) -> usize {
        self.state
            .lock()
            .unwrap()
            .calls
            .iter()
            .filter(|argv| argv.iter().any(|arg| arg == "run"))
            .count()
    }
    pub(crate) fn gate_reached(&self) -> watch::Receiver<Vec<String>> {
        self.phases.subscribe()
    }

    /// Successful prerequisites and named command visits are distinct from
    /// mutation results. Matrix tests assert both the visit and its effect.
    fn hit(&self, phase: &str) -> bool {
        self.phases.send_modify(|phases| phases.push(phase.into()));
        let mut state = self.state.lock().unwrap();
        if state.fail.as_deref() == Some(phase) {
            state.fail = None;
            state.failed = Some(phase.into());
            true
        } else {
            false
        }
    }

    fn container(&self, target: &str) -> Option<Container> {
        self.state
            .lock()
            .unwrap()
            .containers
            .values()
            .find(|item| item.id == target || item.name == target)
            .cloned()
    }

    /// Tags can remain the only durable authority after a commit reply is
    /// lost. Inspect/exists resolve them without forgetting canonical identity.
    fn image(&self, target: &str) -> Option<Image> {
        let state = self.state.lock().unwrap();
        state
            .images
            .get(target)
            .or_else(|| state.images.get(&format!("sha256:{target}")))
            .or_else(|| {
                state
                    .image_tags
                    .get(target)
                    .and_then(|id| state.images.get(id))
            })
            .cloned()
    }

    /// All model-owned images must remain in durable provider state until a
    /// confirmed removal. A base is deliberately excluded from this invariant.
    pub(crate) async fn assert_ownership_accounted(&self) {
        let (_, state) = self
            .store
            .tensorlake_recipe_row("dev")
            .await
            .unwrap()
            .unwrap();
        let saved = state.podman.get(&self.place).cloned().unwrap_or_default();
        let owned: Vec<_> = self
            .state
            .lock()
            .unwrap()
            .images
            .values()
            .filter(|image| image.owned)
            .map(|image| image.id.clone())
            .collect();
        for id in owned {
            assert!(
                saved
                    .image
                    .as_ref()
                    .is_some_and(|image| same_image(&image.id, &id))
                    || saved
                        .prepared
                        .as_ref()
                        .is_some_and(|image| same_image(&image.id, &id))
                    || saved
                        .retired_images
                        .iter()
                        .any(|recorded| self.image(recorded).is_some_and(|image| image.id == id)),
                "unrecorded owned image {id}"
            );
        }
        let model = self.state.lock().unwrap();
        assert!(
            !model.removed_images.iter().any(|image| image == UBUNTU),
            "user-owned registry base must survive"
        );
    }
}

/// Prerequisite probes and manager reads use the text convenience call.
/// Engine commands retain nonzero exit status separately from their output.
#[async_trait::async_trait]
impl PlaceCommands for Commands {
    async fn run(&self, _: &BaseRoute, argv: &[String]) -> anyhow::Result<String> {
        use crate::environment::podman_probe::{PLACE_IDENTITY_READ, TEST_PLACE_IDENTITY};

        Ok(match argv[0].as_str() {
            "uname" if argv[1] == "-s" => "Linux".into(),
            "uname" => "x86_64".into(),
            "sh" if argv[2] == PLACE_IDENTITY_READ => TEST_PLACE_IDENTITY.into(),
            "sh" => "/usr/bin/podman".into(),
            "/usr/bin/podman" => serde_json::json!({"version":{"Version":"4.9.3"},
                "host":{"security":{"rootless":true},"cgroupVersion":"v2","cgroupManager":"systemd"}}).to_string(),
            "busctl" => {
                let proxy = self.state.lock().unwrap().proxy.clone().unwrap_or_else(|| BTreeMap::from([
                    ("HTTP_PROXY".into(), String::new()), ("https_proxy".into(), PROXY_SECRET.into()),
                ]));
                serde_json::json!({"type":"as","data":proxy.into_iter().map(|(name,value)|format!("{name}={value}")).collect::<Vec<_>>()}).to_string()
            },
            "systemd-run" | "systemctl" => String::new(),
            other => panic!("unexpected probe {other}: {argv:?}"),
        })
    }

    async fn run_bounded(
        &self,
        _: &BaseRoute,
        argv: &[String],
        bound: Duration,
        _: Option<&str>,
    ) -> anyhow::Result<CommandResult> {
        use crate::environment::podman_probe::{TEST_PLACE_IDENTITY, simulate_verified_place};
        simulate_verified_place(argv, TEST_PLACE_IDENTITY, |argv| {
            self.execute(argv, None, bound)
        })
        .await
    }

    async fn run_with_input(
        &self,
        _: &BaseRoute,
        argv: &[String],
        input: &[u8],
        bound: Duration,
        _: &(dyn for<'a> Fn(&'a str) -> String + Sync),
    ) -> anyhow::Result<CommandResult> {
        use crate::environment::podman_probe::{TEST_PLACE_IDENTITY, simulate_verified_place};
        // Container setup scripts carry the place proof like every bound
        // container command, with their private input passed through.
        simulate_verified_place(argv, TEST_PLACE_IDENTITY, |argv| {
            self.execute(argv, Some(input), bound)
        })
        .await
    }
}

impl Commands {
    /// Input and argv remain separate even in the model. Phase recognition
    /// reads private input; recorded argv is exactly what production lowers.
    async fn execute(
        &self,
        argv: &[String],
        input: Option<&[u8]>,
        bound: Duration,
    ) -> anyhow::Result<CommandResult> {
        assert!(bound > Duration::ZERO && bound <= IMAGE_WORK);
        if matches!(argv[0].as_str(), "busctl" | "systemctl") {
            // A new container's proxy read goes through the place proof, so it
            // arrives here rather than at the probe's text seam. It reads the
            // same manager environment, so it gets the probe's answer.
            let text = PlaceCommands::run(self, &BaseRoute::Local, argv).await?;
            return Ok(output(0, &text));
        }
        self.state.lock().unwrap().calls.push(argv.to_vec());
        if let Some(input) = input {
            self.state
                .lock()
                .unwrap()
                .inputs
                .push((argv.to_vec(), input.to_vec()));
        }
        let args = if argv[0] == "systemd-run" {
            assert!(
                argv.iter().any(|arg| arg == "--scope")
                    && argv.iter().any(|arg| arg == "--collect")
            );
            let program = argv
                .iter()
                .position(|arg| arg == "/usr/bin/podman")
                .unwrap();
            &argv[program + 1..]
        } else {
            assert_eq!(argv[0], "/usr/bin/podman", "current private absolute path");
            &argv[1..]
        };
        let last = args.last().unwrap().as_str();
        match (args[0].as_str(), args.get(1).map(String::as_str)) {
            ("container", Some("exists")) => {
                if self.state.lock().unwrap().fail_absence {
                    return Ok(failure("absence-unanswered"));
                }
                Ok(output(
                    if self.container(last).is_some() { 0 } else { 1 },
                    "",
                ))
            }
            ("container", Some("inspect")) => {
                assert_eq!(&args[2..4], ["--format", CONTAINER_INSPECTION]);
                let item = self.container(last).expect("inspect only after existence");
                Ok(output(0, &serde_json::json!({"Id":item.id,"Name":item.name,"Status":item.status,
                    "Labels":{"farhelm.helm":self.helm,"farhelm.role":item.role,"farhelm.recipe":"dev"}}).to_string()))
            }
            ("image", Some("exists")) => {
                let held = self.state.lock().unwrap().hold_image_absence;
                if held {
                    self.phases
                        .send_modify(|phases| phases.push("held-image-absence".into()));
                    self.image_absence_release.notified().await;
                }
                let refusing = {
                    let state = self.state.lock().unwrap();
                    state.fail_image_absence || (state.cleanup_fails && state.failed.is_some())
                };
                if refusing {
                    let corrupt = self.state.lock().unwrap().corrupt_on_image_lookup.take();
                    if let Some(host) = corrupt {
                        assert_eq!(
                            self.store
                                .connection_for_test()
                                .lock()
                                .execute(
                                    "UPDATE hosts SET entry_uuid = 'broken' WHERE id = ?1",
                                    [host],
                                )
                                .unwrap(),
                            1
                        );
                        assert!(self.store.list_hosts().await.is_err());
                    }
                    return Ok(failure("image-absence-unanswered"));
                }
                Ok(output(if self.image(last).is_some() { 0 } else { 1 }, ""))
            }
            ("image", Some("inspect")) => {
                assert_eq!(&args[2..5], ["--format", build::IMAGE_INSPECTION, "--"]);
                let image = self.image(last).expect("inspect an existing image");
                let labels = if image.owned {
                    serde_json::json!({"farhelm.helm":self.helm,"farhelm.recipe":"dev","farhelm.artifact":image.artifact})
                } else {
                    serde_json::json!({})
                };
                Ok(output(
                    0,
                    &serde_json::json!({"Id":image.id,"Labels":labels}).to_string(),
                ))
            }
            ("pull", _) => {
                if self.hit("pull-base") {
                    return Ok(failure("pull-base"));
                }
                self.state.lock().unwrap().images.insert(
                    last.into(),
                    Image {
                        id: last.into(),
                        owned: false,
                        artifact: String::new(),
                        boot_proxy: false,
                    },
                );
                Ok(output(0, ""))
            }
            ("run", _) => {
                let value =
                    |flag: &str| args[args.iter().position(|arg| arg == flag).unwrap() + 1].clone();
                assert!(args.iter().any(|arg| arg == "--http-proxy=false"));
                assert!(args.iter().any(|arg| arg == "--systemd=always"));
                let name = value("--name");
                let role = args
                    .iter()
                    .find_map(|arg| arg.strip_prefix("farhelm.role="))
                    .unwrap()
                    .to_owned();
                let stage = if role == "session" {
                    "session"
                } else if role == "prepare" {
                    "prepare"
                } else if value("--entrypoint") == "/bin/sh" {
                    "bootstrap"
                } else {
                    "software"
                };
                // The name must already belong to the actual row/recipe before
                // any reply can make it look as if run succeeded.
                let rows = self.store.list_hosts().await?;
                let (_, saved) = self.store.tensorlake_recipe_row("dev").await?.unwrap();
                if role == "session" {
                    let binding = rows
                        .iter()
                        .find_map(|row| row.podman.as_ref().filter(|binding| binding.name == name))
                        .expect("row before run");
                    assert!(binding.pending_create_at.is_some() && binding.login.is_some());
                } else {
                    let saved = &saved.podman[&self.place];
                    let recorded = if role == "prepare" {
                        &saved.preparer_container_id
                    } else {
                        &saved.builder_container_id
                    };
                    assert_eq!(
                        recorded.as_deref(),
                        Some(name.as_str()),
                        "helper name before send"
                    );
                }
                let phase = format!("{stage}-run");
                let failed = self.hit(&phase);
                let (lost_absent, lost_created, gated) = {
                    let state = self.state.lock().unwrap();
                    (
                        stage == "session" && state.lost_absent_run,
                        stage == "session" && state.lost_created_run,
                        stage == "session" && state.session_gate,
                    )
                };
                if gated {
                    self.session_release.notified().await;
                }
                let absent = {
                    let mut state = self.state.lock().unwrap();
                    if state
                        .absent_run
                        .as_ref()
                        .is_some_and(|(selected, _)| selected == &phase)
                    {
                        let (_, outcome) = state.absent_run.take().unwrap();
                        state.failed = Some(phase.clone());
                        Some(outcome)
                    } else {
                        None
                    }
                };
                if let Some(outcome) = absent {
                    return match outcome {
                        AbsentRun::Refused => Ok(failure(&phase)),
                        AbsentRun::SshDisconnected => Ok(output(255, "")),
                        AbsentRun::Signalled => Ok(CommandResult {
                            code: None,
                            signal: Some(15),
                            stdout: vec![],
                            stderr: String::new(),
                        }),
                        AbsentRun::LostReply => {
                            anyhow::bail!("injected failed capture with an unknown outcome")
                        }
                        AbsentRun::InvalidReply => Ok(output(0, "not-a-container-id")),
                        AbsentRun::AbsenceUnanswered => {
                            self.state.lock().unwrap().fail_absence = true;
                            // Distinct from the lookup's 125. The long
                            // log must leave room for both diagnoses.
                            let mut refused = failure(&phase);
                            refused.code = Some(23);
                            refused.stderr = format!("{}\ninjected {phase}", "\x07".repeat(500));
                            Ok(refused)
                        }
                    };
                }
                if lost_absent {
                    anyhow::bail!("injected unanswered run before observation");
                }
                let image_offset = args.iter().position(|arg| arg == "--").unwrap() + 1;
                let boot_proxy = self
                    .image(&args[image_offset])
                    .is_some_and(|image| image.boot_proxy);
                if boot_proxy {
                    self.phases
                        .send_modify(|phases| phases.push(format!("{stage}-inherited-boot-proxy")));
                }
                let id = {
                    let mut state = self.state.lock().unwrap();
                    state.next_container += 1;
                    let id = format!("{:064x}", state.next_container);
                    let exited = stage == "session" && (failed || state.exit_on_launch);
                    state.containers.insert(
                        id.clone(),
                        Container {
                            id: id.clone(),
                            name,
                            role,
                            stage: stage.into(),
                            image: args[image_offset].clone(),
                            status: if exited {
                                "exited".into()
                            } else {
                                "running".into()
                            },
                            boot_proxy,
                        },
                    );
                    id
                };
                if lost_created {
                    anyhow::bail!("injected lost run reply after container creation");
                }
                if failed {
                    return Ok(failure(&phase));
                }
                Ok(output(0, &id))
            }
            ("exec", _) => {
                let offset = args.iter().position(|arg| arg == "--").unwrap();
                let item = self
                    .container(&args[offset + 1])
                    .expect("exec requires the created container");
                assert_eq!(item.status, "running");
                assert_eq!(
                    last, PRIVATE_SCRIPT,
                    "the script must arrive over stdin, not argv"
                );
                let script = std::str::from_utf8(input.expect("private script input")).unwrap();
                let phase = if script.contains("farhelm-base.log") {
                    "bootstrap".to_owned()
                } else if script.contains("getent passwd --") {
                    assert!(
                        args.windows(2).any(|pair| pair == ["--workdir", "/"]),
                        "passwd lookup must also work on an image without /root"
                    );
                    format!("{}-login", item.stage)
                } else if script.contains("/proc/1/comm") {
                    "readiness".into()
                } else if script.contains("systemctl --user is-system-running") {
                    format!("{}-user-ready", item.stage)
                } else if script.contains("systemctl --user show-environment") {
                    format!("{}-proxy-read", item.stage)
                } else if script.contains("systemctl --user unset-environment") {
                    format!("{}-proxy-write", item.stage)
                } else if script.contains("rm -f --") && script.contains("90-farhelm-proxy.conf") {
                    assert!(
                        args.windows(2).any(|pair| pair == ["--workdir", "/"]),
                        "the scrub runs from `/`, not from the login home"
                    );
                    assert!(
                        script
                            .contains("'/home/ubuntu/.config/environment.d/90-farhelm-proxy.conf'"),
                        "the scrub must remove the file the manager reads: {script}"
                    );
                    format!("{}-proxy-scrub", item.stage)
                } else if script.contains("mkdir -p --") && script.contains("environment.d") {
                    format!("{}-proxy-directory", item.stage)
                } else if script.contains("farhelm-build-packages.log") {
                    "packages".into()
                } else if script.contains(crate::tensorlake::build_script::CLAUDE_INSTALLER) {
                    "claude".into()
                } else if script.contains(crate::tensorlake::build_script::CODEX_INSTALLER) {
                    "codex".into()
                } else if script.contains("/etc/machine-id") {
                    "software-finalize".into()
                } else {
                    panic!("unrecognized provider script in {}: {script}", item.stage)
                };
                if self.hit(&phase) {
                    if phase == "software-login"
                        && let Some(reply) = self.state.lock().unwrap().login_reply.take()
                    {
                        return reply;
                    }
                    // A transport can fail before the provider gets an exit
                    // status. Give that path the same proxy echo as a tool.
                    if phase == "prepare-proxy-write" {
                        assert!(script.contains("private-proxy-marker"));
                        anyhow::bail!(
                            "import timed out using {PROXY_SECRET}\n{}\nlast retry\x07",
                            "\x07".repeat(500)
                        );
                    }
                    let mut failed = failure(&phase);
                    if phase.ends_with("-proxy-read") {
                        // The manager can print private values before it fails.
                        failed.stdout = b"PRIVATE=value".to_vec();
                    }
                    if phase == "packages" {
                        // The rendered log fills the entire stderr budget.
                        // The final line identifies this particular failure.
                        failed.code = Some(23);
                        failed.stderr = format!("{}\ninjected packages\x07", "\x07".repeat(500));
                    }
                    if phase == "session-proxy-write"
                        && let Some(value) = self
                            .state
                            .lock()
                            .unwrap()
                            .proxy
                            .as_ref()
                            .and_then(|proxy| proxy.get("http_proxy"))
                    {
                        // A setup tool may echo the exact environment value
                        // in the command diagnostic before returning failure.
                        failed.stderr.push_str(&format!(": {value}"));
                    }
                    return Ok(failed);
                }
                if phase.ends_with("-proxy-scrub") {
                    self.state
                        .lock()
                        .unwrap()
                        .containers
                        .get_mut(&item.id)
                        .unwrap()
                        .boot_proxy = false;
                }
                Ok(output(
                    0,
                    if phase.ends_with("-login") {
                        "ubuntu:x:1000:1000:Ubuntu:/home/ubuntu:/bin/bash\n"
                    } else if phase.ends_with("-proxy-read") {
                        ""
                    } else if phase == "claude" {
                        "claude fixture\n"
                    } else if phase == "codex" {
                        "codex fixture\n"
                    } else {
                        ""
                    },
                ))
            }
            ("stop", _) => {
                assert!(
                    args.windows(2)
                        .any(|pair| pair[0] == "--time" && pair[1] == "-1"),
                    "checkpoint stop cannot force kill"
                );
                let item = self.container(last).expect("stop helper");
                let phase = format!("{}-stop", item.stage);
                if self.hit(&phase) {
                    return Ok(failure(&phase));
                }
                self.state
                    .lock()
                    .unwrap()
                    .containers
                    .get_mut(&item.id)
                    .unwrap()
                    .status = "exited".into();
                Ok(output(0, &item.id))
            }
            ("commit", _) => {
                let offset = args.iter().position(|arg| arg == "--").unwrap();
                let item = self.container(&args[offset + 1]).expect("commit helper");
                assert_eq!(item.status, "exited", "no live capture");
                let phase = format!("{}-commit", item.stage);
                let tag = args[offset + 2].clone();
                let (_, saved) = self.store.tensorlake_recipe_row("dev").await?.unwrap();
                assert!(
                    saved.podman[&self.place].retired_images.contains(&tag),
                    "the random owned commit tag must be durable before commit can create an image"
                );
                if self.hit(&phase) {
                    return Ok(failure(&phase));
                }
                let artifact = args
                    .iter()
                    .find_map(|arg| arg.strip_prefix("LABEL farhelm.artifact="))
                    .unwrap()
                    .to_owned();
                let mut state = self.state.lock().unwrap();
                state.next_image += 1;
                let id = format!("sha256:{:064x}", state.next_image + 100);
                state.images.insert(
                    id.clone(),
                    Image {
                        id: id.clone(),
                        artifact,
                        owned: true,
                        boot_proxy: item.boot_proxy,
                    },
                );
                state.image_tags.insert(tag, id.clone());
                if state.lost_commit.as_deref() == Some(phase.as_str()) {
                    state.lost_commit = None;
                    if state.invalid_commit_reply {
                        return Ok(output(0, "not-a-canonical-image"));
                    }
                    anyhow::bail!("injected lost commit reply after image creation");
                }
                Ok(output(0, &id))
            }
            ("rm", _) => {
                assert!(
                    args.iter().any(|arg| arg == "--volumes"),
                    "owned container removal must include anonymous volumes"
                );
                let gated = self.state.lock().unwrap().removal_gate;
                if gated {
                    self.removal_release.notified().await;
                }
                let refusing = {
                    let state = self.state.lock().unwrap();
                    state.cleanup_fails && state.failed.is_some()
                };
                if refusing {
                    self.hit("cleanup-refused");
                    return Ok(failure("cleanup-refused"));
                }
                let item = self
                    .container(last)
                    .expect("remove only observed canonical resource");
                // Rebuild must still be able to fail after the last capture.
                // Refuse once, so failure cleanup can settle the same helper.
                if item.role == "prepare" && self.hit("prepare-remove") {
                    return Ok(failure("prepare-remove"));
                }
                assert_eq!(
                    last, item.id,
                    "name must be pinned to canonical ID before deletion"
                );
                let mut state = self.state.lock().unwrap();
                state.containers.remove(&item.id);
                state.removed_containers.push(item.id);
                Ok(output(0, ""))
            }
            ("ps", _)
                if args
                    .iter()
                    .any(|arg| arg.starts_with("label=farhelm.helm=")) =>
            {
                assert!(args.iter().any(|arg| arg == "--no-trunc"));
                assert!(args.ends_with(&["--format".into(), "{{.ID}}".into()]));
                let ids = self
                    .state
                    .lock()
                    .unwrap()
                    .containers
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>();
                Ok(output(0, &ids.join("\n")))
            }
            ("ps", _) => {
                assert!(args.iter().any(|arg| arg == "--no-trunc"));
                assert!(args.ends_with(&["--format".into(), "{{.ID}} {{.Names}}".into()]));
                let ancestor = args
                    .iter()
                    .find_map(|arg| arg.strip_prefix("ancestor="))
                    .unwrap();
                let ancestor = self
                    .image(ancestor)
                    .map(|image| image.id)
                    .unwrap_or_else(|| ancestor.into());
                let state = self.state.lock().unwrap();
                if let Some(listing) = state.ancestor_listings.get(&ancestor) {
                    return Ok(output(0, listing));
                }
                let users: Vec<_> = state
                    .containers
                    .values()
                    .filter(|item| same_image(&item.image, &ancestor))
                    .map(|item| format!("{} {}", item.id, item.name))
                    .collect();
                Ok(output(0, &users.join("\n")))
            }
            ("image", Some("rm")) => {
                assert!(!args.iter().any(|arg| arg == "--force" || arg == "-f"));
                let image = self.image(last).expect("remove existing image");
                let mut state = self.state.lock().unwrap();
                assert!(image.owned, "never remove user base");
                assert!(
                    !state
                        .containers
                        .values()
                        .any(|item| same_image(&item.image, &image.id)),
                    "no image user can be discarded"
                );
                state.images.remove(&image.id);
                state.image_tags.retain(|_, id| id != &image.id);
                state.removed_images.push(image.id);
                Ok(output(0, ""))
            }
            other => panic!("unexpected Podman operation {other:?}: {args:?}"),
        }
    }
}

/// Retain truthful status and bytes; exists=1 is not a generic command error.
fn output(code: i32, text: &str) -> CommandResult {
    CommandResult {
        code: Some(code),
        signal: None,
        stdout: text.as_bytes().to_vec(),
        stderr: String::new(),
    }
}
/// A named nonzero reply leaves cleanup observable through later commands.
fn failure(phase: &str) -> CommandResult {
    CommandResult {
        code: Some(125),
        signal: None,
        stdout: vec![],
        stderr: format!("injected {phase}"),
    }
}

/// Both full digest spellings are accepted by Podman's image operations.
fn same_image(left: &str, right: &str) -> bool {
    left.strip_prefix("sha256:").unwrap_or(left) == right.strip_prefix("sha256:").unwrap_or(right)
}

/// Reveal actual work and retain its named progress. A successful cold pass is
/// a fixture premise for failure cases; no fabricated artifact enters create.
#[derive(Default)]
pub(crate) struct Progress {
    needed: std::sync::atomic::AtomicUsize,
    lines: Mutex<Vec<String>>,
    /// A joiner must report an admitted job's step before the test releases it.
    step_seen: Notify,
}
#[async_trait::async_trait]
impl PreparationProgress for Progress {
    async fn needed(&self) {
        self.needed
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    async fn step(&self, line: String) {
        self.lines.lock().unwrap().push(line);
        self.step_seen.notify_one();
    }
}

/// Establish that this model traverses every stage before using it as a
/// failure oracle. The real common installer must execute and finish, and a
/// second ensure must reuse its actual published image without new helpers.
#[farhelm_testtrace::test]
async fn cold_provider_success_establishes_build_install_and_reuse_premise() {
    let f = Fixture::new().await;
    let progress = Progress::default();
    let artifact = f.prepare(&progress).await.unwrap();
    assert!(progress.needed.load(std::sync::atomic::Ordering::SeqCst) > 0);
    assert!(
        !progress.lines.lock().unwrap().is_empty(),
        "cold work must report actual named progress"
    );
    for &phase in COMMAND_PHASES {
        assert!(
            f.commands.phases().iter().any(|seen| seen == phase),
            "missing success phase {phase}"
        );
    }
    let backend = f.backend_events();
    for &(container, event) in BACKEND_PHASES {
        assert!(
            f.backend_reached(container, event),
            "common installer never reached {container}/{event}: {backend:?}"
        );
    }
    assert!(
        !backend.iter().any(|event| event == "attach-supervisor"),
        "preparation cannot attach a host"
    );
    assert!(
        f.commands.container_ids().is_empty(),
        "all successful helpers ended"
    );
    f.commands.assert_ownership_accounted().await;
    drop(artifact);
    let runs = f.commands.run_count();
    let reused = f.prepare(&Progress::default()).await.unwrap();
    assert_eq!(f.commands.run_count(), runs, "fresh reuse cannot rebuild");
    drop(reused);
}

/// A stop between helpers must leave the first Rebuild visible, and a
/// replacement must stay visible without taking its working pair out of use.
/// Inspect every committed state as a restarted helm would see it. Looking
/// only at Podman commands misses a clear followed by another reservation.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn rebuild_keeps_a_helper_record_until_it_publishes_both_images() {
    for replacing in [false, true] {
        let f = Fixture::new().await;
        if replacing {
            drop(f.prepare(&Progress::default()).await.unwrap());
        }
        let before = f.recipe_state().await;
        assert_eq!(before.prepared.is_some(), replacing);
        let removed = f.commands.removed_containers().len();
        let db = f.store.conn();
        db.call("watching recipe writes", |conn| {
            // The fixture shares one connection with its writer. The trace
            // rolls back with the write and lives only on that connection.
            conn.execute_batch(
                "CREATE TEMP TABLE writes (state TEXT);
                 CREATE TEMP TRIGGER trace_build AFTER UPDATE OF state_json ON tensorlake_recipes
                 WHEN NEW.name = 'dev' BEGIN INSERT INTO writes VALUES (NEW.state_json); END;",
            )?;
            Ok(())
        })
        .await
        .unwrap();
        let place = Place::PodmanHost(f.place);
        f.provider
            .rebuild_recipe("dev", place, Arc::new(FleetEvents::new()))
            .await
            .unwrap();
        let builds = &f.provider.0.builds;
        // This runtime cannot run the newly spawned job before we join it.
        assert!(builds.podman_job("dev", f.place).is_some());
        drop(f.prepare(&Progress::default()).await.unwrap());
        assert!(builds.podman_job("dev", f.place).is_none());
        let (recipe, after) = f.store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
        let published = &after.podman[&f.place];
        assert_ne!(published.prepared, before.prepared);
        assert_ne!(published.image, before.image);
        let helpers = f.commands.removed_containers();
        assert_eq!(
            helpers.len() - removed,
            3,
            "bootstrap, software and preparation"
        );
        let writes = db
            .call("reading recipe writes", |conn| {
                let mut query = conn.prepare("SELECT state FROM writes ORDER BY rowid")?;
                let mut rows = query.query([])?;
                let mut states = Vec::new();
                while let Some(row) = rows.next()? {
                    states.push(serde_json::from_str::<recipes::RecipeState>(
                        &row.get::<_, String>(0)?,
                    )?);
                }
                Ok(states)
            })
            .await
            .unwrap();

        // Admission may clear a previous failure before the first reservation.
        let mut started = false;
        let mut seen = Vec::new();
        let mut finished = false;
        for saved in writes {
            let state = saved.podman.get(&f.place).cloned().unwrap_or_default();
            let builder = state.builder_container_id.as_deref();
            let preparer = state.preparer_container_id.as_deref();
            assert_eq!(builder.is_some(), state.build_started_at.is_some());
            assert_eq!(preparer.is_some(), state.prepare_started_at.is_some());
            if state.prepared == published.prepared {
                assert_eq!(state.image, published.image);
                assert!(builder.is_none() && preparer.is_none(), "{state:?}");
                finished = true;
                continue;
            }
            assert!(!finished);
            assert_eq!(state.image, before.image);
            assert_eq!(state.prepared, before.prepared);
            started |= builder.is_some();
            if !started {
                continue;
            }
            let helper = builder
                .xor(preparer)
                .expect("one helper record until publication");
            if canonical(helper).is_ok() {
                seen.push(helper.to_owned());
            }
            let view = builds.place_view("dev", &recipe, &saved, place, None);
            assert_eq!(view.ready, replacing);
            assert!(view.cleanup_pending);
            assert_eq!(
                view.reason.as_deref(),
                Some(if replacing {
                    "Rebuild interrupted. New sessions use the previous image"
                } else {
                    "Build interrupted"
                })
            );
        }
        seen.dedup();
        assert_eq!(seen, helpers[removed..]);
        assert!(finished, "the trace must include publication");
    }
}

/// A launch must join a Rebuild even when the job holds the source guard and
/// the old pair is still fresh. The real preparation stages then show whether
/// a failed replacement preserves that pair and a successful one replaces it.
/// Even a failure removing the last helper must leave the old pair in use.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn launch_joins_rebuild_and_only_success_replaces_the_working_pair() {
    for failure in [Some("prepare-commit"), Some("prepare-remove"), None] {
        let f = Fixture::new().await;
        drop(f.prepare(&Progress::default()).await.unwrap());
        let before = f.recipe_state().await;
        let software = before.image.unwrap();
        let prepared = before.prepared.unwrap();
        assert_eq!(prepared.source_image, software.id);
        assert!(f.commands.image(&software.id).is_some());
        assert!(f.commands.image(&prepared.id).is_some());
        assert!(before.retired_images.is_empty());
        let removed_before = f.commands.state.lock().unwrap().removed_images.len();
        if let Some(phase) = failure {
            f.commands.fail(phase);
        }

        let (recipe, _) = f.store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
        let provider = f.provider.clone();
        let place = f.place;
        let builds = provider.0.builds.clone();
        let events = Arc::new(FleetEvents::new());
        let (release, released) = tokio::sync::oneshot::channel();
        let job = builds
            .start_podman(
                "dev",
                place,
                true,
                builds.import_generation(),
                events.clone(),
                move |view, cancel| async move {
                    let guard = provider.0.builds.lock_podman_use("dev", place).await?;
                    build::enter(&view, &events, "Rebuild holds source selection");
                    released.await?;
                    drop(guard);
                    provider
                        .prepare_images("dev", &recipe, place, view, events, cancel, true)
                        .await
                },
            )
            .unwrap();
        assert!(builds.podman_job("dev", place).is_some());

        let progress = Progress::default();
        let mut launch = std::pin::pin!(f.prepare(&progress));
        tokio::select! {
            result = &mut launch => panic!("launch returned before Rebuild settled: {:?}", result.err()),
            seen = tokio::time::timeout(Duration::from_secs(5), progress.step_seen.notified()) => {
                seen.expect("launch did not report the held Rebuild's progress");
            }
        }
        assert_eq!(
            progress.lines.lock().unwrap().as_slice(),
            &["Rebuild holds source selection"]
        );
        assert!(job.borrow().result.is_none(), "Rebuild is still held");
        release.send(()).unwrap();
        let launched = launch.await;
        let state = f.recipe_state().await;
        let current = state.prepared.unwrap();
        let source = state.image.unwrap();
        assert_eq!(current.source_image, source.id);
        assert!(
            state.retired_images.is_empty(),
            "unused retired images must be cleaned up"
        );

        if let Some(phase) = failure {
            let error = launched
                .err()
                .expect("joined launch must receive the failed Rebuild");
            let outcome = job.borrow().result.clone().unwrap().unwrap_err();
            assert_eq!(error.to_string(), outcome);
            assert_eq!(f.commands.failed().as_deref(), Some(phase));
            assert!(state.preparer_container_id.is_none() && state.prepare_started_at.is_none());
            assert!(f.commands.container_ids().is_empty());
            assert_eq!(source, software);
            assert_eq!(current, prepared);
            assert!(f.commands.image(&software.id).is_some());
            assert!(f.commands.image(&prepared.id).is_some());
            assert_eq!(
                f.commands.state.lock().unwrap().removed_images.len() - removed_before,
                if phase == "prepare-remove" { 3 } else { 2 },
                "all captured layers of the failed replacement must be cleaned up"
            );

            let (recipe, saved) = f.store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
            let view = builds.place_view("dev", &recipe, &saved, Place::PodmanHost(place), None);
            assert!(view.ready);
            assert_eq!(
                view.reason.as_deref(),
                Some(
                    format!("Rebuild failed: {outcome}. New sessions use the previous image.")
                        .as_str()
                )
            );
            let unavailable = builds.place_view(
                "dev",
                &recipe,
                &saved,
                Place::PodmanHost(place),
                Some("the host is unavailable".into()),
            );
            assert_eq!(unavailable.reason.as_deref(), Some(outcome.as_str()));
            // Switching bases leaves both images intact. Their freshness alone
            // no longer warrants promising a fallback to the previous image.
            let changed = crate::environment::recipes::Recipe {
                base: farhelm_proto::recipes::RecipeBase::TensorlakeImage {
                    image: "team-base".into(),
                },
                ..recipe.clone()
            };
            let retained =
                builds.place_view("dev", &changed, &saved, Place::PodmanHost(place), None);
            assert!(retained.ready);
            assert_eq!(retained.reason.as_deref(), Some(outcome.as_str()));
            let runs = f.commands.run_count();
            let retry = f.prepare(&Progress::default()).await.unwrap();
            let PreparedArtifact::Podman(retry) = retry else {
                panic!("expected a Podman artifact");
            };
            assert_eq!(retry.image, prepared);
            assert_eq!(
                f.commands.run_count(),
                runs,
                "a later launch reuses the fresh pair"
            );
        } else {
            let PreparedArtifact::Podman(launched) = launched.unwrap() else {
                panic!("expected a Podman artifact");
            };
            assert_ne!(source.id, software.id);
            assert_ne!(current.id, prepared.id);
            assert_eq!(launched.image, current);
            assert!(state.last_failure.is_none());
            assert!(f.commands.image(&software.id).is_none());
            assert!(f.commands.image(&prepared.id).is_none());
        }
        f.commands.assert_ownership_accounted().await;
    }
}

/// A removed place fails before the container can report any environment
/// values. Keep the remedy for the missing host visible during proxy setup.
#[farhelm_testtrace::test]
async fn proxy_directory_preserves_the_place_failure() {
    let f = Fixture::new().await;
    let missing = i64::MAX;
    assert!(
        f.store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .all(|row| row.id != missing)
    );
    let user = ContainerUser {
        name: "ubuntu".into(),
        uid: 1000,
        home: "/home/ubuntu".into(),
    };
    let error = f
        .provider
        .proxy_directory(missing.into(), "unused", &user)
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "the container host is no longer registered"
    );
}

/// A typo on a custom base should point to the field to fix. A shell
/// diagnostic or a partial reply at the same exit status must keep the
/// step and status instead. A failed Rebuild shows the same reason before
/// the sentence explaining that the previous image still works.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn only_a_silent_login_lookup_exit_two_names_the_missing_user() {
    let f = Fixture::new().await;
    drop(f.prepare(&Progress::default()).await.unwrap());
    let mut edit = crate::environment::recipes::tests_support::save();
    edit.base = RecipeBase::ContainerImage {
        reference: "registry.example/dev:latest".into(),
        user: "mistyped".into(),
    };
    f.store
        .update_tensorlake_recipe("dev".into(), edit)
        .await
        .unwrap()
        .unwrap();
    let place = Place::PodmanHost(f.place);
    let mut noisy = output(2, "");
    noisy.stderr = "syntax error".into();
    for (reply, expected) in [
        (
            output(2, ""),
            "The image has no user named 'mistyped'. Container login user must be an account that already exists in the image.",
        ),
        (
            noisy,
            "Checking the base image: container setup failed (exit status 2): syntax error",
        ),
        (
            output(2, "partial"),
            "Checking the base image: container setup failed (exit status 2): no error output",
        ),
        (
            CommandResult {
                code: None,
                signal: Some(15),
                ..output(0, "")
            },
            "Checking the base image: container setup failed (terminated by signal 15): no error output",
        ),
        (
            output(0, "invalid"),
            "Checking the base image: the image returned invalid login coordinates",
        ),
    ] {
        f.commands.state.lock().unwrap().login_reply = Some(Ok(reply));
        f.commands.fail("software-login");
        f.provider
            .rebuild_recipe("dev", place, Arc::new(FleetEvents::new()))
            .await
            .unwrap();
        // Join before yielding to the Rebuild on this single-thread runtime.
        let builds = &f.provider.0.builds;
        assert!(builds.podman_job("dev", f.place).is_some());
        let error = f
            .prepare(&Progress::default())
            .await
            .err()
            .expect("the login lookup must fail");
        assert!(f.commands.state.lock().unwrap().login_reply.is_none());
        assert_eq!(error.to_string(), expected);
        let (recipe, saved) = f.store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
        let view = builds.place_view("dev", &recipe, &saved, place, None);
        assert!(view.ready);
        assert_eq!(
            view.reason.unwrap(),
            format!(
                "Rebuild failed: {}. New sessions use the previous image.",
                expected.trim_end_matches('.')
            )
        );
    }
}

/// A published step must not obscure the remedy for a moved host or a
/// failed SSH login. Cancellation between commands must not blame the
/// preceding command either. Check the actual failure saved for Settings.
#[farhelm_testtrace::test]
async fn cancellation_and_host_refusals_keep_their_own_words_after_a_step() {
    use crate::environment::podman_probe::{interrupted_login, ssh_place_unverified};
    use std::sync::atomic::{AtomicBool, Ordering};

    let f = Fixture::new().await;
    let (_, route, _) = f.provider.place(f.place).await.unwrap();
    let BaseRoute::Ssh { name, .. } = &route else {
        panic!("the fixture needs an SSH place");
    };
    // Use the same typed startup failure the capture layer returns when
    // the login shell exits before running the command.
    let startup = interrupted_login()
        .run_bounded(&route, &["true".into()], COMMAND, None)
        .await
        .err()
        .expect("the greeting must prevent a command result");
    assert!(startup.is::<PlaceStartupFailure>());
    let recipe = f
        .store
        .tensorlake_recipe_spec("dev")
        .await
        .unwrap()
        .unwrap();
    for refusal in [
        Some(anyhow::Error::msg(ssh_place_unverified())),
        Some(crate::transport::SessionLimitRefusal::at(name).into()),
        Some(startup),
        None,
    ] {
        let (progress, view) = watch::channel(PodmanProgress::default());
        let cancel = Arc::new(AtomicBool::new(false));
        let events = Arc::new(FleetEvents::new());
        let expected = if let Some(error) = refusal {
            let message = error.to_string();
            f.commands.state.lock().unwrap().login_reply = Some(Err(error));
            f.commands.fail("software-login");
            message
        } else {
            // Request cancellation synchronously at publication. The job
            // sees it at its next check, after the login and readiness work.
            let step = view.clone();
            let flag = cancel.clone();
            events.observe_bumps(move || {
                if step.borrow().line == "Checking the base image" {
                    flag.store(true, Ordering::SeqCst);
                }
            });
            "container image work was cancelled for recipe deletion".to_owned()
        };
        let error = tokio::time::timeout(
            Duration::from_secs(10),
            f.provider
                .prepare_images("dev", &recipe, f.place, progress, events, cancel, false),
        )
        .await
        .expect("image work did not settle")
        .unwrap_err();
        assert_eq!(view.borrow().line, "Checking the base image");
        assert_eq!(error.to_string(), expected);
        assert_eq!(f.recipe_state().await.last_failure, Some(expected));
    }
}

/// SSH can drop after the place proof. Keep the status with the stage
/// that lost its reply, even if the helper's fate is still uncertain.
#[farhelm_testtrace::test]
async fn a_dropped_ssh_connection_keeps_the_failed_build_step() {
    let f = Fixture::new().await;
    f.commands
        .absent_run("prepare-run", AbsentRun::SshDisconnected);
    let error = f
        .prepare(&Progress::default())
        .await
        .err()
        .expect("the helper start lost its reply");
    assert_eq!(f.commands.failed().as_deref(), Some("prepare-run"));
    let reason = f.recipe_state().await.last_failure.unwrap();
    assert_eq!(reason, error.to_string());
    assert!(
        reason.starts_with(
            "Preparing Farhelm's installation: the container could not start (exit status 255)"
        ),
        "{reason}"
    );
}

/// A long package log can crowd the step and status out of the saved Rebuild
/// reason. Both Settings and a launch waiting for this job need the status
/// and the last line that explains the refusal.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn rebuild_keeps_the_status_and_escaped_log_tail() {
    let f = Fixture::new().await;
    f.commands.fail("packages");
    let place = Place::PodmanHost(f.place);
    f.provider
        .rebuild_recipe("dev", place, Arc::new(FleetEvents::new()))
        .await
        .unwrap();
    // On this runtime the newly spawned job cannot finish before we join it.
    let builds = &f.provider.0.builds;
    assert!(builds.podman_job("dev", f.place).is_some());
    let error = f
        .prepare(&Progress::default())
        .await
        .err()
        .expect("the launch joins the failed Rebuild");
    assert_eq!(f.commands.failed().as_deref(), Some("packages"));
    let (recipe, saved) = f.store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
    let reason = builds
        .place_view("dev", &recipe, &saved, place, None)
        .reason
        .unwrap();
    assert_eq!(saved.podman[&f.place].last_failure.as_ref(), Some(&reason));
    assert_eq!(reason, error.to_string());
    assert!(
        reason.starts_with("Installing recipe packages: container setup failed (exit status 23): "),
        "{reason}"
    );
    assert!(reason.ends_with(r"injected packages\u{7}"), "{reason}");
}

/// Every named mutator can fail after a helper exists. Real failure cleanup
/// must remove those helpers and retain all committed layers in durable state.
/// Run failures deliberately leave a created helper, proving recovery by name.
/// The saved step should identify what failed, including the work between
/// the last agent installation and publication of each image.
/// A manager read stays private. Even a long import timeout must keep the
/// masked cause and final retry without retaining the whole escaped log.
#[farhelm_testtrace::test]
async fn cold_provider_command_failures_cleanup_each_reachable_phase() {
    for &phase in COMMAND_PHASES {
        let f = Fixture::new().await;
        f.commands.fail(phase);
        let result = f.prepare(&Progress::default()).await;
        assert!(
            result.is_err(),
            "injected phase {phase} unexpectedly succeeded"
        );
        assert_eq!(
            f.commands.failed().as_deref(),
            Some(phase),
            "the requested boundary must be reached"
        );
        let error = result.err().unwrap().to_string();
        let step = match phase {
            "pull-base" | "bootstrap-run" | "bootstrap" | "bootstrap-stop" | "bootstrap-commit"
            | "software-run" => "Preparing the recipe's base image",
            "software-login" | "readiness" => "Checking the base image",
            "packages" => "Installing recipe packages",
            "claude" => "Installing Claude Code",
            "codex" => "Installing Codex",
            "software-finalize"
            | "software-proxy-read"
            | "software-proxy-scrub"
            | "software-stop"
            | "software-commit" => "Saving the software image",
            "prepare-run" | "prepare-login" | "prepare-proxy-write" => {
                "Preparing Farhelm's installation"
            }
            "prepare-proxy-read" | "prepare-proxy-scrub" | "prepare-stop" | "prepare-commit" => {
                "Saving the prepared image"
            }
            _ => panic!("missing step expectation for {phase}"),
        };
        assert!(error.starts_with(&format!("{step}: ")), "{phase}: {error}");
        if phase == "pull-base" {
            assert!(
                error.contains(
                    "downloading the base image failed (exit status 125): injected pull-base"
                ),
                "{error}"
            );
        }
        if phase == "prepare-proxy-write" {
            assert!(
                error.contains(
                    "import timed out using https://[proxy setting hidden]@proxy.example"
                ),
                "{error}"
            );
            assert!(!error.contains("private-proxy-marker"));
            assert!(error.ends_with(r"last retry\u{7}"), "{error}");
            assert!(error.chars().count() <= 2257, "{error}");
        } else if phase.ends_with("-proxy-read") {
            // Even the status is private for a manager environment read.
            assert_eq!(
                error,
                format!("{step}: could not read the systemd user manager environment")
            );
        }
        assert!(
            f.commands.container_ids().is_empty(),
            "{phase}: helper cleanup left a resource"
        );
        if phase != "pull-base" {
            assert!(
                !f.commands.removed_containers().is_empty(),
                "{phase}: an observed helper must actually be removed"
            );
        }
        let state = f.recipe_state().await;
        assert!(
            state.builder_container_id.is_none()
                && state.preparer_container_id.is_none()
                && state.build_started_at.is_none()
                && state.prepare_started_at.is_none(),
            "{phase}: {state:?}"
        );
        assert_eq!(
            state.last_failure.as_deref(),
            Some(error.as_str()),
            "{phase}"
        );
        assert!(
            state.retired_images.iter().all(|id| image_id(id).is_ok()),
            "{phase}: a definite command refusal cannot leave an unresolved absent commit tag"
        );
        f.commands.assert_ownership_accounted().await;
    }
}

/// Image helpers must never write the boot proxy file: a capture would keep
/// it, and every container created from the image would boot with the build
/// host's proxies, a proxy password included, until its own create replaced
/// them. Both captures scrub the file after the helper's last script step and
/// before it is stopped for capture, so no later script can bring it back.
#[farhelm_testtrace::test]
async fn image_builds_write_no_boot_proxy_file_and_scrub_before_each_capture() {
    let f = Fixture::new().await;
    drop(f.prepare(&Progress::default()).await.unwrap());
    for helper in [2, 3] {
        assert!(
            !f.backend_reached(helper, "write-proxy"),
            "image helper {helper} wrote a boot proxy file"
        );
    }
    let phases = f.commands.phases();
    let at = |name: &str| {
        phases
            .iter()
            .position(|phase| phase == name)
            .unwrap_or_else(|| panic!("missing phase {name}: {phases:?}"))
    };
    assert!(at("software-finalize") < at("software-proxy-scrub"));
    assert!(at("software-proxy-scrub") < at("software-stop"));
    assert!(at("prepare-proxy-write") < at("prepare-proxy-scrub"));
    assert!(at("prepare-proxy-scrub") < at("prepare-stop"));
    let state = f.recipe_state().await;
    for image in [state.image.unwrap().id, state.prepared.unwrap().id] {
        assert!(!f.commands.image(&image).unwrap().boot_proxy, "{image}");
    }
}

/// Earlier releases wrote the boot proxy file while building the software
/// image, and a launch prepares a new image on that same software image
/// without rebuilding it. The preparer's scrub is what keeps the old file,
/// and the build host's proxies in it, out of the image sessions start from.
#[farhelm_testtrace::test]
async fn a_prepared_image_built_on_an_older_software_image_drops_its_boot_proxy_file() {
    let f = Fixture::new().await;
    drop(f.prepare(&Progress::default()).await.unwrap());
    let before = f.recipe_state().await;
    let software = before.image.unwrap().id;
    let old = before.prepared.unwrap().id;
    f.commands.plant_boot_proxy(&software);
    // Losing the prepared image sends the next launch back to preparation on
    // the recorded software image, which it reuses as it stands.
    {
        let mut state = f.commands.state.lock().unwrap();
        state.images.remove(&old);
        state.image_tags.retain(|_, id| id != &old);
    }
    let runs = f.commands.run_count();
    drop(f.prepare(&Progress::default()).await.unwrap());
    assert_eq!(
        f.commands.run_count(),
        runs + 1,
        "only a preparer ran; the software image was reused"
    );
    assert!(
        f.commands
            .phases()
            .iter()
            .any(|phase| phase == "prepare-inherited-boot-proxy"),
        "premise: the preparer started with the old file"
    );
    let after = f.recipe_state().await;
    assert_eq!(after.image.unwrap().id, software);
    let prepared = after.prepared.unwrap().id;
    assert_ne!(prepared, old);
    assert!(
        !f.commands.image(&prepared).unwrap().boot_proxy,
        "the prepared image kept the build host's boot proxy file"
    );
}

/// A scrub that fails leaves the file in the helper, so saving the image then
/// would publish it. The capture is refused instead: the helper is never
/// stopped for its commit, and no image is recorded for sessions to use.
#[farhelm_testtrace::test]
async fn a_failed_boot_proxy_scrub_refuses_the_capture() {
    for stage in ["software", "prepare"] {
        let f = Fixture::new().await;
        let scrub = format!("{stage}-proxy-scrub");
        f.commands.fail(&scrub);
        assert!(f.prepare(&Progress::default()).await.is_err(), "{stage}");
        assert_eq!(f.commands.failed(), Some(scrub));
        let phases = f.commands.phases();
        for later in [format!("{stage}-stop"), format!("{stage}-commit")] {
            assert!(
                !phases.contains(&later),
                "{stage}: {later} after a failed scrub"
            );
        }
        let state = f.recipe_state().await;
        assert!(state.prepared.is_none(), "{stage}");
        if stage == "software" {
            assert!(state.image.is_none());
        }
        f.commands.assert_ownership_accounted().await;
    }
}

/// A session created after the place's proxies changed boots with only the
/// new values. It starts from the state an upgrade leaves: a software image
/// an earlier release captured with the boot file, and a prepared image made
/// on it after the upgrade, which the preparer's scrub must have cleaned, or
/// the session would boot with the build host's file. Its own setup installs
/// the boot file and imports the manager from the current map, in which one
/// build-time key is gone and another is now set to empty. The
/// boot file is rendered from that same map (`proxy_file`, whose absent and
/// empty keys `proxy_writers_preserve_literal_values_and_omit_absent_names`
/// pins), so the import's exports stand for both.
#[farhelm_testtrace::test]
async fn a_new_session_boots_with_only_the_current_proxies() {
    let f = Fixture::new().await;
    drop(f.prepare(&Progress::default()).await.unwrap());
    let before = f.recipe_state().await;
    let old = before.prepared.unwrap().id;
    f.commands.plant_boot_proxy(&before.image.unwrap().id);
    {
        let mut state = f.commands.state.lock().unwrap();
        state.images.remove(&old);
        state.image_tags.retain(|_, id| id != &old);
    }
    let artifact = f.prepare(&Progress::default()).await.unwrap();
    assert!(
        f.commands
            .phases()
            .iter()
            .any(|phase| phase == "prepare-inherited-boot-proxy"),
        "premise: the new prepared image was made on a software image with the file"
    );
    // Built with the fixture's default place proxies: https_proxy holds the
    // secret and HTTP_PROXY is empty. Now https_proxy is gone and no_proxy,
    // absent at build time, is set to empty.
    assert!(
        f.commands
            .state
            .lock()
            .unwrap()
            .inputs
            .iter()
            .any(|(_, input)| String::from_utf8_lossy(input).contains("private-proxy-marker")),
        "premise: the images were built with the old proxies"
    );
    let current = BTreeMap::from([("no_proxy".to_string(), String::new())]);
    let provider = provider_with_proxy(&f, current).await;
    let host = f
        .store
        .register_pending_session_container(
            "farhelm-sess-current".into(),
            "dev".into(),
            f.place,
            None,
        )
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
    let events_before = f.backend_events().len();
    let inputs_before = f.commands.state.lock().unwrap().inputs.len();
    provider
        .create(
            &row.environment_binding().unwrap(),
            Some(artifact),
            &Progress::default(),
        )
        .await
        .unwrap();
    assert!(
        !f.commands
            .phases()
            .iter()
            .any(|phase| phase == "session-inherited-boot-proxy"),
        "the session's image carried a build-time boot proxy file"
    );
    assert_eq!(
        &f.backend_events()[events_before..],
        &["write-proxy", "restart-supervisor"]
    );
    let state = f.commands.state.lock().unwrap();
    let import = state.inputs[inputs_before..]
        .iter()
        .map(|(_, bytes)| std::str::from_utf8(bytes).unwrap())
        .find(|input| input.contains("systemctl --user import-environment"))
        .expect("the session's setup imports the current proxies");
    assert!(import.contains("export 'no_proxy='\n"), "{import}");
    assert!(import.contains("systemctl --user import-environment 'no_proxy' || exit 1"));
    for stale in [
        "export 'https_proxy",
        "export 'HTTP_PROXY",
        "private-proxy-marker",
    ] {
        assert!(!import.contains(stale), "{stale} survived: {import}");
    }
}

/// Logind and ordinary installer actions run through the selected existing
/// backend. Their failure must propagate before prepared publication, then use
/// the same Podman helper cleanup as script failures. Both helpers prepare
/// a user manager, so the step must identify which one failed.
#[farhelm_testtrace::test]
async fn cold_provider_backend_and_common_installer_failures_cleanup_before_publication() {
    for &(container, event) in BACKEND_PHASES {
        let f = Fixture::new().await;
        f.fail_backend(container, event);
        let result = f.prepare(&Progress::default()).await;
        assert!(
            result.is_err(),
            "backend {container}/{event} unexpectedly succeeded"
        );
        assert!(
            f.backend_reached(container, event),
            "the intended canonical helper/backend boundary never ran"
        );
        let step = match container {
            2 => "Checking the base image",
            3 => "Preparing Farhelm's installation",
            _ => panic!("unexpected backend target {container}"),
        };
        let error = result.err().unwrap().to_string();
        assert!(
            error.starts_with(&format!("{step}: ")),
            "{container}/{event}: {error}"
        );
        assert!(f.commands.container_ids().is_empty(), "{container}/{event}");
        assert!(
            f.recipe_state().await.prepared.is_none(),
            "no failed installer can certify a checkpoint"
        );
        f.commands.assert_ownership_accounted().await;
    }
}

/// Failed cleanup is an explicit retained owner, never a fake success. A later
/// real guarded cleanup retries that canonical helper and removes ownership
/// only after both the helper and owned images are confirmed absent.
/// The launch and the stored failure must explain the original package
/// failure as well as both cleanup failures.
#[farhelm_testtrace::test]
async fn cleanup_failure_keeps_canonical_helper_and_explicit_recipe_retry_finishes() {
    let f = Fixture::new().await;
    f.commands.fail("packages");
    f.commands.fail_cleanup();
    let error = f
        .prepare(&Progress::default())
        .await
        .err()
        .expect("packages must fail");
    assert_eq!(f.commands.failed().as_deref(), Some("packages"));
    let saved = f.recipe_state().await;
    let helper = saved
        .builder_container_id
        .clone()
        .expect("unconfirmed helper retained");
    assert_eq!(helper.len(), 64, "canonical observation survives failed rm");
    assert!(f.commands.container_ids().contains(&helper));
    let reason = saved.last_failure.unwrap();
    assert_eq!(reason, error.to_string());
    assert!(
        reason.starts_with("Installing recipe packages: "),
        "{reason}"
    );
    assert!(reason.contains("exit status 23"), "{reason}");
    assert!(reason.contains(r"injected packages\u{7}"), "{reason}");
    assert!(
        reason.contains("exit status 125): injected cleanup-refused"),
        "{reason}"
    );
    assert!(
        reason.contains("exit status 125): injected image-absence-unanswered"),
        "{reason}"
    );
    f.commands.state.lock().unwrap().cleanup_fails = false;
    f.clean_recipe().await.unwrap();
    assert!(f.commands.container_ids().is_empty());
    assert!(!f.recipe_state().await.needs_cleanup());
}

/// A refused commit followed by an unanswered lookup leaves the image
/// tag pending. Even another lookup failure during cleanup must leave
/// the original refusal and its immediate check in the saved reason.
#[farhelm_testtrace::test]
async fn failed_capture_and_absence_check_keep_both_diagnostics() {
    let f = Fixture::new().await;
    f.commands.fail("bootstrap-commit");
    f.commands.fail_cleanup();
    let error = f
        .prepare(&Progress::default())
        .await
        .err()
        .expect("commit must fail");
    assert_eq!(f.commands.failed().as_deref(), Some("bootstrap-commit"));
    let saved = f.recipe_state().await;
    assert!(
        saved
            .retired_images
            .iter()
            .any(|tag| tag.starts_with("localhost/farhelm-"))
    );
    let reason = saved.last_failure.unwrap();
    assert_eq!(reason, error.to_string());
    let (primary, _) = reason.split_once("image helper cleanup").unwrap();
    assert!(
        primary.contains("exit status 125): injected bootstrap-commit"),
        "{reason}"
    );
    assert!(
        primary.contains("exit status 125): injected image-absence-unanswered"),
        "{reason}"
    );
}

/// Commit can create an owned layer before its reply is lost or unusable.
/// A pre-send durable tag must keep that layer reachable after helper cleanup,
/// and ordinary guarded recipe cleanup must finish it without deleting a base.
#[farhelm_testtrace::test]
async fn lost_or_invalid_commit_reply_retains_tag_ownership_until_confirmed_cleanup() {
    for phase in ["bootstrap-commit", "software-commit", "prepare-commit"] {
        for invalid_reply in [false, true] {
            let f = Fixture::new().await;
            {
                let mut state = f.commands.state.lock().unwrap();
                state.lost_commit = Some(phase.into());
                state.invalid_commit_reply = invalid_reply;
            }
            assert!(
                f.prepare(&Progress::default()).await.is_err(),
                "{phase}/{invalid_reply}"
            );
            assert!(f.commands.phases().iter().any(|seen| seen == phase));
            assert!(
                f.commands.container_ids().is_empty(),
                "helper cleanup must still finish"
            );
            f.commands.assert_ownership_accounted().await;
            let unremoved = f
                .commands
                .state
                .lock()
                .unwrap()
                .images
                .values()
                .any(|image| image.owned);
            assert!(
                !unremoved || f.recipe_state().await.needs_cleanup(),
                "a remaining committed layer must retain ownership; confirmed cleanup may already have removed it"
            );
            f.clean_recipe().await.unwrap();
            assert!(!f.recipe_state().await.needs_cleanup());
            assert!(
                !f.commands
                    .state
                    .lock()
                    .unwrap()
                    .images
                    .values()
                    .any(|image| image.owned)
            );
            assert!(
                f.commands.image(UBUNTU).is_some(),
                "registry base survives every failure retry"
            );
        }
    }
}

/// A real successful cold build must keep proxies out of every command layer,
/// including the SSH wrapper and the bootstrap. The command model receives the
/// exact private input separately, so redacting only a display cannot pass.
#[farhelm_testtrace::test]
async fn cold_build_sends_exact_proxy_values_only_as_private_input() {
    let f = Fixture::new().await;
    let artifact = f.prepare(&Progress::default()).await.unwrap();
    assert!(f.recipe_state().await.prepared.is_some());
    assert!(
        f.commands.container_ids().is_empty(),
        "success cleans all helpers"
    );
    drop(artifact);
    let directory = tempfile::tempdir().unwrap();
    let (calls, inputs) = {
        let state = f.commands.state.lock().unwrap();
        (state.calls.clone(), state.inputs.clone())
    };
    assert!(
        !inputs.is_empty(),
        "the real provider must use the input seam"
    );
    // The expected script is independent of the code that serializes it.
    // It preserves the empty value, embedded quote, backslash and newline.
    let exports = r#"unset http_proxy https_proxy ftp_proxy all_proxy no_proxy HTTP_PROXY HTTPS_PROXY FTP_PROXY ALL_PROXY NO_PROXY
export 'HTTP_PROXY='
export 'https_proxy=https://u:private-proxy-marker a'\''$x\"@proxy.example/
line'
"#;
    let routes = [
        BaseRoute::Local,
        BaseRoute::Ssh {
            destination: "place.example".into(),
            access: crate::ssh::SshAccessKind::UserConfig,
            name: crate::access::PlaceName::new("place.example"),
        },
    ];
    for argv in &calls {
        for route in &routes {
            let process = crate::environment::podman_probe::lowered_command_for_test(
                directory.path(),
                route,
                argv,
            )
            .await
            .unwrap();
            assert!(
                !process
                    .program
                    .to_string_lossy()
                    .contains("private-proxy-marker")
            );
            assert!(
                process
                    .args
                    .iter()
                    .all(|arg| !arg.contains("private-proxy-marker")),
                "a lowerer leaked a proxy value"
            );
        }
    }
    let mut bootstrap = false;
    let mut imported = false;
    for (argv, input) in &inputs {
        assert_eq!(argv.last().map(String::as_str), Some(PRIVATE_SCRIPT));
        let input = std::str::from_utf8(input).unwrap();
        assert!(
            input.starts_with(exports),
            "exports must preserve the exact observed values"
        );
        assert!(!input.contains("systemctl --user set-environment "));
        if input.contains("farhelm-base.log") {
            bootstrap = true;
            assert_eq!(
                input.matches("private-proxy-marker").count(),
                1,
                "bootstrap must inherit once"
            );
        }
        if let Some(import) = input
            .lines()
            .find(|line| line.starts_with("systemctl --user import-environment "))
        {
            imported = true;
            assert_eq!(
                import,
                format!(
                    "systemctl --user import-environment {} {} || exit 1",
                    crate::ssh::shell_quote("HTTP_PROXY"),
                    crate::ssh::shell_quote("https_proxy")
                )
            );
        }
    }
    assert!(
        bootstrap && imported,
        "both bootstrap and the running manager need inheritance"
    );
}

/// Actual prepared artifacts establish the ordinary installer premise before
/// testing create settlement. Delete is immediate only after an own completed
/// refusal and confirmed absence; all ambiguous outcomes retain the safeguard.
/// The launch reports the run and inspection failures together when the
/// inspection leaves ownership unsettled.
#[farhelm_testtrace::test]
async fn absent_session_create_settles_only_a_completed_confirmed_refusal() {
    for outcome in [
        AbsentRun::Refused,
        AbsentRun::SshDisconnected,
        AbsentRun::Signalled,
        AbsentRun::LostReply,
        AbsentRun::InvalidReply,
        AbsentRun::AbsenceUnanswered,
    ] {
        let f = Fixture::new().await;
        let artifact = f.prepare(&Progress::default()).await.unwrap();
        assert!(f.recipe_state().await.prepared.is_some());
        let host = f
            .store
            .register_pending_session_container(
                "farhelm-sess-refusal".into(),
                "dev".into(),
                f.place,
                None,
            )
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
        assert!(row.podman.as_ref().unwrap().pending_create_at.is_none());
        f.commands.absent_run("session-run", outcome);
        let error = f
            .provider
            .create(
                &row.environment_binding().unwrap(),
                Some(artifact),
                &Progress::default(),
            )
            .await
            .err()
            .expect("an absent container cannot launch");
        if matches!(outcome, AbsentRun::AbsenceUnanswered) {
            let reason = format!("{error:#}");
            assert!(reason.contains("exit status 23"), "{reason}");
            assert!(reason.contains("injected session-run"), "{reason}");
            assert!(
                reason.contains("exit status 125): injected absence-unanswered"),
                "{reason}"
            );
            assert!(!error.is::<CreateRefused>());
        }
        assert_eq!(
            f.commands.failed().as_deref(),
            Some("session-run"),
            "the real run boundary must be reached"
        );
        assert!(
            f.commands.session_ids().is_empty(),
            "all outcomes deliberately leave Podman absent"
        );
        let row = f
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        let settled = matches!(outcome, AbsentRun::Refused);
        assert_eq!(
            row.podman.as_ref().unwrap().pending_create_at.is_none(),
            settled,
            "{outcome:?}"
        );
        let deletion = f
            .provider
            .destroy(&row.environment_binding().unwrap())
            .await;
        assert_eq!(
            deletion.is_ok(),
            settled,
            "{outcome:?}: immediate Delete must follow settlement, not absence alone"
        );
    }
}

/// Every helper role uses the same outcome distinction as session creation.
/// A refused absent run must permit an immediate real rebuild, while a lost
/// outcome still blocks it even though the scripted engine currently has no
/// such helper. Time is never advanced to make the assertion pass.
/// A second failed lookup at cleanup must leave the first lookup's
/// diagnosis alongside the run's refusal.
#[farhelm_testtrace::test]
async fn absent_helper_create_allows_immediate_rebuild_only_after_definite_refusal() {
    for phase in ["bootstrap-run", "software-run", "prepare-run"] {
        for outcome in [
            AbsentRun::Refused,
            AbsentRun::SshDisconnected,
            AbsentRun::Signalled,
            AbsentRun::LostReply,
            AbsentRun::InvalidReply,
            AbsentRun::AbsenceUnanswered,
        ] {
            let f = Fixture::new().await;
            f.commands.absent_run(phase, outcome);
            assert!(
                f.prepare(&Progress::default()).await.is_err(),
                "{phase}/{outcome:?}"
            );
            assert_eq!(f.commands.failed().as_deref(), Some(phase));
            assert!(
                f.commands.container_ids().is_empty(),
                "the configured outcome never creates a helper"
            );
            let saved = f.recipe_state().await;
            if matches!(outcome, AbsentRun::AbsenceUnanswered) {
                let reason = saved.last_failure.as_deref().unwrap();
                let (primary, _) = reason.split_once("image helper cleanup").unwrap();
                assert!(primary.contains("exit status 23"), "{reason}");
                assert!(primary.contains(&format!("injected {phase}")), "{reason}");
                assert!(
                    primary.contains("exit status 125): injected absence-unanswered"),
                    "{reason}"
                );
            }
            let settled = matches!(outcome, AbsentRun::Refused);
            let pending = if phase == "prepare-run" {
                &saved.preparer_container_id
            } else {
                &saved.builder_container_id
            };
            assert_eq!(pending.is_none(), settled, "{phase}/{outcome:?}: {saved:?}");
            // Restore the observer, not the command outcome. An absent lookup
            // after capture loss must still not authorize another run.
            f.commands.state.lock().unwrap().fail_absence = false;
            let runs = f.commands.run_count();
            let retry = f.prepare(&Progress::default()).await;
            assert_eq!(retry.is_ok(), settled, "{phase}/{outcome:?}");
            if settled {
                assert!(
                    f.commands.run_count() > runs,
                    "an actual rebuild must have run"
                );
                assert!(f.recipe_state().await.prepared.is_some());
                assert!(f.commands.container_ids().is_empty());
            } else {
                assert_eq!(
                    f.commands.run_count(),
                    runs,
                    "an unresolved create cannot send a second run"
                );
            }
            drop(retry);
        }
    }
}

/// A failed admitted build can leave a diagnostic without remote resources.
/// Removing that host must still allow the ordinary recipe Delete route.
#[farhelm_testtrace::test]
async fn recipe_delete_drops_failure_only_state_for_a_removed_host() {
    use axum::extract::{Path, Query, State};
    use axum::http::{StatusCode, Uri};

    let f = Fixture::new().await;
    f.commands.fail("pull-base");
    assert!(f.prepare(&Progress::default()).await.is_err());
    assert_eq!(f.commands.failed().as_deref(), Some("pull-base"));
    let saved = f.recipe_state().await;
    assert!(saved.last_failure.is_some() && !saved.needs_cleanup());
    f.store.remove_ssh_host(f.place).await.unwrap();
    assert!(
        f.store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .all(|row| row.id != f.place)
    );
    assert_eq!(f.recipe_state().await.last_failure, saved.last_failure);
    let calls = f.commands.state.lock().unwrap().calls.len();
    let response = crate::environment::recipes::delete_recipe(
        State(f.state()),
        Path("dev".into()),
        Query::try_from_uri(&Uri::from_static("/api/tensorlake/recipes/dev")).unwrap(),
        axum::body::Bytes::new(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        f.store
            .tensorlake_recipe_row("dev")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        f.commands.state.lock().unwrap().calls.len(),
        calls,
        "no engine cleanup is required"
    );
}

/// Exercise the provider's own refusal, before the route combines it
/// with any unfinished Tensorlake cleanup.
async fn clean_recipe_images(f: &Fixture, name: &str) -> anyhow::Result<()> {
    let builds = &f.provider.0.builds;
    let guard = builds
        .begin_delete(name, builds.import_generation(), f.harness.manager.events())
        .unwrap();
    f.provider.clean_images(name, &guard).await
}

/// Both images can be ancestors of one container. A rename between
/// queries must not count it twice or use up another slot in the list.
/// A container with no name still gets a slot, under its full ID.
#[farhelm_testtrace::test]
async fn recipe_delete_names_blocking_containers_once() {
    let f = Fixture::new().await;
    drop(f.prepare(&Progress::default()).await.unwrap());
    assert!(
        f.store
            .update_alias(f.place, Some("Workshop"))
            .await
            .unwrap()
    );
    let before = f.recipe_state().await;
    let images = [before.image.unwrap().id, before.prepared.unwrap().id];
    assert_ne!(images[0], images[1]);
    let [first, second] = images.each_ref().map(|id| f.commands.image(id).unwrap().id);
    let unnamed = "b".repeat(64);
    let shared = "a".repeat(64);
    f.commands.state.lock().unwrap().ancestor_listings = HashMap::from([
        (first, format!("{shared} worker\n{unnamed} \n")),
        (
            second,
            format!(
                "{shared} renamed\n{:064x} db\n{:064x} web\n{:064x} cache\n{:064x} sixth\n{:064x} seventh\n",
                3, 4, 5, 6, 7
            ),
        ),
    ]);
    let reason = clean_recipe_images(&f, "dev")
        .await
        .unwrap_err()
        .to_string();
    assert!(reason.starts_with("container host Workshop: "), "{reason}");
    let users = format!("worker, {unnamed}, db, web, cache and 2 more");
    assert!(reason.contains(&users), "{reason}");
    assert!(!reason.contains("renamed"), "{reason}");
    assert!(!reason.contains("place.example"), "{reason}");
    assert!(
        !reason.contains("sixth") && !reason.contains("seventh"),
        "{reason}"
    );
    assert_eq!(f.recipe_state().await.retired_images, images);
}

/// A stale ownership record still requires cleanup. No host number
/// can help the user find an entry that no longer exists.
#[farhelm_testtrace::test]
async fn recipe_delete_reports_a_removed_container_host() {
    let f = Fixture::new().await;
    let place = f.place;
    f.store.remove_ssh_host(place).await.unwrap();
    assert!(
        f.store
            .list_hosts()
            .await
            .unwrap()
            .iter()
            .all(|row| row.id != place)
    );
    f.store
        .update_tensorlake_recipe_state("dev", move |_, state| {
            state
                .podman
                .entry(place)
                .or_default()
                .retired_images
                .push("a".repeat(64));
        })
        .await
        .unwrap()
        .unwrap();
    assert!(f.recipe_state().await.needs_cleanup());
    let reason = clean_recipe_images(&f, "dev")
        .await
        .unwrap_err()
        .to_string();
    assert!(reason.starts_with("a removed container host: "), "{reason}");
    assert!(f.recipe_state().await.needs_cleanup());
}

/// Failure reporting must preserve Podman's reason if the registry
/// becomes unreadable. A later cleanup with only a diagnostic to drop
/// has no need for a route or host name and must still succeed.
#[farhelm_testtrace::test]
async fn recipe_cleanup_survives_an_unreadable_host_list() {
    let f = Fixture::new().await;
    let other = f
        .store
        .add_ssh_host("other.example", None, None)
        .await
        .unwrap();
    f.provider
        .edit("dev", f.place, |state| {
            state.retired_images.push("a".repeat(64))
        })
        .await
        .unwrap();
    {
        let mut model = f.commands.state.lock().unwrap();
        model.fail_image_absence = true;
        model.corrupt_on_image_lookup = Some(other);
    }
    let reason = clean_recipe_images(&f, "dev")
        .await
        .unwrap_err()
        .to_string();
    assert!(reason.starts_with("a container host: "), "{reason}");
    assert!(reason.contains("image-absence-unanswered"), "{reason}");
    assert!(f.recipe_state().await.needs_cleanup());

    // A separate recipe keeps the failed cleanup's ownership intact.
    crate::environment::recipes::tests_support::create(&f.store, "other").await;
    let place = f.place;
    f.store
        .update_tensorlake_recipe_state("other", move |_, state| {
            state.podman.entry(place).or_default().last_failure = Some("old failure".into());
        })
        .await
        .unwrap()
        .unwrap();
    let saved = f
        .store
        .tensorlake_recipe_state("other")
        .await
        .unwrap()
        .unwrap();
    assert!(!saved.podman[&place].needs_cleanup());
    assert!(f.store.list_hosts().await.is_err());
    clean_recipe_images(&f, "other").await.unwrap();
    assert!(
        f.store
            .tensorlake_recipe_state("other")
            .await
            .unwrap()
            .unwrap()
            .podman
            .is_empty()
    );
}

/// The first refusal (no account key) must not hide a second failed
/// cleanup or expose the address behind its alias. An absent capture
/// still needs consent on retry. Once confirmed,
/// that cleanup must succeed independently of the missing account key. While the
/// container host fails, the choice to forget the snapshot changes nothing.
#[farhelm_testtrace::test]
async fn recipe_delete_names_each_failed_provider() {
    use axum::extract::{Path, Query, State};
    use axum::http::{StatusCode, Uri};
    use farhelm_proto::http::{RECIPE_CAPTURE_CONFIRMATION_HEADER, TENSORLAKE_FORGET_HEADER};

    let f = Fixture::new().await;
    assert!(
        f.store
            .update_alias(f.place, Some("Workshop"))
            .await
            .unwrap()
    );
    let tag = format!(
        "localhost/farhelm-{}-software:interrupted",
        f.provider.tag().await.unwrap()
    );
    let place = f.place;
    let pending = tag.clone();
    f.store
        .update_tensorlake_recipe_state("dev", move |_, state| {
            state.retired_snapshots.push("old".into());
            state
                .podman
                .entry(place)
                .or_default()
                .retired_images
                .push(pending);
        })
        .await
        .unwrap()
        .unwrap();
    let (_, saved) = f.store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
    assert_eq!(saved.retired_snapshots, ["old"]);
    assert!(
        f.store
            .tensorlake_config()
            .await
            .unwrap()
            .api_key()
            .is_none()
    );
    assert_eq!(
        saved.podman[&place].retired_images,
        std::slice::from_ref(&tag)
    );
    assert!(f.commands.image(&tag).is_none());
    let delete_with = |uri: &'static str, body: &'static str| {
        crate::environment::recipes::delete_recipe(
            State(f.state()),
            Path("dev".into()),
            Query::try_from_uri(&Uri::from_static(uri)).unwrap(),
            axum::body::Bytes::from_static(body.as_bytes()),
        )
    };
    let delete = |uri| delete_with(uri, "");
    const RECIPE: &str = "/api/tensorlake/recipes/dev";
    f.commands.state.lock().unwrap().fail_image_absence = true;
    // The user already agreed to forget the snapshot, but the recipe stays
    // because of the container host, so the snapshot stays recorded too.
    let agreed = r#"{"forget":[{"kind":"snapshot","recipe":"dev","id":"old"}]}"#;
    let reply = delete_with(RECIPE, agreed).await;
    assert_eq!(reply.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!reply.headers().contains_key(TENSORLAKE_FORGET_HEADER));
    let bytes = axum::body::to_bytes(reply.into_body(), 64 * 1024)
        .await
        .unwrap();
    let heading = std::str::from_utf8(&bytes).unwrap().lines().next().unwrap();
    assert!(
        heading.contains("Tensorlake") && heading.contains("Podman"),
        "{heading}"
    );
    let (_, kept) = f.store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
    assert_eq!(kept, saved);

    let reply = delete(RECIPE).await;
    // The container host's failure decides the answer: an offer to forget
    // the Tensorlake snapshot would only lead the user back to it.
    assert_eq!(reply.status(), StatusCode::INTERNAL_SERVER_ERROR);
    for question in [RECIPE_CAPTURE_CONFIRMATION_HEADER, TENSORLAKE_FORGET_HEADER] {
        assert!(!reply.headers().contains_key(question), "{question}");
    }
    let bytes = axum::body::to_bytes(reply.into_body(), 64 * 1024)
        .await
        .unwrap();
    let text = std::str::from_utf8(&bytes).unwrap();
    let heading = text.lines().next().unwrap();
    assert!(
        heading.contains("Tensorlake") && heading.contains("Podman"),
        "{text}"
    );
    assert!(
        text.contains("API key") && text.contains("image-absence-unanswered"),
        "{text}"
    );
    assert!(text.contains("container host Workshop: "), "{text}");
    assert!(!text.contains("place.example"), "{text}");
    assert!(!text.contains(&format!("container host {place}")), "{text}");
    assert_eq!(
        f.store
            .tensorlake_recipe_row("dev")
            .await
            .unwrap()
            .unwrap()
            .1,
        saved
    );

    // The first observed absence coincides with a Tensorlake snapshot that
    // no saved key can confirm. That question comes first, and the saved
    // observation must survive it and ask on retry.
    f.commands.state.lock().unwrap().fail_image_absence = false;
    let offer = delete(RECIPE).await;
    assert_eq!(offer.status(), StatusCode::CONFLICT);
    assert!(offer.headers().contains_key(TENSORLAKE_FORGET_HEADER));
    assert_eq!(f.recipe_state().await.absent_capture, Some(tag));
    let prompt = delete(RECIPE).await;
    assert_eq!(prompt.status(), StatusCode::CONFLICT);
    assert_eq!(
        prompt.headers()[RECIPE_CAPTURE_CONFIRMATION_HEADER],
        "confirmation-required"
    );
    let reply = delete("/api/tensorlake/recipes/dev?forget_missing_captures=true").await;
    assert_eq!(reply.status(), StatusCode::CONFLICT);
    assert!(reply.headers().contains_key(TENSORLAKE_FORGET_HEADER));
    let bytes = axum::body::to_bytes(reply.into_body(), 1024).await.unwrap();
    let offer: farhelm_proto::tensorlake::UnconfirmedCleanup =
        serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        offer.entries,
        [farhelm_proto::tensorlake::RecordedEntry::Snapshot {
            recipe: "dev".into(),
            id: "old".into()
        }]
    );
    let (_, remaining) = f.store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
    assert_eq!(remaining.retired_snapshots, ["old"]);
    assert!(remaining.podman.is_empty());
}

/// Delete can stop after either question. Cancel sends nothing to the helm,
/// so the recipe and the provider's copies must already be intact at each
/// reply. Starting over after Cancel also exercises the other question order.
#[farhelm_testtrace::test]
async fn recipe_delete_keeps_current_snapshots_until_both_questions_are_answered() {
    for cancel_first_offer in [false, true] {
        check_mixed_recipe_delete(cancel_first_offer).await;
    }
}

/// Give the two providers the same recipe. Recording the complete pair
/// lets the test detect a lost link to its source or a lost key fingerprint
/// even when both snapshot IDs survive.
async fn seed_mixed_recipe(
    store: &HelmStore,
    place: HostId,
    pending: String,
    model: &mut crate::tensorlake::e2e::FakeModel,
) {
    use crate::environment::recipes::{now_secs, tests_support};
    use crate::tensorlake::{
        accounts::save_key,
        build::BuiltSnapshot,
        prepared::{PreparedInstallFacts, PreparedSnapshot},
        reach::fingerprint_of,
    };

    save_key(store, Some("current")).await;
    tests_support::create(store, "dev").await;
    let built = model.plant_snapshot("builder");
    let installed = model.plant_snapshot("preparer");
    let obsolete = model.plant_snapshot("old-builder");
    store
        .update_tensorlake_recipe_state("dev", move |recipe, state| {
            let version = farhelm_proto::BUILD_VERSION.to_string();
            state.snapshot = Some(BuiltSnapshot {
                id: built.clone(),
                built_at: now_secs(),
                base: recipe.base.clone(),
                disk_gb: 20,
                packages: recipe.packages.clone(),
                claude_version: None,
                codex_version: None,
            });
            state.prepared = Some(PreparedSnapshot {
                id: installed,
                prepared_at: now_secs(),
                farhelm_version: version.clone(),
                source_snapshot: built,
                disk_gb: 20,
                facts: PreparedInstallFacts {
                    home: "/home/ubuntu".into(),
                    farhelm_path: "/home/ubuntu/.local/bin/farhelm".into(),
                    state_dir: "/home/ubuntu/.local/state/farhelm".into(),
                    farhelm_version: version,
                },
            });
            state.retired_snapshots.push(obsolete);
            state.record_as_made_with(&fingerprint_of("current"));
            state
                .podman
                .entry(place)
                .or_default()
                .retired_images
                .push(pending);
        })
        .await
        .unwrap()
        .unwrap();
}

/// Podman has an interrupted capture and Tensorlake has a usable pair plus an
/// obsolete snapshot. The latter must go even when the container host fails.
async fn check_mixed_recipe_delete(cancel_first_offer: bool) {
    use crate::tensorlake::e2e::{E2eTensorlake, FakeModel};
    use axum::body::Bytes;
    use axum::extract::{Path, Query, State};
    use axum::http::{StatusCode, Uri};
    use farhelm_proto::http::{RECIPE_CAPTURE_CONFIRMATION_HEADER, TENSORLAKE_FORGET_HEADER};
    use farhelm_proto::tensorlake::{ForgetEntries, RecordedEntry, UnconfirmedCleanup};

    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    std::fs::write(dir.join("ENABLED"), "farhelm-e2e-tensorlake-v1\n").unwrap();
    let api = E2eTensorlake::new(dir.to_owned(), dir).unwrap();
    let (fleet, place) = crate::rest_harness::FleetBuilder::new()
        .await
        .ssh("place.example", Default::default())
        .await;
    let store = fleet.store().clone();
    let helm = crate::tensorlake::config::helm_tag(&store.registry_namespace().await.unwrap());
    let tag = format!("localhost/farhelm-{helm}-software:interrupted");
    let commands = Commands::new(store.clone(), place, helm);
    let harness = fleet
        .tensorlake_api(Arc::new(api))
        .place_commands(commands.clone())
        .production_podman()
        .start()
        .await;
    harness.await_refreshed(place).await;
    harness
        .state
        .podman_places
        .fresh(&store, place)
        .await
        .unwrap();

    let mut model = FakeModel::default();
    seed_mixed_recipe(&store, place, tag.clone(), &mut model).await;
    let file = dir.join("state.json");
    let remote = || serde_json::from_slice::<FakeModel>(&std::fs::read(&file).unwrap()).unwrap();
    std::fs::write(&file, serde_json::to_vec(&model).unwrap()).unwrap();
    assert_eq!(remote(), model);
    let saved = async || store.tensorlake_recipe_state("dev").await.unwrap().unwrap();
    let mut expected = saved().await;
    assert_eq!(
        expected.podman[&place].retired_images,
        std::slice::from_ref(&tag)
    );
    assert!(commands.image(&tag).is_none());
    assert_eq!(
        expected.snapshot.as_ref().unwrap().id,
        model.snapshots[0].id
    );
    assert_eq!(
        expected.prepared.as_ref().unwrap().id,
        model.snapshots[1].id
    );
    assert_eq!(expected.retired_snapshots, [model.snapshots[2].id.clone()]);
    assert_eq!(expected.tensorlake_keys.len(), 3);

    const RECIPE: &str = "/api/tensorlake/recipes/dev";
    const CONFIRMED: &str = "/api/tensorlake/recipes/dev?forget_missing_captures=true";
    let delete = |uri: &'static str, body| {
        crate::environment::recipes::delete_recipe(
            State(harness.state.clone()),
            Path("dev".into()),
            Query::try_from_uri(&Uri::from_static(uri)).unwrap(),
            body,
        )
    };
    commands.state.lock().unwrap().fail_image_absence = true;
    let reply = delete(RECIPE, Bytes::new()).await;
    assert_eq!(reply.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let bytes = axum::body::to_bytes(reply.into_body(), 64 * 1024)
        .await
        .unwrap();
    assert!(
        std::str::from_utf8(&bytes)
            .unwrap()
            .contains("image-absence-unanswered")
    );
    let retired = expected.retired_snapshots.pop().unwrap();
    expected.tensorlake_keys.remove(&retired);
    model.delete_snapshot(&retired).unwrap();
    assert_eq!(saved().await, expected);
    assert_eq!(remote(), model);

    // A 404 for a leftover with no recorded key now needs consent. The
    // container host confirms absence for the first time on this same Delete.
    commands.state.lock().unwrap().fail_image_absence = false;
    store
        .update_tensorlake_recipe_state("dev", |_, state| {
            state.retired_snapshots.push("foreign".into());
        })
        .await
        .unwrap()
        .unwrap();
    expected.retired_snapshots.push("foreign".into());
    assert_eq!(saved().await, expected);
    let offer = async |reply: axum::response::Response| {
        assert_eq!(reply.status(), StatusCode::CONFLICT);
        assert!(reply.headers().contains_key(TENSORLAKE_FORGET_HEADER));
        assert!(
            !reply
                .headers()
                .contains_key(RECIPE_CAPTURE_CONFIRMATION_HEADER)
        );
        let bytes = axum::body::to_bytes(reply.into_body(), 4096).await.unwrap();
        let offer: UnconfirmedCleanup = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            offer.entries,
            [RecordedEntry::Snapshot {
                recipe: "dev".into(),
                id: "foreign".into()
            }]
        );
        Bytes::from(
            serde_json::to_vec(&ForgetEntries {
                forget: offer.entries,
            })
            .unwrap(),
        )
    };
    let mut consent = offer(delete(RECIPE, Bytes::new()).await).await;
    expected.podman.get_mut(&place).unwrap().absent_capture = Some(tag.clone());
    assert_eq!(saved().await, expected);
    assert_eq!(remote(), model);

    // Either carry the Tensorlake answer forward, or start over with no
    // answers. In both cases the recorded absence asks before cleanup runs.
    let body = if cancel_first_offer {
        Bytes::new()
    } else {
        consent.clone()
    };
    let reply = delete(RECIPE, body).await;
    assert_eq!(reply.status(), StatusCode::CONFLICT);
    assert_eq!(
        reply.headers()[RECIPE_CAPTURE_CONFIRMATION_HEADER],
        "confirmation-required"
    );
    assert!(!reply.headers().contains_key(TENSORLAKE_FORGET_HEADER));
    assert_eq!(saved().await, expected);
    assert_eq!(remote(), model);

    commands.state.lock().unwrap().calls.clear();
    if cancel_first_offer {
        consent = offer(delete(CONFIRMED, Bytes::new()).await).await;
        expected.podman.clear();
        assert_eq!(saved().await, expected);
        assert_eq!(remote(), model);
        // Tensorlake can now see the leftover. Forget consent still requires
        // trying it again, which in this case should actually delete it.
        let mut visible = model.snapshots[0].clone();
        visible.id = "foreign".into();
        model.snapshots.push(visible);
        std::fs::write(&file, serde_json::to_vec(&model).unwrap()).unwrap();
        assert_eq!(remote(), model);
    }
    let reply = delete(CONFIRMED, consent).await;
    assert_eq!(reply.status(), StatusCode::OK);
    assert!(
        commands
            .state
            .lock()
            .unwrap()
            .calls
            .iter()
            .any(|args| args.ends_with(&[
                "image".into(),
                "exists".into(),
                "--".into(),
                tag.clone()
            ]))
    );
    assert!(remote().snapshots.is_empty());
    assert!(
        store
            .tensorlake_recipe_state("dev")
            .await
            .unwrap()
            .is_none()
    );
}

/// An interrupted capture can leave a durable tag with no image. Recipe
/// Delete keeps that tag until the user agrees to forget it, and even a
/// confirmed retry needs a positive absence report from the container host.
/// Admission stays closed past the reply bound while cleanup owns the
/// recipe. A late absence report must still let the next Delete ask for consent.
#[farhelm_testtrace::test]
async fn recipe_delete_needs_explicit_consent_to_forget_an_absent_capture() {
    check_capture_consent(true).await;
}

/// A prompt first absence must ask for consent without a prior timed-out Delete.
#[farhelm_testtrace::test]
async fn first_recipe_delete_prompts_for_an_absent_capture() {
    check_capture_consent(false).await;
}

/// Both prompt and late absence share the same interrupted capture premise.
async fn check_capture_consent(hold_first_answer: bool) {
    use axum::extract::{Path, Query, State};
    use axum::http::{StatusCode, Uri};
    use farhelm_proto::http::RECIPE_CAPTURE_CONFIRMATION_HEADER;
    let f = Fixture::new().await;
    let tag = format!(
        "localhost/farhelm-{}-software:interrupted",
        f.provider.tag().await.unwrap()
    );
    assert!(f.commands.image(&tag).is_none());
    let pending = tag.clone();
    f.provider
        .edit("dev", f.place, move |state| {
            state.retired_images.push(pending)
        })
        .await
        .unwrap();
    let delete = |uri: &'static str| {
        crate::environment::recipes::delete_recipe(
            State(f.state()),
            Path("dev".into()),
            Query::try_from_uri(&Uri::from_static(uri)).unwrap(),
            axum::body::Bytes::new(),
        )
    };
    const RECIPE: &str = "/api/tensorlake/recipes/dev";
    if !hold_first_answer {
        assert!(f.recipe_state().await.absent_capture.is_none());
        let reply = delete(RECIPE).await;
        assert_eq!(reply.status(), StatusCode::CONFLICT);
        let confirmation = &reply.headers()[RECIPE_CAPTURE_CONFIRMATION_HEADER];
        assert_eq!(confirmation, "confirmation-required");
        assert_eq!(f.recipe_state().await.retired_images, [tag]);
        return;
    }
    f.commands.state.lock().unwrap().hold_image_absence = true;
    tokio::time::pause();
    let timed_out = crate::rest_harness::within_reply_bound(delete(RECIPE)).await;
    assert_eq!(timed_out.status(), StatusCode::GATEWAY_TIMEOUT);
    assert!(
        f.commands
            .phases()
            .iter()
            .any(|phase| phase == "held-image-absence"),
        "the cleanup reached the container host before timing out"
    );
    tokio::time::resume();
    let state = f.state();
    // A 504 must leave admission closed until the container host answers.
    let builds = state.recipe_builds();
    assert!(builds.is_deleting("dev"));
    assert!(matches!(builds.admit_config_import(), Err(busy) if busy == ["dev"]));
    assert!(
        tokio::time::timeout(Duration::from_secs(5), builds.lock_snapshot_use("dev"))
            .await
            .expect("cleanup must release the snapshot lock before waiting for Podman")
            .is_err()
    );
    assert_eq!(delete(RECIPE).await.status(), StatusCode::CONFLICT);
    let mut bumped = state.manager.events().subscribe();
    f.commands.state.lock().unwrap().hold_image_absence = false;
    f.commands.image_absence_release.notify_one();
    tokio::time::timeout(Duration::from_secs(5), async {
        while state.recipe_builds().is_deleting("dev") {
            bumped.changed().await.unwrap();
        }
    })
    .await
    .expect("the absence answer settled the original Delete");

    // A host that could not answer again cannot prevent the earlier positive
    // observation from reaching the confirmation. The later retry still
    // needs to ask the host before it can change ownership.
    f.commands.state.lock().unwrap().fail_image_absence = true;
    let ordinary = delete(RECIPE).await;
    assert_eq!(ordinary.status(), StatusCode::CONFLICT);
    assert_eq!(
        ordinary.headers()[RECIPE_CAPTURE_CONFIRMATION_HEADER],
        "confirmation-required"
    );
    assert_eq!(
        f.recipe_state().await.retired_images,
        std::slice::from_ref(&tag)
    );

    let confirmed = "/api/tensorlake/recipes/dev?forget_missing_captures=true";
    let refused = delete(confirmed).await;
    assert!(!refused.status().is_success());
    assert!(
        !refused
            .headers()
            .contains_key(RECIPE_CAPTURE_CONFIRMATION_HEADER)
    );
    let bytes = axum::body::to_bytes(refused.into_body(), 64 * 1024)
        .await
        .unwrap();
    let text = std::str::from_utf8(&bytes).unwrap();
    assert!(
        text.starts_with("Recipe cleanup failed on Podman:"),
        "{text}"
    );
    assert_eq!(f.recipe_state().await.retired_images, [tag]);

    f.commands.state.lock().unwrap().fail_image_absence = false;
    assert!(delete(confirmed).await.status().is_success());
    assert!(
        f.store
            .tensorlake_recipe_row("dev")
            .await
            .unwrap()
            .is_none()
    );
}

/// A new provider process can observe changed place proxies while reusing the
/// same prepared image. Reuse the existing command/backend assembly and source
/// registry, replacing only the probe cache before the create under test.
async fn provider_with_proxy(f: &Fixture, proxy: BTreeMap<String, String>) -> Podman {
    f.commands.state.lock().unwrap().proxy = Some(proxy.clone());
    let places = PodmanPlaces::with_commands(f.commands.clone());
    places.fresh(&f.store, f.place).await.unwrap();
    let provider = Podman::new(
        f.store.clone(),
        places,
        f.provider.0.delivery.clone(),
        f.provider.0.builds.clone(),
        f.provider.0.preparer.clone(),
    );
    assert_eq!(
        provider.place(f.place).await.unwrap().2.proxy,
        proxy,
        "the test must observe the changed place environment"
    );
    provider
}

/// Initial proxy setup belongs to admission, not to run's reply or canonical
/// identity. Lost replies and known-ID unadmitted retries must refresh the
/// supervisor before admission. The first setup reads current values even
/// with a warm cache. A failed import shows the proxy host and status
/// while keeping the credentials private.
/// An admitted retry keeps its original snapshot.
#[farhelm_testtrace::test]
async fn creation_proxy_restart_follows_admission_across_fresh_and_recovered_creates() {
    for lost_reply in [false, true] {
        let f = Fixture::new().await;
        let artifact = f.prepare(&Progress::default()).await.unwrap();
        let image = f.recipe_state().await.prepared.unwrap().id;
        let launch_proxy = BTreeMap::from([
            (
                "http_proxy".into(),
                "https://launch-proxy-marker@proxy.example/".into(),
            ),
            ("HTTPS_PROXY".into(), String::new()),
        ]);
        let provider = &f.provider;
        assert_eq!(
            provider.place(f.place).await.unwrap().2.proxy["https_proxy"],
            PROXY_SECRET,
            "preparation left an older proxy observation in the same provider"
        );
        f.commands.state.lock().unwrap().proxy = Some(launch_proxy);
        assert_eq!(
            f.recipe_state().await.prepared.unwrap().id,
            image,
            "a rebuilt image must not hide the proxy mismatch"
        );
        let host = f
            .store
            .register_pending_session_container(
                "farhelm-sess-proxy".into(),
                "dev".into(),
                f.place,
                None,
            )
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
        let events_before = f.backend_events().len();
        let inputs_before = f.commands.state.lock().unwrap().inputs.len();
        if lost_reply {
            f.commands.lost_run(true);
        }
        let created = provider
            .create(
                &row.environment_binding().unwrap(),
                Some(artifact),
                &Progress::default(),
            )
            .await
            .unwrap();
        assert_eq!(created.created, !lost_reply);
        let events = f.backend_events();
        assert_eq!(
            &events[events_before..],
            &["write-proxy", "restart-supervisor"],
            "private file installation must precede the ordinary supervisor restart"
        );
        {
            let state = f.commands.state.lock().unwrap();
            let import = state.inputs[inputs_before..]
                .iter()
                .map(|(_, bytes)| std::str::from_utf8(bytes).unwrap())
                .find(|input| input.contains("systemctl --user import-environment"))
                .expect("initial setup must import the place's proxy into the manager");
            assert!(import.contains("launch-proxy-marker"));
            assert!(!import.contains("private-proxy-marker"));
        }
        let row = f
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert!(
            row.remote_farhelm.is_none() && row.remote_state_dir.is_none(),
            "create has not admitted its install"
        );
        let id = row.podman.as_ref().unwrap().container_id.clone().unwrap();
        let facts = f
            .store
            .podman_prepared_install(host)
            .await
            .unwrap()
            .unwrap();
        let runs = f.commands.run_count();
        if !lost_reply {
            f.commands.fail("session-proxy-write");
            let error = provider
                .create(
                    &row.environment_binding().unwrap(),
                    None,
                    &Progress::default(),
                )
                .await
                .err()
                .expect("the simulated import failure must reach the caller")
                .to_string();
            assert!(error.contains("exit status 125"));
            assert!(error.contains(
                "injected session-proxy-write: https://[proxy setting hidden]@proxy.example/"
            ));
            assert!(!error.contains("launch-proxy-marker"));
        }
        let events_before = f.backend_events().len();
        let recovered = provider
            .create(
                &row.environment_binding().unwrap(),
                None,
                &Progress::default(),
            )
            .await
            .unwrap();
        assert!(!recovered.created);
        assert_eq!(
            f.commands.run_count(),
            runs,
            "a known-ID recovery must not create another container"
        );
        assert_eq!(
            &f.backend_events()[events_before..],
            &["write-proxy", "restart-supervisor"],
            "known-ID unadmitted recovery still needs proxy setup and restart"
        );
        let row = f
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert!(
            f.store
                .admit_podman_install(
                    crate::store::PodmanInstallGuard::of(&row).unwrap(),
                    facts.farhelm_path.to_str().unwrap(),
                    facts.state_dir.to_str().unwrap(),
                )
                .await
                .unwrap()
        );
        let row = f
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert!(
            row.remote_farhelm.is_some() && row.remote_state_dir.is_some(),
            "the existing durable admission must be present"
        );
        let provider = provider_with_proxy(&f, BTreeMap::new()).await;
        let inputs_before = f.commands.state.lock().unwrap().inputs.len();
        let events_before = f.backend_events().len();
        let recovered = provider
            .create(
                &row.environment_binding().unwrap(),
                None,
                &Progress::default(),
            )
            .await
            .unwrap();
        assert!(!recovered.created);
        assert_eq!(
            f.backend_events().len(),
            events_before,
            "an admitted create cannot rewrite the file or restart the supervisor"
        );
        assert_eq!(
            f.commands.state.lock().unwrap().inputs.len(),
            inputs_before,
            "an admitted create cannot read readiness or import a new environment"
        );
        let row = f
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(
            row.podman.unwrap().container_id.as_deref(),
            Some(id.as_str())
        );
        assert_eq!(f.commands.run_count(), runs);
    }
}

/// A supervisor restart failure is still initial setup failure. The provider
/// must return the backend's diagnosis while both admission coordinates remain absent, retaining
/// the selected installation for the ordinary owner to clean up or retry.
#[farhelm_testtrace::test]
async fn failed_initial_proxy_restart_leaves_installation_unadmitted() {
    let f = Fixture::new().await;
    let artifact = f.prepare(&Progress::default()).await.unwrap();
    let host = f
        .store
        .register_pending_session_container(
            "farhelm-sess-proxy-failed".into(),
            "dev".into(),
            f.place,
            None,
        )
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
    assert!(row.remote_farhelm.is_none() && row.remote_state_dir.is_none());
    f.fail_backend(4, "restart-supervisor");
    let result = f
        .provider
        .create(
            &row.environment_binding().unwrap(),
            Some(artifact),
            &Progress::default(),
        )
        .await;
    let error = result.err().expect("restart must fail").to_string();
    assert!(
        error.contains("injected restart-supervisor failure"),
        "{error}"
    );
    assert!(error.contains("injected backend boundary"), "{error}");
    assert!(f.backend_reached(4, "write-proxy") && f.backend_reached(4, "restart-supervisor"));
    let row = f
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == host)
        .unwrap();
    assert!(row.remote_farhelm.is_none() && row.remote_state_dir.is_none());
    assert!(row.podman.as_ref().unwrap().container_id.is_some());
    assert!(
        f.store
            .podman_prepared_install(host)
            .await
            .unwrap()
            .is_some()
    );
    assert!(!f.backend_reached(4, "attach-supervisor"));
}

/// A partial admission is neither a fresh clone nor an admitted environment.
/// Refuse it without importing proxies or restarting possible user work. This
/// fixture deliberately plants each otherwise-invalid coordinate pair.
#[farhelm_testtrace::test]
async fn partial_install_coordinates_refuse_proxy_recovery_without_mutating_the_container() {
    for farhelm_only in [false, true] {
        let f = Fixture::new().await;
        let artifact = f.prepare(&Progress::default()).await.unwrap();
        let host = f
            .store
            .register_pending_session_container(
                "farhelm-sess-partial".into(),
                "dev".into(),
                f.place,
                None,
            )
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
        f.provider
            .create(
                &row.environment_binding().unwrap(),
                Some(artifact),
                &Progress::default(),
            )
            .await
            .unwrap();
        f.store
            .conn()
            .call("plant partial installation coordinates", move |conn| {
                conn.execute(
                    "UPDATE hosts SET remote_farhelm = ?1, remote_state_dir = ?2 WHERE id = ?3",
                    rusqlite::params![
                        farhelm_only.then_some("/fixture/farhelm"),
                        (!farhelm_only).then_some("/fixture/state"),
                        host,
                    ],
                )?;
                Ok(())
            })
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
        assert_ne!(row.remote_farhelm.is_some(), row.remote_state_dir.is_some());
        let inputs_before = f.commands.state.lock().unwrap().inputs.len();
        let events_before = f.backend_events().len();
        assert!(
            f.provider
                .create(
                    &row.environment_binding().unwrap(),
                    None,
                    &Progress::default()
                )
                .await
                .is_err()
        );
        assert_eq!(f.backend_events().len(), events_before);
        assert_eq!(f.commands.state.lock().unwrap().inputs.len(), inputs_before);
    }
}
