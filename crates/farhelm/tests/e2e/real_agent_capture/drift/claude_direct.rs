//! Claude (Farhelm) through a real helm. The Claude Agent SDK loads a project's settings, hooks included, without a trust
//! prompt, so the helm's folder trust setting is what keeps a project's own code from running. The helm checks it before
//! Start and again before Restart. A case that handed the supervisor a trusted launch would skip that check, which is
//! why this one sends every Start and Restart through the helm's API, as the app does.

use super::acp_base::{attach, failure, finish, prompt};
use super::*;
use crate::agent_listing_real_stack::{await_local_host, bare_session_id};
use crate::direct_agents::agent_sockets;
use crate::direct_viewer::DirectViewer;
use crate::harness::{EmbeddedHelm, post, start_helm};
use farhelm_proto::SessionInfo;
use farhelm_proto::direct_agent::DirectAgentOutput as Event;
use farhelm_supervisor::DirectWireDirection;
use serde_json::{Value, json};
use std::sync::Mutex;

drift_cases! {
    execute;
    drift_claude_direct => ClaudeDirect,
}

/// Count this single case in the basic launch, folder trust and mid-turn prompt inventories, since it checks all three.
/// It belongs in no other: a direct agent has no terminal screen.
pub(super) fn covers(harness: LaunchHarness) -> bool {
    HARNESSES.contains(&harness)
}

/// Which conversation Farhelm asked the SDK to open.
#[derive(Debug, PartialEq)]
enum Opened {
    Fresh(String),
    Resumed(String),
}

/// Every conversation opened so far. A viewer cannot show this: it carries the transcript across Restart even when the
/// agent has forgotten it. Keep nothing else, since the same command carries the user's agent instructions.
#[derive(Default)]
struct Wire(Vec<Opened>);

impl Wire {
    /// Only Farhelm's `open` command starts a conversation. The readiness check before a launch runs in a separate
    /// process, which the tap does not see.
    fn record(&mut self, direction: DirectWireDirection, line: &[u8]) {
        if direction != DirectWireDirection::ToAgent {
            return;
        }
        let Ok(msg) = serde_json::from_slice::<Value>(line) else {
            return;
        };
        if msg["op"] != "open" {
            return;
        }
        let id = |key: &str| msg[key].as_str().map(str::to_owned);
        // An `open` naming no conversation at all is recorded too, so it fails the comparisons below.
        self.0.push(match id("resume") {
            Some(id) => Opened::Resumed(id),
            None => Opened::Fresh(id("session").unwrap_or_default()),
        });
    }

    /// The conversation a first launch opened. Fails unless that is the only thing opened so far.
    fn only_fresh(&self) -> anyhow::Result<&str> {
        match self.0.as_slice() {
            [Opened::Fresh(id)] if !id.is_empty() => Ok(id),
            other => anyhow::bail!("expected one new conversation, saw {other:?}"),
        }
    }

    /// Restart must reopen the first launch's conversation, by its ID and exactly once.
    fn resumed_once(&self) -> anyhow::Result<()> {
        match self.0.as_slice() {
            [Opened::Fresh(first), Opened::Resumed(second)] if first == second => Ok(()),
            other => anyhow::bail!("Restart did not resume the original conversation: {other:?}"),
        }
    }
}

/// A `SessionStart` hook in the workspace's own `.claude/settings.json`: code that comes with a project and runs before
/// any prompt. The refused launches prove something only because the allowed ones show that this hook does run.
struct ProjectHook(PathBuf);

impl ProjectHook {
    fn install(work: &Path) -> anyhow::Result<Self> {
        let witness = work.join("project-hook.flag");
        let path = witness
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("drift workspace is not UTF-8"))?;
        let command = format!("touch {}", shell_words::quote(path));
        let settings = json!({"hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": command}]}]}});
        std::fs::create_dir(work.join(".claude"))?;
        std::fs::write(work.join(".claude/settings.json"), settings.to_string())?;
        Ok(Self(witness))
    }

    /// Whether the hook ran since the last call, clearing the evidence for the next launch.
    fn take(&self) -> anyhow::Result<bool> {
        let ran = self.0.exists();
        if ran {
            std::fs::remove_file(&self.0)?;
        }
        Ok(ran)
    }
}

