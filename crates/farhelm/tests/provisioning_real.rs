//! Real installs belong in the binary package. Cargo builds the current
//! farhelm for this integration target even on the first run in a clean tree.

use anyhow::{Context as _, bail};
use async_trait::async_trait;
use farhelm_helm::manager::ConnectionManager;
use farhelm_helm::provisioning_test_seams::*;
use farhelm_helm::store::{HelmStore, HostKind};
use farhelm_proto::provisioning::{AddRequest, RunStatus, StepStatus};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The CentOS test supplies a musl build because the runner's glibc binary
/// won't run on that host. Elsewhere Cargo supplies the binary under test.
fn farhelm_binary() -> PathBuf {
    resolve_farhelm_binary(
        std::env::var_os("FARHELM_TEST_BINARY"),
        env!("CARGO_BIN_EXE_farhelm"),
    )
}

/// A missing payload is a broken test setup, even on a machine where the
/// systemd or ssh check will skip the test. Never fall back from an override.
fn resolve_farhelm_binary(override_env: Option<OsString>, cargo_bin: &str) -> PathBuf {
    let (source, path) = match override_env {
        Some(path) => ("FARHELM_TEST_BINARY", PathBuf::from(path)),
        None => ("CARGO_BIN_EXE_farhelm", PathBuf::from(cargo_bin)),
    };
    assert!(
        path.is_file(),
        "{source} does not name a file: {}",
        path.display()
    );
    path
}

/// Silently using Cargo's binary here would exercise the wrong build in
/// the CentOS gate. Reject a missing override even with a valid fallback.
#[farhelm_testtrace::test]
#[should_panic(expected = "FARHELM_TEST_BINARY does not name a file")]
fn missing_payload_override_fails() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("missing").into_os_string();
    resolve_farhelm_binary(Some(missing), env!("CARGO_BIN_EXE_farhelm"));
}

/// Ends, on drop, every terminal host whose socket is in `hosts`, so a
/// failing test never leaves a host behind, including a start that
/// failed midway or a host that never answered. It is made before the
/// spawn and needs no pid from the host: it finds the processes whose
/// command line is `... internal terminal-host --socket <hosts>/<name>`,
/// which only this test's hosts can have, since `hosts` is in the test's
/// own temporary directory.
#[cfg(target_os = "linux")]
struct RealHostsGuard {
    hosts: PathBuf,
}

#[cfg(target_os = "linux")]
impl RealHostsGuard {
    /// The pids of live processes serving a socket in `hosts`.
    fn hosts_running(&self) -> Vec<i32> {
        let prefix = format!("{}/", self.hosts.display());
        let Ok(entries) = std::fs::read_dir("/proc") else {
            return Vec::new();
        };
        entries
            .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<i32>().ok())
            .filter(|pid| {
                std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|cmdline| {
                    let args: Vec<&[u8]> = cmdline.split(|byte| *byte == 0).collect();
                    args.windows(3).any(|window| {
                        window[0] == b"terminal-host"
                            && window[1] == b"--socket"
                            && window[2].starts_with(prefix.as_bytes())
                    })
                })
            })
            .collect()
    }
}

#[cfg(target_os = "linux")]
impl Drop for RealHostsGuard {
    fn drop(&mut self) {
        for pid in self.hosts_running() {
            // SAFETY: signalling a host of this test's own socket
            // directory, found by its command line just above.
            unsafe {
                libc::kill(pid, libc::SIGCONT);
                libc::kill(pid, libc::SIGKILL);
            }
            eprintln!("fixture: killed the terminal host {pid} the test left");
        }
    }
}

/// Why this matters: the stop step's host stop is only worth anything if
/// the real command, run the way the script runs it, ends a real host,
/// and the step leaves the state directory such that a retry, including
/// one after the lib removal deleted `farhelm`, completes without it.
///
/// Spec: a live host started from the built `farhelm` in the state
/// directory is ended by the stop step (its process gone, its socket file
/// and `hosts` gone) and the step completes; a retry skips as already
/// done, and so does a retry whose `farhelm` no longer exists.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn uninstall_stop_ends_a_live_terminal_host() {
    let farhelm = farhelm_binary();
    let root = tempfile::tempdir().unwrap();
    let state = root.path().join("state");
    tokio::fs::create_dir_all(&state).await.unwrap();
    let guard = RealHostsGuard {
        hosts: state.join("hosts"),
    };
    let spawned = farhelm_supervisor::hosts::spawn_host(
        &farhelm,
        &state,
        farhelm_supervisor::hosts::ChildSpec {
            argv: vec!["/bin/sh".into(), "-c".into(), "exec sleep 600".into()],
            cwd: "/".into(),
            env: vec![("PATH".into(), "/usr/bin:/bin".into())],
            size: terminal_host::protocol::Size { cols: 80, rows: 24 },
            journal_cap: 1024 * 1024,
            initial_snapshot: None,
        },
        &farhelm_supervisor::hosts::HostTag {
            session_id: "0f8e2b9c-4c1d-4e7a-9a53-7d2f61c0b8e4".into(),
            created_ns: farhelm_supervisor::hosts::tag::creation_stamp(),
            role: farhelm_supervisor::hosts::HostRole::Agent {
                generation: 1,
                agent_instance: None,
            },
        },
    )
    .await
    .expect("the host starts");
    let running = guard.hosts_running();
    assert_eq!(
        running.len(),
        1,
        "fixture premise: exactly the one host runs before the stop"
    );
    let pid = running[0];

    let outcome = run_stop_step_in_fixture_home(root.path(), &farhelm, &state).await;
    assert!(
        matches!(outcome, Ok(ActionOutcome::Completed)),
        "the stop must end the host: {outcome:?}"
    );
    wait_for_exit(pid, "the stop step must end the live terminal host").await;
    assert!(
        !spawned.socket.exists() && !guard.hosts.exists(),
        "an ended host leaves no socket file, and the step removes hosts"
    );
    for retry_farhelm in [farhelm.clone(), root.path().join("removed-farhelm")] {
        assert!(
            matches!(
                run_stop_step_in_fixture_home(root.path(), &retry_farhelm, &state)
                    .await
                    .unwrap(),
                ActionOutcome::Skipped(_)
            ),
            "a retry with {} finds nothing left",
            retry_farhelm.display()
        );
    }
}

