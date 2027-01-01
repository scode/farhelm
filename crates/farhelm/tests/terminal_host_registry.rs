//! Discovery (`farhelm_supervisor::hosts::registry`) against real terminal
//! hosts, started from the real `farhelm` binary.
//!
//! Here rather than in the supervisor's unit tests because a host forks, so
//! it is never started inside a test process. The classes a real host never
//! produces (another protocol version, busy, silence) are covered against
//! stand-ins in `hosts::registry::tests`; what this adds is the real thing:
//! hosts the supervisor's own spawn tagged, a host carrying a tag that is not
//! Farhelm's, and the socket a killed host leaves.
//!
//! Every host lives in the test's own `farhelm_teststate` state directory,
//! whose drop ends every host in its `hosts` directory (`Shutdown`, never a
//! signal), so a failing assertion leaves nothing running. The one signal a
//! test sends goes to the peer of a connection to its own exact socket,
//! after that peer answers `Info`. The basename-only process search below
//! supplies non-destructive liveness assertions, never signal authority:
//! random names make a cross-run match unlikely, but cannot rule one out.

mod terminal_host_support;

use farhelm_supervisor::hosts::client::{ClientDeadlines, HostConnection};
use farhelm_supervisor::hosts::process::socket_process;
use farhelm_supervisor::hosts::{
    Gone, HostName, HostProcess, HostRegistry, HostRole, HostTag, ScanOptions, SocketRemoval,
    SpawnedHost, UnreadableTag, WhyUnavailable, ensure_agents_dir, ensure_hosts_dir, spawn_host,
};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use terminal_host::protocol::{Size, Spawn};
use terminal_host_support::{eventually, farhelm, sleeper, start_raw_agent_host, start_raw_host};

const SESSION: &str = "0f8e2b9c-4c1d-4e7a-9a53-7d2f61c0b8e4";

/// Start a host in `state` with `tag`, through the supervisor's own spawn.
async fn start(state: &Path, tag: HostTag) -> SpawnedHost {
    spawn_host(&farhelm(), state, sleeper(), &tag)
        .await
        .expect("the host starts")
}

/// Start a host at `<state>/hosts/<a random name>` whose tag is `tag`'s raw
/// bytes: the supervisor's spawn only writes tags it can encode, and this
/// one must be unreadable.
async fn start_with_raw_tag(state: &Path, tag: &[u8]) -> PathBuf {
    let socket = std::path::absolute(ensure_hosts_dir(state).unwrap())
        .unwrap()
        .join(HostName::random().unwrap().as_str());
    let spawn = Spawn {
        argv: vec![b"/bin/sleep".to_vec(), b"600".to_vec()],
        cwd: b"/".to_vec(),
        env: vec![b"PATH=/usr/bin:/bin".to_vec()],
        size: Size { cols: 80, rows: 24 },
        journal_cap: 1024 * 1024,
        tag: tag.to_vec(),
        initial_snapshot: None,
    };
    start_raw_host(&socket, &spawn).await;
    socket
}

/// A liveness candidate for assertions, never a process safe to signal.
/// The search matches only a basename and can name another directory's host.
fn host_process(socket: &Path) -> HostProcess {
    socket_process(socket)
        .expect("searching the process table")
        .expect("a process serving the socket")
}