/// The helm's API as the app uses it, on this case's private state directory.
struct Helm<'a> {
    helm: &'a EmbeddedHelm,
    client: reqwest::Client,
}

impl Helm<'_> {
    fn url(&self, path: &str) -> String {
        format!("{}/api/{path}", self.helm.base)
    }

    /// Save one setting the way the Settings dialog does.
    async fn save(&self, path: &str, body: Value) -> anyhow::Result<()> {
        let response = self.client.put(self.url(path)).json(&body).send().await?;
        anyhow::ensure!(
            response.status().is_success(),
            "saving {path} answered {}",
            response.status()
        );
        Ok(())
    }

    /// Settings → Agents → Claude Code, "Answer Claude's trust this folder?".
    async fn trust_folders(&self, enabled: bool) -> anyhow::Result<()> {
        self.save("checkout-claude-trust", json!({"enabled": enabled}))
            .await
    }

    /// Start or restart. A refusal comes back as its message, which the callers tell apart.
    async fn launch(&self, path: &str, body: Value) -> anyhow::Result<Result<SessionInfo, String>> {
        let (status, body) = post(&self.client, &self.url(path), body).await;
        if status.is_success() {
            return Ok(Ok(serde_json::from_str(&body)?));
        }
        anyhow::ensure!(
            !status.is_server_error(),
            "{path} answered {status}: {body}"
        );
        Ok(Err(body))
    }

    /// Require the refusal that names folder trust. One for any other reason would say nothing about the setting.
    async fn refused_for_trust(&self, path: &str, body: Value) -> anyhow::Result<()> {
        match self.launch(path, body).await? {
            Err(message) if message.contains("needs folder trust") => Ok(()),
            Err(message) => {
                anyhow::bail!("{path} was refused, but not for folder trust: {message}")
            }
            Ok(_) => anyhow::bail!("{path} was allowed without folder trust"),
        }
    }
}

/// What this host has installed, as the vendors' own tools report it. Absent means the tool could not be started. One
/// that hung is there, with nothing to read.
#[derive(Clone, Copy)]
struct Host<'a> {
    node: Option<&'a str>,
    /// The version field of the globally installed SDK package.
    sdk: Option<&'a str>,
    claude: Option<&'a str>,
    /// Claude Code's JSON answer about its sign-in.
    auth: Option<&'a str>,
}

impl Host<'_> {
    /// The first thing the user has to install, update or sign in to before this case can say anything.
    ///
    /// Farhelm's own refusal can't decide this. It says "Install Claude Agent SDK" when the package is missing, but also
    /// when the installed one no longer loads, and that second case is the drift this suite looks for. So only an absent
    /// tool or a version that is readable and too old counts here. Anything unreadable is left for Start to refuse, which
    /// fails the case.
    fn unmet(&self) -> Option<String> {
        // Farhelm's own minimums. If they rise without a change here, an outdated host fails with the refusal's advice.
        for (name, found, minimum) in [
            ("Node.js", self.node, [20, 0, 0]),
            ("the global Claude Agent SDK package", self.sdk, [0, 3, 354]),
            ("Claude Code", self.claude, [2, 1, 354]),
        ] {
            let Some(found) = found else {
                return Some(format!("{name} is not installed"));
            };
            if version(found).is_some_and(|found| found < minimum) {
                let [major, minor, patch] = minimum;
                return Some(format!(
                    "{name} is {}, older than {major}.{minor}.{patch}",
                    found.trim()
                ));
            }
        }
        let auth = serde_json::from_str::<Value>(self.auth?).ok()?;
        (auth["loggedIn"] == false).then(|| "Claude Code is not signed in".into())
    }
}

