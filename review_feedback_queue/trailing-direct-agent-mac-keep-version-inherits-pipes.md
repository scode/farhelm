# On macOS versioned installs, the detached keep-version helper inherits direct-agent protocol pipes on FDs 40 and 41

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

On macOS versioned app installs, the detached `keep-version` helper process inherits the direct-agent protocol pipes on
file descriptors 40 and 41. Normal agent exit still completes because `kqueue NOTE_EXIT` ends the helper when the agent
exits, but while the helper lives it holds those pipe ends open and can delay dead-stream or broken-stdin detection.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### On macOS versioned layout, session_hold's detached keep-version process inherits direct-agent protocol pipes on FDs 40 and 41

Reviewer record `g15/f2` (finding); location:
crates/farhelm-supervisor/src/launch.rs:295-363,crates/farhelm-supervisor/src/session_hold.rs:206-266 (commit
e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other (verified against macOS
`kqueue` `NOTE_EXIT` and `agent-host` `R-W8GJX`: does not leave sessions stuck on agent exit, so `other` rather than
`high`) **Confidence**: confirmed **TLDR**: On macOS desktop app installs (the versioned bundle layout), Farhelm's own
background version-keeper process inherits the direct agent's protocol stdin/stdout pipe descriptors, keeping those
pipes open while the keeper runs and preventing the agent host from detecting closed agent stdout/stdin pipes during
that window (or for the whole session if the best-effort `.launched` mark write fails). **Details**: In
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:625-714`, `prepare_launch` wraps the login shell in
`session_hold::held_window_command` (`farhelm internal hold <spec> -- <shell> ...`) for versioned layouts, and
`spawn_direct_agent_in_host` then wraps that command outside it with `launch::protocol_stdio_command`
(`farhelm internal agent-stdio -- farhelm internal hold ...`). `launch::exec_protocol_stdio`
(`crates/farhelm-supervisor/src/launch.rs:319-363`) `dup2`s the agent host's protocol stdout and stdin onto FDs 40
(`PROTOCOL_STDOUT_FD`) and 41 (`PROTOCOL_STDIN_FD`) without `FD_CLOEXEC`, then `exec`s `farhelm internal hold`.
`session_hold::run_hold` (`crates/farhelm-supervisor/src/session_hold.rs:150-266`) then calls `start_keeper`, which
double-forks and execs a detached `farhelm internal keep-version` daemon with `/dev/null` on FDs 0..2, without closing
or setting `FD_CLOEXEC` on FDs 40 and 41. Thus `keep-version` inherits both the write end of protocol stdout and the
read end of protocol stdin.

Audit of other pre-shim helpers: `exec_protocol_stdio` (`launch.rs:319-363`), `exec_wrapped_launch`
(`launch.rs:1245-1286`), and `systemd-run --user --scope` all `exec` in place and spawn no child processes;
`farhelm internal launch` (`launch.rs:1376-1387`) marks FDs 40 and 41 `FD_CLOEXEC` before running checkout preparation.
`session_hold::start_keeper` is therefore the sole Farhelm pre-shim helper that leaks FDs 40 and 41.

Impact assessment on macOS:

1. On agent exit, the session does NOT get stuck: `agent-host` journals `Exited` on child reap without waiting for
   stdout EOF (`crates/agent-host/CONTRACT.md` `R-W8GJX`), and `keep-version` watches the single exec-chain PID via
   macOS `kqueue` `EVFILT_PROC`/`NOTE_EXIT` (`session_hold.rs:379-453`), so `keep-version` wakes and exits as soon as
   the agent process exits.
2. While the agent process is alive, `keep-version` normally polls `.launched` every 100 ms (`LAUNCHED_POLL_FAST`, 1 s
   after 10 s), holding FDs 40 and 41 during startup and that poll window. However, `session_hold::mark_launched`
   (`session_hold.rs:120-129`) is explicitly best-effort; if writing `.launched` fails, `keep-version` stays alive for
   the entire lifetime of the agent process. While `keep-version` holds FD 40, an agent closing stdout without exiting
   will not trigger `StreamClosed(Stdout)` (defeating `direct_agent` `R-8SQ2T` dead-protocol-stream error detection);
   while it holds FD 41, an agent closing stdin without exiting will not trigger `EPIPE` on host stdin writes.
3. `launch/CONTRACT.md` `R-HRGEV` only accepts "A daemon the login shell's startup files leave running inherits them, an
   accepted gap"; `keep-version` is Farhelm's own pre-shell helper.

How to verify: In a test with `version_lock::process_hold()` active under `exec_protocol_stdio`, inspect
`keep-version`'s open file descriptors (`/proc/<pid>/fd` or `lsof`) for FDs 40 and 41.

Fix: Close or set `FD_CLOEXEC` on `PROTOCOL_STDOUT_FD` and `PROTOCOL_STDIN_FD` (or close all FDs other than 0, 1, 2,
`lock_fd`, `ready_fd`) in `session_hold::start_keeper`'s `pre_exec`, or invert the wrapping order so
`farhelm internal hold` runs outside `farhelm internal agent-stdio`. **possible_cover**: none (`R-HRGEV` only accepts
daemons left running by the login shell's startup files) **proposed_drop**: none

### Mac version-lock keeper inherits parked direct-agent protocol pipes (fds 40 and 41)

Reviewer record `g18/f1` (finding); location: crates/farhelm/src/main.rs:2210,
crates/farhelm-supervisor/src/session_hold.rs:206-257 (commit e527fe255).

- **Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15
- **Suggested bucket**: other (bounded to macOS versioned app layout; verified against `crates/agent-host/src/host.rs`
  that normal child exit drain is NOT blocked and macOS `kqueue NOTE_EXIT` ends the keeper when the watched child exits,
  so impact is confined to dead-stream / broken-stdin detection while the keeper lives)
- **Confidence**: confirmed (established directly from source across `main.rs`, `launch.rs`, `session_hold.rs`, and
  `agent-host/src/host.rs`)
- **TLDR**: On macOS installed via Farhelm.app, launching a directly integrated agent (`Antigravity (ACP)`) leaks the
  agent's protocol stdout (fd 40) and stdin (fd 41) pipes into Farhelm's detached version-lock keeper helper
  (`farhelm internal keep-version`). While the keeper stays alive (normally up to 100 ms–1 s after launch, or for the
  entire session lifetime if writing `.launched` fails or login-shell startup does not preserve the watched PID), the
  agent host cannot observe stdout EOF (`StreamClosed`) or stdin `EPIPE` if the running agent closes its streams.
- **Details**:
  - In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:625,711` (`spawn_direct_agent_in_host`), the
    supervisor builds the window command via `prepare_launch` -> `shim_window_command`
    (`crates/farhelm-supervisor/src/service/core.rs:8058-8063`), which in the Mac app's versioned layout wraps the login
    shell in `farhelm internal hold <spec> -- ...` (`crates/farhelm-supervisor/src/session_hold.rs:75-92`), and then
    wraps that command in `farhelm internal agent-stdio -- ...` (`crates/farhelm-supervisor/src/launch.rs:295-306`).
  - `crates/farhelm/src/main.rs:2210-2212` dispatches `InternalCmd::AgentStdio` to
    `farhelm_supervisor::launch::exec_protocol_stdio` (`crates/farhelm-supervisor/src/launch.rs:319-369`), which `dup2`s
    the agent host's stdout write-end onto fd 40 (`PROTOCOL_STDOUT_FD`) and stdin read-end onto fd 41
    (`PROTOCOL_STDIN_FD`) without `FD_CLOEXEC`, then `exec`s `farhelm internal hold`.
  - `crates/farhelm/src/main.rs:2225-2233` dispatches `InternalCmd::Hold` to `session_hold::run_hold`
    (`crates/farhelm-supervisor/src/session_hold.rs:150-186`), which calls `start_keeper`
    (`crates/farhelm-supervisor/src/session_hold.rs:206-266`) to double-fork and exec `farhelm internal keep-version` in
    its own session (`setsid`). `start_keeper` redirects fds 0/1/2 to `/dev/null` and clears `FD_CLOEXEC` on `lock_fd`
    and `ready_fd`, but never closes or marks `FD_CLOEXEC` on fds 40 and 41 in its `pre_exec` closure
    (`session_hold.rs:233-256`).
  - Thus the detached `keep-version` helper inherits open copies of both protocol pipes BEFORE `take_protocol_stdio`
    (`crates/farhelm-supervisor/src/launch.rs:371-419`) runs in the launch shim to mark them `FD_CLOEXEC`.
    `take_protocol_stdio`'s own docstring explains why pre-agent children must not inherit them, and R-HRGEV
    (`crates/farhelm-supervisor/src/launch/CONTRACT.md:129-143`) accepts inheritance only for daemons left behind by the
    user's login-shell startup files, not Farhelm's own `keep-version` helper.
  - **Verified host interaction (`crates/agent-host/src/host.rs`)**:
    - _Child exit is NOT blocked_: `reap_child` (`host.rs:580-601`) and `finish_drain` (`host.rs:605-612`) journal exit
      once `!self.output_waiting()` (`POLLIN` on stdout/stderr, not EOF) or `EXIT_DRAIN_TIME` (200 ms) elapses, and on
      macOS `ExitWatch` (`session_hold.rs:379-454`) uses `kqueue` `EVFILT_PROC | NOTE_EXIT` so `keep-version` exits
      immediately when the watched child exits.
    - _Live-child stream close IS suppressed/delayed_: while `keep-version` runs (up to 100 ms–1 s polling `.launched`
      at `session_hold.rs:64-66,361-373`, or until the watched process exits if best-effort `mark_launched` at
      `session_hold.rs:123-129` fails or shell startup does not `exec` in place), `keep-version` keeps fd 40 (stdout
      write-end) open so `read_output` (`host.rs:642-684`) gets `EAGAIN` instead of EOF and never emits `StreamClosed`
      (suppressing R-8SQ2T dead-protocol-stream Error detection), and keeps fd 41 (stdin read-end) open so `write_input`
      (`host.rs:707-739`) writes into the pipe buffer and advances `input_written` instead of observing `EPIPE` when the
      agent closes stdin (breaking R-650Q4 broken-stdin detection).
  - **How to verify**: inspect `crates/farhelm-supervisor/src/session_hold.rs:232-256`,
    `crates/farhelm-supervisor/src/launch.rs:324-349,371-419`, and `crates/agent-host/src/host.rs:580-739`; or run
    `farhelm internal agent-stdio -- farhelm internal hold <spec> -- ...` in a versioned-layout test and inspect the
    keeper's open fds for 40 and 41.
  - **Fix**: In `session_hold::start_keeper`'s `pre_exec` closure
    (`crates/farhelm-supervisor/src/session_hold.rs:233-256`), close `crate::launch::PROTOCOL_STDOUT_FD` and
    `crate::launch::PROTOCOL_STDIN_FD` (ignoring `EBADF` for terminal launches, and ensuring neither equals `lock_fd` or
    `ready_fd`), or mark them `FD_CLOEXEC` before exec.
- **possible_cover**: none (R-HRGEV only accepts daemons left by user login-shell startup files, not Farhelm's own
  `keep-version` helper)
- **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g15/f2` (finding, verified), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 16
- `g18/f1` (finding, duplicate), group `g18-direct-agent-fixtures-and-e2e`, findings log line 9