/// Record every spawn so the local case can detect an accidental
/// round trip through ssh even if localhost happens to work.
struct RecordingLauncher {
    programs: Mutex<Vec<String>>,
}

impl RecordingLauncher {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            programs: Mutex::new(Vec::new()),
        })
    }
}

impl CommandLauncher for RecordingLauncher {
    fn spawn(
        &self,
        command: &mut tokio::process::Command,
    ) -> std::io::Result<tokio::process::Child> {
        self.programs.lock().unwrap().push(
            command
                .as_std()
                .get_program()
                .to_string_lossy()
                .into_owned(),
        );
        command.spawn()
    }
}

/// A payload source whose `farhelm` the real-transport case swaps
/// between its ADD and UPDATE runs, so the update installs a binary
/// that differs from the one it replaces.
#[derive(Debug)]
struct MutablePayload {
    farhelm: Mutex<PathBuf>,
}

#[async_trait]
impl PayloadSource for MutablePayload {
    async fn path(&self, _arch: PayloadTarget) -> anyhow::Result<PathBuf> {
        Ok(self.farhelm.lock().unwrap().clone())
    }
}

/// Failure-safe cleanup for every real user unit created below.
///
/// Drop uses only the nonce-named unit and the fixture's own state
/// directory. It never broad-matches Farhelm units or paths, and therefore remains
/// safe on assertion failure as well as on the happy path.
struct UnitGuard {
    unit: String,
    unit_path: PathBuf,
    state_dir: PathBuf,
    cleaned: bool,
    /// Set when ending the fixture's terminal hosts could not be
    /// confirmed, so that a [`FixtureRoot`] sharing it keeps the state
    /// (the hosts' sockets and the supervisor's log) instead of deleting
    /// the only evidence of a host that may still run.
    keep_root: Arc<std::sync::atomic::AtomicBool>,
}

/// A fixture's temporary root that is kept, and named on stderr, rather
/// than removed when its [`UnitGuard`] could not confirm that the
/// terminal hosts it held have ended. Removed on drop otherwise, as the
/// plain temporary directory it wraps would be.
struct FixtureRoot {
    dir: Option<tempfile::TempDir>,
    keep: Arc<std::sync::atomic::AtomicBool>,
}

impl FixtureRoot {
    fn new() -> Self {
        Self {
            dir: Some(tempfile::tempdir().expect("isolated provisioning root")),
            keep: Arc::default(),
        }
    }

    fn path(&self) -> &Path {
        self.dir.as_ref().expect("held until drop").path()
    }

    /// The flag a [`UnitGuard`] sets to keep this root.
    fn keep_flag(&self) -> Arc<std::sync::atomic::AtomicBool> {
        self.keep.clone()
    }
}

impl Drop for FixtureRoot {
    fn drop(&mut self) {
        if self.keep.load(std::sync::atomic::Ordering::SeqCst)
            && let Some(dir) = self.dir.take()
        {
            eprintln!(
                "provisioning fixture root kept for diagnosis, since ending its terminal hosts was not \
                 confirmed: {}",
                dir.keep().display()
            );
        }
    }
}

impl UnitGuard {
    /// Finish teardown only after every fixture-owned resource is proven
    /// absent; callers must surface failure instead of trusting Drop.
    fn cleanup(&mut self) -> anyhow::Result<()> {
        // The provisioned supervisor runs the bare `supervisor run`, so its
        // sessions run in terminal hosts, which live in the unit's control
        // group and outlive its main process (`KillMode=process`):
        // stopping the unit alone leaves them running. End everything in
        // the group first; a unit that is not loaded has nothing to end.
        let _ = std::process::Command::new("systemctl")
            .args([
                "--user",
                "kill",
                "--kill-whom=all",
                "--signal=SIGTERM",
                "--",
                &self.unit,
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let disable = std::process::Command::new("systemctl")
            .args(["--user", "--runtime", "disable", "--now", "--", &self.unit])
            .output()
            .context("stopping the nonce provisioning unit")?;
        if !disable.status.success()
            && !String::from_utf8_lossy(&disable.stderr).contains("does not exist")
        {
            bail!(
                "stopping nonce unit {} failed: {}",
                self.unit,
                String::from_utf8_lossy(&disable.stderr)
            );
        }
        match std::fs::remove_file(&self.unit_path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error).context("removing the fixture-owned unit file"),
        }
        let reload = std::process::Command::new("systemctl")
            .args(["--user", "daemon-reload"])
            .output()
            .context("reloading after nonce unit removal")?;
        if !reload.status.success() {
            bail!(
                "reloading after nonce unit removal failed: {}",
                String::from_utf8_lossy(&reload.stderr)
            );
        }

        let active = std::process::Command::new("systemctl")
            .args(["--user", "is-active", "--", &self.unit])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .context("verifying nonce unit inactivity")?;
        let enabled = std::process::Command::new("systemctl")
            .args(["--user", "is-enabled", "--", &self.unit])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .context("verifying nonce unit disablement")?;
        if active.success() || enabled.success() || self.unit_path.exists() {
            bail!(
                "nonce teardown verification failed: active={}, enabled={}, file={}",
                active.success(),
                enabled.success(),
                self.unit_path.exists(),
            );
        }
        // Whatever the unit's control group no longer reaches: a unit
        // the uninstall already removed and forgot leaves no group to
        // signal, and a host whose stop failed would outlive it.
        let ended = end_fixture_hosts(&self.state_dir)
            .and_then(|()| wait_no_listening_host_sockets(&self.state_dir));
        if let Err(error) = ended {
            self.keep_root
                .store(true, std::sync::atomic::Ordering::SeqCst);
            return Err(error).context("nonce teardown verification failed");
        }
        self.cleaned = true;
        Ok(())
    }
}

/// End every terminal host still listening under `state_dir`'s
/// `hosts/`, without relying on the provisioned unit still existing, and
/// report every host whose end could not be confirmed.
///
/// The unit-wide kill reaches hosts only while systemd still knows the
/// unit; once an uninstall has removed and forgotten it, a host its stop
/// missed keeps running with nothing left to end it, and this fixture's
/// state is a plain temporary directory no harness sweep looks at. So:
/// first the supervisor's own stop of a state directory's hosts (the
/// command an uninstall runs), which needs their socket files; then, for
/// every listener the kernel still lists under that path (its file may be
/// gone), the process found by its command line naming that socket
/// (within the bounded search the supervisor itself uses), ended by the
/// verified signal, which re-checks the process's identity and command
/// line before each signal. Every remaining host is tried before the
/// failures are reported together. Runs on a thread of its own with a
/// runtime of its own, since its callers include `Drop` and code already
/// inside a test's runtime; that runtime is shut down without waiting for
/// a process-table walk the search gave up on, as `farhelm`'s own command
/// does, so a stuck walk costs a thread, never the teardown.
fn end_fixture_hosts(state_dir: &Path) -> anyhow::Result<()> {
    use farhelm_supervisor::hosts::process::{
        PROCESS_SEARCH_DEADLINE, find_socket_process, terminate_verified,
    };
    let state_dir = state_dir.to_path_buf();
    std::thread::spawn(move || -> anyhow::Result<()> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .context("a runtime for ending the fixture's hosts")?;
        let failures = runtime.block_on(async {
            let _ = farhelm_supervisor::hosts::stop::stop_terminal_hosts(&state_dir).await;
            let sockets = match listening_host_sockets(&state_dir) {
                Ok(sockets) => sockets,
                Err(error) => return vec![format!("{error:#}")],
            };
            let mut failures = Vec::new();
            for socket in sockets {
                match find_socket_process(&socket, PROCESS_SEARCH_DEADLINE).await {
                    Ok(Some(host)) => {
                        if let Err(error) = terminate_verified(&host, &socket).await {
                            failures.push(format!("{}: {error}", socket.display()));
                        }
                    }
                    Ok(None) => failures.push(format!(
                        "{}: still listening, and no process names it",
                        socket.display()
                    )),
                    Err(why) => failures.push(format!("{}: {why}", socket.display())),
                }
            }
            failures
        });
        runtime.shutdown_background();
        if failures.is_empty() {
            Ok(())
        } else {
            bail!(
                "ending the fixture's terminal hosts was not confirmed: {}",
                failures.join("; ")
            )
        }
    })
    .join()
    .map_err(|_| anyhow::anyhow!("the thread ending the fixture's hosts panicked"))?
}