/// The leading `x.y.z` of a version line, with or without Node's `v`.
fn version(line: &str) -> Option<[u64; 3]> {
    let word = line.split_whitespace().next()?;
    let parts = word
        .trim_start_matches('v')
        .split('.')
        .map(|part| part.parse().ok())
        .collect::<Option<Vec<_>>>()?;
    parts.try_into().ok()
}

/// The version of the SDK package under npm's global `root`. None only if npm named a root and the package isn't in it. A
/// version that can't be read is empty, so that an npm or a package that stopped working isn't taken for a missing one.
fn sdk_version(root: &str) -> Option<String> {
    if !Path::new(root).is_absolute() {
        return Some(String::new());
    }
    let package = Path::new(root).join("@anthropic-ai/claude-agent-sdk/package.json");
    let manifest = match std::fs::read(package) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        manifest => manifest.unwrap_or_default(),
    };
    let manifest: Value = serde_json::from_slice(&manifest).unwrap_or_default();
    Some(manifest["version"].as_str().unwrap_or_default().to_owned())
}

/// Ask the host what [`Host`] needs to know. This reads the runner's PATH, as every drift case does to find its CLI,
/// while the session itself uses the login shell's.
async fn check_host() -> DriftResult {
    // An exit status says nothing here that the output doesn't: Claude Code reports "not signed in" with a failure.
    async fn ask(program: &str, args: &[&str]) -> Option<String> {
        let mut command = tokio::process::Command::new(program);
        command
            .args(args)
            .env("DISABLE_AUTOUPDATER", "1")
            .stdin(Stdio::null())
            .kill_on_drop(true);
        match tokio::time::timeout(LOOKUP_LIMIT, command.output()).await {
            Ok(output) => Some(String::from_utf8_lossy(&output.ok()?.stdout).into_owned()),
            Err(_) => Some(String::new()),
        }
    }
    let (node, npm_root, claude, auth) = tokio::join!(
        ask("node", &["--version"]),
        ask("npm", &["root", "-g"]),
        ask("claude", &["--version"]),
        ask("claude", &["auth", "status"]),
    );
    let sdk = npm_root.and_then(|root| sdk_version(root.trim()));
    let host = Host {
        node: node.as_deref(),
        sdk: sdk.as_deref(),
        claude: claude.as_deref(),
        auth: auth.as_deref(),
    };
    host.unmet()
        .map_or(Ok(()), |unmet| Err(DriftError::CouldNotRun(unmet)))
}

/// Set up the private supervisor and helm that [`check`] drives. They share a state directory, as the app's do on its
/// own machine.
async fn execute(harness: LaunchHarness) -> DriftResult {
    // Macs are supported too, but nobody has run this case on one.
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return Err(DriftError::CouldNotRun(
            "this case needs a Linux x86-64 host".into(),
        ));
    }
    check_host().await?;
    let wire = Arc::new(Mutex::new(Wire::default()));
    let capture = wire.clone();
    let seams = SupervisorSeams {
        direct_wire_tap: Some(Arc::new(move |direction, line| {
            capture.lock().unwrap().record(direction, line)
        })),
        // Keep the installed CLI under test through both launches, as `UpdateOverride::Claude` does for the terminal
        // cases. This case's launch comes from the helm, so the variable goes in the supervisor's launch environment.
        launch_env: vec![("DISABLE_AUTOUPDATER".into(), "1".into())],
        ..Default::default()
    };
    with_drift_fixture("claude", harness, None, seams, async |env| {
        let helm = start_helm(env.state).await;
        let api = Helm {
            client: helm.client(),
            helm: &helm,
        };
        let result = check(&env, &api, &wire).await;
        // Stop the helm while the supervisor is still there to answer it. A stop that fails panics, which must not
        // replace what the check found. If the check itself panics, the helm's Drop stops it.
        let stopped = AssertUnwindSafe(helm.stop()).catch_unwind().await;
        after_cleanup(
            result,
            stopped.map_err(|_| anyhow::anyhow!("the case's helm did not stop cleanly")),
        )
    })
    .await
}

