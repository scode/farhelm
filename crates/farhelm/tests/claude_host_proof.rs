//! Opt-in experiment with the real agent host and launch shim. The test
//! replaces the supervisor's host connection. No Claude supervisor driver
//! exists here, and only the isolated runner may select the SDK backend.

mod terminal_host_support;

use agent_host::protocol::{ChildExit, Info, InputOutcome, Spawn, StdinState, Stream};
use farhelm_supervisor::hosts::agent_client::{AgentConnection, AgentEvent, CheckpointReply};
use farhelm_supervisor::hosts::{ClientDeadlines, HostProcess, ensure_agents_dir};
use farhelm_supervisor::launch::{
    LaunchSpec, protocol_stdio_command, status_path_for_spec, window_command,
};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use terminal_host_support::{WAIT, eventually, farhelm, poll_until, start_raw_agent_host};
use tokio::time::timeout;
use uuid::Uuid;

const MAX_LINE: usize = 8192;
const STARTUP: Duration = Duration::from_secs(45);
const TURN: Duration = Duration::from_secs(60);

/// The runner stages every executable and module outside the sample project.
/// No PATH fallback to an installed CLI or Deno, even for scripted runs.
fn staged(name: &str) -> String {
    let path = std::env::var(name).unwrap_or_else(|_| panic!("missing {name}"));
    assert!(Path::new(&path).is_absolute(), "{name} must be absolute");
    path
}

/// Keep the socket inside a TestDir so an assertion failure still shuts
/// down the daemon. Its child has a separate process group which belongs
/// to this run, even if a descendant keeps running after the helper exits.
struct Fixture {
    _state: Option<farhelm_teststate::TestDir>,
    socket: PathBuf,
    work: PathBuf,
    status: PathBuf,
    generation: String,
    group: Option<i32>,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(group) = self.group {
            // SAFETY: the host started this group for this test alone.
            unsafe { libc::kill(-group, libc::SIGKILL) };
        }
        if let Ok(reason) = fs::read_to_string(&self.status) {
            eprintln!("launch shim failure: {reason}");
        }
    }
}

impl Fixture {
    /// Start a controlled login shell without ambient startup files. Keep
    /// the wrapper quiet so its output cannot corrupt the frames (R-HRGEV).
    async fn start() -> Self {
        // Keep socket paths short on macOS and skip sweeping unrelated test directories.
        let state = farhelm_teststate::tempdir_in(Path::new("/tmp")).unwrap();
        let root = state.path().canonicalize().unwrap();
        Self::start_in(root, Uuid::new_v4().to_string(), Some(state)).await
    }

    /// On the worker, the coordinator keeps the directory guard across
    /// SSH logouts. For local cases the fixture owns the guard directly.
    async fn start_in(
        root: PathBuf,
        generation: String,
        state: Option<farhelm_teststate::TestDir>,
    ) -> Self {
        let socket = ensure_agents_dir(&root).unwrap().join("proof");
        let work = root.join("project");
        let home = root.join("home");
        let config = root.join("config");
        for dir in [&work, &home, &config] {
            fs::create_dir(dir).unwrap();
        }

        let backend = std::env::var("FH_PROOF_BACKEND").unwrap();
        let mut env = vec![
            "PATH=/usr/bin:/bin".to_owned(),
            format!("HOME={}", home.display()),
            format!("CLAUDE_CONFIG_DIR={}", config.display()),
            "HISTFILE=/dev/null".to_owned(),
            "DENO_NO_UPDATE_CHECK=1".to_owned(),
            "NO_COLOR=1".to_owned(),
        ];
        match backend.as_str() {
            "scripted" => {}
            "sdk" => {
                assert_eq!(std::env::var("FH_PROOF_ISOLATED").as_deref(), Ok("1"));
                env.push("FH_PROOF_ISOLATED=1".to_owned());
                env.push(format!("FH_PROOF_TRUSTED_PROJECT={}", work.display()));
                for key in ["FH_PROOF_SDK", "FH_PROOF_CLI"] {
                    env.push(format!("{key}={}", staged(key)));
                }
            }
            _ => panic!("unknown backend"),
        }
        // Pass the expected directory as Bash $0. The shim starts one
        // directory above it, so a skipped chdir fails before Deno starts.
        let mut argv = vec![
            "/bin/bash".into(),
            "-c".into(),
            r#"test "$PWD" = "$0" || exit 90; exec "$@""#.into(),
            work.to_str().unwrap().into(),
            staged("FH_PROOF_DENO"),
            "run".into(),
            "--no-config".into(),
            "--no-lock".into(),
            "--no-npm".into(),
            "--cached-only".into(),
            "-A".into(),
        ];
        if backend == "sdk" {
            let sdk = PathBuf::from(staged("FH_PROOF_SDK"));
            let map = sdk.with_file_name("imports.json");
            argv.push(format!("--import-map={}", map.display()));
        }
        argv.extend([
            format!("{}/helper.ts", staged("FH_PROOF_DIR")),
            backend,
            generation.clone(),
            work.to_str().unwrap().into(),
            "1".into(),
        ]);
        let program = farhelm();
        let path = root.join("proof.json");
        let status = status_path_for_spec(&path);
        let spec = LaunchSpec {
            argv,
            working_directory: Some(work.clone()),
            status_file: status.clone(),
            session_id: generation.clone(),
            session_token: "dummy".into(),
            supervisor_sock: root.join("unused.sock"),
            farhelm_bin_dir: program.parent().unwrap().into(),
            protocol_stdio: true,
            scope_waypoint_expected: false,
            claude_workspace_trust: false,
            records_grok_trust: false,
            restore_claude_endpoint: false,
            require_grok_build: false,
            preparation: None,
            browser_command: None,
            profile: None,
            container: None,
            env: vec![],
        };
        fs::write(&path, serde_json::to_vec(&spec).unwrap()).unwrap();
        let mut window = window_command("/bin/bash", &program, &path, vec![]);
        window.splice(1..1, ["--noprofile".into(), "--norc".into()]);
        let spawn = Spawn {
            argv: protocol_stdio_command(&program, window)
                .into_iter()
                .map(String::into_bytes)
                .collect(),
            cwd: root.to_str().unwrap().as_bytes().to_vec(),
            env: env.into_iter().map(String::into_bytes).collect(),
            journal_cap: 64 * 1024,
            tag: generation.as_bytes().to_vec(),
            initial_checkpoint: None,
        };
        start_raw_agent_host(&socket, &spawn).await;
        Self {
            _state: state,
            socket,
            work,
            status,
            generation,
            group: None,
        }
    }