/// Fail while holding a unit's guard, as a test does whose assertion or
/// `?` ends it early. Nothing here cleans up, so only the guard's `Drop`
/// can.
fn planted_failure(_guard: UnitGuard) -> anyhow::Result<()> {
    bail!("planted failure")
}

impl Drop for UnitGuard {
    fn drop(&mut self) {
        if self.cleaned {
            return;
        }
        // As in `cleanup`: the unit's terminal hosts first, which a stop
        // of its main process leaves running.
        let _ = std::process::Command::new("systemctl")
            .args([
                "--user",
                "kill",
                "--kill-whom=all",
                "--signal=SIGTERM",
                "--",
                &self.unit,
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = std::process::Command::new("systemctl")
            .args(["--user", "--runtime", "disable", "--now", "--", &self.unit])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = std::fs::remove_file(&self.unit_path);
        let _ = std::process::Command::new("systemctl")
            .args(["--user", "daemon-reload"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        // Hosts the unit no longer reaches, then what still listens, said
        // out loud: Drop cannot fail the test, and the fixture's root goes
        // right after it, so a surviving host would otherwise go unseen.
        let ended = end_fixture_hosts(&self.state_dir);
        let still = listening_host_sockets(&self.state_dir);
        if ended.is_err() || !still.as_ref().is_ok_and(Vec::is_empty) {
            self.keep_root
                .store(true, std::sync::atomic::Ordering::SeqCst);
        }
        eprintln!(
            "provisioning test teardown fell back to Drop for nonce unit {}; explicit cleanup did not \
             complete; ending its terminal hosts: {ended:?}; still listening: {still:?}",
            self.unit
        );
    }
}

async fn user_manager_available() -> bool {
    tokio::process::Command::new("systemctl")
        .args(["--user", "show-environment"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|status| status.success())
}

/// Can this machine reach `destination` unattended, over the user's own
/// ssh configuration, with no prompt of any kind?
///
/// The option set is the transport's own: `BatchMode` refuses to ask for
/// a passphrase or password, and `StrictHostKeyChecking=yes` refuses to
/// ask about an unknown host key. A destination that fails this check
/// would fail every ssh the provisioning run makes, so answering it here
/// turns an unusable environment into a named skip instead of a
/// mid-install failure.
///
/// Takes the destination rather than assuming `localhost`: the same
/// probe guards the ssh-to-localhost variant and the remote one
/// [`ssh_test_destination`] selects.
async fn ssh_available(destination: &str) -> bool {
    tokio::process::Command::new("ssh")
        .args([
            "-o",
            "BatchMode=yes",
            "-o",
            "StrictHostKeyChecking=yes",
            "-o",
            "ConnectTimeout=10",
            destination,
            "true",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|status| status.success())
}

/// The ssh destination the real-provisioning case installs onto, when
/// something outside the test names one.
///
/// This is the switch between the case's two shapes, and it exists
/// because a helm and the host it provisions are only ever the same
/// machine in a test. `scripts/test-provision-centos.sh` sets it to an
/// ssh alias for a systemd-booted CentOS Stream 9 container, which is
/// how the suite covers a helm on one distribution installing onto
/// another — the case the removed `ID=ubuntu` gate used to forbid, and
/// one no GitHub-hosted runner can otherwise stand in for.
///
/// Absent — a developer laptop, and CI's own Ubuntu runner — the case
/// keeps its localhost shape unchanged. Present, it becomes remote:
/// installs land in the target's own default paths and every
/// post-condition is read back through the helm, because the test
/// process cannot see the target's filesystem.
///
/// READ, never written. Tests in this binary share one process, so a
/// test that set environment variables would race every other one; the
/// value is supplied by whoever launched `cargo test`.
fn ssh_test_destination() -> Option<String> {
    std::env::var("FARHELM_TEST_SSH_DESTINATION")
        .ok()
        .map(|destination| destination.trim().to_string())
        .filter(|destination| !destination.is_empty())
}

/// Prove both halves of session survival: the supervisor still reports a
/// live process, and the post-restart supervisor can drive its terminal.
///
/// Wait through provisional `Unknown` (R-GPJJR) before checking whether
/// the retained session is live.
///
/// The terminal is driven the way the desktop app drives it, as a grid
/// viewer typing `text` and an Enter `key`, and the typed line must then
/// show its output in the grid's rows.
async fn assert_session_operable(client: &farhelm_helm::SupervisorClient, session_id: &str) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    let session = loop {
        let listing = client.list_sessions().await.expect("list live session");
        let session = listing
            .sessions
            .iter()
            .find(|session| session.id == session_id)
            .cloned()
            .expect("the retained session must remain listed");
        if session.status.is_live()
            || !matches!(session.status, farhelm_proto::SessionStatus::Unknown)
            || tokio::time::Instant::now() >= deadline
        {
            break session;
        }
        // sleep-ok: wait for status sampling; the deadline bounds observation.
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert!(
        session.status.is_live(),
        "the retained session is not running: {:?}",
        session.status
    );

    let (channel, mut terminal) = client
        .attach_terminal(
            session_id,
            80,
            24,
            farhelm_proto::TerminalSelector::default(),
            "",
        )
        .await
        .expect("attach to the retained session");
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match terminal.recv().await {
                Some(farhelm_helm::TermEvent::ReplayComplete) => break,
                Some(farhelm_helm::TermEvent::Data(_)) => {}
                Some(farhelm_helm::TermEvent::Detached(reason)) => {
                    panic!("retained terminal detached during replay: {reason}")
                }
                None => panic!("retained terminal ended during replay"),
            }
        }
    })
    .await
    .expect("retained terminal replay did not complete");

    let token = format!("farhelmoperable{}", uuid::Uuid::new_v4().simple());
    let marker = token.to_ascii_uppercase();
    let command = format!("printf '%s\\n' '{token}' | tr '[:lower:]' '[:upper:]'");
    // The desktop app's grid client sends typed characters as `text` and
    // Enter as a `key`, and the supervisor encodes them for the program
    // from the terminal's modes.
    use farhelm_proto::grid::GridInput;
    let enter = GridInput::Key {
        key: "Enter".into(),
        code: "Enter".into(),
        kc: 13,
        mods: 0,
        mac: false,
    };
    for message in [GridInput::Text { data: command }, enter] {
        client
            .send_grid_input(channel, message.encode().expect("a grid input message"))
            .await
            .expect("the retained terminal takes grid input");
    }
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match terminal.recv().await {
                // A grid stream carries the screen's rows, not the
                // program's bytes: the marker is looked for in the text
                // of the rows each message draws or adds to history.
                Some(farhelm_helm::TermEvent::Data(bytes)) => {
                    use farhelm_proto::grid::{GridOutput, Row};
                    let text = |row: &Row| {
                        row.runs
                            .iter()
                            .map(|run| run.text.as_str())
                            .collect::<String>()
                    };
                    let shown = match GridOutput::decode(&bytes).expect("a grid message") {
                        GridOutput::Rows { rows, .. } => {
                            rows.iter().any(|row| text(&row.row).contains(&marker))
                        }
                        GridOutput::History { rows, .. } => {
                            rows.iter().any(|row| text(row).contains(&marker))
                        }
                        _ => false,
                    };
                    if shown {
                        break;
                    }
                }
                Some(farhelm_helm::TermEvent::ReplayComplete) => {}
                Some(farhelm_helm::TermEvent::Detached(reason)) => {
                    panic!("retained terminal detached before accepting input: {reason}")
                }
                None => panic!("retained terminal ended before accepting input"),
            }
        }
    })
    .await
    .expect("retained terminal did not echo post-restart input");
    client.detach(channel).await;
}