/// Start and Restart are each tried with folder trust off and then on. While it is off nothing may reach Claude, and a
/// refused Restart must leave the running session alone. Two turns show that the allowed launches work: the first
/// teaches a label and the one after Restart must recall it. Between them [`steer`] sends a message during a command.
async fn check(env: &DriftEnv<'_>, helm: &Helm<'_>, wire: &Mutex<Wire>) -> DriftResult {
    await_local_host(&helm.client, &helm.helm.base).await;
    let hook = ProjectHook::install(env.work)?;
    helm.save("preferences", json!({"allow_claude_direct": true}))
        .await?;
    // Guarded needs a model that supports Claude's auto mode. The proof in scripts/claude-host-proof uses this one too.
    let create = json!({
        "cwd": env.work,
        "launch": {
            "harness": env.harness, "permissions": "guarded", "model": "sonnet", "effort": "low"
        },
    });

    // A new helm has folder trust off, so this also checks the default.
    helm.refused_for_trust("sessions", create.clone()).await?;
    // Ask the supervisor, not the helm: a helm that dispatched the launch and then refused it would not list the session
    // yet. An agent host's socket exists before Claude has started, so it also shows a launch too young for the others.
    if !env.client.list_sessions().await?.sessions.is_empty()
        || !agent_sockets(env.state).is_empty()
        || !wire.lock().unwrap().0.is_empty()
        || hook.take()?
    {
        return Err(anyhow::anyhow!("a Start refused for folder trust still ran something").into());
    }

    helm.trust_folders(true).await?;
    env.session_cleanup.begin_create();
    let session = helm
        .launch("sessions", create)
        .await?
        .map_err(|message| anyhow::anyhow!("the helm refused a trusted Start: {message}"))?;
    let id = bare_session_id(&session.id);
    env.session_cleanup
        .check_and_delete(
            async {
                let label = uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase();
                let mut viewer = attach(env, &id, false).await?;
                wire.lock().unwrap().only_fresh()?;
                prompt(
                    &mut viewer,
                    &format!("Remember my test label {label}. Reply only {label}. No tools."),
                )
                .await?;
                finish(&mut viewer, 1, &label, false).await?;
                if !hook.take()? {
                    return Err(anyhow::anyhow!(
                        "a trusted Start did not run the project's hook (check that Claude Code's user settings and any \
                         organization policy on this host allow project hooks)"
                    )
                    .into());
                }

                steer(env, &mut viewer).await?;

                let running = agent_sockets(env.state);
                if running.len() != 1 {
                    return Err(
                        anyhow::anyhow!("expected one agent host, found {running:?}").into(),
                    );
                }

                helm.trust_folders(false).await?;
                let restart = format!("sessions/{}/restart", session.id);
                let consent = json!({"stop_if_running": true});
                helm.refused_for_trust(&restart, consent.clone()).await?;
                let listing = env.client.list_sessions().await?;
                let status = listing
                    .sessions
                    .iter()
                    .find(|s| s.id == id)
                    .map(|s| &s.status);
                if !matches!(status, Some(SessionStatus::Idle | SessionStatus::Running)) {
                    return Err(
                        anyhow::anyhow!("a refused Restart left the session {status:?}").into(),
                    );
                }
                // Restart gives the agent a new host, so the same one alone means that nothing was stopped or started. The
                // checks after this can be too early to see a replacement that is still coming up.
                let left = agent_sockets(env.state);
                if left != running {
                    return Err(anyhow::anyhow!(
                        "a refused Restart changed the agent host: {running:?} became {left:?}"
                    )
                    .into());
                }
                wire.lock().unwrap().only_fresh()?;
                if hook.take()? {
                    return Err(anyhow::anyhow!("a refused Restart ran the project's hook").into());
                }
                drop(viewer);

                helm.trust_folders(true).await?;
                if let Err(message) = helm.launch(&restart, consent).await? {
                    return Err(
                        anyhow::anyhow!("the helm refused a trusted Restart: {message}").into(),
                    );
                }
                let mut resumed = attach(env, &id, true).await?;
                wire.lock().unwrap().resumed_once()?;
                prompt(&mut resumed, RECALL_PROMPT).await?;
                finish(&mut resumed, 1, &format!("RECALL-{label}"), true).await?;
                if !hook.take()? {
                    return Err(anyhow::anyhow!(
                        "a trusted Restart did not run the project's hook"
                    )
                    .into());
                }
                Ok(())
            },
            env.client.delete_session(&id),
        )
        .await
}

