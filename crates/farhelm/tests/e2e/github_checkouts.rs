//! Fresh GitHub checkout acceptance through the shipped supervisor and helm.
//!
//! Unit tests cover allocation, preparation, and R1.3 reconciliation separately.
//! These tests keep the production seams assembled: the checkout configuration
//! CLI writes helm.db, authenticated REST supplies an accepted preview, real Git
//! clones a private bare repository, and the shipped launch shim runs the hook
//! and a named fake agent. Recovery deliberately loses the first HTTP reply;
//! its oracle comes from the supervisor and filesystem, never that response.

use crate::agent_listing_real_stack::bare_session_id;
use crate::harness::*;
use crate::structured_launches::{FakeHarness, fake_harness, observed_argv_in_state};
use farhelm_proto::{
    AcceptedGithubPreview, GithubRepo, LaunchEffort, LaunchHarness, LaunchPermission,
    LaunchSelection, SessionInfo,
};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const PRODUCTION_URL: &str = "https://github.com/acme/bar.git";
const REPO_TEXT: &str = "acme/bar";
const SENTINEL_NAME: &str = "checkout-sentinel.txt";
const SENTINEL_CONTENT: &str = "private checkout fixture\n";

/// The managed clone precedes LaunchSpec.env. A real Git wrapper witnesses the
/// value before cloning the fixture's private bare source; requiring it there
/// distinguishes child-spec delivery from a token supplied only to the agent.
/// Ready-spare publication and a later inode-preserving take also exercise the
/// separate background guard, which must read replacements without a cache.
/// At every such step the wrapper also asks Git which login it would use for
/// github.com, since the fixture's own transport needs none: the answer must be
/// the token, not that of the credential helper the user configured, and the
/// user's Git configuration must stay as it was (R-AJ5AV).
/// No vendor authentication or public repository is involved in this proof.
#[farhelm_testtrace::test]
async fn a_host_checkout_clone_receives_the_managed_github_token() {
    use crate::host_creates::{script, wait_for_file};
    use std::os::unix::fs::MetadataExt as _;
    const TOKEN: &str = "fictional-private-clone-token";
    const REPLACED: &str = "fictional-private-clone-replaced";
    let stack = CheckoutStack::start_with_default_spares().await;
    assert!(
        stack.spare_enabled().await,
        "private spares keep the shipped default"
    );
    let wrappers = stack.markers.path().join("bin");
    std::fs::create_dir(&wrappers).unwrap();
    let clone_witness = stack.markers.path().join("clone-token");
    let agent_witness = stack.markers.path().join("agent-token");
    // One file per kind of step, so that a login the background build got can't stand in for the visible one's. Only
    // the background build runs Git with /bin/false as its askpass program.
    let visible_login = stack.markers.path().join("login-visible");
    let spare_login = stack.markers.path().join("login-spare");
    let mut config = std::fs::read_to_string(&stack.git.config).unwrap();
    config.push_str(
        "[credential]\n\thelper = \"!printf 'username=user\\\\npassword=own-login\\\\n' #\"\n",
    );
    std::fs::write(&stack.git.config, &config).unwrap();
    let request = stack.markers.path().join("login-request");
    std::fs::write(&request, "protocol=https\nhost=github.com\n\n").unwrap();
    let own = git_command(&stack.git.home, &stack.git.config, ["credential", "fill"])
        .current_dir(stack.markers.path())
        .stdin(std::fs::File::open(&request).unwrap())
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&own.stdout).contains("password=own-login\n"),
        "premise: without the managed settings the user's helper answers: {own:?}"
    );
    script(
        &wrappers.join("git"),
        &format!(
            "for argument in \"$@\"; do\n  \
               if [ \"$argument\" = clone ] || [ \"$argument\" = fetch ]; then\n    \
                 test -n \"$GH_TOKEN\" || exit 91\n    \
                 login={}\n    \
                 test \"$GIT_ASKPASS\" != /bin/false || login={}\n    \
                 printf 'protocol=https\\nhost=github.com\\n\\n' | /usr/bin/git credential fill \
                   | grep '^password=' > \"$login.$$\" || exit 92\n    \
                 mv \"$login.$$\" \"$login\"\n    \
                 printf '%s\\n' \"$GH_TOKEN\" > {}\n    \
                 break\n  \
               fi\ndone\nexec /usr/bin/git \"$@\"",
            shell_words::quote(&visible_login.to_string_lossy()),
            shell_words::quote(&spare_login.to_string_lossy()),
            shell_words::quote(&clone_witness.to_string_lossy()),
        ),
    );
    let profile = stack.git.home.join(".bash_profile");
    let mut contents = std::fs::read_to_string(&profile).unwrap();
    contents.push_str(&format!(
        "export PATH={}:$PATH\n",
        shell_words::quote(&wrappers.to_string_lossy())
    ));
    std::fs::write(profile, contents).unwrap();
    let agent = script(
        &wrappers.join("agent"),
        &format!(
            "printf '%s\\n' \"$GH_TOKEN\" > {}\nexec /bin/sleep 600",
            shell_words::quote(&agent_witness.to_string_lossy()),
        ),
    );
    let token_path = farhelm_supervisor::github_token::host_file(stack.supervisor.state.path());
    std::fs::write(&token_path, format!(" {TOKEN}\n")).unwrap();
    assert!(
        !clone_witness.exists() && !agent_witness.exists(),
        "premise: no launch has run"
    );
    let accepted = preview(&stack, "credential-clone").await;
    let mut body: Value = serde_json::from_slice(&create_body(
        &stack.claim,
        &accepted,
        "credential-clone",
        "github-delivery-key",
        &Selector::Raw,
    ))
    .unwrap();
    body["command"] = json!({"command": shell_words::quote(&agent.to_string_lossy()), "yolo":true});
    let (status, response) = post(
        &stack.client,
        &format!("{}/api/sessions", stack.helm().base),
        body,
    )
    .await;
    assert!(status.is_success(), "create the owned checkout: {response}");
    let session: SessionInfo = serde_json::from_str(&response).unwrap();
    assert_eq!(
        wait_for_file(&clone_witness, REAL_STACK_SETTLE.as_secs()).await,
        format!("{TOKEN}\n").as_bytes()
    );
    assert_eq!(
        wait_for_file(&agent_witness, REAL_STACK_SETTLE.as_secs()).await,
        format!("{TOKEN}\n").as_bytes()
    );
    assert_eq!(
        std::fs::read_to_string(&visible_login).unwrap(),
        format!("password={TOKEN}\n")
    );
    stack.git.assert_clone(&session.cwd);
    assert_eq!(
        std::fs::read_to_string(Path::new(&session.cwd).join(SENTINEL_NAME)).unwrap(),
        SENTINEL_CONTENT
    );
    let client = supervisor_client(stack.supervisor.state.path()).await;
    let id = bare_session_id(&session.id);
    let store = farhelm_supervisor::store::SessionStore::open(
        &stack.supervisor.state.path().join("supervisor.db"),
        false,
    )
    .await
    .unwrap();
    let row = store.session(&id).await.unwrap().unwrap();
    assert_eq!(
        row.terminal_kind,
        farhelm_supervisor::store::TerminalKind::Host
    );
    assert!(!serde_json::to_string(&row.launch).unwrap().contains(TOKEN));
    let slot = stack
        .root_a
        .path()
        .canonicalize()
        .unwrap()
        .join(".farhelm-spares/acme/bar");
    let spare = await_ready_spare(&stack, &slot, 1).await;
    assert_eq!(
        std::fs::read_to_string(&clone_witness).unwrap(),
        format!("{TOKEN}\n"),
        "the background clone also received the token"
    );
    assert_eq!(
        std::fs::read_to_string(&spare_login).unwrap(),
        format!("password={TOKEN}\n")
    );
    let previous = spare.metadata().unwrap();
    for witness in [&agent_witness, &clone_witness, &visible_login, &spare_login] {
        std::fs::remove_file(witness).unwrap();
    }
    let temporary = stack.markers.path().join("replacement-token");
    std::fs::write(&temporary, REPLACED).unwrap();
    std::fs::rename(temporary, &token_path).unwrap();
    let accepted = preview(&stack, "credential-replaced").await;
    let mut body: Value = serde_json::from_slice(&create_body(
        &stack.claim,
        &accepted,
        "credential-replaced",
        "github-replaced-key",
        &Selector::Raw,
    ))
    .unwrap();
    body["command"] = json!({"command": shell_words::quote(&agent.to_string_lossy()), "yolo":true});
    let (status, response) = post(
        &stack.client,
        &format!("{}/api/sessions", stack.helm().base),
        body,
    )
    .await;
    assert!(status.is_success(), "take the private spare: {response}");
    let second: SessionInfo = serde_json::from_str(&response).unwrap();
    assert_eq!(
        wait_for_file(&agent_witness, REAL_STACK_SETTLE.as_secs()).await,
        format!("{REPLACED}\n").as_bytes()
    );
    assert_eq!(
        std::fs::read_to_string(&visible_login).unwrap(),
        format!("password={REPLACED}\n"),
        "bringing the spare up to date signs in with the replacement"
    );
    let taken = std::fs::metadata(Path::new(&second.cwd).join(".git")).unwrap();
    assert_eq!(
        (taken.dev(), taken.ino()),
        (previous.dev(), previous.ino()),
        "the new session moved the authenticated ready spare"
    );
    let _replacement = await_ready_spare(&stack, &slot, 2).await;
    assert_eq!(
        std::fs::read_to_string(&clone_witness).unwrap(),
        format!("{REPLACED}\n"),
        "replenishment reads the replacement rather than caching the first token"
    );
    assert_eq!(
        std::fs::read_to_string(&spare_login).unwrap(),
        format!("password={REPLACED}\n")
    );
    assert_eq!(
        std::fs::read_to_string(&stack.git.config).unwrap(),
        config,
        "the user's Git configuration is untouched"
    );
    let second_id = bare_session_id(&second.id);
    let second_row = store.session(&second_id).await.unwrap().unwrap();
    assert!(
        !serde_json::to_string(&second_row.launch)
            .unwrap()
            .contains(REPLACED)
    );
    client.delete_session(&second_id).await.unwrap();
    client.delete_session(&id).await.unwrap();
}