/// Capture the ended session's own socket before uninstall removes it.
/// A different session's listener would make the teardown check inconclusive.
async fn host_socket_of(state_dir: &Path, session_id: &str) -> PathBuf {
    use farhelm_supervisor::store::{SessionStore, TerminalKind};
    let row = SessionStore::open(&state_dir.join("supervisor.db"), false)
        .await
        .expect("open the supervisor's store without migrations")
        .session(session_id)
        .await
        .expect("read the session")
        .expect("the session's row");
    assert_eq!(row.terminal_kind, TerminalKind::Host);
    assert!(
        !row.terminal_address.is_empty(),
        "the host row of {session_id} names no socket"
    );
    state_dir.join("hosts").join(row.terminal_address)
}

/// Every socket path in the kernel's table of unix sockets
/// (`/proc/net/unix`, Linux only, as this suite is) that a live process
/// listens on and that lies under `state_dir`'s `hosts/`, in the spelling
/// given or its canonical form.
///
/// Read by path prefix rather than from the directory's entries: an
/// uninstall unlinks the socket files and the directory after its stop
/// reports success, and a listener whose file is gone is still in the
/// table, so walking the directory would report a surviving host as
/// absent. Passive on purpose, too: connecting to a host would make it
/// serve this test instead of its supervisor. A table that cannot be read
/// is an error, never "none".
fn listening_host_sockets(state_dir: &Path) -> anyhow::Result<Vec<PathBuf>> {
    // The listen flag (`__SO_ACCEPTCON`) in the table's flags column.
    const LISTENING: u32 = 0x0001_0000;
    let mut prefixes = vec![state_dir.join("hosts")];
    if let Ok(real) = std::fs::canonicalize(state_dir) {
        prefixes.push(real.join("hosts"));
    }
    let table = std::fs::read_to_string("/proc/net/unix").context("reading /proc/net/unix")?;
    let mut found = Vec::new();
    for line in table.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let (Some(flags), Some(path)) = (fields.get(3), fields.get(7)) else {
            continue;
        };
        let flags = u32::from_str_radix(flags, 16)
            .with_context(|| format!("an unreadable flags column in /proc/net/unix: {line}"))?;
        let path = PathBuf::from(path);
        if flags & LISTENING != 0 && prefixes.iter().any(|prefix| path.starts_with(prefix)) {
            found.push(path);
        }
    }
    Ok(found)
}

/// Whether a live process listens on `socket`, by the same table.
fn socket_listens(socket: &Path) -> bool {
    let state_dir = socket
        .parent()
        .and_then(Path::parent)
        .expect("a host socket lives in <state>/hosts/");
    let real = std::fs::canonicalize(socket).ok();
    listening_host_sockets(state_dir)
        .expect("reading the kernel's socket table")
        .iter()
        .any(|listening| listening == socket || Some(listening) == real.as_ref())
}