/// A scan of real hosts finds the supervisor's own by their tags, keeps a
/// host with a foreign tag as unavailable, and judges a killed host's
/// socket gone; removing that socket leaves the live hosts running.
///
/// Why: this is what a restarted supervisor will do to find its terminals
/// again, against the processes and sockets real hosts leave, including
/// the one socket it may clean up (a killed host's) beside hosts it must
/// never touch. Spec: in one state directory, an agent host (generation 3
/// of a session), two tab hosts of that session spawned with creation
/// stamps 200 (tab `a`, first) and 100 (tab `b`), an agent host of another
/// session, a host started directly with the tag `not a farhelm tag`, and
/// a host killed with SIGKILL after it started; scanned with a 1 s refusal
/// window, the agent lookup gives the first host (its connection's peer is
/// the host's process, and the connection answers `Info` after the host
/// is taken from the registry), the tab lookup gives `b` then `a` (stamp
/// order, against both tab-id and spawn order) with no duplicates, the
/// other session's agent is found under its own session, the foreign-tag
/// host is unavailable as not Farhelm's with its process as the peer, the
/// killed host's socket is gone (refused), and the scan is not complete;
/// removing the gone socket removes its file, and every other host is
/// still running afterwards.
#[farhelm_testtrace::test]
async fn a_scan_of_real_hosts_finds_them_by_their_tags() {
    let state = farhelm_teststate::tempdir().expect("state dir");
    let agent = start(
        state.path(),
        HostTag {
            session_id: SESSION.into(),
            created_ns: 1,
            role: HostRole::Agent {
                generation: 3,
                agent_instance: None,
            },
        },
    )
    .await;
    let tab = |tab_id: &str, created_ns| HostTag {
        session_id: SESSION.into(),
        created_ns,
        role: HostRole::Tab {
            number: None,
            tab_id: tab_id.into(),
            scoped: false,
        },
    };
    let tab_a = start(state.path(), tab("a", 200)).await;
    let tab_b = start(state.path(), tab("b", 100)).await;
    let other = start(
        state.path(),
        HostTag {
            session_id: "another session".into(),
            created_ns: 1,
            role: HostRole::Agent {
                generation: 1,
                agent_instance: None,
            },
        },
    )
    .await;
    let foreign = start_with_raw_tag(state.path(), b"not a farhelm tag").await;
    let killed = start(
        state.path(),
        HostTag {
            session_id: "killed session".into(),
            created_ns: 1,
            role: HostRole::Agent {
                generation: 1,
                agent_instance: None,
            },
        },
    )
    .await;
    let mut connection = HostConnection::connect(&killed.socket)
        .await
        .expect("connect to the test's exact socket");
    let killed_process = connection.peer().expect("the connection's pinned peer");
    let info = connection
        .info()
        .await
        .expect("the peer is still answering");
    assert_eq!(info.host_pid, killed_process.pid);
    drop(connection);
    // SAFETY: this peer answered on the test's exact socket, rather than
    // merely sharing its random basename with a host in another directory.
    assert_eq!(
        unsafe { libc::kill(killed_process.pid as libc::pid_t, libc::SIGKILL) },
        0
    );
    assert!(
        eventually(|| HostProcess::current(killed_process.pid) != Some(killed_process)),
        "premise: the killed host ended"
    );
    assert!(
        killed.socket.exists(),
        "premise: a killed host leaves its socket"
    );
    let live_hosts = [
        &agent.socket,
        &tab_a.socket,
        &tab_b.socket,
        &other.socket,
        &foreign,
    ]
    .map(|socket| (socket.clone(), host_process(socket)));

    let options = ScanOptions {
        deadlines: ClientDeadlines {
            refusal_window: Duration::from_secs(1),
            ..ClientDeadlines::default()
        },
        ..ScanOptions::default()
    };
    let mut registry = HostRegistry::scan(state.path(), &options)
        .await
        .expect("the scan runs");

    let found = registry
        .agent(SESSION, 3)
        .expect("one agent host")
        .expect("the agent host");
    assert_eq!(found.socket, agent.socket);
    assert_eq!(found.peer(), Some(host_process(&agent.socket)));
    let tabs = registry.tabs(SESSION);
    assert!(tabs.duplicates.is_empty());
    let tab_ids: Vec<&HostRole> = tabs.hosts.into_iter().map(|host| &host.tag.role).collect();
    assert_eq!(
        tab_ids,
        [
            &HostRole::Tab {
                number: None,
                tab_id: "b".into(),
                scoped: false
            },
            &HostRole::Tab {
                number: None,
                tab_id: "a".into(),
                scoped: false
            },
        ]
    );
    assert_eq!(
        registry
            .agent("another session", 1)
            .unwrap()
            .map(|host| host.socket.clone()),
        Some(other.socket.clone())
    );

    let [unavailable] = registry.unavailable() else {
        panic!(
            "expected one unavailable host: {:?}",
            registry.unavailable()
        );
    };
    assert_eq!(unavailable.socket, foreign);
    assert!(
        matches!(
            unavailable.why,
            WhyUnavailable::Tag {
                tag: UnreadableTag::NotFarhelm,
                ..
            }
        ),
        "{:?}",
        unavailable.why
    );
    assert_eq!(unavailable.peer, Some(host_process(&foreign)));

    let [gone] = registry.gone() else {
        panic!("expected one gone socket: {:?}", registry.gone());
    };
    assert_eq!(gone.socket, killed.socket);
    assert_eq!(gone.why, Gone::Refused);
    assert!(!registry.is_complete());

    assert_eq!(gone.remove_socket().await, SocketRemoval::Removed);
    assert!(!killed.socket.exists());

    let mut taken = registry
        .take(OsStr::new(agent.name.as_str()))
        .expect("taken");
    let info = taken
        .connection
        .info()
        .await
        .expect("the scan's connection");
    assert_eq!(Some(info.host_pid), taken.peer().map(|peer| peer.pid));
    drop(taken);
    drop(registry);
    for (socket, process) in live_hosts {
        assert_eq!(
            HostProcess::current(process.pid),
            Some(process),
            "the host at {} ended",
            socket.display()
        );
        assert!(socket.exists(), "{} lost its socket", socket.display());
    }
}

