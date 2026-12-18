//! Process-level tests of what the host and its child look like as
//! processes (CONTRACT.md, "Start and readiness", "The child", "Command
//! line and child spec"): the child's standard descriptors and session, its
//! signal state, environment and descriptors, and the host's own command
//! line, descriptors and start failures.
//!
//! Adapted from the terminal host's `tests/host_process.rs`, which these
//! follow case for case where the start is shared; the pty-specific cases
//! (terminal settings, a short input reaching a raw-mode reader) are
//! replaced by the pipe-specific one (the child's stdio are pipes, and it
//! has no controlling terminal). Where Linux shows a process's state in
//! `/proc`, macOS needs `ps`, `lsof` or the child's own report instead;
//! such tests come in a variant per platform.

mod common;

use agent_host::protocol::{ChildExit, ClientMessage, HostMessage, InputOutcome, encode_spawn};
use common::*;
use std::os::unix::process::CommandExt as _;

/// Run `argv` in a host and return everything it printed on stdout until
/// it exited.
fn run_to_exit(argv: &[&str]) -> String {
    run_to_exit_with(argv, |_| {})
}

/// [`run_to_exit`] with a starter configured by `configure`.
fn run_to_exit_with(argv: &[&str], configure: impl FnOnce(&mut std::process::Command)) -> String {
    read_to_exit(&start_with(&spec(argv), configure))
}

/// Everything `host`'s child printed on stdout, read from the start until
/// its exit record (bounded, see [`Client::output_to_exit`]).
fn read_to_exit(host: &Host) -> String {
    host.connect(false).output_to_exit().stdout
}

/// The child's standard descriptors are pipes, and it leads a session of its
/// own with no controlling terminal.
///
/// Why: this is the host's reason to exist beside the terminal host
/// (CONTRACT.md, "The child"): a program speaking a protocol on its stdio
/// must get plain pipes, never a terminal that would echo, translate line
/// endings or deliver signals for control characters; and its own session
/// is what lets a client end the whole tree it starts with one process
/// group signal. Spec: in the child, each of descriptors 0, 1 and 2 is a
/// FIFO (`test -p`), opening `/dev/tty` fails, and its process group id is
/// its own pid (a session leader from `setsid` also leads its group).
#[test]
fn the_childs_stdio_are_pipes_and_it_has_no_terminal() {
    let text = run_to_exit(&[
        "/bin/sh",
        "-c",
        "for fd in 0 1 2; do test -p /dev/fd/$fd && echo pipe-$fd; done; (: </dev/tty) 2>/dev/null || echo no-tty; echo pid=$$ pgid=$(ps -o pgid= -p $$ | tr -d ' ')",
    ]);
    for fd in 0..3 {
        assert!(text.contains(&format!("pipe-{fd}")), "{text:?}");
    }
    assert!(text.contains("no-tty"), "{text:?}");
    let field = |name: &str| -> String {
        text.split(&format!("{name}="))
            .nth(1)
            .and_then(|rest| rest.split_whitespace().next())
            .unwrap_or_else(|| panic!("no {name} in {text:?}"))
            .to_owned()
    };
    assert_eq!(field("pid"), field("pgid"), "{text:?}");
}