/// Wait, within a bound, until no process listens on a terminal-host
/// socket under `state_dir`, failing with what still listens.
///
/// Synchronous because the teardown guard's checks are; a bounded poll
/// of the kernel's table is the only observable of a host's listener
/// ending.
fn wait_no_listening_host_sockets(state_dir: &Path) -> anyhow::Result<()> {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        let listening = listening_host_sockets(state_dir)?;
        if listening.is_empty() {
            return Ok(());
        }
        if std::time::Instant::now() >= deadline {
            bail!(
                "terminal hosts still listen under {}: {listening:?}",
                state_dir.display()
            );
        }
        // sleep-ok: bounded polling of the kernel's socket table for the hosts' listeners to end
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Exercise the complete installer against a real user manager, through
/// direct local process/file operations, through ssh to localhost, or
/// through ssh to a genuinely different machine.
///
/// The two SELF-DIRECTED shapes (local, and ssh to localhost) keep every
/// install/state path fixture-owned and linger simulated: the unit file
/// stays below the fixture root and the user manager sees it only
/// through a nonce-scoped runtime link removed by [`UnitGuard`] on every
/// exit. That isolation exists because the target is the developer's own
/// machine, and a test has no business installing into the real
/// `~/.local/lib/farhelm`.
///
/// The REMOTE shape — selected by [`ssh_test_destination`] — inverts
/// that. The target is a disposable container on another distribution,
/// so it installs into the target's own default paths (which is the
/// layout the product actually ships) and there is nothing on this
/// machine to guard. It also cannot assert on files: this process can
/// see none of the target's filesystem, so convergence is read back
/// through the helm instead — the run completes, the host connects, a
/// session spawns and stays operable across an UPDATE that replaced the
/// binary underneath it. Every fixture-path assertion below is therefore
/// gated on `remote`, with the reason at the site.
///
/// SSH exercises Add. The local fixture uses a test-only Update planner
/// to exercise direct installation under a real user manager (R-8E43S).
async fn real_provisioning_case(use_ssh: bool, update: bool) {
    let payload = farhelm_binary();
    // An explicitly named destination is the remote shape; the ssh case
    // otherwise dials this machine as `localhost`, exactly as before.
    let remote_destination = use_ssh.then(ssh_test_destination).flatten();
    let remote = remote_destination.is_some();
    let destination = remote_destination.unwrap_or_else(|| "localhost".to_string());
    // Skips name the destination, so a log that says a run was skipped
    // also says WHICH host went uncovered. A remote leg exists to prove
    // one specific host got provisioned; "skipped" without that name is
    // indistinguishable from the localhost run that always skips on a
    // manager-less runner.
    let test_name = if use_ssh {
        format!("provisioning_over_ssh_to_{destination}")
    } else {
        "provisioning_over_the_direct_local_transport".to_string()
    };
    // A user manager is required HERE only when the install lands here.
    // The remote shape installs nothing on this machine, and the runner
    // that hosts the container has no user manager of its own — gating
    // on one would skip the leg exactly where it is meant to run.
    if !remote && !user_manager_available().await {
        eprintln!("SKIPPED {test_name}: no usable systemd user manager exists on this host");
        return;
    }
    if use_ssh && !ssh_available(&destination).await {
        eprintln!(
            "SKIPPED {test_name}: passwordless, already-trusted ssh to {destination} is unavailable"
        );
        return;
    }

    let root = FixtureRoot::new();
    let lib_dir = root.path().join("lib");
    let supervisor_state = root.path().join("supervisor-state");
    let probe_state = root.path().join("probe-state-never-created");
    let probe_farhelm = root.path().join("probe-farhelm-never-created");
    let unit_dir = root.path().join("units");
    let helm_state = if use_ssh {
        root.path().join("helm-state")
    } else {
        supervisor_state.clone()
    };
    tokio::fs::create_dir_all(&helm_state).await.unwrap();
    // The unit name stays nonce-scoped in every shape. On this machine
    // that is what keeps the fixture from colliding with a real
    // installation; on the container it costs nothing and makes the run
    // identifiable in the target's journal.
    let unit = format!("farhelm-provisioning-test-{}.service", uuid::Uuid::new_v4());
    let unit_path = unit_dir.join(&unit);
    // No guard for a remote target: every resource it verifies (this
    // user manager's units, the fixture's terminal hosts) belongs to
    // the machine running the test, and the remote install owns none of
    // them. The container is the teardown.
    let mut guard = (!remote).then(|| UnitGuard {
        unit: unit.clone(),
        unit_path: unit_path.clone(),
        state_dir: supervisor_state.clone(),
        cleaned: false,
        keep_root: root.keep_flag(),
    });
    let store = HelmStore::open(&helm_state.join("helm.db")).await.unwrap();
    let manager = ConnectionManager::start(
        store.clone(),
        Arc::new(farhelm_helm::manager::SystemTransport::new(&helm_state)),
        farhelm_helm::manager::Cadence::default(),
    )
    .await
    .unwrap();
    let payloads = Arc::new(MutablePayload {
        farhelm: Mutex::new(payload.clone()),
    });
    let launcher = RecordingLauncher::new();
    // Linger stays simulated in every shape, including the remote one:
    // `scripts/test-provision-centos.sh` already enables it on the
    // container's account (the user manager has to survive the ssh
    // session that starts it), so a real `loginctl enable-linger` here
    // would prove nothing the harness has not already established, and
    // it keeps the backend identical across the three shapes.
    let system_backend = SystemBackend::with_simulated_linger(helm_state.clone(), Ok(()), true)
        .with_launcher(launcher.clone());
    // Fixture-owned paths exist to keep an install off the DEVELOPER's
    // machine. A remote target is a disposable container, so it takes
    // the production layout instead — which is also the only layout
    // whose directories the plan can be sure exist there, and the one
    // real users get.
    let layout = if remote {
        PlanLayout {
            local_state_dir: supervisor_state.clone(),
            override_lib_dir: None,
            override_farhelm_path: None,
            override_state_dir: None,
            override_unit_dir: None,
            unit_name: unit.clone(),
        }
    } else {
        PlanLayout {
            local_state_dir: supervisor_state.clone(),
            override_lib_dir: Some(lib_dir.clone()),
            override_farhelm_path: None,
            override_state_dir: Some(supervisor_state.clone()),
            override_unit_dir: Some(unit_dir),
            unit_name: unit.clone(),
        }
    };
    let service = injected_service(
        store.clone(),
        Arc::clone(&manager),
        system_backend,
        Arc::clone(&payloads) as Arc<dyn PayloadSource>,
        layout,
        payload.clone(),
    );
    let (accepted, plan) = if use_ssh {
        // The self-directed probe points at paths under the fixture root
        // that are never created, which is how it guarantees "absent"
        // without depending on what this machine happens to have
        // installed. A remote probe passes neither: the container has no
        // supervisor at all, so the target's own defaults answer absent
        // on their own — and letting the probe use them is what makes
        // the recorded coordinates the ones a real ADD would record.
        let (probe_remote_farhelm, probe_remote_state_dir) = if remote {
            (None, None)
        } else {
            (
                Some(
                    probe_farhelm
                        .to_str()
                        .expect("temp path is UTF-8")
                        .to_string(),
                ),
                Some(
                    probe_state
                        .to_str()
                        .expect("temp path is UTF-8")
                        .to_string(),
                ),
            )
        };
        let response = service
            .probe(ProbeRequest {
                target: ProbeDestination::Ssh {
                    destination: destination.clone(),
                    tailscale: None,
                },
                remote_farhelm: probe_remote_farhelm,
                remote_state_dir: probe_remote_state_dir,
                new_entry: None,
            })
            .await
            .unwrap();
        let ProbeResponse::Provisionable { probe_id, plan, .. } = response else {
            panic!("an absent isolated supervisor must produce a plan")
        };
        let accepted = service
            .start_add(AddRequest {
                probe_id,
                consent: None,
            })
            .await
            .unwrap();
        (accepted, plan)
    } else {
        let local = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.kind == HostKind::Local)
            .expect("the reserved local row always exists");
        let planned = service
            .plan_update_for_local_executor_tests(local.id)
            .await
            .unwrap();
        let accepted = service
            .start_update(
                local.id,
                ProvisionRequest {
                    probe_id: planned.probe_id,
                },
            )
            .await
            .unwrap();
        (accepted, planned.plan)
    };
    assert_eq!(
        plan.is_remote(),
        use_ssh,
        "the local case must never silently become SSH-to-self"
    );
    let completed = match wait_real_run(&service, accepted.host_id).await {
        Ok(completed) => completed,
        Err(error) => {
            service.abort_run(accepted.host_id).await;
            if let Some(guard) = guard.as_mut() {
                guard
                    .cleanup()
                    .expect("cleanup after the timed-out install");
            }
            panic!("{error:#}");
        }
    };
    assert_eq!(completed.status, RunStatus::Completed, "{completed:?}");
    // Everything in this block reads the TARGET's filesystem through
    // this process's own, which only holds where the target is this
    // machine. The remote shape's equivalent evidence is the connected
    // host and the operable session below: a supervisor cannot answer
    // the protocol hello unless the binary landed, the unit was written,
    // and the user manager started it.
    if !remote {
        assert!(lib_dir.join("farhelm").is_file());
        assert!(unit_path.is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o7777;
            assert_eq!(mode(&lib_dir), 0o755);
            assert_eq!(mode(&supervisor_state), 0o700);
            assert_eq!(mode(unit_path.parent().unwrap()), 0o755);
        }
        let active = tokio::process::Command::new("systemctl")
            .args(["--user", "is-active", "--", &unit])
            .output()
            .await
            .unwrap();
        assert!(
            active.status.success(),
            "the nonce unit is not active: {}",
            String::from_utf8_lossy(&active.stderr)
        );
    }
    assert!(
        manager
            .state(accepted.host_id)
            .is_some_and(|state| state.is_connected())
    );
    if !use_ssh {
        assert!(
            launcher
                .programs
                .lock()
                .unwrap()
                .iter()
                .all(|program| { !program.ends_with("ssh") }),
            "the direct local case launched ssh"
        );
    }

    // A rerun of discovery uses the answering supervisor as-is. It does
    // not reinterpret an explicit retry as permission to update — and
    // for the local row this is also the proof that a supervisor which
    // ANSWERS still discovers normally, rather than being swallowed by
    // the refusal an absent one now gets.
    let previous_run = completed.run_id;
    let rerun = service
        .probe(ProbeRequest {
            target: if use_ssh {
                ProbeDestination::Ssh {
                    destination: destination.clone(),
                    tailscale: None,
                }
            } else {
                ProbeDestination::Local
            },
            remote_farhelm: None,
            remote_state_dir: None,
            new_entry: None,
        })
        .await
        .unwrap();
    assert!(matches!(rerun, ProbeResponse::Discovered { .. }));
    assert_eq!(
        service.view(accepted.host_id).await.unwrap().run_id,
        previous_run
    );

    // The working directory has to exist ON THE TARGET. The fixture root
    // does for a self-directed run; a remote target has never heard of
    // it, so use the one directory every POSIX host is required to have.
    let cwd = if remote {
        "/tmp".to_string()
    } else {
        root.path()
            .to_str()
            .expect("temp path is UTF-8")
            .to_string()
    };
    // The rerun probe immediately above ends with `retry_now`, which
    // drops this host's live connection without waiting for the actor,
    // so THIS is the call most likely to be issued on a connection the
    // manager is retiring underneath it — see
    // [`through_the_current_connection`]. The intent key is what makes
    // the retry safe: a create whose answer was lost is replayed rather
    // than repeated, so a second session can never appear behind this
    // test's back.
    let create_key = uuid::Uuid::new_v4().to_string();
    let session = through_the_current_connection(
        &manager,
        accepted.host_id,
        "create an operable session through the provisioned host",
        |client| {
            let cwd = cwd.clone();
            let key = create_key.clone();
            async move {
                client
                    .create_session_with_key(&cwd, "/bin/sh", None, 80, 24, Some(key))
                    .await
            }
        },
    )
    .await;

    if update {
        let newer = root.path().join("farhelm-newer");
        let mut bytes = tokio::fs::read(&payload).await.unwrap();
        bytes.extend_from_slice(b"farhelm-test-newer-payload");
        tokio::fs::write(&newer, &bytes).await.unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            tokio::fs::set_permissions(&newer, std::fs::Permissions::from_mode(0o755))
                .await
                .unwrap();
        }
        *payloads.farhelm.lock().unwrap() = newer;
        let update_plan = if use_ssh {
            service.plan_update(accepted.host_id).await.unwrap()
        } else {
            service
                .plan_update_for_local_executor_tests(accepted.host_id)
                .await
                .unwrap()
        };
        let update_run = service
            .start_update(
                accepted.host_id,
                ProvisionRequest {
                    probe_id: update_plan.probe_id,
                },
            )
            .await
            .unwrap();
        let completed = match wait_real_run(&service, update_run.host_id).await {
            Ok(completed) => completed,
            Err(error) => {
                service.abort_run(update_run.host_id).await;
                if let Some(guard) = guard.as_mut() {
                    guard.cleanup().expect("cleanup after timed-out UPDATE");
                }
                panic!("{error:#}");
            }
        };
        assert_eq!(completed.status, RunStatus::Completed, "{completed:?}");
        if remote {
            // No filesystem to hash, so the run's own steps say that the
            // new binary moved. The run's status cannot: it is Completed
            // as well when the hash guard skips both steps. What follows
            // shows the rest: the unit restarted onto a binary that
            // landed whole and executable, since the helm reconnects to a
            // supervisor that still owns the session started before the
            // replacement.
            for name in ["upload-farhelm", "install-farhelm"] {
                let step = completed
                    .steps
                    .iter()
                    .find(|step| step.step == name)
                    .unwrap_or_else(|| panic!("no step {name}: {completed:?}"));
                assert_eq!(step.status, StepStatus::Completed, "{step:?}");
            }
        } else {
            // Keep the binary out of the failure output.
            assert!(
                tokio::fs::read(lib_dir.join("farhelm")).await.unwrap() == bytes,
                "UPDATE must converge to the newer payload"
            );
        }
    }
    // A bare snapshot is enough HERE, unlike at the create above: the
    // only `retry_now` left behind is the UPDATE run's own
    // `AttachSupervisor`, which does not complete until it has observed
    // a NEW incarnation, so `wait_real_run` returning means the
    // reconnect this test could race has already happened and no nudge
    // is outstanding. Nothing after this point asks the manager to
    // reconfigure or re-dial the row.
    let client = wait_real_client(&manager, accepted.host_id).await;
    assert_session_operable(&client, &session.id).await;
    client.delete_session(&session.id).await.unwrap();

    // UNINSTALL leg, for the ssh shapes only: the helm's own machine has
    // no panel uninstall (it is `farhelm uninstall`'s). The panel's
    // removal runs for real over ssh.
    if use_ssh {
        // An ENDED session keeps its terminal alive: a terminal host
        // keeps its process and final screen after its program exits (every
        // terminal of a provisioned supervisor is a host).
        // Uninstall accepts ended sessions, and its stop must end that
        // process as well. Removing the unit and reloading restores
        // control-group termination; the ended terminal distinguishes
        // that mechanism from a process exiting when its last terminal
        // disappears.
        let ended = client
            .create_session_with_key(
                &cwd,
                "true",
                None,
                80,
                24,
                Some(uuid::Uuid::new_v4().to_string()),
            )
            .await
            .unwrap();
        let settled = tokio::time::timeout(Duration::from_secs(60), async {
            loop {
                let listing = client.list_sessions().await.unwrap();
                if listing
                    .sessions
                    .iter()
                    .any(|session| session.id == ended.id && session.status.has_ended())
                {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(100)).await; // sleep-ok: polling interval for the session's exit to be reported
            }
        })
        .await;
        assert!(
            settled.is_ok(),
            "the `true` session never reported having ended"
        );
        let listing = client.list_sessions().await.unwrap();
        assert!(
            listing
                .sessions
                .iter()
                .any(|session| session.id == ended.id),
            "fixture premise: the ended session is listed"
        );
        // Its own socket, captured now: the uninstall removes the file and
        // the directory, and the check afterwards must not depend on them.
        let ended_socket = if remote {
            None
        } else {
            Some(host_socket_of(&supervisor_state, &ended.id).await)
        };
        if let Some(socket) = &ended_socket {
            assert!(
                socket_listens(socket),
                "fixture premise: the ended session's host still listens on {}",
                socket.display()
            );
        }

        let planned = service.plan_uninstall(accepted.host_id).await.unwrap();
        // Before confirming, prove every path and unit the plan would
        // remove is this test's own: the nonce unit everywhere, and on
        // this machine the fixture's unit file and lib directory under
        // the temporary root. Anything else here would be the developer's
        // real install.
        let mut removed_unit = None;
        let mut removed_lib = None;
        for action in &planned.plan.actions {
            match action {
                ProvisioningAction::DisableSupervisor { unit: named }
                | ProvisioningAction::StopSupervisor { unit: named, .. } => {
                    assert_eq!(
                        named, &unit,
                        "uninstall named a unit that is not the fixture's"
                    )
                }
                ProvisioningAction::RemoveUnit {
                    unit: named,
                    destination,
                } => {
                    assert_eq!(named, &unit);
                    if !remote {
                        assert_eq!(destination, &unit_path);
                    }
                    removed_unit = Some(destination.clone());
                }
                ProvisioningAction::RemoveDirectory { path } => {
                    if !remote {
                        assert_eq!(path, &lib_dir);
                    }
                    removed_lib = Some(path.clone());
                }
                ProvisioningAction::DaemonReload | ProvisioningAction::ForgetHost => {}
                other => panic!("unexpected uninstall action {other:?}"),
            }
        }
        let removed_unit = removed_unit.expect("the plan removes the unit file");
        let removed_lib = removed_lib.expect("the plan removes the lib directory");
        if !remote {
            assert!(planned.plan.state_dir.starts_with(root.path()));
        }
        service
            .start_uninstall(
                accepted.host_id,
                ProvisionRequest {
                    probe_id: planned.probe_id,
                },
            )
            .await
            .unwrap();
        // Wait for the row to go and then its actor. This test doesn't need
        // to wait for the run's progress to disappear just after the actor.
        // Bounded like `wait_real_run`'s stall window: five short host
        // commands and a supervisor stop.
        let forgotten = tokio::time::timeout(STEP_STALL_TIMEOUT, async {
            loop {
                let rows = store.list_hosts().await.unwrap();
                if rows.iter().all(|row| row.id != accepted.host_id)
                    && manager.status(accepted.host_id).is_none()
                {
                    return;
                }
                if let Ok(view) = service.view(accepted.host_id).await
                    && view.status == RunStatus::Failed
                {
                    panic!("the real uninstall failed: {view:?}");
                }
                tokio::time::sleep(Duration::from_millis(100)).await; // sleep-ok: polling interval while the real run finishes
            }
        })
        .await;
        if forgotten.is_err() {
            service.abort_run(accepted.host_id).await;
            if let Some(guard) = guard.as_mut() {
                guard.cleanup().expect("cleanup after timed-out UNINSTALL");
            }
            panic!("the real uninstall did not finish within {STEP_STALL_TIMEOUT:?}");
        }
        // Read the result back through the same ssh destination, which
        // works for the remote container too: the unit file and lib
        // directory are gone and the data directory is still there.
        let inspector = SystemBackend::with_simulated_linger(helm_state.clone(), Ok(()), true);
        planned
            .plan
            .assert_uninstalled(&inspector, &unit, &removed_unit, &removed_lib)
            .await;
        if !remote {
            wait_no_listening_host_sockets(&supervisor_state)
                .expect("the uninstall's stop ended every terminal host");
            let socket = ended_socket.as_ref().expect("captured on this machine");
            assert!(
                !socket_listens(socket),
                "the ended session's host still listens on {} after the uninstall",
                socket.display()
            );
        }
    }

    service.abort_run(accepted.host_id).await;
    manager.shutdown();
    drop(service);
    drop(manager);
    drop(store);
    if let Some(guard) = guard.as_mut() {
        guard.cleanup().expect("checked nonce resource teardown");
    }
    drop(guard);
    // Only the self-directed cases can inspect the runner's user manager.
    // The remote case checked removal over SSH above.
    if !remote {
        assert!(!unit_path.exists(), "the nonce unit file survived teardown");
        let inactive = tokio::process::Command::new("systemctl")
            .args(["--user", "is-active", "--", &unit])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await
            .unwrap();
        assert!(!inactive.success(), "the nonce unit survived teardown");
    }
    let root_path = root.path().to_path_buf();
    drop(root);
    assert!(
        !root_path.exists(),
        "the temporary install/state root survived teardown"
    );
}

