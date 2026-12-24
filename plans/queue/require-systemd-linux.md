# Require a systemd user manager for sessions on Linux

## Goal

The maintainer's request, from `TODO.md`:

> **Require a systemd user manager on Linux, with no fallback.** Decided 2026-10-02: on Linux, a usable `systemd --user`
> is simply required, and Farhelm has no fallback for working without one; macOS has no systemd and keeps the portable
> process sweep. A Linux host whose user manager is missing, hung or broken is a broken host, like one with an I/O error
> or a full disk, not a mode Farhelm adapts to. What is left is the implementation, not the decision.

> Both go. A launch or tab open on Linux that cannot get its scope fails visibly instead of starting unscoped, and a
> supervisor that once found the manager unusable checks again rather than keeping that verdict.

> Delete skips a tab's scope (`delete-skips-scoped-tab-on-stale-verdict.md`). An agent launched without a scope because
> systemd was briefly unreachable, a terminal tab later opened inside one, and a supervisor whose first systemd check
> after a restart failed: Delete then never checks the tab's scope and reports success, and a process the sweep cannot
> see (such as an `ssh-agent` started by the tab's shell startup files) outlives the session with nothing left that can
> find it.

The entry's other two cases, about failed creates, are plan `failed-create-keeps-session`, which must be on main first.

Intent: on Linux every new session launch, Restart and terminal tab runs in its own systemd scope or doesn't start. A
host that recovers works again on the next try, without a supervisor restart. macOS does not change.

Acceptance criteria:

1. On Linux, when the check finds no usable user manager, starting a session is refused with an error that names the
   host's systemd user manager and says what to check. No session, terminal, process or checkout is left, and sending
   the same request again once the host is fixed works.
2. Restart there is refused before anything is stopped. A running agent keeps running with its terminal and tabs.
3. Opening a terminal tab there is refused, and nothing is started.
4. When the manager starts answering again, the next launch, Restart or tab works at once, whatever the supervisor had
   concluded before. That includes retrying a create the supervisor was stopped in the middle of.
5. A session already running without a scope when the user updates keeps running, and can be attached to, stopped and
   deleted. Its next Restart gives it a scope.
6. Delete never reports success over a tab's scope only because an earlier check of the manager failed. It checks again,
   or refuses while it waits out a check that ran out of time. When the new check finds definitely no manager and no
   scope is recorded, it goes ahead with the process sweep.
7. On a Mac, launches, Restart, tabs, Stop and Delete behave as before, and nothing asks for systemd.
8. No release, prerelease or devbuild can be told to run Linux sessions without a scope.

## Decisions already made

- Settled by the maintainer on 2026-10-02: required on Linux, no fallback, visible failure, check again, macOS keeps the
  sweep. Not reopened.
- **Each user action checks again, once.** A launch, Restart or tab open that meets a failed verdict, a definite "no" or
  a timed-out one of any age, runs one new check (at most 15 seconds) and goes by its answer. Actions that arrive while
  a check runs share it. A usable verdict stays cached, as today. There is no second attempt after a time-out: the
  maintainer called a hung manager a broken host.
- **A freshly booted container or sandbox needs nothing extra.** Its supervisor is itself a systemd user unit, so the
  manager is up before the helm can connect, and the helm's container setup talks to that manager too. A manager that
  then stays silent for 15 seconds fails the launch, and the helm discards the new environment as it does for any first
  launch that fails (R-RQ73C, R-DS5H8).
- **The create check runs inside the create**, after replays are answered and after the "this environment is being
  deleted" refusal, and before a checkout, row or reservation exists. A replay of an existing session still answers on a
  host without a manager. The refusal is not recorded against the request's key, so a plain retry works.
- **Restart checks before it stops anything**, after its first consent check and before settling earlier hosts. It also
  asks a manager it believes usable one live question (5 seconds at most), because a manager that died after its first
  success would otherwise be noticed only once the agent was gone.
- **Opening a tab asks the same live question** before anything starts. A tab reports only a shell that dies within its
  first 250 ms (R-KX4TH). After that it closes without a message (R-X6VMT), so a manager that hung after its first
  success would give the user an empty tab that vanishes.
- **Creates skip the live question.** They stop nothing, and the wrapper's own failure is already reported (R-7W50T,
  R-NC17F), at the price that a create then leaves a session showing that error. Asking on every launch was considered:
  it costs a question each time, for a rare case the request does not mention.
- **The existing error kind `Unavailable` is used.** Its documented meaning, nothing happened and the same request works
  later, is exactly this. No protocol change.
- **"No scopes on this platform" and "no usable manager" become different answers.** The first is macOS, chosen by
  target system and not by looking for `systemctl`, and it is what a disabled manager means in tests. The second exists
  only on Linux and always refuses.
- **Test processes get a debug-only opt-out.** The headless GUI harness on Linux runs the app on a private session bus,
  where the supervisor cannot reach a user manager. An environment variable that `farhelm supervisor run` reads only in
  builds with debug assertions makes such a supervisor behave as on a platform without scopes. Release, `dist` and
  devbuild binaries do not contain it (devbuild builds with `--release`). Giving the harness the real user manager
  instead was rejected: ordinary runs keep it private on purpose, and the machines are shared.
- **Tests that are not about scopes stop depending on the machine's user manager.** Every test supervisor probes the
  real one today, and a probe that ran out of time has failed runs before (`FLAKES_ARCHIVE.md`, September and November
  2026). Until now such a launch went on without a scope; after PR 4 it is refused, so the same silence would fail tests
  that say nothing about scopes. The end-to-end harness therefore defaults to no scopes, and named tests keep covering
  the real manager. The maintainer's answers of 2026-12-23:

- Delete of a session with no recorded scope refuses while the manager does not answer in time, and goes ahead with the
  process sweep when a new check finds definitely no manager. The gap this accepts is stated in R-TMNM3's detail.
- Restart checks again at once, even within the minute after a check that ran out of time. Stop, Delete and tab close
  keep waiting out that minute.
- The product rules change as worded under "Must change".
- A host shows the problem only through refusals and in setup, with no standing warning.
- The TODO entry shrinks to the one about the process sweep on Linux, worded under PR 4. It stays an entry of its own.

## Implementation outline

**The scope manager** (`crates/farhelm-supervisor/src/scope.rs`). `ScopeManager` keeps its probe and its shared
in-flight check. What changes:

- The constructor used in production returns the scopeless mode on macOS and `Mode::Systemd` on Linux.
  `ScopeManager::disabled()` stays and now means "this platform has no scopes", so tests that use it stand in for macOS.
- One new method, `require()`: `Ok(false)` where the platform has no scopes, `Ok(true)` with a usable manager, and an
  error that says "missing or broken" or "did not answer in time" otherwise. It probes again after any negative. A
  caller that waited for a probe in flight takes that probe's answer.
- `launch_prefix` returns an error, not `None`, when a required manager is unusable. A scopeless platform and the
  in-crate fake still return "no prefix", so tests that launch through a fake keep working.
- `reprobe()`, used by teardown, probes again after a definite negative every time it is called. The bookkeeping that
  made a second negative final goes. Inside the minute after a time-out it still answers without probing (R-EJ80N), and
  it now says which of the two negatives it has, which Delete needs.
- Correct the module, `Verdict`, `available()` and time-out docs and the three log lines, which describe a silent
  fallback. The same story is told in the comments on `SupervisorSeams::scopes`, `reserved_launch_evidence`,
  `tab_scope_prefix`, `scope_selected`, `prepare_launch`, the Restart relaunch, the code near `earns_reprobe` in
  `sweep.rs`, the listing intro in `teardown.rs`, the scope helpers in the end-to-end `harness.rs`, the supervisor's
  `lib.rs` module docs, `SESSION_ID_ENV_VAR` and the command builder in `launch.rs`, `launch_scoped` and
  `begin_relaunch` in `store.rs`, and `procs.rs`. Each PR corrects the ones its code makes false.

**Create** (`service/core.rs`). `check_create_launch` calls `require()` right after `refuse_when_sealed`. Its callers
already return a refusal that is not a `Conflict` without recording it. `scope_selected` becomes the same question with
the unit name check and returns a result. An ID that cannot name a unit is refused on Linux. Only a hand-edited database
has one. The arm of `prepare_launch` that warns and starts without a scope becomes an error.

**A retried create** (`reserved_launch_evidence`, same file). It asks about the first attempt's scope only when
`available()` says yes, and otherwise treats the scope as absent, so a retry after a supervisor crash can launch beside
a survivor. Use `require()` there, but do not return at its error. Keep the error and go on to ask the terminal host and
the sentinel as today: either one showing a launch is `Present`, and the retry replays it. If neither does, the answer
is `LaunchEvidence::Unresolved` with the kept error, which starts nothing and leaves the request pending. On a platform
without scopes the scope question is skipped, as today. A retry is a launch, so it does not wait out the minute. The
error on this path must not say that nothing was started, because an earlier attempt may have started something. It
keeps today's error kind for an unresolved retry, not `Unavailable`, whose meaning is that nothing happened.

**Restart**. One shared preflight, called next to `check_restart_version` in `restart_session_named` and after the
consent and clear-hold checks in `restart_direct_session`: `scope_selected`, so that an ID that cannot name a unit is
refused here too and not after the stop, then on Linux `ScopeManager::exists` for the session's current unit, where only
an error matters. The later `scope_selected` calls at the relaunch stay as the recorded choice. They cannot fail by
then, since a usable verdict is never taken back.

**Tabs**. `tab_scope_prefix` returns the error, also when the tab's IDs cannot name a unit (its `None` arm, which opens
without a scope today), and `open_host_tab` (`host_tabs.rs`) returns it before anything starts. There it also asks a
manager believed usable the live question Restart asks; share that code.

**Delete** (`prepare_teardown` in `service/teardown.rs`). Today the stale verdict is checked again only when the session
has a recorded scope, and a failed listing is skipped when it has none. Drop the first condition. For a session with no
recorded scope, skip the listing only when the new check gives a definite "no manager" or the platform has no scopes; a
time-out refuses. The existing `TabScopeEnumeration` error reads "no systemd user manager to list units matching …" even
after a time-out, which names the wrong cause and doesn't say that trying again helps, so Delete gets the text under
"Message wording". Sessions with a recorded scope keep refusing in both cases, as R-TMNM3 requires. Correct the comment
there that says a second negative stays final.

**Setup** (`crates/farhelm-helm/src/provisioning/backend.rs`). The refusal for a host whose user manager does not answer
stops telling the user to run the supervisor by hand, since that would no longer start sessions. The messages for an
unsupported architecture, an unusual home directory and a relative configuration path keep that advice. The probe
command does not change: it asks whether the manager answers, and the supervisor's own check stays the authority.

**Opt-out**. `FARHELM_TEST_NO_SCOPES=1`, read once in the `supervisor run` arm of `crates/farhelm/src/main.rs` under
`#[cfg(debug_assertions)]`, beside `FARHELM_AGENT_HOOKS`, and carried in a new required field of `SupervisorStartup`,
the existing route for such overrides. `new_for_startup_claiming` turns it into `ScopeManager::disabled()` and logs a
warning. Never read it in the supervisor crate: its unit tests build supervisors too, and a shell inside a headless GUI
run has the variable set. `scripts/gui-agent.py` sets it in `run_env` on Linux unless the run is a user-session one, and
`bridge_env` already strips the caller's `FARHELM_*` variables, so it can't leak in.

Message wording (final text goes through the user-facing text review):

- create and tab: "This host's systemd user manager isn't working, so nothing was started. Farhelm needs it to run
  sessions on Linux. Check it on the host with `systemctl --user status`, then try again."
- the same after a time-out, with "didn't answer in time" for "isn't working"
- Restart: "... so the session was not restarted, and nothing was stopped. ..."
- a retried create whose first attempt can't be checked: "This host's systemd user manager isn't working, so Farhelm
  can't tell whether the earlier attempt started. Once `systemctl --user status` works there, send the same request
  again."
- Delete, when the check ran out of time: "This host's systemd user manager didn't answer in time, so Farhelm can't
  check for processes this session left running. The session was kept. Try again in a minute." After a definite "no" on
  a session with a recorded scope: "isn't working" for "didn't answer in time", and "Once `systemctl --user status`
  works there, try again." for the last sentence.
- setup: "Farhelm needs a working systemd user manager on a Linux host, and this account's did not answer. Once
  `systemctl --user status` works there, try again."

**Out of scope**: removing the process sweep or its `/proc` reader on Linux (the TODO entry PR 4 leaves), what cleanup
promises on macOS (its own entry), moving running unscoped agents into scopes, a background check of the manager, a
standing host warning, a protocol, database or command line change, and any start-up sweep.

## PRs