/// A starter that ignores SIGQUIT and blocks `blocked`, as a `pre_exec` of
/// the starter's own process (the test process is left alone).
fn odd_signals(command: &mut std::process::Command, blocked: &'static [libc::c_int]) {
    // SAFETY: signal, sigemptyset, sigaddset and sigprocmask are
    // async-signal-safe.
    unsafe {
        command.pre_exec(move || {
            libc::signal(libc::SIGQUIT, libc::SIG_IGN);
            let mut set: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            for &signal in blocked {
                libc::sigaddset(&mut set, signal);
            }
            if libc::sigprocmask(libc::SIG_BLOCK, &set, std::ptr::null_mut()) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

/// A signal set field (`SigIgn:`, `SigBlk:`) of a `/proc/<pid>/status`
/// text, as its bits: signal `n` is bit `n - 1`.
#[cfg(target_os = "linux")]
fn signal_bits(status: &str, field: &str) -> u64 {
    let line = status
        .lines()
        .find(|line| line.starts_with(field))
        .unwrap_or_else(|| panic!("{field} in {status}"));
    let hex = line
        .split_whitespace()
        .nth(1)
        .expect("a value after the field");
    u64::from_str_radix(hex, 16).unwrap_or_else(|_| panic!("{line}"))
}

/// Check that a starter configured by [`odd_signals`] with `blocked`
/// really reaches its `exec` ignoring SIGQUIT and blocking `blocked`: a
/// process run straight from such a starter shows them in its own status.
///
/// The tests that rely on such a starter would otherwise pass without
/// testing anything if `pre_exec` stopped running after std's own reset of
/// the mask and of SIGPIPE.
#[cfg(target_os = "linux")]
fn assert_starter_premise(blocked: &'static [libc::c_int]) {
    let mut command = std::process::Command::new("/bin/cat");
    command.arg("/proc/self/status");
    odd_signals(&mut command, blocked);
    let output = command.output().expect("fixture: running cat");
    let status = String::from_utf8_lossy(&output.stdout);
    assert_ne!(
        signal_bits(&status, "SigIgn:") & (1 << (libc::SIGQUIT - 1)),
        0,
        "premise: the starter ignores SIGQUIT: {status}"
    );
    for &signal in blocked {
        assert_ne!(
            signal_bits(&status, "SigBlk:") & (1 << (signal - 1)),
            0,
            "premise: the starter blocks {signal}: {status}"
        );
    }
}

/// The child starts with no signal ignored and none blocked, whatever its
/// host and the host's starter had.
///
/// Why: ignored dispositions survive exec and a program cannot tell them
/// from its own choice; a host (a Rust program, which ignores SIGPIPE, and
/// which ignores SIGHUP and SIGINT itself) that passed its own on, or its
/// starter's, would leave a program unable to die of a broken pipe or an
/// interrupt. Spec: a process run straight from a starter that ignores
/// SIGQUIT and blocks SIGUSR1 shows both in its `/proc/self/status`; a
/// child run from the host such a starter started shows SigIgn and SigBlk
/// both zero.
#[cfg(target_os = "linux")]
#[test]
fn the_child_starts_with_default_signals_and_an_empty_mask() {
    assert_starter_premise(&[libc::SIGUSR1]);
    let status = run_to_exit_with(&["/bin/cat", "/proc/self/status"], |command| {
        odd_signals(command, &[libc::SIGUSR1])
    });
    for field in ["SigIgn:", "SigBlk:"] {
        assert_eq!(signal_bits(&status, field), 0, "{field} in {status}");
    }
}

/// The same child setup on macOS: the child starts with no signal ignored
/// and none blocked.
///
/// Why: as for the Linux test above, which reads `/proc`; macOS has none.
/// The child reports both itself through Perl, as in the terminal host's
/// test of the same name, which explains the method and why SIGFPE is left
/// out. Spec: run straight from a starter that ignores SIGQUIT and blocks
/// SIGUSR1, the reporter names both; run as the host's child from such a
/// starter, it names neither, nor any other signal but SIGFPE.
#[cfg(target_os = "macos")]
#[test]
fn the_child_starts_with_default_signals_and_an_empty_mask() {
    const REPORT: &str = r#"use POSIX; my $mask = POSIX::SigSet->new; sigprocmask(SIG_BLOCK, POSIX::SigSet->new, $mask) or die "sigprocmask: $!"; my @blocked = grep { $mask->ismember($_) } 1..31; my @ignored = grep { $_ ne "FPE" && ($SIG{$_} // "") eq "IGNORE" } keys %SIG; @ignored = sort @ignored; print "blocked=[@blocked] ignored=[@ignored]\n";"#;
    let mut premise = std::process::Command::new("/usr/bin/perl");
    premise.args(["-e", REPORT]);
    odd_signals(&mut premise, &[libc::SIGUSR1]);
    let output = premise.output().expect("fixture: running perl");
    let direct = String::from_utf8_lossy(&output.stdout).into_owned();
    let listed = |field: &str| -> Vec<String> {
        direct
            .split_once(&format!("{field}=["))
            .and_then(|(_, rest)| rest.split_once(']'))
            .map(|(list, _)| list.split_whitespace().map(str::to_owned).collect())
            .unwrap_or_default()
    };
    assert!(
        listed("ignored").contains(&"QUIT".to_owned())
            && listed("blocked").contains(&libc::SIGUSR1.to_string()),
        "premise: the report sees what its starter set: {direct:?}"
    );
    let text = run_to_exit_with(&["/usr/bin/perl", "-e", REPORT], |command| {
        odd_signals(command, &[libc::SIGUSR1])
    });
    assert!(text.contains("blocked=[] ignored=[]"), "{text:?}");
}

/// The host clears a signal mask its starter left, so SIGTERM still ends it
/// and its child's exit is still noticed with nothing else to wake it.
///
/// Why: a mask survives fork and exec. With SIGTERM blocked, a service
/// manager could not stop the host; with SIGCHLD blocked, a child that
/// exits after closing its pipes would stay an unreaped zombie, its exit
/// unreported, until some connection happened to wake the host
/// (CONTRACT.md, "Start and readiness"). The child's pid comes from a file
/// it writes, not from `Info`: a client connection the host has not yet
/// seen close is one more thing that could wake it. Spec: with a starter
/// that blocks SIGTERM and SIGCHLD (on Linux, shown first in a process run
/// straight from such a starter) and a child that closes its standard
/// descriptors and records its pid: on Linux the host's SigBlk is zero;
/// once the host is idle (it holds only its standard descriptors, its
/// listener, the stdin pipe and the signal pipe, so it has seen the output
/// pipes end and the start's own connection close), the child killed from
/// outside is reaped (its pid gone, not a zombie); and SIGTERM then ends
/// the host.
#[test]
fn the_host_clears_its_starters_signal_mask() {
    #[cfg(target_os = "linux")]
    assert_starter_premise(&[libc::SIGTERM, libc::SIGCHLD]);
    let files = tempfile::tempdir().expect("fixture: a directory for the pid file");
    let pid_file = files.path().join("child.pid");
    let _child = KillByPidFile(pid_file.clone());
    let script = format!(
        "exec </dev/null >/dev/null 2>&1; echo $$ > '{0}.tmp'; mv '{0}.tmp' '{0}'; exec /bin/sleep 1000",
        pid_file.display()
    );
    let host = start_with(&spec(&["/bin/sh", "-c", &script]), |command| {
        odd_signals(command, &[libc::SIGTERM, libc::SIGCHLD])
    });
    let mut child = 0;
    eventually("the child records its pid", || {
        child = std::fs::read_to_string(&pid_file)
            .ok()
            .and_then(|pid| pid.trim().parse::<u32>().ok())
            .unwrap_or(0);
        child != 0
    });
    assert!(child > 1, "implausible child pid {child}");
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string(format!("/proc/{}/status", host.pid)).unwrap();
        assert_eq!(signal_bits(&status, "SigBlk:"), 0, "{status}");
    }
    // 0 to 2, the listener, the stdin pipe's end and the signal pipe's two
    // ends: nothing left that could wake the host but a signal.
    eventually("the host to be idle", || descriptors(host.pid).len() == 7);
    // SAFETY: killing the host's child, which this test started.
    unsafe { libc::kill(child as libc::pid_t, libc::SIGKILL) };
    eventually("the child to be reaped", || !exists(child));
    // SAFETY: signalling the host this test started.
    unsafe { libc::kill(host.pid as libc::pid_t, libc::SIGTERM) };
    eventually("the host to end", || !running(host.pid));
}

/// The host's command line, as the system shows it to any process: its
/// arguments, in order.
fn command_line(pid: u32) -> Vec<String> {
    #[cfg(target_os = "linux")]
    {
        let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap();
        cmdline
            .split(|&b| b == 0)
            .filter(|arg| !arg.is_empty())
            .map(|arg| String::from_utf8_lossy(arg).into_owned())
            .collect()
    }
    #[cfg(target_os = "macos")]
    {
        // `-ww`: never cut to a terminal's width. The test's paths have no
        // spaces, so splitting on whitespace gives the arguments back.
        let output = std::process::Command::new("/bin/ps")
            .args(["-ww", "-o", "command=", "-p", &pid.to_string()])
            .output()
            .unwrap();
        String::from_utf8_lossy(&output.stdout)
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    }
}

/// The child's environment is exactly the spec's, and the host's command
/// line carries none of it.
///
/// Why: a host lives for weeks with a world-readable command line, and its
/// child's environment can hold credentials (an agent's API key, say); the
/// child spec arrives on stdin precisely so it never reaches the command
/// line (CONTRACT.md, "Command line and child spec"). Spec: `env` in the
/// child prints exactly the spec's entries; the host's command line is only
/// the program, `--socket` and the path, and holds no spec entry.
#[test]
fn the_childs_environment_is_exact_and_stays_off_the_host() {
    let mut spawn = spec(&["/usr/bin/env"]);
    spawn.env = vec![
        b"SECRET_FOR_THE_CHILD_ONLY=s3cret".to_vec(),
        b"PATH=/usr/bin:/bin".to_vec(),
    ];
    let host = start(&spawn);
    let args = command_line(host.pid);
    assert!(
        !args.iter().any(|arg| arg.contains("s3cret")),
        "the secret reached the host's command line: {args:?}"
    );
    assert_eq!(args.len(), 3, "{args:?}");
    assert_eq!(args[1], "--socket");
    assert_eq!(std::path::Path::new(&args[2]), host.socket);
    let text = read_to_exit(&host);
    let mut lines: Vec<&str> = text
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .collect();
    lines.sort();
    assert_eq!(
        lines,
        vec!["PATH=/usr/bin:/bin", "SECRET_FOR_THE_CHILD_ONLY=s3cret"]
    );
}

/// Every descriptor process `pid` holds, with what it refers to.
///
/// One the process closes while it is listed is left out: a process that is
/// starting opens and closes files of its own, and those are not what any
/// test looks for.
fn descriptors(pid: u32) -> Vec<(i32, String)> {
    #[cfg(target_os = "linux")]
    {
        std::fs::read_dir(format!("/proc/{pid}/fd"))
            .unwrap()
            .filter_map(|entry| {
                let entry = entry.unwrap();
                let fd = entry.file_name().to_string_lossy().parse().unwrap();
                let target = std::fs::read_link(entry.path()).ok()?;
                Some((fd, target.display().to_string()))
            })
            .collect()
    }
    #[cfg(target_os = "macos")]
    {
        lsof(pid, "0-4096")
            .into_iter()
            .map(|(fd, name)| (fd.parse().unwrap(), name))
            .collect()
    }
}

/// The working directory of process `pid`.
fn working_directory(pid: u32) -> std::path::PathBuf {
    #[cfg(target_os = "linux")]
    {
        std::fs::read_link(format!("/proc/{pid}/cwd")).unwrap()
    }
    #[cfg(target_os = "macos")]
    {
        let entries = lsof(pid, "cwd");
        assert_eq!(entries.len(), 1, "{entries:?}");
        std::path::PathBuf::from(&entries[0].1)
    }
}

/// `lsof`'s files of process `pid` for the descriptor set `set` (macOS has
/// no `/proc`), as (descriptor, name) pairs. In `-F` output each file is an
/// `f` line (its descriptor) followed by an `n` line (its name).
#[cfg(target_os = "macos")]
fn lsof(pid: u32, set: &str) -> Vec<(String, String)> {
    let output = std::process::Command::new("/usr/sbin/lsof")
        .args(["-w", "-a", "-p", &pid.to_string(), "-d", set, "-F", "fn"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    let mut entries = Vec::new();
    let mut fd = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix('f') {
            fd = Some(value.to_owned());
        } else if let Some(name) = line.strip_prefix('n') {
            entries.push((
                fd.take().expect("an n line follows its f line"),
                name.to_owned(),
            ));
        }
    }
    assert!(!entries.is_empty(), "lsof listed nothing: {text:?}");
    entries
}

/// A Perl one-liner that prints the descriptors it holds, found with
/// `fstat` on each number rather than by listing a directory (a listing
/// opens descriptors of its own).
const DESCRIPTOR_REPORT: &str =
    r#"use POSIX; print join(" ", grep { my @s = POSIX::fstat($_); @s } 0..1023), "\n";"#;

/// Neither the host nor its child keeps a descriptor the host's starter
/// left open, the host's standard descriptors are each on `/dev/null`, and
/// its working directory is `/`.
///
/// Why: a host holding its starter's sockets, locks or pipes for weeks
/// would keep them alive long after the starter meant to release them; a
/// child holding one of the host's own descriptors (its socket, another
/// pipe's end) would keep the host's pipes from ever reaching end of file.
/// Spec: with an extra descriptor (64, or 65 if the test's own file got 64)
/// seen open in the starter before it reads its spec, the host's
/// descriptors 0, 1 and 2 each refer to /dev/null and none refers to the
/// extra file, and it holds at most its socket, the child's three pipes,
/// the signal pipe and two connections besides; the child's descriptors are
/// exactly those of the same report run straight from a starter holding only
/// 0 to 2; the host's cwd is `/`.
#[test]
fn descriptors_are_not_inherited_and_the_host_does_not_pin_a_directory() {
    use std::io::Write as _;
    let report = |output: &[u8]| -> Vec<String> {
        String::from_utf8_lossy(output)
            .split_whitespace()
            .map(String::from)
            .collect()
    };
    let mut direct = std::process::Command::new("/usr/bin/perl");
    direct.args(["-e", DESCRIPTOR_REPORT]);
    // SAFETY: close is async-signal-safe. Whatever the test process holds
    // without close-on-exec (a harness's jobserver pipe, say) is not the
    // reporter's own.
    unsafe {
        direct.pre_exec(|| {
            for fd in 3..1024 {
                libc::close(fd);
            }
            Ok(())
        });
    }
    let baseline = report(&direct.output().expect("fixture: running perl").stdout);
    assert!(
        baseline.starts_with(&["0".into(), "1".into(), "2".into()]),
        "premise: the reporter sees its standard descriptors: {baseline:?}"
    );

    let dir = tempfile::tempdir().unwrap();
    let leak = std::fs::File::create(dir.path().join("leak")).unwrap();
    let leak_fd = std::os::fd::AsRawFd::as_raw_fd(&leak);
    // The target lies well above the descriptors `spawn` opens for itself
    // in a test process of its own, as nextest runs it; `pre_exec` refuses
    // it if it is open anyway, so a busier process fails loudly rather than
    // weakening the check. A low one could land on the write end of the pipe `spawn` uses to
    // learn whether exec failed (it opens it after the stdin pipe, at 7 in
    // a fresh test process): the dup2 would close it before exec, `spawn`
    // would return while the child had not exec'd yet, and the premise
    // check below could look at the forked test process instead of the
    // starter. A dup2 onto the file's own number would leave it
    // close-on-exec, hence the fallback.
    let target = if leak_fd == 64 { 65 } else { 64 };
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_agent-host"));
    command.arg("--socket").arg(dir.path().join("h"));
    // SAFETY: fcntl and dup2 are async-signal-safe.
    unsafe {
        command.pre_exec(move || {
            if libc::fcntl(target, libc::F_GETFD) != -1 {
                return Err(std::io::Error::other("the dup2 target is already open"));
            }
            if libc::dup2(leak_fd, target) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.stdin(std::process::Stdio::piped()).spawn().unwrap();
    // The starter waits for its spec on stdin, so it can be looked at
    // first: the descriptor must really have reached it.
    let starter: Vec<(i32, String)> = descriptors(child.id());
    assert!(
        starter
            .iter()
            .any(|(fd, name)| *fd == target && name.ends_with("/leak")),
        "premise: the starter holds the extra descriptor {target}: {starter:?}"
    );
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&encode_spawn(&spec(&[
            "/usr/bin/perl",
            "-e",
            DESCRIPTOR_REPORT,
        ])))
        .unwrap();
    assert!(child.wait().unwrap().success());
    let socket = dir.path().join("h");
    let host = Host::adopt(dir, socket);
    let fds = descriptors(host.pid);
    for fd in 0..3 {
        assert!(
            fds.contains(&(fd, "/dev/null".to_owned())),
            "the host's descriptor {fd}: {fds:?}"
        );
    }
    assert!(
        !fds.iter().any(|(_, target)| target.ends_with("/leak")),
        "the host kept an inherited descriptor: {fds:?}"
    );
    // 0 to 2, the listener, three pipe ends, the signal pipe's two ends,
    // and room for two connections.
    assert!(fds.len() <= 11, "{fds:?}");
    assert_eq!(working_directory(host.pid), std::path::Path::new("/"));
    let listed = report(read_to_exit(&host).as_bytes());
    assert_eq!(listed, baseline, "the child's descriptors");
}

/// A child killed by a signal is reported with that signal.
///
/// Why: a client tells a crash from a clean exit by this. Spec: a child
/// that sends itself SIGTERM yields an exit record with signal 15.
#[test]
fn a_signal_exit_is_reported_as_such() {
    let host = start(&spec(&["/bin/sh", "-c", "kill -TERM $$"]));
    let mut client = host.connect(false);
    client.read_all();
    let exit = client.until(|m| matches!(m, HostMessage::Exited { .. }));
    assert!(
        matches!(
            exit,
            HostMessage::Exited {
                exit: ChildExit::Signal(15),
                ..
            }
        ),
        "{exit:?}"
    );
}

/// Input after the child exited is acknowledged as discarded.
///
/// Why: a client must not wait forever for an acknowledgement that cannot
/// come, nor take input that went nowhere for input the program got
/// (CONTRACT.md, "Input"). Spec: after the child exited, so that nothing
/// reads its stdin, an Input of 17 bytes, the first since spawn, is
/// acknowledged as discarded at position 17.
#[test]
fn input_after_the_child_exited_is_acknowledged_as_discarded() {
    let host = start(&spec(&["/bin/sh", "-c", "exit 0"]));
    let mut client = host.connect(false);
    client.read_all();
    client.until(|m| matches!(m, HostMessage::Exited { .. }));
    client.send(&ClientMessage::Input(b"nobody reads this".to_vec()));
    assert_eq!(
        client.until(|m| matches!(m, HostMessage::InputAck { .. })),
        HostMessage::InputAck {
            end: 17,
            outcome: InputOutcome::Discarded
        }
    );
}

/// Connections that never say Hello do not crowd out a client, and a
/// client that disconnects in the middle of a frame does not hurt the host.
///
/// Why: the host must stay reachable whatever stray or broken connections
/// do (CONTRACT.md, "Connections and version negotiation"). Spec: with more
/// silent connections than the pending limit, and one that sent half a
/// frame and closed, a new client still connects and works.
#[test]
fn silent_and_broken_connections_do_not_block_a_client() {
    use std::io::Write as _;
    let host = start(&spec(&["/bin/cat"]));
    let silent: Vec<std::os::unix::net::UnixStream> = (0..12)
        .map(|_| std::os::unix::net::UnixStream::connect(&host.socket).unwrap())
        .collect();
    {
        let mut broken = std::os::unix::net::UnixStream::connect(&host.socket).unwrap();
        let hello = agent_host::protocol::encode_client(&ClientMessage::Hello {
            version: 1,
            take_over: false,
        });
        broken.write_all(&hello[..3]).unwrap();
    }
    let mut client = host.connect(false);
    assert!(client.info().child_exit.is_none());
    drop(silent);
}

/// A program named by anything but an absolute path refuses the start.
///
/// Why: the host does no `PATH` lookup (CONTRACT.md, "Command line and
/// child spec"): its starter resolves the program, so what runs never
/// depends on whose `PATH` a lookup would use, nor a relative name on the
/// child's working directory. Spec: a bare name (`sh`, which `/bin` holds)
/// and a relative path (`bin/sh`, with `/` as the working directory, where
/// it would name `/bin/sh`) each make the start exit 1 saying the program
/// is not an absolute path, and leave no socket.
#[test]
fn a_program_that_is_not_an_absolute_path_is_refused() {
    for program in ["sh", "bin/sh"] {
        let (dir, started) = start_raw(
            &encode_spawn(&spec(&[program, "-c", "exit 0"])),
            &["--socket", "{dir}/h"],
        );
        assert_eq!(started.status, 1, "{program}: {}", started.stderr);
        assert!(
            started.stderr.contains("not an absolute path"),
            "{program}: {}",
            started.stderr
        );
        assert!(!dir.path().join("h").exists(), "{program} left a socket");
    }
}

/// A child spec beyond its size limit is refused, and one of exactly the
/// limit is not refused for its size.
///
/// Why: the spec comes from a pipe; the host must not read without bound,
/// but the limit is part of the contract, so a spec at it must be read
/// whole. Spec: CONTRACT.md, "Command line and child spec": more than
/// `MAX_SPEC` + 4 bytes on stdin exit 1 saying the spec is too long;
/// exactly `MAX_SPEC` + 4 bytes (here zeros, which are not a valid spec)
/// are decoded and refused as malformed instead.
#[test]
fn an_oversized_child_spec_is_refused() {
    let limit = agent_host::protocol::MAX_SPEC + 4;
    let (_, started) = start_raw(&vec![0u8; limit + 1], &["--socket", "{dir}/h"]);
    assert_eq!(started.status, 1);
    assert!(started.stderr.contains("too long"), "{}", started.stderr);
    let (_, started) = start_raw(&vec![0u8; limit], &["--socket", "{dir}/h"]);
    assert_eq!(started.status, 1);
    assert!(
        started.stderr.contains("malformed") && !started.stderr.contains("too long"),
        "{}",
        started.stderr
    );
}

/// The command line is exactly `--socket <absolute path>`; anything else
/// is a usage error.
///
/// Why: a malformed command line must fail before starting a host on a
/// socket nobody will find. A relative path is one of those: the host
/// changes to `/` before it binds, so it would be checked in one directory
/// and bound in another (CONTRACT.md, "Command line and child spec"). Spec:
/// no arguments, an empty path, a relative path, another flag, and an extra
/// argument each exit 2 with the usage line, before reading the spec; no
/// socket appears.
#[test]
fn the_command_line_takes_only_a_socket_path() {
    let valid = encode_spawn(&spec(&["/bin/sh", "-c", "exit 0"]));
    for args in [
        &[][..],
        &["--socket", ""][..],
        &["--socket", "relative-socket-of-an-agent-host-test"][..],
        &["--sock", "{dir}/h"][..],
        &["--socket", "{dir}/h", "extra"][..],
    ] {
        let (dir, started) = start_raw(&valid, args);
        assert_eq!(started.status, 2, "{args:?}: {}", started.stderr);
        assert!(
            started.stderr.contains("usage"),
            "{args:?}: {}",
            started.stderr
        );
        assert!(!dir.path().join("h").exists(), "{args:?} started a host");
    }
    for root in [std::path::Path::new("/"), std::path::Path::new(".")] {
        assert!(!root.join("relative-socket-of-an-agent-host-test").exists());
    }
}

/// A start that fails after the socket is bound removes the socket again.
///
/// Why: the first stage reports the failure, and a retry on the same path
/// would otherwise be refused because the path exists, for a host that
/// never ran (CONTRACT.md, "Start and readiness"). Without fault
/// injection, a descriptor limit in the starter is what makes a later step
/// fail. Spec (Linux, where the descriptors the start uses are numbered as
/// counted here): with at most 7 descriptors the child's pipes cannot be
/// made, and with at most 13 the pipe that reports the child's start cannot
/// be; either start exits 1, naming that step, and leaves no socket.
#[cfg(target_os = "linux")]
#[test]
fn a_failure_after_binding_leaves_no_socket() {
    // The first stage needs 0 to 5 for its readiness pipe (renumbered
    // through a spare descriptor). The second stage holds 0 to 2 and the
    // readiness pipe's writer at 3; the signal pipe takes 4 and 5 before
    // the listener takes 6, then the child's three pipes need 7 to 12 and
    // its error pipe 13 and 14. (The signal pipe comes before the socket,
    // so its failure leaves no socket to remove.)
    for (limit, step) in [
        (7, "creating the child's pipes"),
        (13, "creating the child's error pipe"),
    ] {
        let (dir, started) = start_raw_with(
            &encode_spawn(&spec(&["/bin/sleep", "60"])),
            &["--socket", "{dir}/h"],
            |command| {
                // SAFETY: close and setrlimit are async-signal-safe; they act
                // only on the starter (and the host it forks), not the test.
                unsafe {
                    command.pre_exec(move || {
                        // Whatever else the test process holds without
                        // close-on-exec (a harness's jobserver pipe, say)
                        // would shift the numbering counted above.
                        for fd in 3..1024 {
                            libc::close(fd);
                        }
                        let limit = libc::rlimit {
                            rlim_cur: limit,
                            rlim_max: limit,
                        };
                        if libc::setrlimit(libc::RLIMIT_NOFILE, &limit) != 0 {
                            return Err(std::io::Error::last_os_error());
                        }
                        Ok(())
                    });
                }
            },
        );
        assert_eq!(started.status, 1, "limit {limit}: {}", started.stderr);
        assert!(
            started.stderr.contains(step),
            "premise: limit {limit} fails at the {step}: {}",
            started.stderr
        );
        assert!(
            !dir.path().join("h").exists(),
            "limit {limit} left the socket"
        );
    }
}

/// A start that runs out of descriptors while setting up its readiness pipe
/// fails with a one-line report, not a crash.
///
/// Why: the first stage renumbers both ends of that pipe above the standard
/// descriptors, and a renumbering that fails is a failed start like any
/// other: one line on stderr and exit 1 (CONTRACT.md, R-Q3EPQ), never a
/// panic the starter has to make sense of. Spec (Linux, where the
/// descriptors the start uses are numbered as counted here): with at most 5
/// descriptors the pipe itself still fits, but renumbering it does not, and
/// the start exits 1 naming the pipe and leaves no socket.
#[cfg(target_os = "linux")]
#[test]
fn running_out_of_descriptors_for_the_readiness_pipe_is_reported() {
    // 0 to 2 are the starter's stdio and the pipe takes 3 and 4, so moving
    // its read end needs 5, which the limit of 5 excludes.
    let (dir, started) = start_raw_with(
        &encode_spawn(&spec(&["/bin/sleep", "60"])),
        &["--socket", "{dir}/h"],
        |command| {
            // SAFETY: fcntl and setrlimit are async-signal-safe; they act
            // only on the starter, not the test.
            unsafe {
                command.pre_exec(|| {
                    // Only 3 and 4 can shift the numbering counted above, and
                    // anything the test process holds there without
                    // close-on-exec is marked so, not closed: closing would
                    // also close the pipe that `spawn` reports a failed
                    // exec through, if it sits there. An empty slot fails
                    // with EBADF, which is fine.
                    for fd in 3..5 {
                        libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
                    }
                    let limit = libc::rlimit {
                        rlim_cur: 5,
                        rlim_max: 5,
                    };
                    if libc::setrlimit(libc::RLIMIT_NOFILE, &limit) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        },
    );
    assert_eq!(started.status, 1, "{}", started.stderr);
    assert!(
        started.stderr.contains("creating a pipe"),
        "the report names the pipe: {}",
        started.stderr
    );
    assert_eq!(
        started.stderr.lines().count(),
        1,
        "one line: {}",
        started.stderr
    );
    assert!(!dir.path().join("h").exists(), "a socket was left behind");
}
