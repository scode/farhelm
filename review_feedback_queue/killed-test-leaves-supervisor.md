# A test process killed outright leaves its Farhelm supervisor running

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If only the test process is killed outright (out-of-memory kill, a manual kill -9), the test's Farhelm supervisor keeps
running on the developer's machine. The cleanup that later tidies killed runs ends the run's terminals and deletes its
files, but leaves this process behind with nothing to serve. From a plain shell it runs until someone ends it by hand or
the machine reboots. Farhelm users are not affected.

## Details

Bucket: `other`. Harm is confined to maintainer tooling: one leaked idle process per such kill, and no user data.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-harness-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/harness.rs:696`.

`spawn_supervisor_process` (`harness.rs:685-721`) starts `farhelm supervisor run --state-dir ...` with only
`kill_on_drop`(true), which needs the test process to run destructors. The struct doc (`harness.rs:617-623`) reasons
only about failed assertions. It does not pass --exit-on-stdin-close, the existing option that ends a supervisor when
its parent dies however it dies (`crates/farhelm/src/main.rs:2500-2548`). Without that option the stop future is
std::future::pending() (`main.rs:2529-2531`), so only SIGTERM, SIGINT and SIGHUP stop it
(`crates/farhelm-supervisor/src/service/core.rs:17784-17795`); a grep of the farhelm and farhelm-supervisor sources
finds no parent-death signal. The same pattern is in `host_processes.rs:105-121` and, apart from its tether cases,
`supervisor_stop.rs:104-126` and :294-304. farhelm-teststate's sweep does not cover it: reap
(`crates/farhelm-teststate/src/lib.rs:492-513`) ends terminal and agent hosts, then removes the directory, and never
looks for a supervisor. Its own doc (`lib.rs:480-484`) says a server whose socket directory is deleted under it lingers
forever, but it applies that only to hosts.

What does reach the child: (1) a kill of the test's whole process group. The harness child does not leave the group; the
`supervisor_stop.rs:119` case with `process_group`(0) does. `.config/nextest.toml:19-22` says the runner kills a stuck
test's process group. (2) If the tests ran inside a Farhelm session, the child inherits that session's
FARHELM_SESSION_ID (the harness removes only CODEX_HOME and what a test names), and the outer Farhelm's teardown looks
for processes by that marker (`crates/farhelm-supervisor/src/launch.rs:44-62`; `service/sweep.rs:177-184`). So stopping
or deleting that session is expected to end it. The reviewer read the marker match, not the whole kill path.

How to verify: from source as above; not reproduced.

Fix: give these children a piped stdin and --exit-on-stdin-close, keeping the pipe in SupervisorProcess. Tests about the
bare command line (`harness.rs:631-632` says 'the bare command, as every shipped launch runs it') may need to stay
untethered; alternatively let the sweep end a supervisor that holds a dead run's supervisor.lock.

Reviewer's suggested bucket: other. Harm is confined to maintainer tooling: one leaked idle process per such kill, no
user data.

Confidence: confirmed from source, not observed.

Possible cover: none known. R-CH45P covers leftover files, not processes. R-B7SE2 promises only terminal and agent
hosts.