1. **`test: let harness supervisors run without systemd scopes`**. The debug-only opt-out, `scripts/gui-agent.py`
   setting it, and their tests: `scripts/test-gui-agent.py` (with its entry in `.agents/validation.md`) for the variable
   in ordinary, staged and user-session runs, and a supervisor test for the effect, which sets the field and no
   environment variable. Update `docs/gui-agent.md` and the `start_mutter` docstring. Spec: the new opt-out rule and
   R-ZF3K2. Nothing changes yet for a supervisor without the variable.
2. **`fix: check systemd again before Delete skips a tab's scope`**. The platform split in `ScopeManager`, repeatable
   re-probing for teardown, and Delete's listing. The two Delete messages. Spec: R-YR8KD, R-QTPAC, R-EJ80N's Delete
   part, and R-TMNM3's gap with R-A2RY0's exception. Tests with fakes: the entry's exact case (agent unscoped, tab scope
   listed only by the manager, first check failed) ends the tab's scope; the same with a time-out refuses and keeps the
   session; a definite "no" twice goes on with the sweep; a recorded scope refuses in both cases; an unscoped session
   whose manager was found usable and then fails its listing refuses and keeps the session; the time-out refusal says
   the manager didn't answer and never that there is none; a new time-out within the minute restarts the wait, and a
   definite "no" ends it; a scopeless platform never probes. Replace
   `a_still_negative_reprobe_is_final_for_this_process` and `a_timed_out_reprobe_still_spends_the_negative_reprobe`,
   which pin the behavior being removed. Rename and re-document `a_negative_verdict_reprobes_once_and_can_become_usable`
   and `a_definite_negative_after_a_timeout_keeps_the_negative_rules`, whose names and docs state the old "once" rule.
   Update R-YR8KD's `enforced_by` for all of them. Fragment `kind: fixed`.
3. **`feat: refuse Restart before the stop without systemd`**. `require()` and the Restart preflight for both agent
   kinds. It comes before PR 4 so that no revision stops an agent and then refuses to start it. Spec: the new product
   rule, limited to Restart, and its ID in `crates/farhelm/CONTRACT.md`'s `implements_rules` beside R-RXATZ, since PR
   1's switch there can break it; R-EJ80N's Restart part, with the Restart-within-the-minute test in its `enforced_by`;
   and R-8K281. The docs of `ErrorKind::Unavailable` (`crates/farhelm-proto/src/lib.rs`) and `supervisor_reply_status`
   (`crates/farhelm-helm/src/lib.rs`) list what can cause that kind; add Restart here and create and tab open in PR 4,
   by name, since Delete's refusal and an unresolved retry keep other kinds. The doc comment on `http_error` in the same
   helm file gives a full management table as the only cause; make it "a REST call meets `Unavailable` when a supervisor
   refuses a request before doing anything (see [`supervisor_reply_status`])". Tests for a terminal and a directly
   integrated agent: refused with the agent, terminal and tabs untouched when the manager is missing, silent, or usable
   at first and dead now, and when the session's ID cannot name a unit; works on the next try after recovery, inside the
   minute too; an unscoped session from an earlier release restarts into a scope; a scopeless platform restarts as
   before. The fake manager's `exists` never fails today, so it needs a setting for "dead now", and Restart tests that
   count `fake_vanishing` answers must allow for one more question. Fragment `kind: none`, pointing at PR 4's.