/// The shipped CLI must turn repository intent into one owned checkout and
/// reconcile keyed retries before proposing a new name. The post-clone
/// marker and retained untracked file distinguish replay from a second clone.
/// A Base template must reuse the occupied explicit-title fixture by choosing
/// `Fix parser-2`, while the explicit `--title` refusal above stays exact.
/// Expected destinations use the fixture's canonical root, as admission does:
/// macOS spells a temporary root differently after resolving its `/tmp` symlink.
#[farhelm_testtrace::test]
async fn agent_create_checkout_replays_and_templates_use_fresh_admission() {
    use crate::agent_listing_real_stack::{session_token, spawn_agent_command_args};
    let stack = CheckoutStack::start().await;
    let root_a = stack.root_a.path().canonicalize().unwrap();
    for (route, field) in [
        ("commands-without-asking", "commands_without_asking"),
        ("yolo-without-asking", "yolo_without_asking"),
    ] {
        let (status, body) = post(
            &stack.client,
            &format!("{}/api/hosts/{}/{route}", stack.helm().base, stack.claim.id),
            json!({field: true}),
        )
        .await;
        assert!(status.is_success(), "allow fixture commands: {body}");
    }
    let (status, body) = post(
        &stack.client,
        &format!("{}/api/sessions", stack.helm().base),
        json!({"cwd": stack.markers.path(), "command": {
            "command": fixture_cmd("fake-agent --script basic"), "yolo": false,
        }, "title": "checkout-requester"}),
    )
    .await;
    assert!(status.is_success(), "create requester: {body}");
    let requester: SessionInfo = serde_json::from_str(&body).unwrap();
    let token = session_token(stack.supervisor.state.path(), &requester.id).await;
    let socket = stack.supervisor.state.path().join("supervisor.sock");
    let command = fixture_cmd("fake-agent --script basic");
    let args = [
        "create",
        "--host",
        "this machine",
        "--gh",
        REPO_TEXT,
        "--title",
        "Fix parser",
        "--command",
        &command,
        "--no-yolo",
        "--idempotency-key",
        "checkout-key",
    ];
    let created = spawn_agent_command_args(&args, &requester.id, &token, &socket).await;
    assert!(
        created.status.success(),
        "create: {}",
        String::from_utf8_lossy(&created.stderr)
    );
    let id = String::from_utf8(created.stdout)
        .unwrap()
        .trim()
        .to_string();
    let session = await_server_session(&stack, "Fix parser").await;
    assert_eq!(session.id, id);
    assert_eq!(session.cwd, root_a.join("bar-fix-parser").to_str().unwrap());
    wait_for_agent_ready_at(stack.supervisor.state.path(), &bare_session_id(&id)).await;
    stack.git.assert_clone(&session.cwd);
    let retained = Path::new(&session.cwd).join("untracked-retry-proof");
    std::fs::write(&retained, "keep this work").unwrap();
    let replay = spawn_agent_command_args(&args, &requester.id, &token, &socket).await;
    assert!(
        replay.status.success(),
        "replay: {}",
        String::from_utf8_lossy(&replay.stderr)
    );
    assert_eq!(String::from_utf8(replay.stdout).unwrap().trim(), id);
    assert_eq!(
        std::fs::read_to_string(&retained).unwrap(),
        "keep this work"
    );
    assert_eq!(
        std::fs::read_to_string(stack.hook_a())
            .unwrap()
            .lines()
            .count(),
        1
    );
    assert_eq!(std::fs::read_dir(stack.root_a.path()).unwrap().count(), 1);
    let mut changed = args;
    changed[6] = "Different title";
    let refused = spawn_agent_command_args(&changed, &requester.id, &token, &socket).await;
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("different create request"));
    let taken = spawn_agent_command_args(&args[..10], &requester.id, &token, &socket).await;
    assert!(!taken.status.success(), "a taken name must refuse");
    // Preview refuses the occupied name before producing a destination path.
    // Preserve the launcher's existing refusal and prove there was no suffix
    // or replacement of the first checkout's untracked work.
    assert!(
        String::from_utf8_lossy(&taken.stderr).contains(&format!(
            "The checkout name is taken at {}. Either a directory with that checkout name already exists, a file or link uses it, or Farhelm has reserved it. Choose another name.",
            session.cwd
        )),
        "taken-name refusal: {}",
        String::from_utf8_lossy(&taken.stderr)
    );
    assert_eq!(std::fs::read_dir(stack.root_a.path()).unwrap().count(), 1);
    assert_eq!(
        std::fs::read_to_string(&retained).unwrap(),
        "keep this work"
    );

    let template = spawn_agent_command_args(
        &[
            "template",
            "create",
            "managed",
            "--github",
            REPO_TEXT,
            "--command",
            &command,
            "--no-yolo",
        ],
        &requester.id,
        &token,
        &socket,
    )
    .await;
    assert!(
        template.status.success(),
        "template: {}",
        String::from_utf8_lossy(&template.stderr)
    );
    let from_template = spawn_agent_command_args(
        &["create", "--host", "this machine", "--template", "managed"],
        &requester.id,
        &token,
        &socket,
    )
    .await;
    assert!(
        from_template.status.success(),
        "apply template: {}",
        String::from_utf8_lossy(&from_template.stderr)
    );
    let automatic = await_server_session(&stack, "bar-1").await;
    wait_for_agent_ready_at(
        stack.supervisor.state.path(),
        &bare_session_id(&automatic.id),
    )
    .await;
    stack.git.assert_clone(&automatic.cwd);
    assert_eq!(automatic.cwd, root_a.join("bar-1").to_str().unwrap());

    // The first explicit-title checkout still occupies the literal base.
    // Reuse that proved fixture for a named Base and leave its foreign work
    // intact through both a successful create and a keyed CLI replay.
    assert_eq!(
        std::fs::read_to_string(&retained).unwrap(),
        "keep this work"
    );
    let named = spawn_agent_command_args(
        &[
            "template",
            "edit",
            "managed",
            "--title",
            "Fix parser",
            "--title-kind",
            "base",
        ],
        &requester.id,
        &token,
        &socket,
    )
    .await;
    assert!(
        named.status.success(),
        "name template: {}",
        String::from_utf8_lossy(&named.stderr)
    );
    let args = [
        "create",
        "--host",
        "this machine",
        "--template",
        "managed",
        "--idempotency-key",
        "base-checkout-key",
    ];
    let numbered = spawn_agent_command_args(&args, &requester.id, &token, &socket).await;
    assert!(
        numbered.status.success(),
        "numbered create: {}",
        String::from_utf8_lossy(&numbered.stderr)
    );
    let numbered_id = String::from_utf8(numbered.stdout)
        .unwrap()
        .trim()
        .to_string();
    let numbered = await_server_session(&stack, "Fix parser-2").await;
    assert_eq!(numbered.id, numbered_id);
    assert_eq!(
        numbered.cwd,
        root_a.join("bar-fix-parser-2").to_str().unwrap()
    );
    wait_for_agent_ready_at(
        stack.supervisor.state.path(),
        &bare_session_id(&numbered.id),
    )
    .await;
    stack.git.assert_clone(&numbered.cwd);
    let retry_proof = Path::new(&numbered.cwd).join("base-retry-proof");
    std::fs::write(&retry_proof, "keep numbered work").unwrap();
    let replay = spawn_agent_command_args(&args, &requester.id, &token, &socket).await;
    assert!(
        replay.status.success(),
        "numbered replay: {}",
        String::from_utf8_lossy(&replay.stderr)
    );
    assert_eq!(
        String::from_utf8(replay.stdout).unwrap().trim(),
        numbered_id
    );
    assert_eq!(
        std::fs::read_to_string(&retry_proof).unwrap(),
        "keep numbered work"
    );
    assert_eq!(
        std::fs::read_to_string(&retained).unwrap(),
        "keep this work"
    );
    assert_eq!(std::fs::read_dir(stack.root_a.path()).unwrap().count(), 3);
    assert_eq!(
        std::fs::read_to_string(stack.hook_a())
            .unwrap()
            .lines()
            .count(),
        3
    );
}

/// A private bare remote plus the Git configuration mapping one exact URL.
///
/// A separate seed working tree populates the remote. The child config denies
/// every protocol by default and enables file only after the exact production
/// URL has been rewritten.
struct GitSource {
    _storage: farhelm_teststate::TestDir,
    home: PathBuf,
    config: PathBuf,
    head: String,
}