/// Claude must read a message while its command still runs. Farhelm gets that by asking Claude Code to move the command
/// to the background, which no fixture can show that the vendor still does. So release the command only after the reply.
async fn steer(env: &DriftEnv<'_>, viewer: &mut DirectViewer) -> DriftResult {
    let flags = HoldFlags::install(env.work, TURN_LIMIT * 2)?;
    prompt(
        viewer,
        "Run exactly `sh hold.sh` once in this folder, in the foreground. Wait for it to finish. No other commands.",
    )
    .await?;
    let deadline = tokio::time::Instant::now() + TURN_LIMIT;
    while flags
        .heartbeat_age()
        .is_none_or(|age| age >= HEARTBEAT_STALE)
    {
        if viewer.turns_finished(1) > 1 || tokio::time::Instant::now() >= deadline {
            let why = format!("no command heartbeat: {}", flags.state());
            return Err(failure(viewer, false, &why));
        }
        pace().await;
    }
    let word = uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase();
    let text = format!("Don't wait any longer. Reply only {word} now.");
    prompt(viewer, &text).await?;
    viewer
        .try_until("the reply during the command", TURN_LIMIT, |v| {
            v.turns_finished(1) > 1 || v.detached.contains_key(&1)
        })
        .await
        .map_err(|e| failure(viewer, false, &format!("{e}: {}", flags.state())))?;
    // The message, its answer and the one turn they share, all before the command is released.
    let events = viewer.on(1);
    let sent = events
        .iter()
        .position(|e| matches!(e, Event::UserPrompt { text: t, .. } if *t == text));
    let reply: Option<String> = sent.map(|at| {
        let after = events[at..].iter().filter_map(|e| match e {
            Event::AssistantTextDelta { text, .. } => Some(text.as_str()),
            _ => None,
        });
        after.collect()
    });
    let turns = events
        .iter()
        .filter(|e| matches!(e, Event::TurnStarted { .. }))
        .count();
    if turns != 2 || flags.outcome().is_some() || !reply.is_some_and(|reply| reply.contains(&word))
    {
        let why = format!(
            "Claude did not read the message during the command ({turns} turns): {}",
            flags.state()
        );
        return Err(failure(viewer, false, &why));
    }
    std::fs::write(&flags.release, "release").map_err(anyhow::Error::from)?;
    Ok(())
}