4. **`feat!: require a systemd user manager to start Linux sessions`**. Create and tab refusal, the retried create's
   question, the end of both unscoped fallbacks, and the setup message, since from this PR on a supervisor started by
   hand no longer helps on a host without a user manager. Spec: the new product rule widened to creates and tabs,
   R-FNKWQ, R-5TGQN, the process-cleanup, terminal-tabs, sweep and host-launch edits below, R-8K281's create part, and
   history entries. Correct the comment on `farhelm supervisor run` in `crates/farhelm/src/main.rs` that cites R-FNKWQ
   as the way to try Farhelm on any host. Tests: a create is refused with no row, reservation, checkout or process, and
   the same key works after recovery; a shell or command launch is refused the same way as an agent; a replay still
   answers; a fresh create on a sealed supervisor still says it is sealed; a Replace leaves the original alone; a tab is
   refused with nothing started, also when the manager was usable at first and is dead now; a create and a tab whose ID
   cannot name a unit are refused; a create and a tab open that overlap share one probe; a pending create whose scope
   cannot be asked about is replayed when its terminal host or its sentinel is found, for a terminal agent and a
   directly integrated one, and is otherwise neither replayed nor relaunched, says so in the words above, and is settled
   by a retry right after recovery; a scopeless platform launches unscoped.
   `reach_output_parser_covers_platform_and_tool_boundaries` checks that only setup's missing-manager message lost its
   advice to run the supervisor by hand. Reword `a_timed_out_probe_is_retried_after_the_interval_not_cached` as a
   teardown test, since launches no longer wait.

   Test harnesses, all in `crates/farhelm/tests/e2e`: the default entry points in `harness.rs` (`harness`,
   `harness_with_timeouts`, `supervisor_on`) use `scopeless_seams`, and the real supervisor processes tests start
   (`spawn_supervisor_process`, `HostStack::start` in `host_processes.rs`, `stop_attached_supervisor` in
   `supervisor_stop.rs`) get PR 1's opt-out unless the test is about scopes. Their docs, which say they start the
   supervisor exactly as shipped, change with them. Tests about scopes keep the probed manager (`probed_scope_manager`,
   `scope_gated_harness`). Keep at least one named end-to-end test each for create, Restart, tab and Delete on the real
   manager, one of them through a real supervisor process, so the shipping path stays covered. The skip message in
   `harness.rs` stops saying the fallback runs instead. Check `docs/harness-drift-tests.md` and the capture supervisor
   in `real_agent_capture/drift/base.rs` for the same assumption. Correct `.agents/tensorlake.md` ("without a user
   manager it runs them unscoped") and `review_feedback_queue/FILTER.md`, "A hung systemd user manager", which should
   list refused launches and Restarts among the consequences that stay on the host. Fragment `kind: breaking`.

   Add a note in `website/docs-notes.d/`: the "What happens on Stop" section of the agent wrappers page still describes
   Linux hosts without a user manager. Replace the TODO entry with this one:

   > - **Decide what the process sweep still has to do on Linux.** Every new launch, Restart and terminal tab on Linux
   >   runs in its own systemd scope. The walk down from the process numbers of a session's terminals has one job left
   >   there: sessions and tabs an earlier release started without a scope, until they are restarted or closed. Decide
   >   when it can go, which would also remove on Linux the short process-number reuse race R-AZJV7 accepts for now.
   >   Decide too whether the environment-marker sweep stays as a backstop for a process that left the scope but kept
   >   the session marker (an agent running `systemd-run --user --scope`, say). R-YQ043 already accepts that such a
   >   process can survive when the scope is confirmed gone, so the sweep is no dependable backstop today. Settle it
   >   together with what process cleanup promises on macOS. From plan `require-systemd-linux`.

## Validation

- In-crate tests with fakes are the main evidence for every refusal, since no shared machine should have its real user
  manager stopped.
- The supervisor crate's tests and the end-to-end suites for creates, Restarts, tabs, session lifecycle and marker model
  must run on Linux **with** a user manager, so that the named real-manager tests run. One of those failing because the
  shared manager went silent for 15 seconds is an environment event under `AGENTS.md`, "Sharing the machine with other
  agents".
- Scope-gated tests that print `SKIPPED` are not evidence.
- PR 1: one headless GUI run through `scripts/gui-agent.py` and the GUI smoke test on Linux; one user-session run if the
  machine has a user manager. Repeat the headless run after PR 4, which is where the variable starts to matter.
- That the opt-out is absent from an optimized build: a test compiled under `not(debug_assertions)`, or building the
  binary with the `dist` profile and searching it for the variable's name.
- macOS: the supervisor's tests on a Mac and one launch, Restart and tab there. If the session has no Mac, the
  scopeless-platform tests stand in and the report says so. Do not claim macOS was checked.
- A first launch in a new Podman container needs rootless Podman, and one in a new Tensorlake sandbox needs an account
  and costs money. Run the Podman one if the machine has it. Leave Tensorlake to the maintainer and say so.
- The setup message against a real host without a user manager needs a container set up that way. The parser test is
  enough if none is at hand.

## How to run this plan

This section is addressed to the session executing the plan. `plans/.agents/executing.md`, "Executing one plan", governs
claiming, pushing, blocking, delivering and closing; where it and this section differ, it wins.

**Checkout.** The goal runs inside a checkout of `scode/farhelm`: the nearest Git worktree or jj workspace containing
the session's working directory, with a remote that points at that GitHub repository. Confirm that first. If it is not
one, stop before anything else, write nothing, and say that the goal must be started from a checkout of the project.
Every repository path here is relative to that checkout's root.

**Working log and resuming.** The working log is `log.md` in the plan's record, `plan/require-systemd-linux`. After
claiming the plan, `cargo xtask records path plan/require-systemd-linux` prints the record's directory
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that log's
path. If the log exists, read it all, check it against the open PRs and the version-control state, and carry on from
there. If it does not, this is a fresh start. Record progress as it happens, and log every consequential design choice
as a `DECISION` entry with the alternatives considered.

**Execution mode.** No-workhorse. No unit of this work goes to a weaker model or a lower effort than the executing
session's own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active, this plan is the maintainer's instruction to stop it for this run. Sub-agents at the session's own model and
effort are fine where they finish the work sooner without costing quality, in separate worktrees or jj workspaces if
they could conflict; the executing session merges their results and owns the stack and every PR. Exempt from the rule
about models are the review gate below and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", lists, the
spec-compliance review and the user-facing text review among them. A sub-agent whose model the harness cannot launch
natively goes through `scode-harness-shellout`.

**Resource watchdog.** Before the first delegation or build, start the `scripts/watchdog` script from the
`scode-build-goal` skill's own directory (path with symlinks resolved), and keep it running until the plan closes. Its
status file is `farhelm-plan-require-systemd-linux-watchdog.json` in the parent directory of the executing checkout.
Resolve all paths to absolute ones when starting it.

- Run `watchdog sample --status <file>` with `--path` for the checkout, the home directory, `/tmp`, the status file's
  directory, the session's scratch directory, and any worktree or build directory on another filesystem. Keep the
  default 60-second interval and alert levels.
- In Claude Code, run `watchdog observe --status <file>` under the Monitor tool first, then the sampler under a second
  Monitor, both at the maximum timeout, and re-arm both together when either expires. In Codex, run
  `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, and arm a fresh observer after each event. Then run
  `watchdog check --status <file>`.
- First prove the mechanism in each session on throwaway status files with `--interval 5`: `--synthetic-alert` must
  deliver an `ALERT`, a killed sampler must be reported as an exit, and `--stall-after 2` must produce `STALE`. If the
  harness has neither mechanism or it fails this test, log that, run the sampler as a plain background process, and rely
  on `check`. Never poll the status file on a timer. Without `deno` there is no watchdog, and launches wait until it is
  installed.
- Run `check` before every new workload and at natural boundaries. On a shortage, launch nothing new, remove worktrees
  and build output this run owns, stop the delegate most likely responsible, and resume only when `check` passes. On a
  monitoring failure, pause launches until monitoring is restored; stop a hung sampler before starting another.
- Record the monitor handles and paths in the log. A resumed session stops an earlier session's monitors (through the
  logged handles, or the `pid` in a status file whose heartbeat is fresh) before starting its own.

**Stack and PRs.** Build a linear stack of small, reviewable draft PRs with the `jjstack` skill, on `main@origin` or on
this plan's own open PRs when resuming, never on another plan's PRs. Bookmarks are
`plan/require-systemd-linux/<nn>-<short-name>`. Do not rebase onto `main@origin` during the run or before delivery. When
a PR needs correcting, restructure it rather than adding a correction on top; that includes this plan's PRs from an
earlier run. Never mark a PR ready and never merge. Never edit `plans/`. Commit messages, PR text, changelog fragments,
documentation passes and validation follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and
validation", and the files they name.

**Review gate for every PR.** Before a PR is finished, have its changes reviewed by one fresh-context agent on Opus at
high effort (`opus`, `high`). This model and effort are the maintainer's explicit demand. The reviewer starts with none
of the executing session's conversation. Give it the checkout root, the PR's commit range, this plan file, a findings
file in the scratch directory, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> plan's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, each with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no
> version-control state.

When a PR changes tests or fixtures, also give it the full text of `.agents/test-authoring.md`. Resolve the findings
before moving on, and before launching a spec-compliance review of the same PR.

**Scope reassessment.** Before building anything that departs substantially from the implementation outline (a new
subsystem, persistent state, compatibility layer or protocol, a second mechanism for a job an existing one does, or a
generalization the outline does not plan), and before a third round of fixes to the same component, get a fresh-context
review at the session's own model and effort. Give it the request, the decisions, the outline, the current diff, what
would change and why, the simpler alternative ruled out, a findings file, and this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or version-control state.

**Unattended fallback.** Nobody is watching this run. Never ask the maintainer anything in conversation: no question
tool, no optional question, no offer of more work, no turn that ends waiting for a confirmation. Every fork goes one of
two ways:

- A routine choice within the agreed scope is decided, logged as a `DECISION`, and built. That includes dropping
  planner-invented machinery when the requested behavior and the rules still hold.
- A material expansion of scope, a weakened guarantee, a required behavior left out, or a rule change that needs the
  maintainer and that `## Spec compliance` or a `## Decisions` entry does not approve is a block
  (`plans/.agents/executing.md`, "Executing one plan", step 10). Finish the independent work first. A review finding or
  a logged decision never authorizes one of these.

Things the maintainer should know and possible follow-ups go into the report as statements.

**Done.** The goal is achieved when every PR listed above exists as an open draft and has passed its review gate, the
stack together meets the acceptance criteria, the last code PR removes this plan's TODO entry, and the latest
`## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12), not part of the goal.

## Spec compliance

### Must honor

- R-YQ043, R-V41AF, R-JYC0E: when a confirmed scope replaces the sweep, and when the sweep stays, does not change.
- R-HBEHS, R-GVF5A: a session or tab without a scope, or whose record can't be read, keeps the sweep. Upgraded sessions
  rely on this.
- R-8QR2Y, R-00GZB, R-Q7DTB: how scopes are proven, killed and named (R-8QR2Y's wording is edited).
- R-EWWP0, R-KQHJK, R-SB991, R-MP3CE: the unscoped limits and sweeps that macOS and older sessions keep.
- R-RZ3CE, R-BB0YW, R-2AHS7, R-8J5JV, R-VE4WN: Restart's order of consent, settle, second consent, stop.
- R-9BG71, R-SBZ3E, R-MSEN9: the preflight loosens no consent guard, and a refused Restart leaves the agent and tabs
  alone.
- R-CBH9A, R-Y0HXW: tabs survive a refused Restart; an unconfirmed create is settled by Delete, not Stop.
- R-5ET5A, R-FZD2N: Replace and Replace with create first, so a refused create leaves the original.
- R-T6ZVQ, R-QE606, R-7WKAX: a refusal before allocation leaves nothing; a retried create keeps its key and allocation.
- R-1ZYR9, R-12PKE: a refused launch gives the draft back with the reason.
- R-6BR2C, R-1ZSRD, R-7SH56, R-XNR62: a retired containerized session is only deleted, with its container's absence
  still confirmed, and after a container comes back nothing restarts by itself.
- R-KX4TH, R-X6VMT: which dead tabs are reported, and which just close.
- R-4V8Y6, R-PHV9M: Add host adopts a supervisor that already answers, whatever the state of the user manager.
- R-19H3A: Restart with validates before stopping anything.
- R-WN0VK, R-0GZCQ, R-EF0DR: a failed precondition leaves no session, says what is wrong, and an unsupported
  configuration is refused clearly.
- R-KY294: a replay still answers. The sealed refusal comes first.
- R-QM9QE, R-Y7VXX, R-W9PAV, R-BV9CM, R-BWNEN: tab opens that fail leave nothing; close, retries and tags are unchanged.
- R-5519D, R-H7DBX, R-W79B6: updating interrupts and loses no session.
- R-SCDAF: agent and terminal hosts still have no scope of their own.
- R-7W50T, R-NC17F: a wrapper that fails inside the terminal is still reported as such.
- R-EMX7P, R-N7GHQ: a launch may wait up to 15 seconds for a check. Creates queue behind each other, so on a silent host
  each runs its own check. No new locking, and terminals, status and lists don't wait on it.
- R-RQ73C, R-DS5H8, R-QXVS1: what happens to a new environment whose first launch fails.
- R-8A4M7, R-3DFEJ, R-XSY62: containers and sandboxes already require systemd.
- R-WSXKJ, R-HNJRC, R-AV7W7: setup's targets don't change. Hand-run supervisors stay best effort.
- R-7NVTN, R-9A5TQ, R-TTSY5: no new start-up sweep or durable cleanup.
- R-R73TB: `Unavailable` means a retry is free, and is not translated by default between levels.
- R-AZJV7: stays as written. The retained TODO entry is the question it points at.
- R-12NBF, R-0WZT4: the pattern for test-only code that never ships.
- R-A4QZ1, R-B6ZV0: what Stop and Delete may end does not widen.
- R-RAZTM, R-ZEPEX, R-9XRNS, R-Q8H6E: a retry that can't be judged settles nothing, and keyed retries keep their rules.
- R-S1AE1, R-ZKWC6, R-19PR4: container leftovers, Replace in a container, and the 20-second answer of its Deletes.
- R-A8JR4, R-K9R36, R-VQZWW: the interrupted card and `farhelm agent restart` show the refusal, and nothing retries it
  automatically.
- R-PR9D0, R-NE49M: only a refusal the supervisor wrote speaks plainly, and Delete refuses only before the seal
  decision.
- R-2CT9W, R-8E43S: the local host's setup message stays "reopen the app".
- R-66XZH, R-57NB0: nothing a running host holds changes meaning.
- R-J8PDG, R-TX2BM, R-7241Y, R-B7SE2: the drift tests and test-state cleanup keep their guarantees.
- R-90Q75, R-7PX5P, R-C9BZJ, R-1F0W7, R-FPGPW, R-3ZX8N, R-158VX, R-RZQAY, R-ZWW0Y, R-XKDVE: creates, retries and
  unwinds.
- R-K3WPG, R-GPRZM, R-WTDKM, R-WJ1HG, R-3QJK3, R-WBJ5C, R-1QVQG, R-NX4XQ, R-T7TZV, R-R9RPJ, R-GHG95, R-361EN: Delete's
  refusals, start-up retries, waits and setup's requirement.
- R-JBGB5, R-1PMHJ, R-HQJ57, R-02JKD, R-3J0VK, R-BQ832, R-VQ08N, R-FVQNC, R-BCP5M, R-RASGT, R-68T8R, R-M92Q2, R-A2BX8,
  R-GF2WF, R-CMWST, R-YFS7C, R-WFG7C, R-EVMXY, R-MBTTZ, R-66SF7, R-S8H3A, R-JT4JY, R-WBB7X, R-MSM0D, R-JEEEJ, R-9DAVH,
  R-K532M, R-DCCV6, R-2N1JJ, R-F64VS, R-4DGJ9, R-PQN2N, R-CZJE4, R-WEVKW, R-AXJCJ, R-Y06B7, R-EET3F, R-C0AHZ, R-KZ016,
  R-F9P84, R-P4JPM, R-KBE93, R-XJFA6, R-CK9VV, R-0WK6P, R-S6GA7, R-MBRDM, R-FG7RX, R-58387, R-VZZNA, R-F4YP1, R-JZ3D1,
  R-X0VQ2, R-20YJ5, R-ZZXEG, R-CH45P, R-SMCM7: found by the planning review to govern code this plan touches. None
  changes.

### Must change

Every edit in this section lands with the code that makes it true. PR 2 adds R-TMNM3's gap (with R-A2RY0's exception).
PR 3 adds the new product rule limited to Restart, and PR 4 widens it to creates and tabs. Each PR adds the history
entry for the rules it edits. The texts below are the final ones. In PR 3 the new product rule's summary reads: "On
Linux, Restart checks for a usable systemd user manager before it stops anything. When the check finds none, Restart is
refused visibly and the agent, its terminal and its tabs keep running; a manager that fails after that check can still
leave the session stopped (detail)." Its detail there has only the sentences about Restart.

**Approved by the maintainer on 2026-12-23.** The summaries of the four rules here, and of R-TMNM3 further down with the
accepted gap in its detail, are approved word for word. The new rule's detail, and what R-5TGQN's detail adds, were
summed up for the maintainer point by point.

_New rule_, `CONTRACT/process-cleanup.md`, first under the scoped-launch heading, PRs 3 and 4. No current rule. Proposed
title: "Linux sessions need a systemd user manager". Proposed summary:

> On Linux, every session launch, Restart and terminal tab runs in its own systemd scope, with no fallback. When
> Farhelm's check finds no usable user manager, the action is refused visibly, with nothing started and nothing stopped;
> a manager that fails after that check can still leave a session stopped or showing the error, or a new tab closing by
> itself (detail).

Its `enforced_by`: PR 3's Restart refusal test, PR 4's create and tab refusal tests, and `review`.

Proposed detail:

> A Linux host whose systemd user manager is missing, hung or broken is a broken host, like one with a full disk. A
> failed check of the manager is never final: the next launch, Restart or tab open checks again. Restart checks before
> it stops the running agent, and a tab open before it starts anything, even when an earlier check found the manager
> usable. A manager that fails between that check and the new launch can still leave the session stopped, with the
> failure shown, or a new tab closing by itself. A new session does not check a manager found usable earlier: one that
> has failed since is noticed only when the scope cannot be made, so the session can be left showing that error.
> Sessions and tabs that an earlier release started without a scope keep running under the limits of unscoped launches
> until they are restarted or closed. macOS has no scopes and is not affected.

_R-FNKWQ_, `CONTRACT/hosts-supported-setup.md`, PR 4. Current summary:

> The supervisor is a plain command-line process on every platform: `farhelm supervisor run` in a terminal always gives
> a working host, and system integration is layered on top.

Current detail:

> That path always exists, on any platform. System integration (systemd units, launchd jobs, the desktop app's detached
> start) is layered on top of it, not baked in.

Proposed summary:

> The supervisor is a plain command-line process on every platform: `farhelm supervisor run` in a terminal gives a
> working host, on Linux as long as the account's systemd user manager works, and system integration is layered on top.

Proposed detail:

> That path always exists, on any platform. System integration (systemd units, launchd jobs, the desktop app's detached
> start) is layered on top of it, not baked in. On Linux, starting sessions also needs a usable systemd user manager for
> the account, however the supervisor itself was started.

The "Why" stays. The supervisor code can now make this rule false, so R-FNKWQ joins `implements_rules` in the manifests
of `service/sweep/CONTRACT.md` (`["R-RSKP3","R-ZKTPS","R-FNKWQ"]`) and `service/core/CONTRACT.md` (`["R-FNKWQ"]`).

_R-5TGQN_, same file, PR 4. Current summary:

> A Linux host without a usable systemd user manager, or on an architecture with no payload, falls back to the
> best-effort manual path of running the binary yourself.

Proposed summary:

> A Linux host on an architecture with no payload falls back to the best-effort manual path of running the binary
> yourself. Setup and Update refuse a Linux host without a usable systemd user manager and say what it needs.

Proposed detail:

> The manual path is best effort under R-HNJRC. Discovery still adds a supervisor that already answers on a host without
> a usable user manager; it starts sessions once that manager works (R-FNKWQ).

`enforced_by` gains the parser test, `provisioning.rs::reach_output_parser_covers_platform_and_tool_boundaries`.

_R-EJ80N_, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, PRs 2 and 3. This replaces what the maintainer
confirmed on 2026-09-30, for Restart and for Delete. Current summary:

> After a timed-out scope probe, Stop, Restart, Delete and tab close on a recorded scope refuse until the minute passes;
> periodic dead-tab reaping warns each tick.

Current detail:

> After a scope probe timed out, teardown waits out the one-minute re-probe interval (R-YR8KD): Stop, Restart, Delete
> and tab close on a session or tab whose scope is recorded (a scoped launch row, or a tab whose host's tag records a
> scope) refuse until it has passed, and the periodic reaping of dead tabs warns on each tick for the same reason.
> Teardown does not probe again for each such request. A retry after the minute probes again and succeeds once the
> manager answers.

Proposed summary:

> After a timed-out scope probe, Stop and tab close on a recorded scope, and Delete, refuse until a minute after the
> latest such probe or until another action's check gets an answer; Restart checks again at once; periodic dead-tab
> reaping warns each tick.

Proposed detail:

> After a scope probe timed out, Stop and tab close on a session or tab whose scope is recorded (a scoped launch row, or
> a tab whose host's tag records a scope) wait out the one-minute re-probe interval (R-YR8KD): they refuse until a
> minute after the latest probe that timed out, and the periodic reaping of dead tabs warns on each tick for the same
> reason. Delete does the same, with or without a recorded scope, since it lists the session's scopes from the manager.
> They do not probe again for each such request. A retry after the minute probes again and succeeds once the manager
> answers. Restart is a launch, so it probes again at once, before it stops anything, and any answer it gets ends the
> wait for the others too.

The "Why" stays.

**Follows directly from the decision, R-TMNM3 excepted.**

_`CONTRACT/process-cleanup.md`_, PR 4, apart from what PR 2 adds as said above:

- Heading "Scoped launches (Linux with a usable user manager)" becomes "Scoped launches (Linux)". Heading "Unscoped
  launches (macOS, or Linux with no usable user manager)" becomes "Unscoped launches (macOS, and Linux sessions from
  earlier releases)".
- R-VWAAM. Current: "Unscoped covers macOS and a Linux launch made while no usable systemd user manager answered."
  Proposed: "Unscoped covers macOS and, on Linux, a launch or tab that an earlier release started without a scope." The
  summary and the rest stay.
- R-3MGAF. Title: "A retried create of an unscoped launch". Current detail: "With no cgroup to consult, the retry cannot
  see the first attempt's detached processes." Proposed: the same, then "On Linux this is left only for a create an
  earlier release started without a scope."
- R-MMTRR. Current summary: "The limits of hosts without a usable scope are accepted limits, not defects to engineer
  around." Proposed: "The limits of unscoped launches and tabs are accepted limits, not defects to engineer around."
  Current detail: "The limits of R-VWAAM, R-EWWP0 and R-3MGAF belong to macOS and to Linux without a usable systemd user
  manager." Proposed: "The limits of R-VWAAM, R-EWWP0 and R-3MGAF belong to macOS and to what an earlier release started
  without a scope on Linux."
- R-A2RY0. Current: "Exceptions: the accepted limits of hosts without a usable user manager (R-M2CHK), and coinciding
  rare faults and exactly timed crashes (R-XJFA6, in the durability part)." Proposed: "Exceptions: the accepted limits
  of unscoped launches and tabs (R-M2CHK), the accepted gap in R-TMNM3, and ..." with the rest as it is. The words about
  that gap come in PR 2. Its summary, as plan `failed-create-keeps-session` left it, stays.
- R-TMNM3. Current summary: "Cleanup counts as confirmed only under every mechanism used: a scoped launch or tab needs
  its scope confirmed gone even if the sweep found nothing, and an unexaminable process counts as unconfirmed." Proposed
  summary (PR 2; approved): "Cleanup counts as confirmed only under every mechanism used: a scoped launch or tab needs
  its scope confirmed gone even if the sweep found nothing (accepted gap in detail: some sessions from earlier
  releases), and an unexaminable process counts as unconfirmed." Current detail: "where no user manager exists, the
  sweep is the whole mechanism." Proposed: "for a launch or tab without a scope, the sweep is the whole mechanism." The
  detail also gains (approved): "Accepted gap: when neither the session's launch nor any tab Delete still finds has a
  recorded scope, and a check made for this Delete finds definitely no user manager, Delete goes ahead with the sweep
  alone. A scope left by an earlier launch of the session, or by a tab whose host no longer says it had one, is then not
  looked for. Only a session an earlier release started without a scope can be in this state."
- R-M2CHK. Current summary: "Processes Farhelm has no way to identify on hosts without a usable user manager do not make
  an operation fail." Proposed: "Processes Farhelm has no way to identify from an unscoped launch or tab do not make an
  operation fail."
- R-XEDC6. Current: "within this part's cleanup limits, including those of hosts without a usable systemd user manager."
  Proposed: "within this part's cleanup limits, including those of unscoped launches and tabs."

_`CONTRACT/terminal-tabs.md`_, PR 4:

- R-SQN98. Current summary: "Beyond R-MP3CE and R-YQ043, tab close follows the cleanup policy: systemd scopes on Linux
  with a usable user manager; without one, and for programs that ignore SIGHUP, cheap sanity checks only." Proposed:
  "Beyond R-MP3CE and R-YQ043, tab close follows the cleanup policy: systemd scopes on Linux; for tabs without a scope,
  and for programs that ignore SIGHUP, cheap sanity checks only." Current detail: "On Linux with a usable systemd user
  manager, Farhelm relies on systemd scopes to end a session's and a tab's processes; without one, and for programs that
  ignore SIGHUP when their terminal host is killed, Farhelm applies cheap sanity checks only and adds no significant
  complexity." Proposed: "On Linux, Farhelm relies on systemd scopes to end a session's and a tab's processes; without a
  scope (macOS, and tabs an earlier release opened without one), and for programs that ignore SIGHUP when their terminal
  host is killed, Farhelm applies cheap sanity checks only and adds no significant complexity."
- R-1S92G residuals. Current: "on hosts without a usable systemd user manager, R-VWAAM and R-EWWP0; and for an unscoped
  tab, a detached tab-started process whose environment is unreadable escapes the sweep." Proposed: "for an unscoped
  tab, R-VWAAM and R-EWWP0, so a detached tab-started process whose environment is unreadable escapes the sweep."

_`crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`_:

- R-V4D35, PR 4, its reason only. Current: "Why: the agent and a later tab can see different verdicts about the user
  manager." Proposed: "Why: a session an earlier release started without a scope can have a tab with one, and the
  reverse."

- R-8QR2Y, PR 4. Current summary: "On Linux each launch runs in its own generation-named systemd scope when a functional
  user manager is proven by a real transient-scope probe via absolute paths." Proposed: "On Linux each launch runs in
  its own generation-named systemd scope, once a real transient-scope probe via absolute paths has proven the user
  manager; without that proof it is refused." Current detail: "Where such a manager exists, each launch is wrapped in
  its own generation-named scope." Proposed: "Each launch is wrapped in its own generation-named scope."
- R-YR8KD, PR 2, finished in PRs 3 and 4. Current summary: "The manager probe is cached, except a timed-out probe (15 s
  overall, 5 s per query) is no answer and a definite negative gets one re-probe for teardown with scope evidence."
  Current detail:

  > The user manager is probed once and the answer cached, with two exceptions. A probe that runs out of time (15
  > seconds overall, 5 per query) is not an answer: that launch runs without its own scope, and the first launch or
  > teardown at least a minute later probes again (teardown meanwhile follows R-EJ80N). A definite negative stays
  > cached, except that teardown with evidence of a scope gets one re-probe: a unit its durable row says was scoped, or
  > a tab whose host's tag records that it was opened in a scope.

  Proposed summary: "A usable manager is cached; a negative or timed-out probe (15 s overall, 5 s per query) never is
  for a launch, Restart or tab open, which probes again; teardown follows R-EJ80N after a time-out." Proposed detail: "A
  usable answer is cached for the supervisor's life. After any other answer, every launch, Restart and tab open probes
  again, sharing a probe already running. Teardown probes again after a definite negative when it holds evidence of a
  scope, and always for Delete, and waits a minute after a time-out (R-EJ80N). Restart and a tab open also ask a manager
  believed usable one question before they stop or start anything, since the cached answer outlives the manager." The
  tab half of that sentence comes in PR 4. The "Why" stays.
- R-QTPAC, PR 2. Current: "A manager enumeration failure is distinct from having no usable manager; it can refuse Delete
  before the portable sweep." Proposed: "A listing that fails refuses Delete before the portable sweep, including when
  the manager was found usable earlier and has died since, because a usable answer is never checked again. A definite
  "no usable manager" from a check made for this Delete refuses it only for a session with a recorded scope; without one
  the sweep is what is left." `enforced_by` gains PR 2's Delete tests, as do R-EJ80N's and R-TMNM3's.

_R-8K281_, `crates/SHARED/agent-relay.md`, PRs 3 and 4, detail only. Added in PR 3 before "For a mutating verb, a
connection lost": "A target host's supervisor also answers with it when it refuses before doing anything because every
management slot is taken or, for a Restart, because a Linux host's systemd user manager is not usable. The helm passes
that on." PR 4 changes "for a Restart" to "for a Restart or a new create".

_New rule_, `crates/farhelm/CONTRACT.md`, "Commands", PR 1. No current rule. Proposed title: "The scope opt-out never
ships". Proposed summary: "`farhelm supervisor run` can be told to run Linux sessions without systemd scopes only in a
build with debug assertions; release, `dist` and devbuild binaries do not contain the switch." Proposed detail: "It
exists for test harnesses whose supervisor cannot reach a user manager, such as the headless GUI runs on a private
session bus. A supervisor using it behaves as on a platform without scopes and says so in its log." `enforced_by`: PR
1's supervisor test, the `not(debug_assertions)` test if one is built, and `review`.

R-HBEHS stays true as written.

_R-KM6WZ_, `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, PR 4. In summary and detail, "in the
tab's own scope when there is a user manager" and "in the tab's own systemd scope when there is a user manager" become
"in the tab's own scope on Linux" and "in the tab's own systemd scope on Linux".

_R-FHJE0_, `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, PR 4. Current summary: "A retried
create whose row shows no launch checks, in order, the published entry, the launch record, the recorded first stage,
then the recorded socket (steps in detail)." Proposed: "A retried create whose row shows no launch checks, in order, the
published entry, the launch record, the recorded first stage, then the recorded socket; on Linux it asks about the
launch's scope first, and while the user manager cannot be asked, finding nothing leaves the retry unresolved (steps in
detail)." The numbered steps stay. The detail gains: "On Linux the launch's scope is asked about before these steps: one
that exists is the launch. While the user manager cannot be asked, these steps can still find the launch, but finding
nothing leaves the retry unresolved." `enforced_by` gains the new test.

_R-ZF3K2_, `scripts/INTERNALS.md`, PR 1. Current summary: "The README and docs media stacks run the bare
`farhelm supervisor run`, so they test what ships." Proposed: "The README and docs media stacks run the bare
`farhelm supervisor run`, so they test what ships, except that headless Linux runs turn systemd scopes off." The detail
gains: "A headless Linux run has a private session bus with no user manager, so it uses the scope opt-out," followed by
the new opt-out rule's ID.

_History_: a dated entry in `spec-lore/HISTORY.md` for the new rule and every changed product rule, and one in the sweep
module's `HISTORY.md` for R-EJ80N, R-YR8KD and R-QTPAC, and one in `spec-lore/crates/farhelm/HISTORY.md` for the opt-out
rule, naming the TODO decision of 2026-10-02 and the maintainer's answers of 2026-12-23 on Delete, Restart and the
product rules. R-3MGAF, R-MMTRR, R-A2RY0, R-TMNM3, R-M2CHK, R-XEDC6, R-EJ80N and R-YR8KD carry earlier confirmations, so
each entry says what this decision replaces.

### Concern answers

- R-3BX7G (supervisor wire): yes, narrowly. No message, field or kind is added, but a supervisor sends an existing error
  kind in new cases. Older helms show its text, so nothing breaks. Opened the `farhelm-proto` CONTRACT's rule index and
  `crates/SHARED/agent-relay.md` (R-8K281).
- R-6D400 (terminal and agent host wire): no. A tab host's tag keeps its scope field and meaning. Read
  `crates/terminal-host/SPEC.md` whole.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. Rows and tags keep their scope fields. New Linux rows always record a scope, and older
  ones still mean what they meant. Opened `CONTRACT/durability-and-upgrades.md`.
- R-QMPWJ (running sessions): yes. A session an older Farhelm started without a scope must stay attachable, stoppable
  and deletable, and restart into a scope. The sweep and its unscoped paths stay for them. Opened the running-sessions
  shared contract, the terminal host's SPEC, the agent host's CONTRACT summary and
  `CONTRACT/durability-and-upgrades.md`.
- R-C5698 (installer and updater layout): no. No unit, path or payload changes.
- Does it change what an older or newer component sees? No format changes. No snapshot fixture changes.
- Does it change what survives a restart, or what a running session needs after an update? Running sessions need nothing
  new. A Restart after the update needs the user manager. A create that was interrupted by the update and whose first
  attempt can't be checked stays pending until the manager answers. Same contracts as R-QMPWJ.
- Does it change the installer's layout, the Mac bundle or the release site? No.
- Does it change the CLI agents are taught, or what an agent sees? No command or flag. An agent that asks for a session
  on a broken host gets the refusal. Terminal contents don't change.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? No. The opt-out only
  weakens cleanup, and only in debug builds.
- Does it add a per-harness or per-provider branch? No. The one new branch is by operating system, inside the scope
  manager.

### During execution

The spec-compliance review runs on every qualifying PR and on the whole stack before delivery
(`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11), and `.agents/spec-compliance-review.md`,
"Repeating a review", decides when it is repeated. Each edit under "Must change" is made in the PR named there. A rule
change this section does not list is a block if it needs the maintainer.

## Release note

On Linux hosts, starting or restarting a session and opening a terminal tab now require a working systemd user manager.
Without one they are refused with the reason, and sessions already running keep running.
