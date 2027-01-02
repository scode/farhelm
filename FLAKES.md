# Flakes

The LATENT flakes currently believed active: tests that pass on the machine they were written on and fail elsewhere, or
sometimes, or only under load, whose cause was not obvious the moment they failed. Every flake in this file is open, and
each has a Deflake entry in TODO.md and an exclusion line in `deflake/known-flakes.txt`. The three come and go together.

When a flake is closed (fixed, dismissed, or moot because its test no longer exists), the PR that closes it adds a dated
closing entry saying which and why. It then moves that entry and every earlier entry for the same flake to
`FLAKES_ARCHIVE.md`, in the same PR that removes its TODO entry and exclusion line. That keeps this file short enough to
read in full, while the archive keeps the history that shows which seams of the test suites keep producing flakes and
whether the fixes hold. Before recording a failure, search the archive for the test's name. A closed flake that recurs
is the most useful thing that history can show, and its new entry goes here, because it is open again, and cites the
archived one by date and title.

NOTE: This is not a record of every red test. A test that was written, flaked in the same working session, and was fixed
before it left that session is not a latent flake and belongs neither here nor in the archive.

Each entry has one observation paragraph under a dated heading naming the test and its file, without line numbers (they
move). Say what was observed, where (which machine or runner, what load), what the cause turned out or is suspected to
be, and the disposition: fixed in which PR, ignored with what reason, or open. When a fixed flake recurs, add a new
dated entry rather than editing the old one.