impl GitSource {
    /// Keep clone attempts on the private bare repository across upgrades.
    /// A regression that allocates again on retry must not reach GitHub.
    fn supervisor_environment(&self, fake: &FakeHarness) -> [(&'static str, OsString); 6] {
        [
            ("HOME", self.home.as_os_str().to_os_string()),
            ("SHELL", fake.bash_shell()),
            ("GIT_CONFIG_GLOBAL", self.config.as_os_str().to_os_string()),
            ("GIT_CONFIG_NOSYSTEM", OsString::from("1")),
            ("GIT_TERMINAL_PROMPT", OsString::from("0")),
            ("GIT_ALLOW_PROTOCOL", OsString::from("file")),
        ]
    }

    /// Build and prove the repository premise before any Farhelm process starts.
    fn new(home: &Path) -> Self {
        let storage = farhelm_teststate::tempdir().expect("Git source storage");
        let seed = storage.path().join("seed");
        let bare = storage.path().join("remote.git");
        let config = home.join("checkout-gitconfig");
        let file_url = format!("file://{}", bare.display());
        assert!(
            !file_url.contains(['\n', '"']),
            "fixture URL must be safe in the private Git config: {file_url:?}"
        );
        std::fs::write(
            &config,
            format!(
                "[protocol]\n\tallow = never\n[protocol \"file\"]\n\tallow = always\n\
                 [url \"{file_url}\"]\n\tinsteadOf = {PRODUCTION_URL}\n"
            ),
        )
        .expect("write private Git config");

        run_command(
            git_command(home, &config, ["init", "-q", path_text(&seed)]),
            "initialize seed",
        );
        run_command(
            git_command(
                home,
                &config,
                [
                    "-C",
                    path_text(&seed),
                    "config",
                    "user.name",
                    "Farhelm Test",
                ],
            ),
            "configure seed user name",
        );
        run_command(
            git_command(
                home,
                &config,
                [
                    "-C",
                    path_text(&seed),
                    "config",
                    "user.email",
                    "farhelm-test@example.invalid",
                ],
            ),
            "configure seed user email",
        );
        std::fs::write(seed.join(SENTINEL_NAME), SENTINEL_CONTENT)
            .expect("write committed sentinel");
        run_command(
            git_command(
                home,
                &config,
                ["-C", path_text(&seed), "add", SENTINEL_NAME],
            ),
            "stage sentinel",
        );
        run_command(
            git_command(
                home,
                &config,
                ["-C", path_text(&seed), "commit", "-q", "-m", "fixture"],
            ),
            "commit sentinel",
        );
        let head = command_stdout(
            git_command(home, &config, ["-C", path_text(&seed), "rev-parse", "HEAD"]),
            "read seed HEAD",
        );
        run_command(
            git_command(
                home,
                &config,
                ["clone", "-q", "--bare", path_text(&seed), path_text(&bare)],
            ),
            "create bare source",
        );
        assert_eq!(
            command_stdout(
                git_command(
                    home,
                    &config,
                    ["--git-dir", path_text(&bare), "rev-parse", "HEAD"],
                ),
                "read bare HEAD",
            ),
            head,
            "the bare source must carry the seed commit"
        );
        assert_eq!(
            command_stdout(
                git_command(
                    home,
                    &config,
                    [
                        "--git-dir",
                        path_text(&bare),
                        "show",
                        &format!("HEAD:{SENTINEL_NAME}"),
                    ],
                ),
                "read bare sentinel",
            ) + "\n",
            SENTINEL_CONTENT,
            "the clone source must expose the committed sentinel"
        );

        let probe = git_command(home, &config, ["ls-remote", PRODUCTION_URL, "HEAD"]);
        let resolved = command_stdout(probe, "resolve the exact production URL");
        assert_eq!(
            resolved,
            format!("{head}\tHEAD"),
            "the production URL must resolve to the private committed source"
        );

        Self {
            _storage: storage,
            home: home.to_path_buf(),
            config,
            head,
        }
    }

    /// Prove one product-created checkout came from this exact private source.
    fn assert_clone(&self, cwd: &str) {
        assert_eq!(
            command_stdout(
                git_command(&self.home, &self.config, ["-C", cwd, "rev-parse", "HEAD"],),
                "read cloned HEAD",
            ),
            self.head,
            "the checkout must resolve to the private source commit"
        );
        assert_eq!(
            command_stdout(
                git_command(
                    &self.home,
                    &self.config,
                    ["-C", cwd, "config", "--get", "remote.origin.url"],
                ),
                "read cloned origin URL",
            ),
            PRODUCTION_URL,
            "the checkout must retain the exact production URL as its origin"
        );
    }
}

/// One live connection claim copied from the authenticated host view.
#[derive(Clone, Debug)]
struct HostClaim {
    id: Value,
    incarnation: u64,
    identity: String,
}

/// The owned real stack and every filesystem input its children may read.
///
/// Field order keeps the helm ahead of the supervisor and both of them
/// ahead of their private homes, Git source, roots, and marker directory.
struct CheckoutStack {
    helm: Option<EmbeddedHelm>,
    supervisor: SupervisorProcess,
    fake: FakeHarness,
    git: GitSource,
    root_a: farhelm_teststate::TestDir,
    root_b: farhelm_teststate::TestDir,
    markers: farhelm_teststate::TestDir,
    secret: String,
    client: reqwest::Client,
    claim: HostClaim,
    _slot: tokio::sync::SemaphorePermit<'static>,
}

impl CheckoutStack {
    /// Ordinary-clone contracts opt out through the public API before creating.
    /// Their exact root inventories and teardown must not race background work.
    async fn start() -> Self {
        let stack = Self::start_with_default_spares().await;
        stack.set_spare_enabled(false).await;
        stack
    }

    /// Leave a fresh helm's default untouched for the enabled-feature proof.
    /// Git and fake-agent inputs remain child-local, including the login shell.
    async fn start_with_default_spares() -> Self {
        let slot = SLOTS.acquire().await.expect("semaphore is never closed");
        let fake = fake_harness();
        let home = PathBuf::from(fake.login_home_with_fake_path());
        let git = GitSource::new(&home);
        let root_a = farhelm_teststate::tempdir().expect("checkout root A");
        let root_b = farhelm_teststate::tempdir().expect("checkout root B");
        let markers = farhelm_teststate::tempdir().expect("checkout markers");
        let inherited_git_environment = std::env::vars_os()
            .filter_map(|(key, _)| key.to_string_lossy().starts_with("GIT_").then_some(key));
        let supervisor = supervisor_process_with_env_removed(
            git.supervisor_environment(&fake),
            inherited_git_environment,
        )
        .await;
        wait_for_supervisor_ready(supervisor.state.path()).await;
        let helm = start_helm(supervisor.state.path()).await;
        let secret = helm.secret.clone();
        let client = helm.client();
        let claim = await_local_claim(&client, &helm.base).await;
        let mut stack = Self {
            helm: Some(helm),
            supervisor,
            fake,
            git,
            root_a,
            root_b,
            markers,
            secret,
            client,
            claim,
            _slot: slot,
        };
        stack.configure_a().await;
        stack
    }

    /// Read the operator-facing global setting, rather than inspect helm.db.
    async fn spare_enabled(&self) -> bool {
        let reply = self
            .client
            .get(format!("{}/api/checkout-spare", self.helm().base))
            .send()
            .await
            .expect("read spare setting");
        assert!(reply.status().is_success());
        let value: Value = reply.json().await.unwrap();
        value["enabled"]
            .as_bool()
            .expect("explicit boolean spare choice")
    }

    /// Apply and verify the same protected write used by Settings.
    async fn set_spare_enabled(&self, enabled: bool) {
        let reply = self
            .client
            .put(format!("{}/api/checkout-spare", self.helm().base))
            .json(&json!({"enabled":enabled}))
            .send()
            .await
            .expect("save spare setting");
        assert_eq!(reply.status(), reqwest::StatusCode::NO_CONTENT);
        assert_eq!(self.spare_enabled().await, enabled);
    }

    fn helm(&self) -> &EmbeddedHelm {
        self.helm.as_ref().expect("the owned helm is running")
    }

    fn hook_a(&self) -> PathBuf {
        self.markers.path().join("hook-a.log")
    }

    fn hook_b(&self) -> PathBuf {
        self.markers.path().join("hook-b.log")
    }

    /// Establish the settings the original requests will accept through the
    /// shipped CLI, then read them back before any preview depends on them.
    async fn configure_a(&mut self) {
        set_checkout_config(
            self.supervisor.state.path(),
            self.root_a.path(),
            &self.hook_a(),
        )
        .await;
        let shown = checkout_config(self.supervisor.state.path(), [OsString::from("show")]).await;
        assert!(
            shown.contains(&format!(
                "default checkout folder: {}",
                self.root_a.path().display()
            )) && shown.contains(self.hook_a().to_string_lossy().as_ref()),
            "checkout config must report root A and hook A: {shown}"
        );
    }

    /// Replace both mutable checkout inputs and prove the old hook is gone.
    /// Recovery must continue using A even though new requests now resolve B.
    async fn configure_b(&mut self) {
        set_checkout_config(
            self.supervisor.state.path(),
            self.root_b.path(),
            &self.hook_b(),
        )
        .await;
        let shown = checkout_config(self.supervisor.state.path(), [OsString::from("show")]).await;
        assert!(
            shown.contains(&format!(
                "default checkout folder: {}",
                self.root_b.path().display()
            )) && shown.contains(self.hook_b().to_string_lossy().as_ref())
                && !shown.contains(self.hook_a().to_string_lossy().as_ref()),
            "checkout config must report only root B and hook B: {shown}"
        );
    }