/// Real SSH UPDATE preserves a session in a terminal host. UNINSTALL
/// stops the supervisor and retains its data. The localhost fixture
/// also checks that the terminal-host sockets stop listening.
///
/// Destination-agnostic on purpose. By default it dials `localhost` into
/// fixture-owned paths, which is what a laptop and the Ubuntu CI runner
/// can offer. With `FARHELM_TEST_SSH_DESTINATION` set it dials that host
/// instead — `scripts/test-provision-centos.sh` points it at a
/// systemd-booted CentOS Stream 9 container — and becomes the only
/// coverage of a helm provisioning a DIFFERENT distribution than its
/// own, which is the case the removed `ID=ubuntu` gate used to reject
/// outright. See [`real_provisioning_case`] for how the two shapes
/// differ.
#[farhelm_testtrace::test]
async fn provisioning_and_update_over_ssh_preserve_an_operable_session() {
    real_provisioning_case(true, true).await;
}

/// The local path performs no SSH, and the explicit UPDATE replaces the
/// payload, restarts only the supervisor, and preserves its session's terminal host.
///
/// The first Update starts with an empty fixture. The second must
/// replace its binary while the session is still running.
#[farhelm_testtrace::test]
async fn local_provisioning_and_update_preserve_a_running_session() {
    real_provisioning_case(false, true).await;
}