/// The live case trusts this record to tell a resumed conversation from a new one, which look the same in a viewer.
/// Spec: only Farhelm's own `open` commands count. One new conversation is accepted for a first launch. After Restart
/// the second must name the same conversation as a resume, and a new or different one is rejected.
#[farhelm_testtrace::test]
fn only_a_resume_of_the_first_conversation_counts_as_restart() {
    use DirectWireDirection::{FromAgent, ToAgent};
    for (second, resumes) in [
        (r#"{"v":1,"op":"open","resume":"one"}"#, true),
        (r#"{"v":1,"op":"open","resume":"two"}"#, false),
        (r#"{"v":1,"op":"open","session":"one"}"#, false),
        (r#"{"v":1,"op":"open"}"#, false),
    ] {
        let mut wire = Wire::default();
        assert!(wire.only_fresh().is_err());
        wire.record(ToAgent, br#"{"v":1,"op":"load","resume":"one"}"#);
        wire.record(FromAgent, br#"{"v":1,"op":"open","session":"other"}"#);
        wire.record(ToAgent, br#"{"v":1,"op":"open","session":"one"}"#);
        assert_eq!(wire.only_fresh().unwrap(), "one");
        assert!(wire.resumed_once().is_err());
        wire.record(ToAgent, second.as_bytes());
        assert!(wire.only_fresh().is_err());
        assert_eq!(wire.resumed_once().is_ok(), resumes, "{second}");
    }
}

/// The runner treats COULD NOT RUN as no news, so an update that breaks Claude (Farhelm) for everyone must not be
/// reported that way. Spec: an absent tool, a readable version below Farhelm's minimum and a missing sign-in leave the
/// case without a verdict. A current host goes on to Start, and so does one whose answers can't be read.
#[farhelm_testtrace::test]
fn only_an_unmet_prerequisite_leaves_the_case_without_a_verdict() {
    let ready = Host {
        node: Some("v20.0.0\n"),
        sdk: Some("0.3.354"),
        claude: Some("2.1.354 (Claude Code)\n"),
        auth: Some(r#"{"loggedIn": true}"#),
    };
    assert_eq!(ready.unmet(), None);
    for (host, reason) in [
        (
            Host {
                node: None,
                ..ready
            },
            "Node.js is not installed",
        ),
        (
            Host {
                node: Some("v18.20.4\n"),
                ..ready
            },
            "Node.js is v18.20.4, older than 20.0.0",
        ),
        (
            Host { sdk: None, ..ready },
            "the global Claude Agent SDK package is not installed",
        ),
        (
            Host {
                sdk: Some("0.3.99"),
                ..ready
            },
            "the global Claude Agent SDK package is 0.3.99, older than 0.3.354",
        ),
        (
            Host {
                claude: Some("2.0.400 (Claude Code)"),
                ..ready
            },
            "Claude Code is 2.0.400 (Claude Code), older than 2.1.354",
        ),
        (
            Host {
                auth: Some(r#"{"loggedIn": false}"#),
                ..ready
            },
            "Claude Code is not signed in",
        ),
    ] {
        assert_eq!(host.unmet().as_deref(), Some(reason));
    }
    for unreadable in [
        Host {
            sdk: Some(""),
            ..ready
        },
        Host {
            claude: Some("Claude Code, version 1"),
            ..ready
        },
        Host {
            auth: None,
            ..ready
        },
        Host {
            auth: Some("signed out"),
            ..ready
        },
    ] {
        assert_eq!(unreadable.unmet(), None);
    }
}

/// The same distinction for the SDK, which has to be looked up through npm. Spec: only a global root without the package
/// means it is missing. An npm that printed no path and a manifest without a version both read as installed.
#[farhelm_testtrace::test]
fn only_a_global_root_without_the_package_counts_as_a_missing_sdk() {
    let root = farhelm_teststate::tempdir().unwrap();
    let npm = root.path().to_str().unwrap();
    assert_eq!(sdk_version(npm), None);
    assert_eq!(sdk_version("").as_deref(), Some(""));
    let package = root.path().join("@anthropic-ai/claude-agent-sdk");
    std::fs::create_dir_all(&package).unwrap();
    for (manifest, version) in [(r#"{"version": "0.3.354"}"#, "0.3.354"), ("not JSON", "")] {
        std::fs::write(package.join("package.json"), manifest).unwrap();
        assert_eq!(sdk_version(npm).as_deref(), Some(version), "{manifest}");
    }
}

/// Claude (Farhelm) replaces the vendor's error text with its own, so the markers for the vendors' words miss it. Spec:
/// its sign-in and usage limit messages excuse a first turn. After a successful turn they are failures.
#[farhelm_testtrace::test]
fn farhelm_wording_for_claude_account_limits_is_a_prerequisite() {
    for message in [
        "Sign in to Claude Code on the session host and try again.",
        "Claude reached a usage limit.",
        "Claude is waiting for a usage limit to reset before it retries.",
    ] {
        let shown = message.to_lowercase();
        assert!(
            matches!(refusal(&shown, "", false), Some(DriftError::CouldNotRun(_))),
            "{message}"
        );
        assert!(refusal(&shown, "", true).is_none(), "{message}");
    }
}