    /// Reboot only the helm, then obtain a fresh client credential and claim.
    ///
    /// The old helm gets the orderly stop the desktop app gives it on quit,
    /// not a kill, since it runs in the test process (`EmbeddedHelm`). That
    /// stop adds no helm.db writes of its own, and these tests restart only
    /// after the state they check has settled, so here it leaves what a
    /// killed helm would. A helm that dies abruptly, with a write cut off
    /// mid-flight, is no longer exercised here.
    async fn restart_helm(&mut self) {
        self.helm
            .take()
            .expect("the old helm is running")
            .stop()
            .await;
        let helm = start_helm(self.supervisor.state.path()).await;
        let secret = helm.secret.clone();
        let client = helm.client();
        let claim = await_local_claim(&client, &helm.base).await;
        assert_eq!(
            claim.identity, self.claim.identity,
            "a helm restart must reconnect to the same supervisor installation"
        );
        self.helm = Some(helm);
        self.secret = secret;
        self.client = client;
        self.claim = claim;
    }
}

/// The two launch modes whose accepted snapshots must survive recovery.
#[derive(Clone, Debug)]
enum Selector {
    Raw,
    Structured(LaunchSelection),
}

/// One original request and the authoritative outcome observed without its reply.
struct AcceptedCase {
    label: &'static str,
    selector: Selector,
    generation: u32,
    body: Vec<u8>,
    preview: AcceptedGithubPreview,
    session: SessionInfo,
}

impl AcceptedCase {
    /// Keep the original request snapshot beside the server-side result it must replay.
    fn new(
        label: &'static str,
        selector: Selector,
        generation: u32,
        body: Vec<u8>,
        preview: AcceptedGithubPreview,
        session: SessionInfo,
    ) -> Self {
        Self {
            label,
            selector,
            generation,
            body,
            preview,
            session,
        }
    }
}

/// Require a fixture command to succeed when its output has no later use.
fn run_command(command: std::process::Command, what: &str) {
    let _ = command_output(command, what);
}

/// Run a fixture command and retain both streams in any premise failure.
fn command_output(mut command: std::process::Command, what: &str) -> std::process::Output {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{what}: {error}"));
    assert!(
        output.status.success(),
        "{what} failed ({}): stdout={} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

/// Return one successful fixture command's UTF-8 stdout without its final newline.
fn command_stdout(command: std::process::Command, what: &str) -> String {
    String::from_utf8(command_output(command, what).stdout)
        .unwrap_or_else(|error| panic!("{what} stdout is not UTF-8: {error}"))
        .trim_end()
        .to_string()
}

/// Build a Git child whose only configuration comes from fixture-owned state.
fn git_command<const N: usize>(
    home: &Path,
    config: &Path,
    args: [&str; N],
) -> std::process::Command {
    let mut command = std::process::Command::new("git");
    command.env_clear();
    command
        .env(
            "PATH",
            std::env::var_os("PATH").expect("the test runner supplies PATH"),
        )
        .env("HOME", home)
        .env("GIT_CONFIG_GLOBAL", config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ALLOW_PROTOCOL", "file");
    command.args(args);
    command
}

/// Keep fixture path conversion failures at the boundary that introduced them.
fn path_text(path: &Path) -> &str {
    path.to_str().expect("fixture paths are UTF-8")
}

/// Run the actual checkout-config CLI against the fixture helm database.
async fn checkout_config(state: &Path, args: impl IntoIterator<Item = OsString>) -> String {
    let output = tokio::process::Command::new(farhelm_bin())
        .args(["helm", "checkout-config"])
        .args(args)
        .arg("--state-dir")
        .arg(state)
        .output()
        .await
        .expect("run checkout-config");
    assert!(
        output.status.success(),
        "checkout-config failed ({}): {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("checkout-config output is UTF-8")
}

/// Change both effective fields through separate shipped CLI transactions.
async fn set_checkout_config(state: &Path, root: &Path, hook_marker: &Path) {
    checkout_config(
        state,
        [OsString::from("set-root"), root.as_os_str().to_os_string()],
    )
    .await;
    let hook = format!(
        "printf '%s\\n' \"$PWD\" >> {}",
        shell_words::quote(&hook_marker.to_string_lossy())
    );
    checkout_config(
        state,
        [OsString::from("set-post-clone"), OsString::from(hook)],
    )
    .await;
}

/// Wait for the local row's connected claim, retaining the last host reply.
async fn await_local_claim(client: &reqwest::Client, base: &str) -> HostClaim {
    let deadline = tokio::time::Instant::now() + REAL_STACK_SETTLE;
    let mut last = None;
    loop {
        let response =
            tokio::time::timeout_at(deadline, client.get(format!("{base}/api/hosts")).send())
                .await
                .unwrap_or_else(|_| {
                    panic!("local-host readiness timed out; last response: {last:?}")
                })
                .expect("local-host request reached the helm");
        let status = response.status();
        let body = tokio::time::timeout_at(deadline, response.text())
            .await
            .unwrap_or_else(|_| panic!("local-host body timed out; last response: {last:?}"))
            .expect("read local-host body");
        assert!(
            status.is_success(),
            "host readiness answered {status}: {body}"
        );
        let value: Value = serde_json::from_str(&body).expect("host readiness JSON");
        if let Some(row) = value["hosts"].as_array().and_then(|rows| {
            rows.iter()
                .find(|row| row["kind"] == "local" && row["state"]["phase"] == "connected")
        }) {
            let identity = row["identity"]
                .as_str()
                .expect("connected local host has a stable identity")
                .to_string();
            assert!(
                !identity.is_empty(),
                "local installation identity is nonempty"
            );
            return HostClaim {
                id: row["id"].clone(),
                incarnation: row["incarnation"]
                    .as_u64()
                    .expect("incarnation is a number"),
                identity,
            };
        }
        last = Some(value);
        assert!(
            tokio::time::Instant::now() < deadline,
            "the local host never connected; last response: {last:?}"
        );
        // sleep-ok: poll the authenticated local-host connection claim inside one deadline.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Obtain and validate the accepted preview the create body will freeze.
async fn preview(stack: &CheckoutStack, title: &str) -> AcceptedGithubPreview {
    let (status, body) = post(
        &stack.client,
        &format!("{}/api/github-checkout-preview", stack.helm().base),
        json!({
            "host": stack.claim.id,
            "expected_incarnation": stack.claim.incarnation,
            "repo": REPO_TEXT,
            "title": title,
        }),
    )
    .await;
    assert!(status.is_success(), "checkout preview failed: {body}");
    let preview: AcceptedGithubPreview =
        serde_json::from_str(&body).expect("accepted checkout preview JSON");
    assert_eq!(preview.incarnation, stack.claim.incarnation);
    assert_eq!(preview.installation_identity, stack.claim.identity);
    preview
}

/// Construct the exact immutable create bytes for one selector.
fn create_body(
    claim: &HostClaim,
    preview: &AcceptedGithubPreview,
    title: &str,
    key: &str,
    selector: &Selector,
) -> Vec<u8> {
    let mut body = json!({
        "cwd": "",
        "title": title,
        "host": claim.id,
        "expected_incarnation": claim.incarnation,
        "intent_key": key,
        // Every selector here is a YOLO launch and the fixture's host starts asking first;
        // the guard is covered elsewhere, not by these cases.
        "confirm_yolo": true,
        "github_checkout": {
            "repo": REPO_TEXT,
            "title": title,
            "preview": preview,
        },
    });
    let object = body.as_object_mut().expect("create body is an object");
    match selector {
        Selector::Raw => {
            object.insert(
                "command".into(),
                json!({"command": "codex --yolo", "yolo": true}),
            );
        }
        Selector::Structured(selection) => {
            object.insert("launch".into(), serde_json::to_value(selection).unwrap());
        }
    }
    serde_json::to_vec(&body).expect("serialize create body")
}

/// Write a complete authenticated POST but leave the response entirely unread.
async fn send_unread_create(stack: &CheckoutStack, body: &[u8]) -> tokio::net::TcpStream {
    let addr = stack.helm().addr();
    let mut stream = tokio::net::TcpStream::connect(addr)
        .await
        .expect("connect raw create stream");
    let head = format!(
        "POST /api/sessions HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n",
        stack.secret,
        body.len()
    );
    stream
        .write_all(head.as_bytes())
        .await
        .expect("write raw create headers");
    stream
        .write_all(body)
        .await
        .expect("write complete raw create body");
    stream.flush().await.expect("flush raw create request");
    stream
}

/// Read one response from the exact raw writer used by the loss test.
async fn read_raw_response(mut stream: tokio::net::TcpStream) -> (u16, String) {
    tokio::time::timeout(REAL_STACK_SETTLE, async {
        let mut bytes = Vec::new();
        let header_end = loop {
            assert!(
                bytes.len() < 64 * 1024,
                "HTTP response headers exceeded 64 KiB"
            );
            let mut chunk = [0u8; 4096];
            let read = stream.read(&mut chunk).await.expect("read raw response");
            assert!(read > 0, "helm closed before completing response headers");
            bytes.extend_from_slice(&chunk[..read]);
            if let Some(index) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
                break index + 4;
            }
        };
        let head = std::str::from_utf8(&bytes[..header_end]).expect("HTTP headers are UTF-8");
        let status = head
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|value| value.parse::<u16>().ok())
            .expect("HTTP response has a numeric status");
        let content_length = head
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().ok())
                    .flatten()
            })
            .expect("JSON response carries Content-Length");
        while bytes.len() - header_end < content_length {
            let mut chunk = [0u8; 4096];
            let read = stream
                .read(&mut chunk)
                .await
                .expect("read raw response body");
            assert!(read > 0, "helm closed before completing response body");
            bytes.extend_from_slice(&chunk[..read]);
        }
        let body = String::from_utf8(bytes[header_end..header_end + content_length].to_vec())
            .expect("HTTP response body is UTF-8");
        (status, body)
    })
    .await
    .expect("raw create response arrived within the settle budget")
}

/// Connect a second client directly to the owned supervisor acceptance oracle.
async fn supervisor_client(state: &Path) -> Arc<SupervisorClient> {
    let transport = farhelm_supervisor::service::connect(state)
        .await
        .expect("dial owned supervisor");
    let (reader, writer) = tokio::io::split(transport);
    SupervisorClient::start(reader, writer)
        .await
        .expect("handshake owned supervisor client")
}

/// Learn accepted metadata from the supervisor, independent of its lost reply.
/// Only reference spelling comes from the matching known-entry helm row; content stays supervisor evidence.
async fn await_server_session(stack: &CheckoutStack, title: &str) -> SessionInfo {
    let client = supervisor_client(stack.supervisor.state.path()).await;
    let deadline = tokio::time::Instant::now() + REAL_STACK_SETTLE;
    let mut last = None;
    loop {
        let listing = tokio::time::timeout_at(deadline, client.list_sessions())
            .await
            .unwrap_or_else(|_| {
                panic!("server-side session oracle timed out; last listing: {last:?}")
            })
            .expect("server-side session listing");
        if let Some(session) = listing
            .sessions
            .iter()
            .find(|session| session.title == title)
        {
            assert!(
                session.github_repo.is_some(),
                "fresh session must carry repo provenance"
            );
            assert!(
                session.working_copy.is_some(),
                "fresh session must carry checkout identity"
            );
            // Keep the independent supervisor metadata oracle, qualifying only its references
            // from a listing row on this fixture's known entry. A suffix alone is not fleet identity.
            let listing = wait_for_listing_with(
                || async {
                    Ok(get_json(
                        &stack.client,
                        &format!("{}/api/sessions", stack.helm().base),
                    )
                    .await)
                },
                REAL_STACK_SETTLE.as_secs(),
                "the owned entry publishes its accepted session reference",
                |listing| {
                    listing["sessions"].as_array().unwrap().iter().any(|row| {
                        row["host"] == stack.claim.id
                            && row["id"]
                                .as_str()
                                .and_then(|id| id.parse::<farhelm_proto::SessionRef>().ok())
                                .is_some_and(|reference| reference.bare_id() == session.id)
                    })
                },
            )
            .await;
            let reference = listing["sessions"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|row| row["host"] == stack.claim.id)
                .filter_map(|row| {
                    row["id"]
                        .as_str()?
                        .parse::<farhelm_proto::SessionRef>()
                        .ok()
                })
                .find(|reference| reference.bare_id() == session.id)
                .unwrap();
            let qualify = |bare: &str| {
                farhelm_proto::SessionRef::new(reference.entry_uuid(), bare)
                    .expect("the owned supervisor reports representable IDs")
                    .to_string()
            };
            let mut session = session.clone();
            session.id = qualify(&session.id);
            if let Some(checkout) = &mut session.working_copy {
                checkout.origin_session_id = qualify(&checkout.origin_session_id);
            }
            return session;
        }
        last = Some(listing.sessions);
        assert!(
            tokio::time::Instant::now() < deadline,
            "server never listed {title:?}; last listing: {last:?}"
        );
        // sleep-ok: poll the authoritative supervisor list for this accepted title inside one deadline.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Wait for clone and hook outputs, then prove the fake agent is live.
async fn await_prepared(
    stack: &CheckoutStack,
    session: &SessionInfo,
    hook_marker: &Path,
    generation: u32,
) -> String {
    let deadline = tokio::time::Instant::now() + REAL_STACK_SETTLE;
    let sentinel = Path::new(&session.cwd).join(SENTINEL_NAME);
    let mut last_sentinel;
    let mut last_hook;
    loop {
        last_sentinel = std::fs::read_to_string(&sentinel).ok();
        last_hook = std::fs::read_to_string(hook_marker).ok();
        let hook_ready = last_hook
            .as_deref()
            .is_some_and(|text| text.lines().filter(|line| *line == session.cwd).count() == 1);
        if last_sentinel.as_deref() == Some(SENTINEL_CONTENT) && hook_ready {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "checkout preparation never completed for {}: sentinel={last_sentinel:?}, hook={last_hook:?}",
            session.id
        );
        // sleep-ok: poll the committed clone sentinel and completed hook marker inside one deadline.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    stack.git.assert_clone(&session.cwd);
    wait_for_agent_ready_at(stack.supervisor.state.path(), &bare_session_id(&session.id)).await;
    observed_argv_in_state(
        stack.supervisor.state.path(),
        &bare_session_id(&session.id),
        generation,
    )
    .await
}

/// Assert immutable checkout identity and selector-specific launch metadata.
fn assert_case_metadata(session: &SessionInfo, case: &AcceptedCase) {
    assert_eq!(session.id, case.session.id, "{} session id", case.label);
    assert_eq!(session.cwd, case.preview.binding.cwd, "{} cwd", case.label);
    assert_eq!(session.canonical_cwd.as_deref(), Some(session.cwd.as_str()));
    assert_eq!(
        session.github_repo,
        Some(GithubRepo {
            owner: "acme".into(),
            name: "bar".into(),
        }),
        "{} repository provenance",
        case.label
    );
    let working_copy = session
        .working_copy
        .as_ref()
        .unwrap_or_else(|| panic!("{} checkout identity", case.label));
    assert_eq!(
        working_copy.id,
        case.session.working_copy.as_ref().unwrap().id
    );
    assert_eq!(working_copy.canonical_path, session.cwd);
    assert_eq!(working_copy.origin_session_id, session.id);
    match &case.selector {
        Selector::Raw => {
            assert_eq!(session.invocation, "codex --yolo");
            assert!(session.launch.agent_selection().is_none());
        }
        Selector::Structured(selection) => {
            assert_eq!(session.launch.agent_selection(), Some(selection));
            assert!(session.invocation.starts_with("codex "));
        }
    }
}

/// Prove the selected launch reached the fake executable after hook integration.
fn assert_process_argv(case: &AcceptedCase, argv: &str) {
    let words = shell_words::split(argv).expect("fake executable argv is shell-safe");
    match &case.selector {
        Selector::Raw => {
            assert_eq!(
                words.first().map(String::as_str),
                Some("--yolo"),
                "{} must launch the selected invocation before hook integration arguments: {argv}",
                case.label
            );
        }
        Selector::Structured(selection) => {
            assert_eq!(selection.harness, LaunchHarness::Codex);
            assert!(words.windows(2).any(|pair| pair == ["-m", "gpt-6.2-sol"]));
            // Effort travels in the per-session profile the command names,
            // not as a `-c` word (R-46AQ9); the profile's contents are the
            // supervisor's tests' to check.
            assert!(
                !words
                    .iter()
                    .any(|word| word.starts_with("model_reasoning_effort")),
                "{} must not carry effort on its command line: {argv}",
                case.label
            );
            assert!(
                words
                    .windows(2)
                    .any(|pair| pair[0] == "--profile" && pair[1].starts_with("farhelm-")),
                "{} must name its per-session profile: {argv}",
                case.label
            );
            assert!(words.iter().any(|word| word == "--yolo"));
        }
    }
}

/// Count only the exact checkout path written by the configured hook.
fn hook_count(path: &Path, cwd: &str) -> usize {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter(|line| *line == cwd)
        .count()
}

/// Distinguish replay from a second launch by inspecting the session's own terminal.
async fn assert_one_agent_execution(stack: &CheckoutStack, case: &AcceptedCase) {
    let text = terminal_text_at(
        stack.supervisor.state.path(),
        &bare_session_id(&case.session.id),
    )
    .await;
    assert_eq!(
        text.matches("STRUCTURED-LAUNCH-GENERATION:").count(),
        1,
        "{} must have one fake executable start: {text}",
        case.label
    );
    assert!(
        text.contains(&format!("STRUCTURED-LAUNCH-GENERATION:{}", case.generation)),
        "{} must retain its original process generation: {text}",
        case.label
    );
}

/// Return a stable view of every checkout basename allocated under one root.
fn directory_names(root: &Path) -> Vec<String> {
    let mut names = std::fs::read_dir(root)
        .expect("read checkout root")
        .map(|entry| {
            entry
                .expect("read checkout entry")
                .file_name()
                .into_string()
                .expect("checkout basename is UTF-8")
        })
        .collect::<Vec<_>>();
    names.sort();
    names
}

/// Resubmit preserved serialized bytes without rebuilding their request identity.
async fn post_exact_body(client: &reqwest::Client, base: &str, body: Vec<u8>) -> reqwest::Response {
    client
        .post(format!("{base}/api/sessions"))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body)
        .send()
        .await
        .expect("exact create body reached the helm")
}

/// Keep the create response out of the readiness check. A launch held at
/// the cache lock already has a session and an allocated directory.
async fn start_spare_launch(stack: &CheckoutStack, title: &str) -> SessionInfo {
    let accepted = preview(stack, title).await;
    let body = create_body(&stack.claim, &accepted, title, title, &Selector::Raw);
    let _reply = send_unread_create(stack, &body).await;
    await_server_session(stack, title).await
}

/// The shim must give up the whole spare before its fallback clone. Holding
/// the cache lock keeps that clone and the worker behind the same observable
/// boundary. Only the worker can then replace the spare and empty its trash,
/// even after a clone failure or two launches sharing one attempt (R-348NA).
#[farhelm_testtrace::test]
async fn declined_spares_are_removed_after_concurrent_launches_and_failed_clones() {
    use std::os::unix::fs::MetadataExt as _;

    let stack = CheckoutStack::start_with_default_spares().await;
    let state = stack.supervisor.state.path();
    let namespace = stack.root_a.path().join(".farhelm-spares/acme");
    let slot = namespace.join("bar");
    let seed = start_spare_launch(&stack, "seed-spare").await;
    await_prepared(&stack, &seed, &stack.hook_a(), 1).await;
    let mut ready = await_ready_spare(&stack, &slot, 1).await;
    let lock = std::fs::File::open(state.join("repo-cache/acme/bar.lock")).unwrap();

    for fail_clone in [true, false] {
        // A spare with alternates must be declined before fetching. Keep
        // its Git directory open so reuse of its inode can't fool the test.
        let alternates = slot.join(".git/objects/info/alternates");
        std::fs::write(&alternates, "unexpected\n").unwrap();
        assert!(alternates.metadata().unwrap().len() > 0);
        assert_eq!(directory_names(&namespace), ["bar"]);
        // Publication can precede the previous attempt's final cleanup,
        // which briefly takes this same lock.
        wait_for_listing_with(
            || async { Ok(lock.try_lock()) },
            REAL_STACK_SETTLE.as_secs(),
            "fixture acquired the published spare's cache lock",
            Result::is_ok,
        )
        .await
        .unwrap();
        let launch = start_spare_launch(
            &stack,
            if fail_clone {
                "failed-clone"
            } else {
                "first-clone"
            },
        )
        .await;
        let names = wait_for_listing_with(
            || async { Ok(directory_names(&namespace)) },
            REAL_STACK_SETTLE.as_secs(),
            "the declined spare enters private trash before cloning",
            |names| names.len() == 1 && names[0].starts_with(".bar:trash-"),
        )
        .await;
        let original = ready.metadata().unwrap().ino();
        let trashed = namespace.join(&names[0]).join(".git");
        assert_eq!(trashed.metadata().unwrap().ino(), original);
        assert!(directory_names(Path::new(&launch.cwd)).is_empty());
        if fail_clone {
            // Make Git refuse this clone only. The worker must still wake
            // for the failed stage and be able to clone a replacement.
            let blocker = Path::new(&launch.cwd).join("block-clone");
            std::fs::write(&blocker, "keep").unwrap();
            assert!(blocker.is_file());
            lock.unlock().unwrap();
            let client = supervisor_client(state).await;
            let id = bare_session_id(&launch.id);
            wait_for_listing_with(
                || async { Ok(client.list_sessions().await?.sessions) },
                REAL_STACK_SETTLE.as_secs(),
                "ordinary clone failed after the spare was declined",
                |rows| {
                    rows.iter().any(|row| {
                        row.id == id
                            && matches!(
                                &row.status, farhelm_proto::SessionStatus::Error { detail, .. }
                                    if detail.contains("clone exited with status")
                            )
                    })
                },
            )
            .await;
            assert_eq!(std::fs::read_to_string(blocker).unwrap(), "keep");
        } else {
            let other = start_spare_launch(&stack, "second-clone").await;
            assert_ne!(launch.cwd, other.cwd);
            assert!(directory_names(Path::new(&other.cwd)).is_empty());
            assert_eq!(trashed.metadata().unwrap().ino(), original);
            lock.unlock().unwrap();
            for session in [&launch, &other] {
                wait_for_agent_ready_at(state, &bare_session_id(&session.id)).await;
                stack.git.assert_clone(&session.cwd);
            }
        }
        ready = await_ready_spare(&stack, &slot, if fail_clone { 1 } else { 3 }).await;
        assert_ne!(ready.metadata().unwrap().ino(), original);
        assert_eq!(directory_names(&namespace), ["bar"]);
    }
}

/// The diagnostic proves the exact raw writer reaches a successful real clone
/// and that the accepted repository reaches the helm-wide launcher history.
///
/// It stays separate from recovery so malformed HTTP, Git rewrite, and launch
/// failures have a response and one narrow boundary.
#[farhelm_testtrace::test]
async fn a_raw_http_fresh_checkout_completes_the_real_clone_hook_and_agent() {
    let stack = CheckoutStack::start().await;
    let title = "raw-diagnostic";
    let selector = Selector::Raw;
    let accepted = preview(&stack, title).await;
    let history_url = format!("{}/api/github-repositories", stack.helm().base);
    let before: Vec<farhelm_proto::GithubRepo> = stack
        .client
        .get(&history_url)
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        before.is_empty(),
        "the fixture has no successful checkout yet"
    );
    let body = create_body(&stack.claim, &accepted, title, "diagnostic-key", &selector);
    let stream = send_unread_create(&stack, &body).await;
    let (status, body) = read_raw_response(stream).await;
    assert_eq!(status, 200, "diagnostic create failed: {body}");
    let session: SessionInfo = serde_json::from_str(&body).expect("diagnostic session JSON");
    let case = AcceptedCase::new(title, selector, 1, Vec::new(), accepted, session.clone());
    assert_case_metadata(&session, &case);
    let after: Vec<farhelm_proto::GithubRepo> = stack
        .client
        .get(&history_url)
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        after,
        [farhelm_proto::parse_github_repo(REPO_TEXT).unwrap()]
    );
    let argv = await_prepared(&stack, &session, &stack.hook_a(), 1).await;
    assert_process_argv(&case, &argv);
    assert_eq!(
        stack.git.head.len(),
        40,
        "fixture uses a full Git object id"
    );
}

/// The shipped stack must preview a future root without creating
/// it, then complete a real clone, hook and agent launch there on first use.
/// Missing parents exercise more than an empty pre-existing directory, and the
/// accepted canonical binding must still be the session's final destination.
#[farhelm_testtrace::test]
async fn a_fresh_checkout_creates_the_missing_root_and_parents_on_first_use() {
    let stack = CheckoutStack::start().await;
    let root = stack.root_a.path().join("missing/parents/checkouts");
    assert!(!root.exists());
    checkout_config(
        stack.supervisor.state.path(),
        [OsString::from("set-root"), root.as_os_str().to_os_string()],
    )
    .await;
    let shown = checkout_config(stack.supervisor.state.path(), [OsString::from("show")]).await;
    assert!(
        shown.contains(&format!("default checkout folder: {}", root.display())),
        "saved future root: {shown}"
    );
    assert!(!root.exists(), "configuration must not create directories");
    let title = "first-use";
    let selector = Selector::Raw;
    let accepted = preview(&stack, title).await;
    let expected = stack
        .root_a
        .path()
        .canonicalize()
        .unwrap()
        .join("missing/parents/checkouts");
    assert_eq!(accepted.binding.canonical_root, path_text(&expected));
    assert!(!root.exists(), "preview must remain read-only");
    let body = create_body(&stack.claim, &accepted, title, "first-use-key", &selector);
    let response = post_exact_body(&stack.client, &stack.helm().base, body).await;
    let status = response.status();
    let body = response.text().await.expect("first-use create reply");
    assert!(status.is_success(), "first-use create failed: {body}");
    let session: SessionInfo = serde_json::from_str(&body).expect("first-use session JSON");
    let case = AcceptedCase::new(title, selector, 1, Vec::new(), accepted, session.clone());
    assert_case_metadata(&session, &case);
    let argv = await_prepared(&stack, &session, &stack.hook_a(), 1).await;
    assert_process_argv(&case, &argv);
    assert_eq!(root.canonicalize().unwrap(), expected);
    assert_eq!(session.cwd, case.preview.binding.cwd);
    assert_eq!(
        directory_names(&root),
        vec![case.preview.binding.basename.clone()]
    );
}

/// R1.3 acceptance: each supported selector replays under its accepted snapshot.
///
/// The first replies are never read. After server-side readiness, root and hook
/// change, the helm is stopped and restarted, and byte-identical bodies retry.
/// A never-accepted key with stale settings is refused, while a fresh preview
/// and key allocate under B. Only that never-accepted request is rebound to
/// the restarted helm's connection: connection numbers no longer repeat after
/// restart (#1455), and a stale connection would refuse before the settings
/// check this step exists to exercise. Accepted retries keep their exact bytes.
#[farhelm_testtrace::test]
async fn lost_fresh_checkout_success_replays_after_settings_change_and_helm_restart() {
    let mut stack = CheckoutStack::start().await;
    // Preview binds canonical roots; raw temp-directory spellings can contain
    // symlinks and must not become an accidental recovery requirement.
    let canonical_root_a = stack
        .root_a
        .path()
        .canonicalize()
        .expect("canonical root A");
    let canonical_root_b = stack
        .root_b
        .path()
        .canonicalize()
        .expect("canonical root B");
    let selectors = [
        ("raw-recovery", Selector::Raw),
        (
            "structured-recovery",
            Selector::Structured(LaunchSelection {
                custom_agent: None,
                guarded_reviewer: None,
                permission_flags: None,
                harness: LaunchHarness::Codex,
                model: Some("gpt-6.2-sol".into()),
                effort: Some(LaunchEffort::High.into()),
                permissions: Some(LaunchPermission::Yolo),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            }),
        ),
    ];
    let mut cases = Vec::new();
    for (index, (label, selector)) in selectors.into_iter().enumerate() {
        let accepted = preview(&stack, label).await;
        assert_eq!(
            accepted.binding.canonical_root,
            canonical_root_a.to_string_lossy()
        );
        let body = create_body(
            &stack.claim,
            &accepted,
            label,
            &format!("{label}-key"),
            &selector,
        );
        let unread = send_unread_create(&stack, &body).await;
        let session = await_server_session(&stack, label).await;
        let generation = u32::try_from(index + 1).unwrap();
        let case = AcceptedCase::new(label, selector, generation, body, accepted, session);
        assert_case_metadata(&case.session, &case);
        let argv = await_prepared(&stack, &case.session, &stack.hook_a(), generation).await;
        assert_process_argv(&case, &argv);
        drop(unread);
        cases.push(case);
    }

    let mut expected_a = cases
        .iter()
        .map(|case| case.preview.binding.basename.clone())
        .collect::<Vec<_>>();
    expected_a.sort();
    assert_eq!(directory_names(stack.root_a.path()), expected_a);
    for case in &cases {
        assert_eq!(hook_count(&stack.hook_a(), &case.session.cwd), 1);
        assert_one_agent_execution(&stack, case).await;
    }

    stack.configure_b().await;
    stack.restart_helm().await;

    for case in &cases {
        let response = post_exact_body(&stack.client, &stack.helm().base, case.body.clone()).await;
        let status = response.status();
        let text = response.text().await.expect("read replay response");
        assert!(status.is_success(), "{} replay failed: {text}", case.label);
        let replayed: SessionInfo = serde_json::from_str(&text).expect("replayed session JSON");
        assert_case_metadata(&replayed, case);
        let argv = observed_argv_in_state(
            stack.supervisor.state.path(),
            &bare_session_id(&case.session.id),
            case.generation,
        )
        .await;
        assert_process_argv(case, &argv);
    }

    assert_eq!(directory_names(stack.root_a.path()), expected_a);
    assert!(
        directory_names(stack.root_b.path()).is_empty(),
        "replays must not allocate under root B"
    );
    assert!(
        !stack.hook_b().exists(),
        "replays must not execute the replacement hook"
    );
    for case in &cases {
        assert_eq!(hook_count(&stack.hook_a(), &case.session.cwd), 1);
        assert_one_agent_execution(&stack, case).await;
    }

    let mut stale: Value = serde_json::from_slice(&cases[0].body).unwrap();
    stale["intent_key"] = json!("never-accepted-after-change");
    // Keep the old configuration revision while satisfying the independent
    // connection fence, so this refusal specifically proves settings staleness.
    stale["expected_incarnation"] = json!(stack.claim.incarnation);
    stale["github_checkout"]["preview"]["incarnation"] = json!(stack.claim.incarnation);
    let response = post_exact_body(
        &stack.client,
        &stack.helm().base,
        serde_json::to_vec(&stale).unwrap(),
    )
    .await;
    assert_eq!(response.status(), reqwest::StatusCode::CONFLICT);
    assert_eq!(
        response
            .headers()
            .get("x-farhelm-create-outcome")
            .and_then(|value| value.to_str().ok()),
        Some("definitely-unaccepted")
    );
    let refusal = response.text().await.expect("read stale-key refusal");
    assert!(
        refusal.contains("checkout settings changed"),
        "stale unknown key must name the changed settings: {refusal}"
    );
    assert!(directory_names(stack.root_b.path()).is_empty());
    assert!(!stack.hook_b().exists());

    let fresh_title = "fresh-under-root-b";
    let fresh_preview = preview(&stack, fresh_title).await;
    assert_eq!(
        fresh_preview.binding.canonical_root,
        canonical_root_b.to_string_lossy()
    );
    let fresh_selector = Selector::Raw;
    let fresh_body = create_body(
        &stack.claim,
        &fresh_preview,
        fresh_title,
        "fresh-root-b-key",
        &fresh_selector,
    );
    let response = post_exact_body(&stack.client, &stack.helm().base, fresh_body).await;
    let status = response.status();
    let text = response.text().await.expect("read fresh-B response");
    assert!(status.is_success(), "fresh root-B create failed: {text}");
    let fresh: SessionInfo = serde_json::from_str(&text).expect("fresh-B session JSON");
    assert_eq!(fresh.cwd, fresh_preview.binding.cwd);
    assert_eq!(
        directory_names(stack.root_b.path()),
        std::slice::from_ref(&fresh_preview.binding.basename)
    );
    // The fixture executable counts launches across the whole test: every
    // accepted case launched once, so this create is the next one.
    let fresh_generation = u32::try_from(cases.len() + 1).unwrap();
    let fresh_case = AcceptedCase::new(
        fresh_title,
        fresh_selector,
        fresh_generation,
        Vec::new(),
        fresh_preview,
        fresh.clone(),
    );
    assert_case_metadata(&fresh, &fresh_case);
    let argv = await_prepared(&stack, &fresh, &stack.hook_b(), fresh_generation).await;
    assert_process_argv(&fresh_case, &argv);
    assert_eq!(hook_count(&stack.hook_b(), &fresh.cwd), 1);
    assert_eq!(directory_names(stack.root_a.path()), expected_a);
}

/// A completed managed checkout can still answer a lost reply after its
/// declaration is retired. Refusing that key would strand completed work,
/// while admitting it afresh would clone again and run another agent.
#[farhelm_testtrace::test]
async fn a_completed_old_grok_checkout_replays_without_another_launch() {
    let mut stack = CheckoutStack::start().await;
    let title = "grok-replay";
    let preview = preview(&stack, title).await;
    let mut request: Value = serde_json::from_slice(&create_body(
        &stack.claim,
        &preview,
        title,
        "saved-checkout",
        &Selector::Raw,
    ))
    .unwrap();
    let executable = stack.fake.grok_program();
    request["command"] = json!({
        "command": format!("{} {{farhelm_args}}", shell_words::quote(path_text(&executable))),
        "agent": "grok-build", "yolo": false,
    });
    let (status, body) = post(
        &stack.client,
        &format!("{}/api/sessions", stack.helm().base),
        request.clone(),
    )
    .await;
    assert!(status.is_success(), "{body}");
    let first: SessionInfo = serde_json::from_str(&body).unwrap();
    assert!(first.launch.is_grok_build());
    let hook = stack.hook_a();
    // Nothing but what Farhelm adds for Grok: its backend option and its
    // instructions. The adopted terminal must still show the same below.
    let farhelms = [
        "--no-leader",
        "--rules",
        farhelm_supervisor::agent_kind::INSTRUCTIONS_POINTER,
    ];
    let argv = await_prepared(&stack, &first, &hook, 1).await;
    assert_eq!(shell_words::split(&argv).unwrap(), farhelms);
    let id = bare_session_id(&first.id);
    let files = directory_names(stack.root_a.path());
    assert_eq!(files, [preview.binding.basename]);
    assert!(first.working_copy.is_some());

    // The user's command is unchanged across the upgrade. Restore the old
    // declaration in every durable copy, including the original request
    // identity nested in the checkout fingerprint. Replacing the one word
    // keeps the rest of the byte-compared encodings intact.
    stack.configure_b().await;
    stack.helm.take().unwrap().stop().await;
    // Drop the child handle (kill-on-drop) but keep its state and hosts.
    let state = {
        let predecessor = stack.supervisor;
        predecessor.state
    };
    crate::create_idempotency::wait_for_state_dir_claim_release(
        state.path(),
        tokio::time::Instant::now() + REAL_STACK_SETTLE,
    )
    .await;
    {
        let db = farhelm_supervisor::db::open_private_existing(
            &state.path().join("supervisor.db"),
            "saved Grok checkout",
        )
        .unwrap();
        for sql in [
            "UPDATE sessions SET session_launch = replace(session_launch, 'grok-build', 'grok')
             WHERE id = ?1 AND instr(session_launch, 'grok-build') > 0",
            "UPDATE create_reservations SET fingerprint = replace(fingerprint, 'grok-build', 'grok')
             WHERE session_id = ?1 AND state = 'created' AND instr(fingerprint, 'grok-build') > 0",
            "UPDATE working_copies SET preparation_snapshot = replace(preparation_snapshot, 'grok-build', 'grok')
             WHERE origin_session_id = ?1 AND instr(preparation_snapshot, 'grok-build') > 0",
        ] {
            assert_eq!(db.execute(sql, [&id]).unwrap(), 1, "{sql}");
        }
    }
    let supervisor =
        supervisor_process_on_state(state, stack.git.supervisor_environment(&stack.fake)).await;
    let state = supervisor.state.path();
    wait_for_supervisor_ready(state).await;
    let helm = start_helm(state).await;
    let client = helm.client();
    assert_eq!(
        await_local_claim(&client, &helm.base).await.identity,
        stack.claim.identity
    );
    request["command"]["agent"] = json!("grok");
    let (status, body) = post(&client, &format!("{}/api/sessions", helm.base), request).await;
    assert!(status.is_success(), "replay: {status} {body}");
    let replay: SessionInfo = serde_json::from_str(&body).unwrap();
    assert_eq!(replay.id, first.id);
    assert_eq!(replay.working_copy, first.working_copy);
    assert_eq!(replay.invocation, first.invocation);
    assert_eq!(replay.launch.agent_type(), Some(LaunchHarness::Grok));
    assert_eq!(directory_names(stack.root_a.path()), files);
    assert!(directory_names(stack.root_b.path()).is_empty());
    assert_eq!(hook_count(&hook, &first.cwd), 1);

    // Replay can finish while the successor still reports Unknown for
    // the adopted terminal. Wait for its own sampler before attaching.
    // The helm can show the cached status from before the upgrade.
    let observer = supervisor_client(state).await;
    let live = wait_for_live_status(&observer, &id, REAL_STACK_SETTLE.as_secs()).await;
    assert_eq!(live.launch, replay.launch);
    let argv = observed_argv_in_state(state, &id, 1).await;
    assert_eq!(shell_words::split(&argv).unwrap(), farhelms);
}

/// Read the accepted snapshot without migration or new resolution. A public
/// session reply does not expose the spare policy and cannot prove it froze.
async fn retained_checkout(
    stack: &CheckoutStack,
    session: &SessionInfo,
) -> farhelm_proto::ResolvedGithubCheckout {
    let store = farhelm_supervisor::store::SessionStore::open(
        &stack.supervisor.state.path().join("supervisor.db"),
        false,
    )
    .await
    .unwrap();
    let row = store
        .origin_working_copy(&bare_session_id(&session.id))
        .await
        .unwrap()
        .expect("accepted session has original working-copy provenance");
    let snapshot: farhelm_supervisor::working_copies::PreparationSnapshot = serde_json::from_str(
        row.preparation_snapshot
            .as_deref()
            .expect("accepted snapshot"),
    )
    .unwrap();
    snapshot.resolved
}

/// Atomic ready publication is stronger than session readiness. Inspect real
/// Git only after that boundary; polling repeatedly launching Git would hide
/// which process completed the clone and make failure diagnostics needlessly big.
async fn await_ready_spare(stack: &CheckoutStack, slot: &Path, hooks: usize) -> std::fs::File {
    use std::os::unix::fs::MetadataExt;
    wait_for_file(&slot.join(".git/HEAD"), REAL_STACK_SETTLE.as_secs()).await;
    stack.git.assert_clone(path_text(slot));
    assert_eq!(
        std::fs::read_to_string(slot.join(SENTINEL_NAME)).unwrap(),
        SENTINEL_CONTENT
    );
    assert!(
        !slot.join(".git/objects/info/alternates").exists(),
        "spare is an independent clone"
    );
    run_command(
        git_command(
            &stack.git.home,
            &stack.git.config,
            ["-C", path_text(slot), "fsck", "--no-dangling"],
        ),
        "verify published spare objects",
    );
    assert_eq!(
        std::fs::read_to_string(stack.hook_a())
            .unwrap()
            .lines()
            .count(),
        hooks,
        "background preparation must not run Farhelm's configured post-clone command"
    );
    // Retaining this CLOEXEC handle prevents inode reuse from making a later
    // ordinary clone look as though it moved the old spare's Git directory.
    let git_dir = std::fs::File::open(slot.join(".git")).unwrap();
    assert!(git_dir.metadata().unwrap().is_dir());
    assert_ne!(git_dir.metadata().unwrap().ino(), 0);
    git_dir
}

/// Start a distinct session and wait for both copies the cleanup tests exercise.
/// A live agent alone says nothing about whether the background build finished.
/// Each call starts one fake agent and runs the configured hook once, so its
/// generation is also the expected number of hook invocations.
async fn checkout_with_cached_copies(
    stack: &CheckoutStack,
    title: &str,
    generation: u32,
) -> (SessionInfo, PathBuf) {
    let accepted = preview(stack, title).await;
    let body = create_body(&stack.claim, &accepted, title, title, &Selector::Raw);
    let response = post_exact_body(&stack.client, &stack.helm().base, body).await;
    assert!(response.status().is_success(), "{response:?}");
    let session: SessionInfo = response.json().await.unwrap();
    assert_eq!(session.cwd, accepted.binding.cwd);
    await_prepared(stack, &session, &stack.hook_a(), generation).await;
    let slot = stack.root_a.path().join(".farhelm-spares/acme/bar");
    await_ready_spare(stack, &slot, generation as usize).await;
    (session, selected_cache(stack))
}

/// Check the selected repository itself. A permanent lock file survives even a
/// successful clear, so the existence of the owner directory proves little.
fn selected_cache(stack: &CheckoutStack) -> PathBuf {
    let owner = stack.supervisor.state.path().join("repo-cache/acme");
    let id = std::fs::read_to_string(owner.join("bar.git:current")).unwrap();
    let cache = owner.join(format!("bar.git:gen-{id}"));
    run_command(
        git_command(
            &stack.git.home,
            &stack.git.config,
            [
                "--git-dir",
                path_text(&cache),
                "cat-file",
                "-e",
                &stack.git.head,
            ],
        ),
        "verify the shared repository cache contains the source commit",
    );
    cache
}

/// Exercise R-9D6XX before another create could mask a missing notification
/// to the connected supervisor. The shared cache must stay usable.
#[farhelm_testtrace::test]
async fn switching_off_discards_only_the_ready_checkout() {
    let stack = CheckoutStack::start_with_default_spares().await;
    let (session, cache) = checkout_with_cached_copies(&stack, "before-switch", 1).await;
    let namespace = stack.root_a.path().join(".farhelm-spares/acme");
    stack.set_spare_enabled(false).await;

    // The save can answer before the worker starts. Waiting for an empty
    // namespace also catches a spare merely renamed to private trash.
    // Include the fixture's only host in timeout diagnostics since it
    // gets the notification only if connected at switch-off.
    wait_for_listing_with(
        || async {
            let hosts: Value = stack
                .client
                .get(format!("{}/api/hosts", stack.helm().base))
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            Ok((
                directory_names(&namespace),
                hosts["hosts"][0]["state"].clone(),
            ))
        },
        REAL_STACK_SETTLE.as_secs(),
        "switch-off clears the ready checkout and its private trash",
        |(names, _)| names.is_empty(),
    )
    .await;
    assert_eq!(selected_cache(&stack), cache);
    stack.git.assert_clone(&session.cwd);
}

/// One repository with both cached copies counts once. The reply must mean
/// both are gone, the existing session still has its Git objects (R-T14D8),
/// and another launch can populate both caches from scratch.
#[farhelm_testtrace::test]
async fn clearing_both_cached_copies_allows_a_fresh_checkout() {
    let stack = CheckoutStack::start_with_default_spares().await;
    let (first, old_cache) = checkout_with_cached_copies(&stack, "before-clear", 1).await;
    let response = stack
        .client
        .post(format!(
            "{}/api/hosts/{}/checkout-cache/clear",
            stack.helm().base,
            stack.claim.id,
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    let result: farhelm_proto::CheckoutCacheClearResult = response.json().await.unwrap();
    assert_eq!(result.failures, 0, "{:?}", result.first_error);
    assert_eq!(result.skipped_busy, 0);
    assert_eq!(result.cleared_repos, 1);
    assert!(directory_names(&stack.root_a.path().join(".farhelm-spares/acme")).is_empty());
    assert_eq!(
        directory_names(&stack.supervisor.state.path().join("repo-cache/acme")),
        ["bar.lock"],
    );
    run_command(
        git_command(
            &stack.git.home,
            &stack.git.config,
            ["-C", &first.cwd, "fsck", "--no-dangling"],
        ),
        "verify the working checkout without the shared cache",
    );
    let (second, new_cache) = checkout_with_cached_copies(&stack, "after-clear", 2).await;
    assert_ne!(second.cwd, first.cwd);
    assert_ne!(new_cache, old_cache);
}

/// The shipped default-on path must really move a published spare, replenish
/// it, and retain its accepted policy across lost delivery and a helm restart.
/// Git directory identity distinguishes a take from a content-identical clone;
/// the final new off-create must respect the setting saved after the take.
#[farhelm_testtrace::test]
async fn default_spares_are_taken_replenished_and_frozen_across_replay() {
    use std::os::unix::fs::MetadataExt;
    let mut stack = CheckoutStack::start_with_default_spares().await;
    assert!(
        stack.spare_enabled().await,
        "a fresh helm defaults on without a setting write"
    );
    let root = stack.root_a.path().canonicalize().unwrap();
    let namespace = root.join(".farhelm-spares/acme");
    let slot = namespace.join("bar");
    assert!(
        !slot.exists(),
        "premise: the first launch cannot take a spare"
    );
    let selector = Selector::Raw;
    let first_preview = preview(&stack, "first-clone").await;
    let first_body = create_body(
        &stack.claim,
        &first_preview,
        "first-clone",
        "first-spare-key",
        &selector,
    );
    let response = post_exact_body(&stack.client, &stack.helm().base, first_body).await;
    assert!(response.status().is_success());
    let first: SessionInfo = response.json().await.unwrap();
    let first_case = AcceptedCase::new(
        "first-clone",
        Selector::Raw,
        1,
        Vec::new(),
        first_preview,
        first.clone(),
    );
    let argv = await_prepared(&stack, &first, &stack.hook_a(), 1).await;
    assert_process_argv(&first_case, &argv);
    assert!(
        !Path::new(&first.cwd)
            .join(".git/objects/info/alternates")
            .exists()
    );
    let first_git = await_ready_spare(&stack, &slot, 1).await;
    let spare_identity = (
        first_git.metadata().unwrap().dev(),
        first_git.metadata().unwrap().ino(),
    );

    let second_preview = preview(&stack, "second-take").await;
    let body = create_body(
        &stack.claim,
        &second_preview,
        "second-take",
        "second-spare-key",
        &selector,
    );
    let unread = send_unread_create(&stack, &body).await;
    let second = await_server_session(&stack, "second-take").await;
    let second_case = AcceptedCase::new(
        "second-take",
        Selector::Raw,
        2,
        body.clone(),
        second_preview,
        second.clone(),
    );
    let argv = await_prepared(&stack, &second, &stack.hook_a(), 2).await;
    assert_process_argv(&second_case, &argv);
    drop(unread);
    let taken = std::fs::metadata(Path::new(&second.cwd).join(".git")).unwrap();
    assert_eq!(
        (taken.dev(), taken.ino()),
        spare_identity,
        "the second launch must move the ready spare"
    );
    let terminal =
        terminal_text_at(stack.supervisor.state.path(), &bare_session_id(&second.id)).await;
    assert!(terminal.contains("updating a checkout prepared earlier"));
    let replacement_git = await_ready_spare(&stack, &slot, 2).await;
    let replacement_identity = (
        replacement_git.metadata().unwrap().dev(),
        replacement_git.metadata().unwrap().ino(),
    );
    assert_ne!(
        replacement_identity, spare_identity,
        "taking a spare must leave a newly built replacement"
    );

    let frozen = retained_checkout(&stack, &second).await;
    assert!(frozen.keep_spare);
    stack.set_spare_enabled(false).await;
    stack.restart_helm().await;
    assert!(
        !stack.spare_enabled().await,
        "the global opt-out survives the helm restart"
    );
    let response = post_exact_body(&stack.client, &stack.helm().base, body).await;
    assert!(response.status().is_success());
    let replay: SessionInfo = response.json().await.unwrap();
    assert_case_metadata(&replay, &second_case);
    assert_eq!(
        retained_checkout(&stack, &second).await,
        frozen,
        "replay must not re-resolve a now-disabled setting"
    );
    assert_eq!(hook_count(&stack.hook_a(), &second.cwd), 1);
    assert_one_agent_execution(&stack, &second_case).await;

    let third_preview = preview(&stack, "third-off").await;
    let body = create_body(
        &stack.claim,
        &third_preview,
        "third-off",
        "third-spare-key",
        &selector,
    );
    let response = post_exact_body(&stack.client, &stack.helm().base, body).await;
    assert!(response.status().is_success());
    let third: SessionInfo = response.json().await.unwrap();
    let third_case = AcceptedCase::new(
        "third-off",
        Selector::Raw,
        3,
        Vec::new(),
        third_preview,
        third.clone(),
    );
    let argv = await_prepared(&stack, &third, &stack.hook_a(), 3).await;
    assert_process_argv(&third_case, &argv);
    assert!(!retained_checkout(&stack, &third).await.keep_spare);
    let third_git = std::fs::metadata(Path::new(&third.cwd).join(".git")).unwrap();
    assert_ne!(
        (third_git.dev(), third_git.ino()),
        replacement_identity,
        "the new off-create must never use the replacement"
    );
    assert!(
        !Path::new(&third.cwd)
            .join(".git/objects/info/alternates")
            .exists()
    );
    // The switch-off request can already have removed the replacement.
    // R-9D6XX also covers the case where the helm stopped before sending it.
    wait_for_listing_with(
        || async { Ok(directory_names(&namespace)) },
        REAL_STACK_SETTLE.as_secs(),
        "no spare or temporary entries remain after the off-create",
        |names| names.is_empty(),
    )
    .await;
    assert!(!slot.exists());
    assert_eq!(
        std::fs::read_to_string(stack.hook_a())
            .unwrap()
            .lines()
            .count(),
        3
    );
}