New entries also identify the retained run or release job, tested commit and dirty-tree status, exact selection and
concurrency, locale, and relevant `FARHELM_*` variable names. Use portable runner descriptions and redacted
paths/commands; never put hostnames, usernames, credentials, or raw private manifests here. Distinguish a recorded
executable identity (a browser's build, say) from a configured or reported version. The recorder and retention rules are
in `docs/test-run-evidence.md` and AGENTS.md.

Record as much of the following as can be had without a new run, and say "unavailable" rather than guessing. Each item
is something that has been easy to note at the time and hard or impossible to recover later:

- The other tests that failed in the same run, or that this one failed alone. A cluster points at a shared cause; a lone
  failure points at the test.
- How long the failing attempt took next to a typical pass, whether it failed fast on an assertion or ran into a
  timeout, and which step the run's own timestamps show stalling.
- What else was running on the machine: other test runs or builds, load average and memory pressure where available, and
  the tests sharing its slot. "Under load" is often suspected here and rarely measured.
- For a dirty tree, what the uncommitted change was (a diffstat or a one-line description), and the versions of the
  tools involved: compiler, Node, Playwright and browser builds, OS and kernel.
- Each reproduction attempt's command, conditions (alone, under added load, with a stand-in) and result as failures out
  of attempts. "Did not reproduce" is evidence only with its count and conditions.
- Hypotheses ruled out, each with the observation that ruled it out.
- The latest changes to the test, its fixture, and the code it covers, or that there were none recently.
- Earlier entries for the same test, and how often it has passed since it was last seen, when that is known.
- Where the full evidence lives (a retained run on one machine, or a hosted artifact) and whether it expires; copy what
  matters into the entry before it does.
- Values that vary between runs and could matter: ports, process IDs, seeds, test order.

Quote the failure itself when the agent recording the entry has it at hand: the assertion or panic message, the
Playwright error, or a script's `FAIL` lines, copied verbatim from the console, the retained run's output, or a CI log
it can read. Put it in a fenced block right after the observation paragraph, trimmed to the lines that say what failed,
with paths and identities redacted as above; no quoted line may start with two hash signs and a space, which would read
as a new entry. Do not reconstruct a message that was never captured; when the run lost it (an interrupted run, a
truncated log), say so in the paragraph instead. Retained runs are private to the machine that made them and hosted CI
artifacts expire, so without the quote a later reader often cannot tell what actually failed, or whether two
observations are the same failure.

After the paragraph (and the quoted failure, if any), add `Class: <class>` and `Cause: <confidence>` as separate
paragraphs. Classes are `readiness`, `replay-live`, `fixture-premise`, `peer-lifecycle`, `process-interference`,
`budget`, `ambiguous-observable`, `pointer-focus`, `substrate`, `product`, `deterministic-regression`, or `unknown`.
Confidence is `established`, `hypothesis`, or `unknown`; `Cause:` is the last line. These fields apply only to new
entries. Missing historical fields are missing evidence, not an implicit cause classification.

## 2026-12-25 — `scoped_podman::failed_podman_stop_warns_on_restart_and_in_the_delete_reply` in `crates/farhelm/tests/e2e/scoped_podman.rs`

This test skipped itself, which a run counts as a pass, on machines whose systemd user manager works. It took 15 seconds
instead of about one. Its three neighbors in the module skip themselves the same way at times. The cause is a race in
Farhelm's own check for a usable systemd (`probe_once` in `crates/farhelm-supervisor/src/scope.rs`), so it can also
reach a user: from the code, a session's first start could be refused after 15 seconds because systemd "didn't answer in
time", and work on the next try. Nobody has reported that. The check starts a throwaway scope, waits until
`systemctl show` no longer calls it `not-found`, and kills it. A scope is listed before systemd has moved the process
into it. A kill in that gap succeeds and reaches nothing, the process then runs on, and the check waits for a scope that
doesn't go away until its 15 seconds are over.

```text
SKIPPED failed_podman_stop_warns_on_restart_and_in_the_delete_reply: this host has no usable systemd user manager, so nothing here covers running a session in a systemd scope (PLAN_M3.md item 10), which is the only way Farhelm runs one on Linux; the rest of this suite runs with scopes turned off
```

- Linux x86-64, a rented machine: skipped once in the end-to-end suite without `podman_environments` (run
  `c51aedd7-e5c6-4f95-8223-04b40e2a9f52`) and once with only its module selected (run
  `2e1ff54c-1903-4c0d-9e6e-90a0293195bb`). Four nextest slots, zero retries, clean trees of the landing round's stack
  (d1b61f48 and f6110a3f), which changes neither the check nor the test.
- Linux arm64, another machine, systemd 255, at c269710b: alone, it ran 5 of 5 times (the first is run
  `43a40099-45f1-4309-b2b8-ac263a2440d2`). With its module, whose four tests start together, it skipped in 3 of 5 runs
  (`8ffb2818-a710-4e0d-bb96-bb5417783801`, `05f451b9-768c-4951-bd8f-41d891d224e4` and
  `48996004-fe93-459b-95b4-ab539acf4ad0`), beside one to three neighbors. Three probe scopes were still active
  afterwards, each running the probe's `sleep 30`.
- A script on that second machine did the check's steps, four at a time and with no pause between looks. The scope
  survived 82 of 100 kills sent once it was listed; all 100 were sent while its `ActiveState` was `inactive`. It
  survived none of 100 sent once `ActiveState` was `active`. The real check looks every 50 ms, so it hits the gap less
  often.
- Waiting for `ActiveState=active` before the kill should therefore fix it. That is not tried in Farhelm yet.
- The retained runs are private to the machines that made them. Load during the runs is unavailable.
- Disposition: open. Read the output of `scoped_podman` runs for `SKIPPED` until it is fixed.

Class: product

Cause: established

## 2026-12-25 — `session_lifecycle::a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server` in `crates/farhelm/tests/e2e/session_lifecycle.rs`

This test failed once in a run of 9519 tests, alone, on one of its own premises. It starts a tmux server inside a
session and expects the program in tmux's pane to be outside the session's systemd scope, because the distribution's
tmux moves each pane into a scope of its own. The program was still in the session's scope. The test looks too early:
tmux 3.4 asks systemd for the new scope and goes on as soon as the request is accepted (`StartTransientUnit` in its
`compat/systemd.c`), while the pane's program already runs. The test waits only for the file in which that program
writes its process ID, and then looks once. Nothing in Farhelm is involved.

```text
assertion `left == right` failed: fixture premise: the server, but not its pane job, belongs to farhelm-59c3cc37-1db8-43e0-bc29-e1427e7fa040-0.scope; pid 834462 has cgroup "0::/user.slice/user-1000.slice/user@1000.service/app.slice/farhelm-59c3cc37-1db8-43e0-bc29-e1427e7fa040-0.scope\n"
  left: true
 right: false
```

- Failing run `b8590a00-493d-4d2b-93c3-6eff7b6eb571`: a rented Linux x86-64 machine that ran nothing else, 16 CPUs,
  Ubuntu 24.04, kernel 7.0.0-44, tmux 3.4, locale en_US.UTF-8, four nextest slots, zero retries. It was test 45 of the
  run and failed after 0.24 seconds, about as long as a usual pass. The tree was a clean snapshot of the
  `host-commands-do-not-wait` stack, which changes neither the test nor how scopes work.
- It did not fail again on that machine: 30 of 30 alone (batch `c4fcf2a6-fabb-4780-80c4-8a4a827350f2`), 8 of 8 with its
  module (`88308956-88b8-4917-8c5c-f728246de390`), and 5 of 5 with four more groups of end-to-end tests
  (`4036e194-2753-47f0-98ba-00b24d6ae0c8`).
- A script on the same machine started 200 such tmux servers, four at a time, and looked at the pane's scope as soon as
  its process ID was written. In 149 of them the program was still in the old scope. All 149 had moved within 18.3 ms,
  half of them within 1.4 ms. The test usually wins because it reads other things first and waits between its looks for
  the file.
- Waiting for the pane's `tmux-spawn` scope, with a limit, before checking the premises should fix it. That is not tried
  yet.
- The test last changed on 2026-12-18 (#5695). Load during the failing run is unavailable. The retained runs are private
  to the machine that made them.
- Disposition: open.

Class: fixture-premise

Cause: established

## 2026-12-26 — `service::handlers::tests::github_checkout_dispatch_paths_preserve_authority_and_require_configuration` in `crates/farhelm-supervisor/src/service/handlers.rs`

This unit test failed alone in a run of 7625 tests. Its last part makes the program that keeps a session's terminal
refuse to start, and expects the create to fail with that program's own words. It got another reason: Farhelm could not
read the process it had just started. The stand-in for that program (`refusable_host_program` in
`crates/farhelm-supervisor/src/service/core.rs`) prints its refusal and exits at once, without reading what Farhelm
sends it. Farhelm looks up the process right after starting it (`host_launch.rs`), and by then the stand-in can be gone.
Changing the stand-in to read its input to the end before it refuses keeps it alive until Farhelm has looked, and the
failure went away.

```text
thread 'service::handlers::tests::github_checkout_dispatch_paths_preserve_authority_and_require_configuration' panicked at crates/farhelm-supervisor/src/service/handlers.rs:8613:9:
the host's refusal is what failed the create: the session's terminal host did not start; the managed checkout itself was allocated and is kept for inspection and deletion: starting the session's terminal host: its first stage's process could not be read
```

- Failing run `9cffc016-b91c-4562-8e9c-b70d12e53c11`: `cargo nextest run --locked --workspace --exclude farhelm-gui`,
  four nextest slots, zero retries, on a rented Linux x86-64 machine that ran nothing else (Ubuntu 24.04.4). It was test
  6694 of the run and failed on the assertion after 0.13 seconds. The tree was a clean snapshot of a landing round's
  stack that changes neither the test nor its stand-in. Kernel and load are unavailable.
- Repeated on the same machine with eight slots and nothing else running: 164 failures in 400 attempts, all with this
  message. With `cat > /dev/null` added before the stand-in's refusal: 0 failures in 400. The recorder ids of these two
  runs were not kept.
- Whether it ever failed on the machine it was written on is unknown. FLAKES.md and its archive have no earlier entry
  for it.
- The part that fails came with #6468 on 2026-12-25. Two tests in
  `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs` use the same stand-in and passed in the failing
  run.
- Where the evidence lives: the failing run is retained privately by the agent that landed the round, and may be
  deleted.
- Disposition: open. The change to the stand-in that is described above is the fix to make.

Class: fixture-premise

Cause: established

## 2026-12-26 — `ProcessTreeTest.test_a_compositor_that_never_comes_up_is_stopped` in `scripts/test-gui-agent.py`

This test of the tool with which agents drive the desktop app starts a stand-in compositor that never comes up, and
checks that its child process is gone once the start has failed. It asks `proc_start` in `scripts/gui-agent.py`, which
still answers for a process that has ended but that its new parent has not reaped yet. The tool itself waits with
`running`, which counts such a process as gone. So the test can look in the moment between the two and find the child.
`test_stop_tree_stops_every_process_under_a_matching_root` in the same class ends with the same check, but has not been
seen to fail by itself.

```text
AssertionError: '36035969' is not None : the compositor's child must be stopped
```

- It failed alone among 98 tests, on a shared Linux x86-64 development machine with a load average of about 20, where
  other builds and tests were running. That run was not recorded. The whole script passed right afterwards (run
  `66d3342e-2905-4305-9cd3-bb4e3872442b`).
- Tree: a clean snapshot of a landing round's stack that changes neither the test nor the tool.
- Both tests together, 120 times, six at once, on the same machine: 0 failures (`df51bc79-7c89-4bdf-94d3-2ced4b9f413e`).
- Both tests under a parent that adopts orphans and never reaps them: both failed with these messages
  (`e8eeebf9-9d34-43fb-b789-a5825ade9675`). That shows the mechanism, though not how often it happens.
- FLAKES.md and its archive have no earlier entry for it. The deflake sweep does not run this script, so
  `deflake/known-flakes.txt` has no line for it.
- Disposition: open. Checking with `running` and the child's start time, taken while it is alive, looks like the fix.

Class: peer-lifecycle

Cause: established

## 2027-01-01 — `service::core::host_restart::tests::a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone` in `crates/farhelm-supervisor/src/service/core/host_restart.rs`

This unit test failed alone in a run of 3755 tests. It runs three supervisors after each other in one process, on the
same state directory, and the third was refused because Farhelm was "already running". The second had been told to stop
just before. At least four earlier runs failed the same way, and none was recorded here. The right to serve a directory
belongs to a claim that all supervisors for it in one process share, and nobody gives it back before the last of them is
gone. The test stops the second supervisor's serving task and drops its own reference, but doesn't wait until nothing
else holds that supervisor. The likely holder is the task that serves the connection with which `serve_until_answering`
(`crates/farhelm-supervisor/src/service/core.rs`) checked that it was up, because stopping the serving task doesn't stop
that one. Only tests run two supervisors in one process, so a user can't meet this.

```text
thread 'service::core::host_restart::tests::a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone' panicked at crates/farhelm-supervisor/src/service/core.rs:30902:13:
serve ended early: Ok(Err(Farhelm is already running on this machine (<state dir>), so there is nothing to start. If this host shows as unreachable, check its connection in the Farhelm app.))
```

- Failing run `f8b4bfad-faea-4d77-ab30-dd8c8b4322cc`: the supervisor's whole suite and the end-to-end tests of its
  hosts, four nextest slots, zero retries, Linux x86-64, Ubuntu kernel 6.8.0-163, 18 CPUs, locale C.UTF-8. It was test
  2186 of the run and failed after 0.6 seconds. The machine was also used by other agents, with a load average of about
  10. The tree was a clean landing stack (5cb058bf, pull request #7603) that doesn't change how a supervisor claims its
  directory.
- Earlier failures with the same message, all in code that the change under test didn't touch: `b355cc88` (2026-12-14),
  `12abd2cf-4555-40cd-af06-128035525848` (2026-12-24, on a loaded machine), `30a3d914` with 1104 tests (2026-12-28) and
  `0dff166d-8623-449c-a3c7-3ec596e24a0e` with 4612 tests (2026-12-31).
- It did not fail again alone: 1 of 1 on the same tree (`f5f93060-758c-4a1d-b4e7-6e89f9b6b79c`) and 20 of 20 after two
  wording changes (batch `70d74a51-bf24-44d2-b169-607da993cbb2`), in 1.0 to 2.2 seconds each. After the failure of
  2026-12-31 it passed 10 of 10 (batch `01f3503a-91e1-49dc-ac45-3fc258cf72f7`).
- Ruled out: the race that `StateDirOwnership::claim` documents, in which the lock file is not closed yet. A supervisor
  that loses that one logs that it starts read-only, and the failing run's trace, which lost no events, has no such
  line. The third supervisor therefore shared the second one's claim.
- Not tried: waiting until nothing else holds a supervisor before dropping it, as `connection.rs` beside it already does
  with `while Arc::strong_count(&sup) > 1`. That should fix it.
- The test came with #4625 on 2026-11-22. The retained runs are private to the machines that made them.
- Disposition: open.

Class: peer-lifecycle

Cause: hypothesis
