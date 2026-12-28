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
use terminal_host_support::{WAIT, eventually, farhelm, start_raw_agent_host};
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
    _state: farhelm_teststate::TestDir,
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
        let socket = ensure_agents_dir(&root).unwrap().join("proof");
        let generation = Uuid::new_v4().to_string();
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
            journal_cap: 1024 * 1024,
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
    exited: bool,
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
                        assert!(self.stdout.len() <= MAX_LINE + 1);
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
            AgentEvent::Exited { exit, .. } => {
                assert_eq!(
                    exit,
                    ChildExit::Code(0),
                    "{}",
                    String::from_utf8_lossy(&self.stderr)
                );
                self.exited = true;
            }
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
    /// connect_with negotiates v1, takes over and asks Info before reading.
    async fn attach(run: &mut Fixture) -> (Self, Info) {
        let (mut host, info) =
            AgentConnection::connect_with(&run.socket, ClientDeadlines::default())
                .await
                .unwrap();
        assert_eq!(info.tag, run.generation.as_bytes());
        assert_eq!(info.child_exit, None);
        assert_eq!(info.stdin, StdinState::Open);
        assert_eq!(info.input_accepted, info.input_written);
        let group = i32::try_from(info.child_pid).unwrap();
        assert!(group > 1);
        assert_eq!(*run.group.get_or_insert(group), group);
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
        let info = self
            .host
            .info(&mut |event| self.reader.apply(event))
            .await
            .unwrap();
        assert_eq!(info.child_exit, None);
        assert_eq!(info.stdin, StdinState::Open);
        value["v"] = json!(1);
        value["generation"] = json!(run.generation);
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
        let value: Value =
            serde_json::from_slice(&std::mem::take(&mut self.reader.stdout)).unwrap();
        assert_eq!(value["v"], 1);
        assert_eq!(value["generation"], run.generation);
        assert_eq!(value["kind"], kind);
        assert_eq!(value["seq"], seq);
        value
    }

    /// A result can precede helper teardown. Check exit and both pipes
    /// before shutting down the host, then check the socket and process.
    async fn finish(mut self, run: &mut Fixture) {
        timeout(WAIT, async {
            while !self.reader.exited || self.reader.closed != [true; 2] {
                self.reader.apply(self.host.next_event().await.unwrap());
            }
        })
        .await
        .expect("helper exit and both pipe ends");
        assert!(self.reader.stdout.is_empty());
        assert!(!run.status.try_exists().unwrap());
        let peer = self.host.peer().unwrap();
        assert_eq!(HostProcess::current(peer.pid), Some(peer));
        assert!(self.host.shutdown().await.unwrap());
        assert!(eventually(
            || !run.socket.try_exists().unwrap() && HostProcess::current(peer.pid) != Some(peer)
        ));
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
    let (mut first, initial) = Client::attach(&mut run).await;
    assert_eq!(initial.input_accepted, 0);
    first.receive(&run, "ready", 0, STARTUP).await;
    run.check_counts(0, 0);
    let id = Uuid::new_v4().to_string();
    let end = first
        .send(
            &run,
            json!({"kind":"prompt","seq":1,"id":id,"text":"proof-one"}),
        )
        .await;
    let pending = first.receive(&run, "pending", 1, TURN).await;
    assert_eq!(pending["id"], id);
    assert!(matches!(pending["request"].as_str(), Some(s) if (1..=256).contains(&s.len())));
    run.check_counts(1, 0);
    let offset = first.reader.offset;
    let reply = first
        .host
        .checkpoint(
            offset,
            serde_json::to_vec(&pending).unwrap(),
            &mut |event| first.reader.apply(event),
        )
        .await
        .unwrap();
    assert_eq!(reply, CheckpointReply::Accepted { seq: 1, offset });
    drop(first);

    let (mut second, info) = Client::attach(&mut run).await;
    assert_eq!(initial.host_pid, info.host_pid);
    assert_eq!(info.input_written, end);
    assert_eq!(info.checkpoint_seq, 1);
    assert_eq!(info.checkpoint_offset, offset);
    assert_eq!(info.tail_start, offset);
    let AgentEvent::Checkpoint { seq, offset, blob } = timeout(WAIT, second.host.next_event())
        .await
        .unwrap()
        .unwrap()
    else {
        panic!("missing checkpoint");
    };
    assert_eq!((seq, offset), (info.checkpoint_seq, info.checkpoint_offset));
    let restored: Value = serde_json::from_slice(&blob).unwrap();
    assert_eq!(restored, pending);
    run.check_counts(1, 0);
    second
        .send(
            &run,
            json!({"kind":"deny","seq":2,"id":restored["id"],"request":restored["request"]}),
        )
        .await;
    let done = second.receive(&run, "done", 2, TURN).await;
    assert_eq!(done["id"], id);
    for field in ["prompts", "denials", "errors"] {
        assert_eq!(done[field], 1);
    }
    second.finish(&mut run).await;
    run.check_counts(1, 1);
}