/// An agent host in the state directory's `agents` directory is invisible
/// to the terminal host registry: never live, unavailable or gone, and
/// left running.
///
/// Why: the registry speaks only the terminal host's protocol, which an
/// agent host refuses after `Welcome` (its `Info` is another kind). An
/// agent host's socket in `hosts/` would come back unavailable on every
/// scan, which makes a supervisor's start-up reclaim leave it alone at best
/// and keeps every scan incomplete; `agents/` exists so that never happens
/// (R-QQJMH, R-SS40A). Spec: in one state directory, a terminal host from
/// the supervisor's spawn and an agent host started directly at
/// `<state>/agents/<a random name>`; a scan finds exactly the terminal host
/// live, nothing unavailable or gone, and is complete; afterwards the agent
/// host still runs, on its socket.
#[farhelm_testtrace::test]
async fn an_agent_host_is_never_seen_by_the_terminal_host_registry() {
    let state = farhelm_teststate::tempdir().expect("state dir");
    let terminal = start(
        state.path(),
        HostTag {
            session_id: SESSION.into(),
            created_ns: 1,
            role: HostRole::Agent {
                generation: 1,
                agent_instance: None,
            },
        },
    )
    .await;
    let agent_socket = std::path::absolute(ensure_agents_dir(state.path()).unwrap())
        .unwrap()
        .join(HostName::random().unwrap().as_str());
    start_raw_agent_host(
        &agent_socket,
        &agent_host::protocol::Spawn {
            // `cat`, which ends when the state directory's cleanup ends
            // its host and so closes its input.
            argv: vec![b"/bin/cat".to_vec()],
            cwd: b"/".to_vec(),
            env: vec![b"PATH=/usr/bin:/bin".to_vec()],
            journal_cap: 1024 * 1024,
            tag: b"agent host tag".to_vec(),
            initial_checkpoint: None,
        },
    )
    .await;
    let agent_process = host_process(&agent_socket);

    let registry = HostRegistry::scan(state.path(), &ScanOptions::default())
        .await
        .expect("the scan runs");
    let live: Vec<&Path> = registry
        .live()
        .iter()
        .map(|host| host.socket.as_path())
        .collect();
    assert_eq!(live, [terminal.socket.as_path()]);
    assert!(
        registry.unavailable().is_empty(),
        "{:?}",
        registry.unavailable()
    );
    assert!(registry.gone().is_empty(), "{:?}", registry.gone());
    assert!(registry.is_complete());
    drop(registry);
    assert_eq!(
        HostProcess::current(agent_process.pid),
        Some(agent_process),
        "the agent host ended"
    );
    assert!(agent_socket.exists(), "the agent host lost its socket");
}