    /// The backend writes this independently of the helper's stdout.
    /// A protocol reply alone cannot establish what the provider saw.
    fn check_counts(&self, prompts: u64, denied: u64) {
        let peer: Value =
            serde_json::from_slice(&fs::read(self.work.join("peer.json")).unwrap()).unwrap();
        assert_eq!(peer["prompts"], prompts);
        assert_eq!(peer["requests"], prompts + denied, "{peer}");
        assert_eq!(peer["rejected"], 0, "{peer}");
        assert_eq!(peer["denials"], denied);
        assert_eq!(peer["errors"], denied);
        assert!(!self.work.join("forbidden.txt").try_exists().unwrap());
    }
}

/// Count stderr toward the checkpoint offset (R-02TNB), retaining
/// only a diagnostic tail. Parse frames from stdout alone.
#[derive(Default)]
struct Reader {
    offset: u64,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    exit: Option<ChildExit>,
    closed: [bool; 2],
}

impl Reader {
    /// Requests can deliver records before their reply. Apply those in
    /// exactly the same order as records delivered by next_event.
    fn apply(&mut self, event: AgentEvent) {
        match event {
            AgentEvent::Output {
                offset,
                stream,
                data,
            } => {
                assert_eq!(self.offset, offset);
                self.offset += data.len() as u64;
                match stream {
                    Stream::Stdout => {
                        self.stdout.extend(data);
                        // A withdrawal and its delayed snapshot may arrive together.
                        assert!(self.stdout.len() <= 2 * (MAX_LINE + 1));
                    }
                    Stream::Stderr => {
                        self.stderr.extend(data);
                        self.stderr.drain(..self.stderr.len().saturating_sub(4096));
                    }
                }
            }
            AgentEvent::InputAcknowledged { outcome, .. } => {
                assert_eq!(outcome, InputOutcome::Written)
            }
            AgentEvent::StreamClosed { stream, .. } => self.closed[stream as usize] = true,
            AgentEvent::Exited { exit, .. } => self.exit = Some(exit),
            other => panic!("unexpected record: {other:?}"),
        }
    }
}

/// One replaceable client. A new client starts with no parser state.
struct Client {
    host: AgentConnection,
    reader: Reader,
}

impl Client {
    /// Initial attachment requires a live helper. Replaying an ended
    /// generation must never register its old pid as a new cleanup target.
    async fn attach(run: &mut Fixture) -> (Self, Info) {
        let (client, info) = Self::adopt(run).await;
        assert_eq!(info.child_exit, None);
        assert_eq!(info.stdin, StdinState::Open);
        let group = i32::try_from(info.child_pid).unwrap();
        assert!(group > 1);
        assert_eq!(*run.group.get_or_insert(group), group);
        (client, info)
    }

    /// connect_with negotiates v1, takes over and asks Info before reading.
    async fn adopt(run: &Fixture) -> (Self, Info) {
        let (mut host, info) =
            AgentConnection::connect_with(&run.socket, ClientDeadlines::default())
                .await
                .unwrap();
        assert_eq!(info.tag, run.generation.as_bytes());
        assert!(info.input_written <= info.input_accepted);
        host.start_read(info.checkpoint_offset).await.unwrap();
        let reader = Reader {
            offset: info.checkpoint_offset,
            ..Reader::default()
        };
        (Self { host, reader }, info)
    }

    /// Send a line in one host Input. Check the peer separately for
    /// application, even after an acknowledgment (R-2EFTN).
    async fn send(&mut self, run: &Fixture, mut value: Value) -> u64 {
        self.positions().await;
        if value.get("v").is_none() {
            value["v"] = json!(1);
        }
        if value.get("generation").is_none() {
            value["generation"] = json!(run.generation);
        }
        let mut data = serde_json::to_vec(&value).unwrap();
        assert!(data.len() <= MAX_LINE);
        data.push(b'\n');
        self.host
            .send_input(&data, &mut |event| self.reader.apply(event))
            .await
            .unwrap()
    }

    /// No second command can be in flight in this case. Wait for both
    /// the expected complete line and the host's input acknowledgement.
    async fn receive(&mut self, run: &Fixture, kind: &str, seq: u64, budget: Duration) -> Value {
        let result = timeout(budget, async {
            while !self.reader.stdout.contains(&b'\n') || !self.host.may_send_input() {
                assert!(
                    !self.reader.closed[0] || self.reader.stdout.contains(&b'\n'),
                    "stdout closed waiting for {kind}: {}",
                    String::from_utf8_lossy(&self.reader.stderr)
                );
                self.reader.apply(self.host.next_event().await.unwrap());
            }
        })
        .await;
        if result.is_err() {
            let info = self.host.info(&mut |event| self.reader.apply(event)).await;
            panic!(
                "timeout waiting for {kind}, host {info:?}, stderr {}",
                String::from_utf8_lossy(&self.reader.stderr)
            );
        }
        let line = &mut self.reader.stdout;
        let end = line.iter().position(|b| *b == b'\n').unwrap();
        assert!(end <= MAX_LINE);
        let value: Value = serde_json::from_slice(&line[..end]).unwrap();
        line.drain(..=end);
        assert_eq!(value["v"], 1);
        assert_eq!(value["generation"], run.generation);
        assert_eq!(value["kind"], kind);
        assert_eq!(value["seq"], seq);
        value
    }