/// Why: tests that start a real user unit rely on their guard's `Drop`
/// when they fail before cleaning up. If it stopped working, each such
/// failure would leave a unit running in the developer's own user manager.
///
/// Spec: after a failure that cleans up nothing itself, a real unit that
/// was active is stopped and no longer registered, and its file is gone.
#[farhelm_testtrace::test]
async fn teardown_guard_runs_on_failure() {
    if !user_manager_available().await {
        eprintln!(
            "SKIPPED teardown_guard_runs_on_failure: no usable systemd user manager exists on this host"
        );
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let unit = format!("farhelm-provisioning-test-{}.service", uuid::Uuid::new_v4());
    let unit_path = root.path().join(&unit);
    let unit_text = "[Service]\nType=simple\nExecStart=/usr/bin/sleep 300\n";
    std::fs::write(&unit_path, unit_text).unwrap();
    let activated = std::process::Command::new("systemctl")
        .args(["--user", "--runtime", "enable", "--now", "--"])
        .arg(&unit_path)
        .output()
        .unwrap();
    // Enabling can leave a live unit even if a later setup step fails.
    // Own cleanup before checking activation; the root directory must
    // outlive this guard, which names it as the state directory.
    let guard = UnitGuard {
        unit: unit.clone(),
        unit_path: unit_path.clone(),
        state_dir: root.path().to_path_buf(),
        cleaned: false,
        keep_root: Arc::default(),
    };
    assert!(
        activated.status.success(),
        "failed to activate nonce unit: {}",
        String::from_utf8_lossy(&activated.stderr)
    );
    // The printed state rather than whether the query succeeded: a unit
    // linked from elsewhere never counts as enabled, so the query fails
    // both before and after the teardown.
    let state = |query: &str| {
        let output = std::process::Command::new("systemctl")
            .args(["--user", query, "--", &unit])
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    };
    assert_eq!(
        [state("is-active"), state("is-enabled")],
        ["active", "linked-runtime"],
        "fixture premise: the unit is running and registered before the failure"
    );
    assert!(planted_failure(guard).is_err());
    assert!(
        !unit_path.exists(),
        "the unit file survived failure teardown"
    );
    assert_eq!(state("is-active"), "inactive");
    // A link left behind reads as "not-found" while its target is missing,
    // the same as no link at all. With the file back in place, only a
    // removed link still does. The file goes with the temporary root.
    std::fs::write(&unit_path, unit_text).unwrap();
    assert_eq!(
        state("is-enabled"),
        "not-found",
        "the unit's registration survived failure teardown"
    );
}