    /// Reaping and pipe closure race. The sleeper holds no pipe ends,
    /// so both ends should arrive even before the owner stops it.
    async fn wait_for_end(&mut self, expected: ChildExit) {
        timeout(WAIT, async {
            while self.reader.exit.is_none() || self.reader.closed != [true; 2] {
                self.reader.apply(self.host.next_event().await.unwrap());
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!(
                "helper exit {:?}, pipes closed {:?}, peer {:?}",
                self.reader.exit,
                self.reader.closed,
                self.host.peer().and_then(|p| HostProcess::current(p.pid))
            )
        });
        assert_eq!(
            self.reader.exit,
            Some(expected),
            "{}",
            String::from_utf8_lossy(&self.reader.stderr)
        );
        assert!(self.reader.stdout.is_empty());
    }

    /// A normal result leaves no work for the session owner.
    async fn finish(mut self, run: &mut Fixture) {
        self.wait_for_end(ChildExit::Code(0)).await;
        self.shutdown_host(run).await;
        let group = run.group.unwrap();
        assert!(
            eventually(|| {
                // SAFETY: signal zero probes this run's process group.
                unsafe {
                    libc::kill(-group, 0) == -1
                        && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
                }
            }),
            "helper process group survived"
        );
        run.group = None;
    }
}

/// Disconnect while a Write callback waits. Only the replacement client
/// answers, using the request restored from the host's checkpoint. Cold
/// resume could lose that callback or duplicate the input.
#[tokio::test]
#[ignore = "requires the opt-in Claude host proof runner"]
async fn joined_denial() {
    let mut run = Fixture::start().await;
    let expected = hold_write(&mut run).await;
    deny_write(&mut run, expected).await;
}

/// Only observations for comparison survive client replacement.
#[derive(serde::Serialize, serde::Deserialize)]
struct Witness {
    host_pid: u32,
    end: u64,
    offset: u64,
    pending: Value,
}

/// Leave the callback pending without retaining a connection to the host.
async fn hold_write(run: &mut Fixture) -> Witness {
    let (mut first, initial) = Client::attach(run).await;
    assert_eq!(initial.input_accepted, 0);
    first.receive(run, "ready", 0, STARTUP).await;
    run.check_counts(0, 0);
    let id = Uuid::new_v4().to_string();
    let end = first
        .send(
            run,
            json!({"kind":"prompt","seq":1,"id":id,"text":"proof-one"}),
        )
        .await;
    let pending = first.receive(run, "pending", 1, TURN).await;
    assert_eq!(pending["id"], id);
    assert!(matches!(pending["request"].as_str(), Some(s) if (1..=256).contains(&s.len())));
    run.check_counts(1, 0);
    let offset = first.save_pending(&pending).await;
    Witness {
        host_pid: initial.host_pid,
        end,
        offset,
        pending,
    }
}

/// Compare host identity, input positions and the actual restored callback
/// before using it to answer. No prompt replay is needed.
async fn deny_write(
    run: &mut Fixture,
    Witness {
        host_pid,
        end,
        offset,
        pending,
    }: Witness,
) {
    let (mut second, info) = Client::attach(run).await;
    assert_eq!(host_pid, info.host_pid);
    assert_eq!(info.input_accepted, end);
    assert_eq!(info.input_written, end);
    assert_eq!(info.checkpoint_seq, 1);
    assert_eq!(info.checkpoint_offset, offset);
    assert_eq!(info.tail_start, offset);
    let restored = second.restore_pending(&info, &pending).await.unwrap();
    run.check_counts(1, 0);
    second.send(run, decision(&restored, "deny", 2)).await;
    let done = second.receive(run, "done", 2, TURN).await;
    assert_eq!(done["id"], pending["id"]);
    for field in ["prompts", "denials", "errors"] {
        assert_eq!(done[field], 1);
    }
    second.finish(run).await;
    run.check_counts(1, 1);
}

/// The local coordinator owns cleanup across two independent SSH sessions.
/// Neither session needs the other's process or any open descriptor.
/// Wait for the first SSH client to exit after the checkpoint. Server
/// login cleanup may still be in flight when the second client starts.
#[tokio::test]
#[ignore = "requires a disposable worker with self-SSH"]
async fn scripted_ssh() {
    assert_eq!(std::env::var("FH_PROOF_BACKEND").as_deref(), Ok("scripted"));
    let state = farhelm_teststate::tempdir_in(Path::new("/tmp")).unwrap();
    let root = state.path().canonicalize().unwrap();
    let generation = Uuid::new_v4();
    for phase in ["start", "finish"] {
        // The remote login shell parses a single command string.
        let args = [
            "/usr/bin/env".into(),
            "-i".into(),
            "PATH=/usr/bin:/bin".into(),
            format!("HOME={}", root.display()),
            "FH_PROOF_BACKEND=scripted".into(),
            format!("FH_PROOF_DIR={}", staged("FH_PROOF_DIR")),
            format!("FH_PROOF_DENO={}", staged("FH_PROOF_DENO")),
            format!("FH_PROOF_GENERATION={generation}"),
            format!("FH_PROOF_PHASE={phase}"),
            std::env::current_exe()
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned(),
            "--ignored".into(),
            "--exact".into(),
            "scripted_ssh_leg".into(),
            "--nocapture".into(),
        ];
        let command = args
            .iter()
            .map(|arg| farhelm_proto::text::shell_quote(arg))
            .collect::<Vec<_>>()
            .join(" ");
        let output = timeout(
            STARTUP + TURN + WAIT,
            tokio::process::Command::new("/usr/bin/ssh")
                .args([
                    "-4",
                    "-T",
                    "-oBatchMode=yes",
                    "-oStrictHostKeyChecking=yes",
                    "-oControlMaster=no",
                    "-oControlPath=none",
                    "-oConnectTimeout=10",
                    "localhost",
                ])
                .arg(command)
                .stdin(std::process::Stdio::null())
                .kill_on_drop(true)
                .output(),
        )
        .await
        .expect("SSH deadline")
        .unwrap();
        let report = String::from_utf8_lossy(&output.stdout);
        eprintln!(
            "SSH {phase} {report}{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.status.success() && report.contains("test scripted_ssh_leg ... ok"));
    }
}

/// The handoff is an independent witness. Only the host's checkpoint
/// supplies the request that the replacement client actually answers.
#[tokio::test]
#[ignore = "invoked twice by scripted_ssh"]
async fn scripted_ssh_leg() {
    assert_eq!(std::env::var("FH_PROOF_BACKEND").as_deref(), Ok("scripted"));
    let generation = Uuid::parse_str(&std::env::var("FH_PROOF_GENERATION").unwrap())
        .unwrap()
        .to_string();
    let root = PathBuf::from(staged("HOME"));
    let witness = root.join("witness.json");
    match std::env::var("FH_PROOF_PHASE").unwrap().as_str() {
        "start" => {
            let mut run = Fixture::start_in(root, generation, None).await;
            let pending = hold_write(&mut run).await;
            fs::write(witness, serde_json::to_vec(&pending).unwrap()).unwrap();
            // Leave the helper in the coordinator's TestDir for adoption.
            run.group = None;
        }
        "finish" => {
            let mut run = Fixture {
                _state: None,
                generation,
                group: None,
                socket: ensure_agents_dir(&root).unwrap().join("proof"),
                work: root.join("project"),
                status: status_path_for_spec(&root.join("proof.json")),
            };
            deny_write(
                &mut run,
                serde_json::from_slice(&fs::read(witness).unwrap()).unwrap(),
            )
            .await;
        }
        _ => panic!("missing SSH phase"),
    }
}

impl Client {
    /// Both replacement cases start from the same unanswered question.
    /// Checkpoint only after the whole line and its input ack arrived.
    async fn save_pending(&mut self, pending: &Value) -> u64 {
        let offset = self.reader.offset;
        self.save(1, pending.clone()).await;
        offset
    }

    /// In this one-question exchange the helper can only wait or die.
    /// A dead helper leaves the same checkpoint behind as a waiting one.
    /// Even if every byte came back, the unfinished operation's outcome
    /// is unknown and the replacement client has nothing it can answer.
    async fn restore_pending(&mut self, info: &Info, expected: &Value) -> Option<Value> {
        self.checkpoint_state(info, Some(expected)).await
    }

    /// A saved prefix and callback belong to a continuous stream from
    /// one live helper. A gap or exit invalidates both together.
    async fn checkpoint_state(&mut self, info: &Info, expected: Option<&Value>) -> Option<Value> {
        let AgentEvent::Checkpoint { seq, offset, blob } = timeout(WAIT, self.host.next_event())
            .await
            .unwrap()
            .unwrap()
        else {
            panic!("missing checkpoint");
        };
        assert_eq!((seq, offset), (info.checkpoint_seq, info.checkpoint_offset));
        let saved: Value = serde_json::from_slice(&blob).unwrap();
        let restored = saved["state"].clone();
        if let Some(expected) = expected {
            assert_eq!(&restored, expected);
        }
        if info.child_exit.is_some() || info.tail_start != offset {
            return None;
        }
        self.reader.stdout = serde_json::from_value(saved["prefix"].clone()).unwrap();
        Some(restored)
    }

    /// Keep descendant cleanup separate from host shutdown (R-QKWRB).
    /// Check the host itself here. Each caller accounts for survivors.
    async fn shutdown_host(self, run: &Fixture) {
        assert!(!run.status.try_exists().unwrap());
        let peer = self.host.peer().unwrap();
        assert_eq!(HostProcess::current(peer.pid), Some(peer));
        assert!(self.host.shutdown().await.unwrap());
        assert!(
            eventually(|| !run.socket.try_exists().unwrap()
                && HostProcess::current(peer.pid) != Some(peer)),
            "host {peer:?} or its socket survived shutdown"
        );
    }
}

/// Crash the scripted helper with a Write outstanding. A new client
/// must retire the question even though the host kept the checkpoint.
/// A descendant with no protocol descriptors survives both pipe closure
/// and host shutdown, so only the session owner's cleanup ends it.
#[tokio::test]
#[ignore = "requires the opt-in scripted Claude host proof runner"]
async fn scripted_lifetime() {
    let mut run = Fixture::scripted().await;
    let (mut first, initial) = Client::attach(&mut run).await;
    first.receive(&run, "ready", 0, STARTUP).await;
    let id = Uuid::new_v4().to_string();
    let end = first
        .send(
            &run,
            json!({
                "kind":"prompt","seq":1,"id":id,"text":"proof-one","lifecycle":true
            }),
        )
        .await;
    let pending = first.receive(&run, "pending", 1, TURN).await;
    assert_eq!(pending["id"], id);
    run.check_counts(1, 0);
    let offset = first.save_pending(&pending).await;

    // The wrapper execs Deno. Check both identities and the group before
    // signalling only the helper, leaving the sleeper for the owner.
    let group = run.group.unwrap();
    let descendant: i32 = fs::read_to_string(run.work.join("descendant"))
        .unwrap()
        .parse()
        .unwrap();
    assert!(descendant > 1 && descendant != group);
    let sleeper = HostProcess::current(descendant as u32).unwrap();
    let helper = HostProcess::current(initial.child_pid).unwrap();
    let current = first
        .host
        .info(&mut |event| first.reader.apply(event))
        .await
        .unwrap();
    assert_eq!(current.child_pid, helper.pid);
    assert_eq!(current.child_exit, None);
    // SAFETY: both positive process numbers came from this private run.
    assert_eq!(unsafe { libc::getpgid(descendant) }, group);
    assert_eq!(HostProcess::current(helper.pid), Some(helper));
    // SAFETY: group is the helper's positive pid. Negating it would
    // kill the very descendant whose survival this test needs to see.
    assert_eq!(unsafe { libc::kill(group, libc::SIGKILL) }, 0);
    let killed = ChildExit::Signal(libc::SIGKILL);
    first.wait_for_end(killed).await;
    drop(first);

    // Reconnect after reaping, before shutdown. Exit and stream closure
    // replay independently and can arrive in either order.
    let (mut second, info) = Client::adopt(&run).await;
    assert_eq!(info.host_pid, initial.host_pid);
    assert_eq!(info.child_exit, Some(killed));
    assert_eq!(info.input_accepted, end);
    assert_eq!(info.input_written, end);
    assert_eq!((info.checkpoint_seq, info.checkpoint_offset), (1, offset));
    assert!(second.restore_pending(&info, &pending).await.is_none());
    second.wait_for_end(killed).await;
    // Even a stale client that ignored the exit cannot deliver its denial.
    let mut stale = decision(&pending, "deny", 2);
    stale["generation"] = json!(run.generation);
    stale["v"] = json!(1);
    let mut bytes = serde_json::to_vec(&stale).unwrap();
    bytes.push(b'\n');
    let mut ack = None;
    let sent = second
        .host
        .send_input(&bytes, &mut |event| ack = Some(event))
        .await
        .unwrap();
    let event = match ack {
        Some(event) => event,
        None => timeout(WAIT, second.host.next_event())
            .await
            .unwrap()
            .unwrap(),
    };
    assert!(
        matches!(event, AgentEvent::InputAcknowledged { end, outcome: InputOutcome::Discarded } if end == sent)
    );
    run.check_counts(1, 0);
    second.shutdown_host(&run).await;

    assert_eq!(HostProcess::current(sleeper.pid), Some(sleeper));
    // SAFETY: this is still the sleeper started in our own group.
    assert_eq!(unsafe { libc::getpgid(descendant) }, group);
    // SAFETY: target only the verified sleeper. Fixture::drop still
    // owns group cleanup if an assertion fails.
    assert_eq!(unsafe { libc::kill(descendant, libc::SIGKILL) }, 0);
    assert!(
        eventually(|| HostProcess::current(sleeper.pid) != Some(sleeper)),
        "descendant {sleeper:?} survived session owner cleanup"
    );
    run.group = None;
}

// Scripted recovery. Every case uses a fresh host, never a fresh Query on reconnect.

impl Fixture {
    /// Only the scripted peer exposes barriers. A bad test filter must fail
    /// before starting the SDK backend.
    async fn scripted() -> Self {
        assert_eq!(std::env::var("FH_PROOF_BACKEND").as_deref(), Ok("scripted"));
        Self::start().await
    }

    /// A barrier belongs to this Query, independent of any connection.
    fn release(&self, name: &str) {
        fs::write(self.work.join(name), []).unwrap();
    }

    /// Compare all effects in order, so two identical texts with different
    /// prompt IDs cannot mask a duplicate or a missing submission.
    fn effects(&self, pending: &Value, expected: Value) {
        let peer: Value =
            serde_json::from_slice(&fs::read(self.work.join("peer.json")).unwrap()).unwrap();
        assert_eq!(peer["generation"], self.generation);
        assert_eq!(peer["request"], pending["request"]);
        assert_eq!(peer["child"], pending["child"]);
        assert_eq!(peer["effects"], expected);
    }
}

impl Client {
    /// Commands written before disconnect can still be queued in the host.
    /// Recheck both counters before drawing any conclusion about delivery.
    async fn positions(&mut self) -> Info {
        let info = self
            .host
            .info(&mut |event| self.reader.apply(event))
            .await
            .unwrap();
        assert_eq!(info.child_exit, None);
        assert_eq!(info.stdin, StdinState::Open);
        info
    }

    /// Persist only the bytes consumed at this offset, including any
    /// unfinished stdout line. Stderr advances the offset independently.
    async fn save(&mut self, seq: u64, state: Value) {
        let offset = self.reader.offset;
        let blob = serde_json::to_vec(&json!({"prefix":self.reader.stdout,"state":state})).unwrap();
        let reply = self
            .host
            .checkpoint(offset, blob, &mut |event| self.reader.apply(event))
            .await
            .unwrap();
        assert_eq!(reply, CheckpointReply::Accepted { seq, offset });
    }

    /// A fresh client always restores the exact checkpoint Info advertised,
    /// even when another checkpoint used the same offset.
    async fn restore(run: &mut Fixture, expected: u64) -> (Self, Info, Value) {
        let (mut client, info) = Self::attach(run).await;
        assert_eq!(info.checkpoint_seq, expected);
        let state = client
            .checkpoint_state(&info, None)
            .await
            .unwrap_or(Value::Null);
        (client, info, state)
    }

    /// A single exchange also waits for the host's acknowledgement.
    async fn exchange(&mut self, run: &Fixture, cmd: &Value, kind: &str, seq: u64) -> Value {
        self.send(run, cmd.clone()).await;
        self.receive(run, kind, seq, TURN).await
    }

    /// Optionally checkpoint after exactly the first 16 bytes of the
    /// request. Barriers force a stderr record between its two halves.
    async fn pending(run: &mut Fixture, split: bool) -> (Self, Value, Value) {
        let (mut client, info) = Self::attach(run).await;
        assert_eq!(info.input_accepted, 0);
        client.receive(run, "ready", 0, STARTUP).await;
        run.check_counts(0, 0);
        let prompt =
            json!({"kind":"prompt","id":Uuid::new_v4().to_string(),"seq":1,"text":"proof-one"});
        let mut start = prompt.clone();
        start["matrix"] = json!(true);
        start["split"] = json!(split);
        let end = client.send(run, start).await;
        if split {
            timeout(WAIT, async {
                while client.reader.stdout.len() < 16 {
                    client.reader.apply(client.host.next_event().await.unwrap());
                }
            })
            .await
            .expect("missing request prefix");
            assert_eq!(client.reader.stdout.len(), 16);
            client.save(1, json!({"end":end})).await;
            drop(client);
            let (mut next, info, state) = Self::restore(run, 1).await;
            assert_eq!(state["end"], info.input_written);
            assert_eq!(info.input_written, end);
            run.release("prefix");
            timeout(WAIT, async {
                while !next.reader.stderr.ends_with(b"between\n") {
                    next.reader.apply(next.host.next_event().await.unwrap());
                }
            })
            .await
            .expect("missing diagnostic between request halves");
            assert_eq!(next.reader.stdout.len(), 16);
            run.release("suffix");
            client = next;
        }
        let pending = client.receive(run, "pending", 1, TURN).await;
        assert_eq!(pending["id"], prompt["id"]);
        for field in ["request", "child"] {
            Uuid::parse_str(pending[field].as_str().unwrap()).unwrap();
        }
        run.check_counts(1, 0);
        (client, prompt, pending)
    }

    /// After the decision settles, leave the helper running for explicit
    /// duplicate and stale-answer checks. Only then ask it to close.
    async fn close(mut self, run: &mut Fixture) {
        self.send(run, json!({"kind":"close"})).await;
        self.finish(run).await;
    }
}

/// An answer targets a child request within a prompt. Neither prompt
/// identity alone nor a sequence number selects the decision.
fn decision(request: &Value, kind: &str, seq: u64) -> Value {
    json!({"kind":kind,"seq":seq,"id":request["id"],"request":request["request"],"child":request["child"]})
}

/// Test replacement while the answer is still in the host, then again
/// after the peer applied it but before the helper published the outcome.
/// A retry is explicit, and must leave exactly one denial at the peer.
#[tokio::test]
#[ignore = "requires the scripted Claude host proof runner"]
async fn scripted_recovery() {
    let mut run = Fixture::scripted().await;
    let (mut client, prompt, pending) = Client::pending(&mut run, true).await;
    let correction =
        json!({"kind":"correct","seq":2,"text":"proof-one","id":Uuid::new_v4().to_string()});
    client.exchange(&run, &correction, "submitted", 2).await;
    client.exchange(&run, &correction, "duplicate", 2).await;
    run.effects(&pending, json!([prompt, correction]));
    let denial = decision(&pending, "deny", 3);
    let mut answer = denial.clone();
    answer["hold"] = json!(true);
    client
        .exchange(&run, &json!({"kind":"pause"}), "paused", 0)
        .await;

    // Fill the pipe with valid, inert records followed by the answer in
    // the same v1 Input. No further Input can be sent until this drains.
    let padding = json!({"kind":"padding","generation":run.generation,"v":1});
    let mut data = serde_json::to_vec(&padding).unwrap();
    data.resize(MAX_LINE - 1, b' ');
    data.push(b'\n');
    data = data.repeat(127);
    let mut wire = answer.clone();
    wire["v"] = json!(1);
    wire["generation"] = json!(run.generation);
    data.extend(serde_json::to_vec(&wire).unwrap());
    data.push(b'\n');
    let start = client.positions().await.input_accepted;
    let end = start + data.len() as u64;
    client
        .save(2, json!({"start":start,"end":end,"answer":answer}))
        .await;
    let sent = client
        .host
        .send_input(&data, &mut |event| client.reader.apply(event))
        .await
        .unwrap();
    assert_eq!(sent, end);
    let queued = client.positions().await;
    assert_eq!(queued.input_accepted, end);
    assert!(queued.input_written < end);
    drop(client);

    let (mut next, info, saved) = Client::restore(&mut run, 2).await;
    assert_eq!(saved["end"], info.input_accepted);
    assert!(info.input_written >= start && info.input_written < end);
    assert!(!next.host.may_send_input());
    run.effects(&pending, json!([prompt, correction]));
    run.release("read");

    // This connection inherited pending bytes, so only Info can make
    // may_send_input true again. Wait for the helper to parse the answer
    // first. It cannot apply it until the next client releases it.
    if !eventually(|| run.work.join("received").try_exists().unwrap()) {
        panic!("missing helper receipt, host {:?}", next.positions().await);
    }
    assert_eq!(next.positions().await.input_written, end);
    run.effects(&pending, json!([prompt, correction]));
    drop(next);
    let (mut next, info, saved) = Client::restore(&mut run, 2).await;
    assert_eq!(info.input_accepted, end);
    assert_eq!(info.input_written, end);
    assert_eq!(saved["answer"], answer);
    run.release("apply");
    // The helper cannot emit the receipt yet. Wait on independent
    // evidence from the peer before dropping this connection too.
    if !eventually(|| {
        fs::read(run.work.join("peer.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .is_some_and(|peer| peer["denials"] == 1)
    }) {
        panic!("no peer denial, host {:?}", next.positions().await);
    }
    assert_eq!(next.positions().await.input_written, end);
    assert!(next.reader.stdout.is_empty());
    drop(next);

    let (mut last, info, saved) = Client::restore(&mut run, 2).await;
    assert_eq!(info.input_written, end);
    assert_eq!(info.input_accepted, end);
    assert_eq!(info.end, info.checkpoint_offset);
    run.release("receipt");
    let done = last.receive(&run, "done", 3, TURN).await;
    assert_eq!(done["outcome"], "deny");
    assert_eq!(last.positions().await.input_accepted, end);
    assert_eq!(
        last.exchange(&run, &saved["answer"], "duplicate", 3).await["outcome"],
        "deny"
    );
    last.exchange(&run, &decision(&pending, "interrupt", 3), "conflict", 3)
        .await;
    last.close(&mut run).await;
    run.check_counts(2, 1);
    run.effects(&pending, json!([prompt, correction, denial]));
}

/// A gap always discards authority. Only the same live helper can provide
/// a fresh decision. A delayed snapshot cannot undo a newer withdrawal.
#[derive(Default)]
struct View {
    event: u64,
    live: Option<Value>,
    missing_history: bool,
}

impl View {
    /// Eviction invalidates even a previously complete question.
    fn gap(&mut self) {
        self.live = None;
        self.missing_history = true;
    }

    /// A snapshot can recover the current request but never the missing
    /// transcript. A single event number orders snapshots and outcomes.
    fn apply(&mut self, message: &Value) {
        let event = message["event"].as_u64().unwrap();
        if event <= self.event {
            return;
        }
        self.event = event;
        self.live = match message["kind"].as_str().unwrap() {
            "snapshot" if message["complete"] == true && message["state"]["live"].is_object() => {
                Some(message["state"]["live"].clone())
            }
            "snapshot" | "done" => None,
            other => panic!("unexpected recovery event {other}"),
        };
    }
}

/// Force a real journal gap with the client away. Recover the callback
/// once, then repeat with a withdrawal overtaking the snapshot. Even an
/// explicit stale answer must never reach the peer in that case.
#[tokio::test]
#[ignore = "requires the scripted Claude host proof runner"]
async fn scripted_gap() {
    for withdraw in [false, true] {
        let mut run = Fixture::scripted().await;
        let (mut client, prompt, pending) = Client::pending(&mut run, false).await;
        let flooding = client
            .exchange(&run, &json!({"kind":"flood"}), "flooding", 0)
            .await;
        client.save(1, pending.clone()).await;
        let start = client.reader.offset;
        drop(client);
        run.release("flood");

        // The peer writes exactly 24 padded records, then waits for the
        // snapshot command. Do not start Read until the tail has settled.
        let end = start + 24 * 4096;
        assert!(
            poll_until(|| async {
                let (_, info) =
                    AgentConnection::connect_with(&run.socket, ClientDeadlines::default())
                        .await
                        .unwrap();
                assert_eq!(info.child_exit, None);
                info.end >= end
            })
            .await,
            "host never journaled the scripted burst"
        );
        let (mut next, info, saved) = Client::restore(&mut run, 1).await;
        assert_eq!(info.end, end);
        assert!(info.tail_start > start);
        assert_eq!(saved, Value::Null);
        let mut view = View {
            live: Some(pending.clone()),
            event: pending["event"].as_u64().unwrap(),
            missing_history: false,
        };
        timeout(WAIT, async {
            let AgentEvent::Gap { from, to } = next.host.next_event().await.unwrap() else {
                panic!("missing journal gap")
            };
            assert_eq!((from, to), (start, info.tail_start));
            view.gap();
            next.reader.offset = to;
            // The tail can begin inside an event. Drain it to the known
            // LF boundary without interpreting it as a live callback.
            while next.reader.offset < end {
                let AgentEvent::Output {
                    offset,
                    stream: Stream::Stdout,
                    data,
                } = next.host.next_event().await.unwrap()
                else {
                    panic!("expected history")
                };
                assert_eq!(offset, next.reader.offset);
                next.reader.offset += data.len() as u64;
                if next.reader.offset == end {
                    assert_eq!(data.last(), Some(&b'\n'));
                }
            }
        })
        .await
        .expect("retained history did not reach the event boundary");
        assert!(view.live.is_none());
        next.send(&run, json!({"kind":"snapshot","delay":withdraw}))
            .await;
        if withdraw {
            assert!(eventually(|| run
                .work
                .join("sampled")
                .try_exists()
                .unwrap()));
            run.release("withdraw");
            let done = next.receive(&run, "done", 0, TURN).await;
            assert_eq!(done["outcome"], "withdraw");
            view.apply(&done);
        }
        let snapshot = next.receive(&run, "snapshot", 0, TURN).await;
        assert_eq!(snapshot["event"], flooding["event"].as_u64().unwrap() + 25);
        let live = &snapshot["state"]["live"];
        assert_eq!(decision(live, "deny", 2), decision(&pending, "deny", 2));
        if withdraw {
            // The request was current when sampled. Its withdrawal
            // arrives before the client installs that sample.
            assert!(view.event > snapshot["event"].as_u64().unwrap());
            view.apply(&snapshot);
            assert!(view.live.is_none());
            next.exchange(&run, &decision(live, "deny", 2), "stale", 2)
                .await;
            let effect =
                json!({"kind":"withdraw","request":pending["request"],"child":pending["child"]});
            run.effects(&pending, json!([prompt, effect]));
        } else {
            view.apply(&snapshot);
            let deny = decision(view.live.as_ref().unwrap(), "deny", 2);
            let done = next.exchange(&run, &deny, "done", 2).await;
            view.apply(&done);
            run.effects(&pending, json!([prompt, deny]));
        }
        assert!(view.live.is_none() && view.missing_history);
        next.save(
            2,
            json!({"event":view.event,"missing_history":view.missing_history}),
        )
        .await;
        drop(next);
        let (last, _, state) = Client::restore(&mut run, 2).await;
        assert_eq!(state["missing_history"], true);
        assert_eq!(state["event"], view.event);
        last.close(&mut run).await;
        run.check_counts(1, u64::from(!withdraw));
    }
}

/// Test admission on both sides of each helper bound. A full correction queue
/// cannot strand an interrupt. Even an evicted receipt must prevent
/// reapplication, without pretending to know the original outcome.
#[tokio::test]
#[ignore = "requires the scripted Claude host proof runner"]
async fn scripted_limits() {
    let mut run = Fixture::scripted().await;
    let (mut client, prompt, pending) = Client::pending(&mut run, false).await;
    let mut stale = decision(&pending, "deny", 2);
    stale["generation"] = json!(Uuid::new_v4().to_string());
    client.exchange(&run, &stale, "incompatible", 0).await;
    let mut wrong_version = decision(&pending, "deny", 2);
    wrong_version["v"] = json!(2);
    client
        .exchange(&run, &wrong_version, "incompatible", 0)
        .await;
    let mut wrong_child = decision(&pending, "deny", 2);
    wrong_child["child"] = json!(Uuid::new_v4().to_string());
    client.exchange(&run, &wrong_child, "stale", 2).await;

    // A valid JSON command with trailing spaces exercises the framing
    // limit independently of the pending text budget.
    let correction =
        json!({"kind":"correct","id":Uuid::new_v4().to_string(),"seq":2,"text":"é".repeat(2048)});
    let mut wire = correction.clone();
    wire["generation"] = json!(run.generation);
    wire["v"] = json!(1);
    for (size, kind, seq) in [(MAX_LINE + 1, "oversize", 0), (MAX_LINE, "submitted", 2)] {
        let mut line = serde_json::to_vec(&wire).unwrap();
        line.resize(size, b' ');
        line.push(b'\n');
        client.positions().await;
        client
            .host
            .send_input(&line, &mut |event| client.reader.apply(event))
            .await
            .unwrap();
        let response = client.receive(&run, kind, seq, TURN).await;
        if seq == 2 {
            assert_eq!(response["pendingBytes"], 4096);
        }
    }
    let extra = json!({"kind":"correct","id":Uuid::new_v4().to_string(),"seq":3,"text":"x"});
    client.exchange(&run, &extra, "full", 3).await;
    let snapshot = client
        .exchange(&run, &json!({"kind":"snapshot"}), "snapshot", 0)
        .await;
    let size = serde_json::to_vec(&snapshot["state"]).unwrap().len();
    assert_eq!(snapshot["bytes"], size);
    let mut view = View::default();
    for budget in [size, size - 1] {
        let sample = client
            .exchange(
                &run,
                &json!({"kind":"snapshot","budget":budget}),
                "snapshot",
                0,
            )
            .await;
        assert_eq!(sample["complete"], budget == size);
        assert_eq!(sample.get("state").is_some(), budget == size);
        view.apply(&sample);
        assert_eq!(view.live.is_some(), budget == size);
    }
    let interrupt = decision(&pending, "interrupt", 3);
    let result = client.exchange(&run, &interrupt, "done", 3).await;
    assert_eq!(result["outcome"], "interrupt");
    client.exchange(&run, &interrupt, "duplicate", 3).await;
    client.close(&mut run).await;
    let effect =
        json!({"kind":"interrupt","seq":3,"request":pending["request"],"child":pending["child"]});
    run.effects(&pending, json!([prompt, correction, effect]));
    run.check_counts(2, 0);

    // Use short corrections to hit the count limit before the byte
    // limit. The fifth accepted command evicts the initial receipt.
    let mut run = Fixture::scripted().await;
    let (mut client, prompt, pending) = Client::pending(&mut run, false).await;
    let mut repeated = prompt.clone();
    repeated["matrix"] = json!(true);
    repeated["split"] = json!(false);
    let mut expected = vec![prompt];
    for seq in 2..=5 {
        let cmd = json!({"kind":"correct","id":Uuid::new_v4().to_string(),"seq":seq,"text":"x"});
        client.exchange(&run, &cmd, "submitted", seq).await;
        expected.push(cmd);
        if seq >= 4 {
            let sample = client
                .exchange(&run, &json!({"kind":"snapshot"}), "snapshot", 0)
                .await;
            if seq == 4 {
                assert_eq!(sample["bytes"], 434);
                assert_eq!(sample["state"]["receipts"].as_array().unwrap().len(), 4);
            } else {
                assert!(sample["bytes"].as_u64().unwrap() > 434);
                assert_eq!(sample["complete"], false);
                assert!(sample.get("state").is_none());
            }
            client
                .exchange(
                    &run,
                    &repeated,
                    if seq == 4 { "duplicate" } else { "unknown" },
                    1,
                )
                .await;
        }
    }
    let overflow = json!({"kind":"correct","id":Uuid::new_v4().to_string(),"seq":6,"text":"x"});
    client.exchange(&run, &overflow, "full", 6).await;
    let answer = decision(&pending, "deny", 6);
    client.exchange(&run, &answer, "done", 6).await;
    expected.push(answer);
    client.close(&mut run).await;
    run.effects(&pending, json!(expected));
    run.check_counts(5, 1);
}
