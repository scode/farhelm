# The Mac app starts, and says why when it cannot

The Farhelm app opens in cases where it now refuses to, and when it cannot open or has to close, its message says what
happened and what to do. Sessions on a Mac also get a UTF-8 language setting, and stopping a session on a Mac no longer
takes down the supervisor that manages it.

## Goal

- When the app refuses to open because the supervisor in its folder speaks another protocol and has no record of being
  the app's own, the message no longer claims that the user started that supervisor. It says that Farhelm may have
  started it itself, and how to end it either way, including restarting the computer.
- When the part of Farhelm inside the app stops while the app runs, the alert says that Farhelm stopped unexpectedly,
  that sessions keep running, and to open it again. It no longer says that Farhelm cannot start.
- While the app waits for the supervisor it just started, one failed or slow check does not end the launch. The app
  keeps checking until the wait is over, and then reports the last error.
- When the supervisor it just started exits, the app's message gives the reason the supervisor wrote, and names the log
  file.
- When another Farhelm manages this computer, the app opens and Hosts shows this computer with Take over.
- When the app is started from inside a session and starts the supervisor, that supervisor carries none of the variables
  that identify the session: its markers, token and socket, and those of the agent reporters. On a Mac, stopping or
  deleting the session then leaves the supervisor that manages it running, also while the app is still open. On Linux
  the supervisor still ends with the session.
- The Open-Source Notices window and `farhelm-desktop --licenses` show the MIT notices of the OpenCode, OMP and Muse
  marks.
- On a Mac, a session whose environment names no language gets a UTF-8 one, and the user's startup files can still
  choose another.

## Outcomes

- `unrecorded-supervisor-blocks-updated-app.md`, `fix code`, PR 1. Smallest option: reword the refusal so that it says
  Farhelm may have started the process itself, and how to end it (for example by restarting the computer). Larger
  option: write a record of intent before starting the service. About 30 lines, tests included. This plan takes the
  smallest option.
- `helm-crash-alert-says-cannot-start.md`, `fix code`, PR 1. Give this case its own title and text, for example that
  Farhelm stopped unexpectedly, that sessions are still running, and to open it again. About 30 lines, tests included.
- `startup-refuses-supervisor-still-sweeping.md`, `fix code`, PR 2. Keep polling after a probe error until the overall
  deadline, bound each probe by the time left, and report the last error when the wait runs out. Test it with a probe
  that fails first. About 45 lines, tests included.
- `supervisor-exit-reason-only-in-log.md`, `fix code`, PR 3. Either name the log file in the message, or also include
  the last error line this start wrote, shortened and cleaned for display. About 50 lines, tests included. This plan
  does both.
- `owned-elsewhere-blocks-desktop-startup.md`, `fix code`, PR 4. Count "managed by another Farhelm" on this computer as
  ready to open, so the window shows the row with Take over. Add a startup test for that state. About 50 lines, tests
  included. The entry asks for it to be fixed together with the matching refusal at import, which the plan
  `config-transfer-is-safe` holds (see Dependencies). **Size gate: if the diff goes over about 100 lines (code, tests
  and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings
  the item back to the maintainer.**
- `app-started-in-session-dies-with-it.md`, `fix spec+code`, PR 5. Remove the session's marker, token and socket
  variables when the app starts its background service, as the other two start routes do, with a test of the composed
  environment. Name the app's route in R-FF6BP. About 30 lines, tests included. The rule states the behavior.
- `harness-marks-ship-without-licenses.md`, `fix code`, PR 6. Add the marks' MIT notices to the text of the notices
  window, with a test that they are there and a step in the marks guide. Optionally widen R-973H7 to artwork. About 90
  lines, tests included.
- `mac-sessions-lack-utf-locale.md`, `fix spec+code`, PR 7. On a Mac, give sessions a UTF-8 default when none of the
  language variables is set, before the user's startup files run so that those still win. Test the composed environment.
  Check first on a Mac. About 45 lines, tests included. The rule (R-C1KZ2) states the behavior.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer (2026-12-24):

- Every outcome above, with its type and completion criteria.
- For `app-started-in-session-dies-with-it.md`: close all remaining gaps where something of yours is lost, exposed, left
  running or left billing.
- For `supervisor-exit-reason-only-in-log.md`: "The only reason not to fix any such things would be a rarity/consequence
  versus extreme complexity tradeoff."
- `service-spares-itself`, answered on 2026-12-24. Question: on a Mac, should stopping a session leave the supervisor
  running when the Farhelm app that started it was opened from that same session and is still open? Choice: "Yes, leave
  the supervisor running", on the understanding that this is about the Farhelm app started from inside a Farhelm
  session, which it is. The same holds for restarting or deleting the session and for closing one of its tabs. The
  question also stated two limits, which stay: on Linux the supervisor still ends with the session, except for sessions
  an earlier release started without a systemd scope, where it is spared too; and the supervisor of a test copy of the
  app, started from inside a session in its own folder, outlives the session once that copy is closed.

By the planner:

- The refusal for an unrecorded supervisor is reworded and no record of intent is written. The gap is a crash in the
  instant between starting the supervisor and writing its record. A second record would need its own rules for being
  stale, and the outcome offers the rewording as sufficient.
- That message mentions that restarting the computer also ends the programs running in sessions. The restart is the
  remedy for people who never started a supervisor by hand, and they should know its cost.
- The alert for a stopped helm keeps the technical reason after the plain words. It is the only place a person without a
  terminal sees it.
- The exit message quotes the reason and does not only name the log, which the outcome would accept. Someone who opened
  the app from Finder has no terminal and would have to find a file in a hidden folder. If the PR grows well past its
  estimate, quoting is the part to drop.
- The exit message quotes only what follows the last `Error: ` this start wrote. `farhelm supervisor run` prints its
  final error that way, while the log lines before it carry terminal color codes and progress. Without such a line the
  message only names the log.
- Opening while another Farhelm manages the computer applies also when this launch started the supervisor. The state
  means the same in both cases, and Take over is the remedy in both.
- Removing the variables is not enough while the app is still open. Stop also follows parent and child processes, and
  the supervisor is the app's child until the app exits. The smallest repair is that a supervisor never counts itself,
  see PR 5. A general list of protected processes is not built.
- The app itself keeps the session's variables, so it still ends with the session it was started from. The outcome asks
  only for the supervisor.
- `LANG=en_US.UTF-8` is the default, not `LC_CTYPE` or `LC_ALL`. Those two win over a `LANG` that a startup file sets,
  and the outcome wants the user's files to win. The region set in System Settings is not read, because that needs a new
  lookup for a value only programs without any language setting would use.
- R-973H7 is not widened to artwork. The outcome leaves it open, the notices can be shown without it, and it is a
  repository-wide principle.
- The window gains the notices of the OpenCode, OMP and Muse marks, the three the outcome's assessment names: they were
  copied from files under the MIT License. The Pi mark comes from a press kit that offers it for reuse, and Goose's is
  under Apache 2.0.
- The MIT text of those three marks moves into one file the app embeds, and `THIRD_PARTY_NOTICES.md` points to it, as it
  already does for the fonts and the xterm.js ports. So no notice exists twice. Embedding `THIRD_PARTY_NOTICES.md`
  itself was considered: it holds text for maintainers, such as where fonts were unpacked from, that does not belong in
  the window.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-FF6BP, New
  rule, R-TC54G, R-NHE74, R-6EZDQ.

## Implementation outline

No step touches a Farhelm installed on the machine that runs this plan. All checks use the tests' own state directories,
and the Mac check in PR 7 uses a throwaway job.

### PR 1: say what happened

`crates/farhelm-desktop/src/lib.rs`.

- `local_supervisor_refusal`, `VersionSkew`, not spawned by this launch: replace the sentence that starts "Stop the
  supervisor you started for" with text to this effect: "Farhelm may have started it itself, or it may be one you
  started for {dir} (for example a `farhelm supervisor run` still running in a terminal). If you started it, stop it.
  Otherwise restart this computer, which also ends the programs running in your sessions. Then start Farhelm again." The
  mismatch before it and the escaping of the peer's build (R-BN9KY) stay. The `spawned` branch is unchanged.
- `native_refusal_commands` and `refuse_and_exit` take the alert title. Every existing caller passes "farhelm-desktop
  cannot start". The monitor thread in `DesktopBootstrap::start` passes "Farhelm stopped unexpectedly" and a message
  from a small pure function: "farhelm-desktop: Farhelm stopped unexpectedly. Your sessions keep running. Open Farhelm
  again to continue." followed by the existing detail ("embedded helm stopped: ...", and so on). The prefix is new here;
  the other refusals already have it (R-8A7GJ).
- The words must also be true when the helm ends after it became ready and before a window exists, which this thread
  covers too.
- Not built: a record of intent, a restart of the helm inside the app (R-CK10S rules it out).
- The doc comment of `local_supervisor_refusal` says that the message tells the user to stop the supervisor; correct it.
- Tests: extend the version-mismatch refusal test to require both possible origins and the restart. Extend
  `native_refusal_commands_escape_each_surface_exactly` with a title. Add
  `an_ended_helm_says_farhelm_stopped_and_sessions_keep_running` for each of the three ways the helm ends.
- Rules: R-93MYF, R-CK10S, and `enforced_by` of R-K4T2F. `R-HNJRC` joins `implements_rules` in
  `crates/farhelm-desktop/CONTRACT.md`, because this refusal is what the rule allows. Keeps R-8A7GJ, R-5CNBG.

### PR 2: keep checking until the wait is over

`await_managed_supervisor_serving` in `crates/farhelm-desktop/src/lib.rs`.

- Follow `await_own_supervisor_answering` in the same file, which already tolerates probe errors: wrap each probe in
  `tokio::time::timeout` with the time left, treat an error or a timeout as "not answering yet", and remember the last
  error. The check that the child still runs stays right after each probe and is still reported first.
- At the deadline, the existing "did not start serving within" message gets the last probe error appended when there is
  one.
- The wait itself (`MANAGED_SUPERVISOR_SERVING_WAIT`) does not change. The two waits stay separate functions: one
  watches a child process, the other a recorded process, and they end differently.
- Tests, with paused time where the neighbors use it: a probe that fails first and then answers succeeds; a probe that
  never finishes ends at the deadline; a probe that always fails puts its last error in the message. The existing
  `waiting_for_the_managed_supervisor_*` tests keep passing, except one that asserts an immediate probe error, if there
  is one, which changes with the behavior.
- Rule: R-CDH7S.

### PR 3: give the reason the supervisor exited

`crates/farhelm-desktop/src/lib.rs` and `login_path.rs`.

- `SpawnInputs::spawn` returns the child together with the log's path and the log's length at the start, read from the
  file `rotated_supervisor_log` returned. That small struct replaces the bare `Child` in
  `ensure_managed_supervisor_running` and `await_managed_supervisor_serving`, which hold the two places that report an
  exit. Both use one function for the message.
- The function reads at most a fixed amount from the end of the log, never from before the start length. It takes the
  text after the last line that begins with `Error: `, joins it into one line, shortens it and escapes it. The bounded
  escaping is the loop `LookupError`'s `Display` in `login_path.rs` uses (`STDERR_CAP`, `escaped_units`); move it into a
  helper both call. The message always names the log file. A log that cannot be read leaves only the name.
- Uncertain: an older supervisor that is still closing down may write to the same file at the same time. Its lines can
  appear in the range, but its own `Error: ` would have to come last to be quoted. That is accepted.
- `escaped_units` decides over the whole text it gets. Cut its units to the limit, never the text before the call.
- Not built: a separate error channel from the supervisor to the app, or a view of the log.
- Tests: a child that writes `Error: first`, a cause and control characters and exits is quoted in one escaped line with
  the log's path; an `Error: ` from before this start is not quoted; no `Error: ` gives only the path; a long reason is
  shortened.
- Rules: R-WEQAE; keeps R-JGC69, R-8A7GJ (one stderr line), R-BN9KY, R-H3HCV.

### PR 4: open when another Farhelm manages this computer

`crates/farhelm-desktop/src/lib.rs`, `await_local_supervisor_until`.

- Accept `HostStateView::OwnedElsewhere` on this machine's row as well as `Connected`. The helm reports it only after
  the identity checks in `crates/farhelm-helm/src/manager.rs`, so a mismatched or unverified identity still refuses.
  `local_supervisor_refusal` keeps returning nothing for it.
- The window needs no change: `crates/gui/farhelm-gui/src/hosts.rs` opens the details of a host in that state, and the
  row offers Take over (R-QPEP8, R-T95MM). The app takes nothing over by itself.
- Update the comments in `lib.rs` and the module docs in `local_host.rs` that say only a connected host ends the wait.
- Tests: with the fake helm of `the_startup_wait_ends_on_a_refused_local_supervisor`, a host list with this machine in
  that state ends the wait successfully, both for a supervisor this launch started and for one it found. A remote host
  in that state, with this machine still connecting, does not.
- Rules: R-X4HJ6 with its `enforced_by`, and `R-X4HJ6` and `R-QPEP8` added to `implements_rules` in
  `crates/farhelm-desktop/CONTRACT.md`.
- The size gate applies. Expected size: about 60 lines.

### PR 5: the supervisor does not belong to a session

`crates/farhelm-desktop/src/lib.rs`, and `launch.rs` and `service/sweep.rs` in `crates/farhelm-supervisor/src/`.

- `scrub_preparation_authority` in `launch.rs` already removes the session's three markers, its token and socket
  variables, and the variables of the Goose, Pi and OMP reporters from a `std::process::Command`. Make it `pub`, give it
  a name and a comment that fit both uses (for example `scrub_session_identity`), and update its three callers. What it
  removes does not change.
- Move the composition of the command in `SpawnInputs::spawn` into a function that returns the `Command`, so that a test
  can read `get_envs`, as the relaunch tests do. Call the scrub there.
- In `snapshot_proc`, remove the row of the supervisor's own process (`std::process::id()`) from the table before
  anything is matched. The parent-child walk (`expand_ppid_closure`) then neither finds the supervisor nor passes
  through it. What a session runs below the supervisor is still found by its markers and its recorded roots, as today.
  The table's own check that the walk saw this process (`procs::snapshot`) runs before that and is unchanged.
- Correct the comment in `crates/farhelm-helm/src/units.rs` that says nothing exempts the supervisor, citing the new
  rule. The unit and the launchd job keep removing the markers, because a marked supervisor would hand them to every
  process it starts.
- On Linux an app started in a session also sits in the session's systemd scope, and so does a supervisor it starts.
  Stopping the scope ends both. Nothing is built for that, and the rules say so.
- Tests: the composed command removes the five session variables next to the existing ones. `enumerate_tree` with the
  test process as a root reports neither that process nor an unmarked child of it, and still reports a child that
  carries the session's marker. Neither test sends a signal.
- Rules: R-FF6BP, R-AHQVJ, R-TC54G, R-6EZDQ, R-XRXV5, a new rule in the sweep module, and the history entries under
  "Must change"; keeps R-8R2J8, R-PRQAD. Manifests: `crates/farhelm-desktop/CONTRACT.md` adds `R-TC54G` to
  `implements_rules`, and `crates/farhelm-helm/src/provisioning/CONTRACT.md` adds
  `crates/farhelm-supervisor/src/service/sweep` to `wire_depends`.

### PR 6: notices for the agent marks

- New file `crates/gui/farhelm-gui/src/marks/LICENSES.txt`: the copyright lines of the OpenCode, OMP and Muse marks,
  each under the mark's name, and the MIT permission text once below them. `PORTED_CODE_NOTICES` in
  `crates/gui/farhelm-gui/src/lib.rs` appends it under its own `===` header. Both the window and `--licenses` print that
  constant. Its doc comment, that of `licenses_text` in `crates/farhelm-desktop/src/lib.rs` and the module comment of
  `crates/gui/farhelm-gui/src/desktop/licenses.rs` name the marks too.
- In `THIRD_PARTY_NOTICES.md` the three marks keep their origin and copyright lines, and their three copies of the
  permission text are replaced by a pointer to the new file.
- The new file gets its own `[[owns]]` entry in `crates/gui/farhelm-gui/src/harness/CONTRACT.md`, beside the entries of
  the other files in `marks/`: tag `move`, reason "license notices of the vendored mark geometry; moves with marks.rs".
  `scripts/spec-for` reports the file as unclaimed until that entry exists. The same manifest gains
  `implements_rules = ["R-NHE74"]`, because the file now holds text that rule promises.
- `docs/harness-marks.md`, "Adding or changing a mark", step 2 becomes: "If the terms permit referential use and the
  mark survives 12px, vendor the exact path bytes from a pinned upstream file, add its origin, copyright lines and
  license name to `THIRD_PARTY_NOTICES.md`, and keep the geometry unaltered. If the source file is under the MIT
  License, put its notice, with every copyright line, in `crates/gui/farhelm-gui/src/marks/LICENSES.txt`, which the
  app's Open-Source Notices window shows, and point to it from `THIRD_PARTY_NOTICES.md`. For another license that
  requires a notice with copies, make sure that window shows what it requires."
- Test: beside `licenses_carry_both_terminal_crates_ported_code_notices`, require each of the five copyright lines in
  the shown text, and the MIT permission sentence below the marks' own header, since other notices contain that sentence
  already.
- Rules: R-WTHDF, R-NHE74; keeps R-973H7.

### PR 7: a UTF-8 language on a Mac

`host_child_env` in `crates/farhelm-supervisor/src/service/core/host_launch.rs`.

- Check first on a Mac the project may use (`docs/gui-agent.md`, "On a Mac"), under its lock. A one-shot launchd job
  with a random label prints `env` and `locale` through a login shell: it should show none of `LANG`, `LC_ALL` and
  `LC_CTYPE`. `locale -a` should list `en_US.UTF-8`. Check the app route too: open a throwaway app bundle that only
  writes its environment to a file, through `/usr/bin/open` from a shell without those three variables. Remove the job
  and the bundle afterwards. Record the output in the working log. If the app route cannot be checked there, log that.
  No Farhelm is installed, started or stopped for it. If no Mac can be reached, or the check disproves the premise, this
  outcome alone blocks; it is the top of the stack so that nothing waits for it.
- After the launch environment is applied, a helper adds `LANG=en_US.UTF-8` when `LC_ALL`, `LC_CTYPE` and `LANG` are all
  missing or empty. It takes whether this is a Mac as an argument, so that every platform tests it; `host_child_env`
  passes `cfg!(target_os = "macos")`. The environment is composed before the login shell starts, so startup files win.
- The helper covers agents, tabs and direct agents at once, since all use `host_child_env`. A session that is already
  running keeps its environment until it is restarted; a tab opened in it gets the new default.
- Tests: on a Mac with nothing set, `LANG` is added; each of the three variables, from either layer, keeps it away; an
  empty value counts as missing; on Linux nothing is added.
  `the_child_gets_the_supervisors_environment_in_farhelms_terminal` compares the whole environment, so give its input a
  `LANG`.
- Rules: R-C1KZ2, R-06JRG; keeps R-D454N.

## PR stack

| PR | Bookmark          | Findings                                                                               | Size | Rule files edited                                                                                                                                                                                       |
| -- | ----------------- | -------------------------------------------------------------------------------------- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | `refusal-words`   | `unrecorded-supervisor-blocks-updated-app.md`, `helm-crash-alert-says-cannot-start.md` | 70   | `crates/farhelm-desktop/INTERNALS.md`, `CONTRACT/helm-connection.md`, `crates/farhelm-desktop/CONTRACT.md` (manifest)                                                                                   |
| 2  | `serving-wait`    | `startup-refuses-supervisor-still-sweeping.md`                                         | 60   | `crates/farhelm-desktop/INTERNALS.md`                                                                                                                                                                   |
| 3  | `exit-reason`     | `supervisor-exit-reason-only-in-log.md`                                                | 100  | `crates/farhelm-desktop/INTERNALS.md`                                                                                                                                                                   |
| 4  | `open-when-owned` | `owned-elsewhere-blocks-desktop-startup.md`                                            | 60   | `CONTRACT/hosts-supported-setup.md`, `crates/farhelm-desktop/CONTRACT.md` (manifest)                                                                                                                    |
| 5  | `service-markers` | `app-started-in-session-dies-with-it.md`                                               | 80   | `crates/farhelm-helm/src/provisioning/CONTRACT.md`, `crates/farhelm-desktop/CONTRACT.md`, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, `CONTRACT/process-cleanup.md`, three history files |
| 6  | `mark-notices`    | `harness-marks-ship-without-licenses.md`                                               | 90   | `crates/gui/CONTRACT.md`, `CONTRACT/desktop-chrome-and-ui.md`, `crates/gui/farhelm-gui/src/harness/CONTRACT.md` (manifest)                                                                              |
| 7  | `mac-utf8`        | `mac-sessions-lack-utf-locale.md`                                                      | 60   | `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, `CONTRACT/session-creation.md`                                                                                                    |

Sizes are changed lines with tests, without rule text and bookkeeping.

## Dependencies

- `config-transfer-is-safe`: PR 4 makes the window reachable while another Farhelm manages this computer, for example
  after the app's own database was lost. From there a configuration can be imported before the takeover, and the import
  could then keep trust for an entry that is this same computer. That plan makes the import refuse in this state. The
  refusal has to be there before the window opens.

Shared text, not dependencies. The executor starts from the text then on main and keeps the other plan's words:

- `crates/farhelm-desktop/src/lib.rs`: `config-transfer-is-safe` and `keep-dictated-speech` edit other functions.
- `crates/farhelm-supervisor/src/service/core/host_launch.rs`: `deletes-finish-or-say-why` and
  `restart-finds-the-conversation` edit other functions.
- `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`: `deletes-finish-or-say-why` edits another rule and the
  manifest.
- `crates/farhelm-helm/src/provisioning/CONTRACT.md`: `host-updates-land-safely` edits other rules.
- R-TC54G in `CONTRACT/process-cleanup.md`: `agents-start-behind-wrappers`, drafted beside this plan, may add another
  item to the same list and the same summary. The two additions are independent.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/app-starts-and-explains`: after claiming the plan, find its directory with
`cargo xtask records path plan/app-starts-and-explains`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/app-starts-and-explains/<nn>-<short-name>`. Never mark
a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-app-starts-and-explains-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-8A7GJ: a refusal prints one `farhelm-desktop: ...` line and exits 1, with Console and a critical alert on a Mac.
- R-K4T2F: a helm that ended inside the app makes the app say so and exit.
- R-WYD8B, R-BXZMA, R-01SVB: the app always runs its own helm, which lives and dies with it, and starts or reuses a
  local supervisor.
- R-V1563, R-SY6RS, R-C6XH1, R-DQ15M, R-F8CXT, R-6DCDH: which supervisor is reused, replaced or left alone does not
  change, and one that is reused keeps its environment.
- R-HNJRC: a supervisor run by hand may be refused, with a clear message.
- R-0GZCQ: every refusal names a concrete cause and something to do.
- R-5CNBG, R-8TBZK, R-7NVTN: no new crash record, sweep or lock for a rare crash window.
- R-BN9KY: text from a peer or a log is escaped and bounded before it is shown; ordinary error evidence is kept.
- R-X0VQ2: the supervisor's log stays available and complete.
- R-JGC69: the log rotates only when a supervisor is about to start.
- R-H3HCV: the login shell error keeps its bounded, escaped, single-line excerpt when its helper is shared.
- R-XDD1K: a supervisor's startup work survives being killed, which the wait in R-CDH7S relies on.
- R-Y06B7: the app's supervisor runs detached and outlives the app.
- R-QPEP8: a host owned elsewhere shows Take over and refuses Setup, Update and uninstall.
- R-T95MM: Take over is an explicit action; opening the app takes nothing over.
- R-FS03P, R-SKZ9H, R-6E0GJ, R-K156Q: admission and the refusal states stay as they are, with identity checked before
  ownership.
- R-690V3, R-91B8Y, R-XEDC6: a session's processes are still ended, within the limits of R-TC54G.
- R-YQ043, R-VWAAM, R-A2RY0, R-TMNM3, R-2YZEB, R-17VA6: scope cleanup, marker selection and visible failure of
  unconfirmed cleanup do not change.
- R-EMBB6: the names and meaning of the session's variables do not change.
- R-8R2J8: markers are hints about ownership, not credentials.
- R-PRQAD: the launchd job removes the session markers, as the systemd unit does (R-AHQVJ, whose reason changes below).
- R-FG4ZV, R-C9ZH7: only PATH comes from the app's login shell, and sessions still start from the inherited PATH.
- R-XB5PP, R-0QARV: `SHELL`, `PWD`, the default `PATH` and the removed variables keep their rules.
- R-G7PC5: the environment is composed at each launch and never changes in a running session.
- R-D454N: the four terminal variables are always set and nothing names tmux.
- R-1N0VC: no credential reaches a host's own arguments, environment, records or logs.
- R-973H7: every binary carries the notices of the ported code it links.
- R-6SWP4: the notices window and `--licenses` show the same text.

### Must change

#### PR 1: R-93MYF, `crates/farhelm-desktop/INTERNALS.md`. Follows from the outcome.

Current summary:

> A crash between spawn and record write leaves a supervisor the app treats as foreign: reused while it answers, not
> replaced on an update until it exits (accepted gap).

Current detail:

> The record is written right after the spawn.

Proposed summary:

> A crash between spawn and record write leaves a supervisor the app treats as foreign: reused while it answers, not
> replaced on an update until it exits (accepted gap). A refusal over its protocol says that Farhelm may have started it
> and how to end it.

Proposed detail:

> The record is written right after the spawn. Without it the app cannot tell such a supervisor from one started by
> hand. When their protocols do not match, the refusal therefore names both origins: stop it if you started it,
> otherwise restart the computer, which also ends the programs running in sessions.

The version-mismatch refusal test joins `enforced_by`.

#### PR 1: R-CK10S, `crates/farhelm-desktop/INTERNALS.md`. Follows from the outcome.

Current summary:

> If the embedded helm task has ended, the app shows the startup-refusal surface and exits; there is no in-process helm
> restarter.

Current detail:

> Beyond R-K4T2F (a helm that has ended inside the app makes the app say its helm stopped and exit): the app says so on
> its existing startup-refusal surface (R-8A7GJ).

Proposed summary:

> If the embedded helm task has ended, the app says on the startup-refusal surface, under its own title, that Farhelm
> stopped unexpectedly, and exits; there is no in-process helm restarter.

Proposed detail:

> Beyond R-K4T2F (a helm that has ended inside the app makes the app say its helm stopped and exit): the app says so on
> its existing startup-refusal surface (R-8A7GJ), with a title and words of its own instead of those for an app that
> cannot start. They say that Farhelm stopped unexpectedly, that sessions keep running and to open Farhelm again, and
> then say how the helm ended, with its error if it gave one.

`enforced_by` becomes `test:src/lib.rs::an_ended_helm_says_farhelm_stopped_and_sessions_keep_running, review`.

#### PR 1: R-K4T2F, `CONTRACT/helm-connection.md`. Follows from the outcome.

Summary and detail stay. `enforced_by` names a test of a path the app does not use, and becomes
`test:crates/farhelm-helm-client/src/channel/tests.rs::helm_ended_is_final, test:crates/farhelm-desktop/src/lib.rs::an_ended_helm_says_farhelm_stopped_and_sessions_keep_running, review`.

#### PR 2: R-CDH7S, `crates/farhelm-desktop/INTERNALS.md`. Follows from the outcome.

Current summary:

> An own supervisor running the current program that does not answer gets `MANAGED_SUPERVISOR_SERVING_WAIT` to answer
> before it is treated as wedged.

Current detail:

> Not answering covers both nothing listening and a failed hello. The app reuses the supervisor if it answers within the
> wait. Treating it as wedged afterwards, and so interrupting it, relies on its startup work surviving a kill (R-XDD1K).
>
> Why: before binding its socket a supervisor waits for the state directory or migrates its database, and after binding
> it runs startup sweeps (the launch directory, the repository cache, attachment reconciliation) before it accepts.

Proposed summary:

> An own supervisor running the current program that does not answer gets `MANAGED_SUPERVISOR_SERVING_WAIT` to answer
> before it is treated as wedged. One this launch started gets the same wait before the app refuses to open.

Proposed detail:

> Not answering covers nothing listening, a failed hello and a check that does not finish; none of them ends the wait
> early. The app reuses the supervisor if it answers within the wait. Treating it as wedged afterwards, and so
> interrupting it, relies on its startup work surviving a kill (R-XDD1K). For a supervisor this launch started, the
> refusal gives the last error a check met, if any, and the supervisor's own exit ends the wait once the check under way
> returns.
>
> Why: before binding its socket a supervisor waits for the state directory or migrates its database, and after binding
> it runs startup sweeps (the launch directory, the repository cache, attachment reconciliation) before it accepts.

The new test with a probe that fails first joins `enforced_by`.

#### PR 3: R-WEQAE, `crates/farhelm-desktop/INTERNALS.md`. Follows from the outcome.

Current summary:

> The app starts its supervisor detached: in its own session, stdin and stdout on `/dev/null`, stderr appended to
> `supervisor.log` (mode 0600) in the state directory, which is moved aside at 16 MiB.

Current detail:

> Beyond R-Y06B7 (the app's local supervisor runs detached and survives quitting the app): detached as a Linux
> supervisor runs under systemd, in a session of its own (`setsid`). A launch that starts a supervisor first moves a log
> of 16 MiB or more aside as `supervisor.log.1`.

Proposed summary:

> The app starts its supervisor detached: in its own session, stdin and stdout on `/dev/null`, stderr appended to
> `supervisor.log` (mode 0600) in the state directory, which is moved aside at 16 MiB. If that supervisor exits during
> startup, the refusal names the log and quotes the error it wrote, if any.

Proposed detail:

> Beyond R-Y06B7 (the app's local supervisor runs detached and survives quitting the app): detached as a Linux
> supervisor runs under systemd, in a session of its own (`setsid`). A launch that starts a supervisor first moves a log
> of 16 MiB or more aside as `supervisor.log.1`.
>
> The quoted error is the last one written to the log since this start, on one line, bounded and control-escaped. When
> there is none, or the log cannot be read, the refusal only names the log.

The new exit-reason test joins `enforced_by`.

#### PR 4: R-X4HJ6, `CONTRACT/hosts-supported-setup.md`. Follows from the outcome.

Current summary:

> The Mac's own supervisor follows the same ownership rule as any host: a second helm must take it over explicitly, and
> the Mac app's host row shows when another Farhelm manages it.

Current detail:

> The Mac runs a normal supervisor. If the app's registry is lost, the host row offers the same Take over action.

Proposed summary:

> The Mac's own supervisor follows the same ownership rule as any host: a second helm must take it over explicitly, and
> while another Farhelm manages it the Mac app still opens and its host row shows that, with Take over.

Proposed detail:

> The Mac runs a normal supervisor. The app opens while another Farhelm manages it, and takes nothing over by itself. If
> the app's registry is lost, the host row offers the same Take over action.

The new startup test joins `enforced_by`, and `crates/farhelm-desktop/CONTRACT.md` adds `R-X4HJ6` and `R-QPEP8` to
`implements_rules`.

#### PR 5: R-FF6BP, `crates/farhelm-helm/src/provisioning/CONTRACT.md`. Approved by the maintainer on 2026-12-24.

Naming the app's route follows from the outcome. The decision `service-spares-itself` covers the rest: the sweep passes
over the supervisor that runs it, which reverses "the sweep has no protected set (accepted)", and the Linux case stays
open as an accepted gap.

Current heading: "Hand-started supervisors are not protected". Current summary:

> Only supervisors started through the provisioned unit are protected from inherited session markers; the sweep has no
> protected set (accepted).

Current detail:

> A supervisor started by hand from an environment carrying markers, and other user services that inherited them, are
> not protected, and the sweep deliberately has no protected-process set.

Proposed heading: "Which supervisors shed inherited markers". Proposed summary:

> Supervisors started through the provisioned unit, the remote Mac's launchd job or the desktop app shed inherited
> session markers; one started by hand does not. Apart from the supervisor running it, a sweep has no protected process,
> and on Linux stopping a session's scope still ends a supervisor started inside it (accepted).

Proposed detail:

> What the desktop app removes is in R-XRXV5. The app itself keeps what it inherited, so an app started from inside a
> session ends with that session. On a Mac the supervisor it started stays when it is the one running the sweep
> (R-XXXXX), or once the app has exited; one for another state directory is swept while its app is still open. On Linux
> the app and the supervisor it started also sit in that session's systemd scope, and stopping the scope ends both.
>
> A supervisor started by hand from an environment carrying markers hands them to what it starts, and another supervisor
> on the same machine can sweep it. Other user services that inherited markers are not protected either.

The composed-environment test joins `enforced_by`.

#### PR 5: new rule, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`. Approved by the maintainer on 2026-12-24.

It is the other half of the same decision. Nothing states this today. The executor mints the ID with
`scripts/spec-for new-id` and writes it wherever this plan says R-XXXXX. The rule goes after R-8R2J8. Heading: "A sweep
passes over its own supervisor".

Proposed summary:

> A process-tree sweep never counts or signals the supervisor running it, and does not reach other processes through it;
> stopping a systemd scope that contains the supervisor still ends it (accepted).

Proposed detail:

> This holds also when that supervisor carries the session's markers or was started by a process of the session, as when
> the desktop app was opened from inside one. Processes below the supervisor are swept when they carry the session's
> markers or descend from the session's recorded roots.
>
> Why: a sweep that signals its own supervisor stops or freezes the service that manages every other session. On Linux a
> supervisor started from inside a session is in that session's scope, and there this does not help (R-FF6BP).

`enforced_by` names the new `enumerate_tree` test.

#### PR 5: R-TC54G, `CONTRACT/process-cleanup.md`. Approved by the maintainer on 2026-12-24.

The maintainer confirmed earlier what a teardown may leave running. This adds to it, under the decision
`service-spares-itself`.

Current summary:

> Teardown need not reach shell-startup services, programs that left the session's groups, tmux jobs moved out, or
> unscoped detached descendants whose environment cannot be read (list in detail).

Current detail:

> Outside the teardown guarantee:
>
> - detached services started by shell initialization before the agent launches (R-CWRRM);
> - under scope-only cleanup, programs that deliberately moved to a separate group or merely carry a session marker
>   (R-YQ043);
> - jobs a user-run tmux moves outside those groups, while its server inside the scope ends (R-WYGMZ);
> - under unscoped cleanup, detached descendants whose environment cannot be read or has been overwritten (R-EWWP0).

Proposed summary:

> Teardown need not reach shell-startup services, programs that left the session's groups, tmux jobs moved out, unscoped
> detached descendants whose environment cannot be read, or, without a scope, some Farhelm supervisors started from
> inside the session (list in detail).

Proposed detail:

> Outside the teardown guarantee:
>
> - detached services started by shell initialization before the agent launches (R-CWRRM);
> - under scope-only cleanup, programs that deliberately moved to a separate group or merely carry a session marker
>   (R-YQ043);
> - jobs a user-run tmux moves outside those groups, while its server inside the scope ends (R-WYGMZ);
> - under unscoped cleanup, detached descendants whose environment cannot be read or has been overwritten (R-EWWP0);
> - under unscoped cleanup, the Farhelm supervisor running the cleanup, even when a program of the session started it,
>   and what is reachable only through it (R-XXXXX); and any other supervisor the desktop app started from inside the
>   session once that app has exited, since it carries no session marker (R-XRXV5).

#### PR 5: R-6EZDQ, `CONTRACT/process-cleanup.md`. Approved by the maintainer on 2026-12-24.

The summary stays:

> Process-tree ownership is session-wide: Restart reaps leftover descendants before relaunching, and Stop and Delete
> reap the agent's processes, all within the containment limits of this part (exceptions in detail).

Current detail:

> Restart reaps leftover descendants before relaunching. Stop and Delete reap the agent's processes. Both hold within
> the containment limits R-YQ043, R-WYGMZ, R-VWAAM, R-EWWP0, R-3MGAF and R-CWRRM.
>
> Exceptions: coinciding rare faults and exactly timed crashes (R-XJFA6).

Proposed detail:

> Restart reaps leftover descendants before relaunching. Stop and Delete reap the agent's processes. Both hold within
> the containment limits R-YQ043, R-WYGMZ, R-VWAAM, R-EWWP0, R-3MGAF and R-CWRRM, and pass over the supervisor running
> the cleanup (R-TC54G).
>
> Exceptions: coinciding rare faults and exactly timed crashes (R-XJFA6).

#### PR 5: R-AHQVJ, `crates/farhelm-helm/src/provisioning/CONTRACT.md`. Follows from the decision

What the unit does stays the same.

Current summary:

> The unit sets `UnsetEnvironment=FARHELM_SESSION_ID FARHELM_AGENT_ID FARHELM_TAB_ID`, so the kill sweep can never
> target a supervisor the unit started.

Current detail:

> The kill sweep claims every process carrying a session's markers and has no exemption for the supervisor. A tab's
> startup file that runs a bare `systemctl --user import-environment`, or
> `dbus-update-activation-environment --systemd --all`, copies that tab's markers into the user manager; a supervisor
> started afterwards would inherit them. A systemd-managed supervisor never legitimately belongs to a session, so
> stripping the markers costs nothing.
>
> Why: a supervisor inheriting a tab's markers through the user manager would signal itself when that session is deleted
> or that tab closed.

Proposed summary:

> The unit sets `UnsetEnvironment=FARHELM_SESSION_ID FARHELM_AGENT_ID FARHELM_TAB_ID`, so a supervisor the unit started
> never inherits a session's markers and hands none on by inheritance.

Proposed detail:

> The kill sweep claims every process carrying a session's markers, except the supervisor running it (R-XXXXX). A tab's
> startup file that runs a bare `systemctl --user import-environment`, or
> `dbus-update-activation-environment --systemd --all`, copies that tab's markers into the user manager; a supervisor
> started afterwards would inherit them. A systemd-managed supervisor never legitimately belongs to a session, so
> stripping the markers costs nothing.
>
> Why: a supervisor that inherited a tab's markers would hand them to the processes it starts, which a sweep of that
> session or tab could then claim, and another supervisor's sweep could claim the marked supervisor itself.

#### PR 5: history entries. Follow from the decision

The history of each module or part whose rule the decision changes gets one entry dated 2026-12-24: the new rule in
`spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md`, R-FF6BP and R-AHQVJ in
`spec-lore/crates/farhelm-helm/src/provisioning/HISTORY.md`, R-TC54G and R-6EZDQ in `spec-lore/HISTORY.md`. Text, with
the IDs that belong to the file:

> - 2026-12-24 (IDs): the maintainer decided that a sweep passes over the supervisor running it, and that on Linux
>   stopping a session's scope still ends a supervisor started inside it. Until then the sweep had no protected process
>   at all, and a supervisor the desktop app started from inside a session could be stopped or frozen by that session's
>   Stop or Delete; source: planning answer `service-spares-itself`, plan `app-starts-and-explains`.

The R-TC54G entry adds: "The same answer accepts that a supervisor the desktop app started from inside a session for
another state directory outlives that session once the app has exited, because it carries no session marker."

#### PR 5: R-XRXV5, `crates/farhelm-desktop/CONTRACT.md`. Follows from the outcome.

Current heading: "The reopen marker stays with one app". Current summary:

> Strip `FARHELM_DESKTOP_REOPENED` from the started supervisor's environment and any Restart-to-update child.

Current detail:

> The marker is the one R-QN65Y sets on a reopen.

Proposed heading: "What the started supervisor does not inherit". Proposed summary:

> Strip `FARHELM_DESKTOP_REOPENED` from the started supervisor's environment and any Restart-to-update child. Strip a
> Farhelm session's marker, token, socket and agent-reporter variables from the started supervisor's environment.

Proposed detail:

> The reopen marker is the one R-QN65Y sets on a reopen. The app has a session's variables when it is opened from inside
> one: `FARHELM_SESSION_ID`, `FARHELM_AGENT_ID`, `FARHELM_TAB_ID`, `FARHELM_SESSION_TOKEN`, `FARHELM_SUPERVISOR_SOCK`
> and those of the Goose, Pi and OMP reporters. R-FF6BP says what removing the markers protects.

The composed-environment test joins `enforced_by`.

#### PR 6: R-WTHDF, `crates/gui/CONTRACT.md`. Follows from the outcome.

Current summary:

> Beyond R-973H7 (every binary carries the notices of the ported code it links), the desktop app embeds and shows the
> GUI crates' ported-code notices (`farhelm_gui::PORTED_CODE_NOTICES`).

Current detail:

> Beyond R-973H7, which holds every binary to the notices of the code it links: two GUI crates hold ported code, each
> with its notice in `crates/gui/farhelm-grid-model/LICENSE-PORTED` and
> `crates/gui/farhelm-input-mapping/LICENSE-PORTED`. The GPUI app crate collects both into
> `farhelm_gui::PORTED_CODE_NOTICES` (`crates/gui/farhelm-gui/src/lib.rs`). The desktop app, which links them, embeds
> that constant, prints it with `farhelm-desktop --licenses` and shows it in its Open-Source Notices window
> (`crates/gui/farhelm-gui/src/desktop/licenses.rs`).

Proposed summary:

> Beyond R-973H7 (every binary carries the notices of the ported code it links), the desktop app embeds and shows the
> GUI crates' ported-code notices and the MIT notices of the OpenCode, OMP and Muse marks
> (`farhelm_gui::PORTED_CODE_NOTICES`).

Proposed detail:

> Beyond R-973H7, which holds every binary to the notices of the code it links: two GUI crates hold ported code, each
> with its notice in `crates/gui/farhelm-grid-model/LICENSE-PORTED` and
> `crates/gui/farhelm-input-mapping/LICENSE-PORTED`. The OpenCode, OMP and Muse marks, copied from MIT-licensed files,
> have theirs in `crates/gui/farhelm-gui/src/marks/LICENSES.txt`. The GPUI app crate collects all three into
> `farhelm_gui::PORTED_CODE_NOTICES` (`crates/gui/farhelm-gui/src/lib.rs`). The desktop app, which links them, embeds
> that constant, prints it with `farhelm-desktop --licenses` and shows it in its Open-Source Notices window
> (`crates/gui/farhelm-gui/src/desktop/licenses.rs`).

The new notices test joins `enforced_by`.

#### PR 6: R-NHE74, `CONTRACT/desktop-chrome-and-ui.md`. Follows from the outcome.

Current summary:

> The Mac app menu has an Open-Source Notices item opening one plain scrolling read-only window of the bundled code and
> font notices; choosing it again brings that window forward.

Current detail:

> The window holds the notices of the open-source code and fonts the app includes: the same notices the command line
> shows, with the license of the fonts the app embeds. Choosing the item again brings that window forward rather than
> opening a second one, and closing it leaves the app running.

Proposed summary:

> The Mac app menu has an Open-Source Notices item opening one plain scrolling read-only window of the bundled code and
> font notices and those of the OpenCode, OMP and Muse marks; choosing it again brings that window forward.

Proposed detail:

> The window holds the notices of the open-source code and fonts the app includes, and the MIT notices of the OpenCode,
> OMP and Muse marks: the same notices the command line shows, with the license of the fonts the app embeds. Choosing
> the item again brings that window forward rather than opening a second one, and closing it leaves the app running.

The new notices test joins `enforced_by`.

#### PR 7: R-C1KZ2, `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`. Follows from the outcome.

Current summary:

> Beyond R-D454N, the host child's environment is the supervisor's, then the launch environment, then the four terminal
> variables over both, the same for agent and tab hosts.

Current detail:

> Beyond R-D454N (the four terminal variables are always set and nothing names tmux): the child's environment
> (`host_child_env`, the same for agent and tab hosts, and for a directly integrated agent's agent host) is built in
> layers. First the supervisor's own environment; the launch environment over it; then the terminal's own variables over
> both: `TERM=xterm-256color` (the terminal type the emulator implements), `COLORTERM=truecolor`,
> `TERM_PROGRAM=farhelm`, and `TERM_PROGRAM_VERSION` set to the launch build's version. The launch environment cannot
> override the four terminal variables.
>
> Why: a supervisor started from some other terminal then passes none of that terminal's claims on.

Proposed summary:

> Beyond R-D454N, the host child's environment is the supervisor's, then the launch environment, then the four terminal
> variables over both, the same for agent and tab hosts. On a Mac, `LANG=en_US.UTF-8` is added when none of `LC_ALL`,
> `LC_CTYPE` and `LANG` is set.

Proposed detail:

> Beyond R-D454N (the four terminal variables are always set and nothing names tmux): the child's environment
> (`host_child_env`, the same for agent and tab hosts, and for a directly integrated agent's agent host) is built in
> layers. First the supervisor's own environment; the launch environment over it; then the terminal's own variables over
> both: `TERM=xterm-256color` (the terminal type the emulator implements), `COLORTERM=truecolor`,
> `TERM_PROGRAM=farhelm`, and `TERM_PROGRAM_VERSION` set to the launch build's version. The launch environment cannot
> override the four terminal variables.
>
> The Mac's language default counts an empty variable as not set. It is in place before the user's startup files run, so
> what they set wins.
>
> Why: a supervisor started from some other terminal then passes none of that terminal's claims on. On a Mac neither a
> launchd job nor an app opened from the Dock is given a language, and programs without one garble text that is not
> ASCII.

The last sentence names only the routes that the check on a Mac confirmed.

The new environment tests join `enforced_by`.

#### PR 7: R-06JRG, `CONTRACT/session-creation.md`. Follows from the outcome.

The summary stays:

> A session process behaves as if the user had SSHed in and typed the command in their interactive shell (PATH, rc-file
> variables, locale); that test settles sourcing disputes.

Current detail:

> This holds even though the supervisor starts at boot. The test settles disputes such as login vs. non-login, or
> `.profile` vs. `.bashrc`.
>
> Deliberate exceptions: Farhelm's own directory on PATH (R-HV33S), the credentials chosen for the host in Farhelm
> (R-MQEMM, R-865TB) with the Git settings that go with a GitHub token (R-AJ5AV), and, on a Mac, the raised open-file
> limit (R-HS9EM).

Proposed detail:

> This holds even though the supervisor starts at boot. The test settles disputes such as login vs. non-login, or
> `.profile` vs. `.bashrc`.
>
> Deliberate exceptions: Farhelm's own directory on PATH (R-HV33S), the credentials chosen for the host in Farhelm
> (R-MQEMM, R-865TB) with the Git settings that go with a GitHub token (R-AJ5AV), and, on a Mac, the raised open-file
> limit (R-HS9EM) and a UTF-8 language when nothing has set one, which the user's startup files can still change
> (R-C1KZ2).

### Concerns

- R-3BX7G (supervisor wire): no. No message or framing changes; the app reads a host state the helm already sends.
- R-6D400 (terminal and agent host wire): no. Hosts, tags and frames are unchanged. A host is only started with one more
  variable for its child.
- R-RDJKN (release site and web): no. Nothing is fetched or sent differently.
- R-ZM4W8 (persisted state): no. No schema, file format or stored default changes. The record of the app's supervisor
  keeps its format, and the log is only read.
- R-QMPWJ (running sessions): no. A session started by an older build is adopted as before and keeps its environment. It
  can gain `LANG` on a Mac only when restarted or in a new tab.
- R-C5698 (installer and updater layout): no. Bundle layout, installer and updater are unchanged. The notices are
  compiled into the app.
- An older or newer component on the other side: no. The version-mismatch refusal only changes its words.
- What survives a restart: no. Nothing new is stored. On a Mac the app's supervisor now survives stopping the session
  its app was opened from (PR 5).
- Installer, updater or Mac bundle: no, as for R-C5698.
- The command line and the agents' terminal: yes. `farhelm-desktop --licenses` prints more text (PR 6), and a Mac
  session's environment can contain `LANG` (PR 7).
- An outbound connection, credential, trust decision or destructive action: yes. PR 5 keeps a session's token and socket
  variables out of the supervisor (R-XRXV5), which is stricter, and the process sweep of Stop and Delete no longer
  signals the supervisor that runs it. PR 4 opens the window while another Farhelm manages the computer, without taking
  it over or trusting anything new.
- A branch per agent or provider: no. The marks' notices are text, and no code tells agents apart.

### Approved sentences in full

The entries above give these as edits. Once the named PR is in, the sentence reads as here, which is what the maintainer
approved. Where another plan has changed the same sentence on `main` first, keep its change and make only this plan's.

- **R-FF6BP**, PR 5: "Supervisors started through the provisioned unit, the remote Mac's launchd job or the desktop app
  shed inherited session markers; one started by hand does not."
- **R-FF6BP**, PR 5: "Apart from the supervisor running it, a sweep has no protected process, and on Linux stopping a
  session's scope still ends a supervisor started inside it (accepted)."
- **R-FF6BP**, PR 5: "The app itself keeps what it inherited, so an app started from inside a session ends with that
  session."
- **R-FF6BP**, PR 5: "On a Mac the supervisor it started stays when it is the one running the sweep (R-XXXXX), or once
  the app has exited; one for another state directory is swept while its app is still open."
- **R-FF6BP**, PR 5: "On Linux the app and the supervisor it started also sit in that session's systemd scope, and
  stopping the scope ends both."
- **R-FF6BP**, PR 5: "A supervisor started by hand from an environment carrying markers hands them to what it starts,
  and another supervisor on the same machine can sweep it."
- **New rule**, PR 5: "A process-tree sweep never counts or signals the supervisor running it, and does not reach other
  processes through it; stopping a systemd scope that contains the supervisor still ends it (accepted)."
- **New rule**, PR 5: "This holds also when that supervisor carries the session's markers or was started by a process of
  the session, as when the desktop app was opened from inside one."
- **New rule**, PR 5: "Processes below the supervisor are swept when they carry the session's markers or descend from
  the session's recorded roots."
- **New rule**, PR 5: "On Linux a supervisor started from inside a session is in that session's scope, and there this
  does not help (R-FF6BP)."
- **R-TC54G**, PR 5: "Teardown need not reach shell-startup services, programs that left the session's groups, tmux jobs
  moved out, unscoped detached descendants whose environment cannot be read, or, without a scope, some Farhelm
  supervisors started from inside the session (list in detail)."
- **R-TC54G**, PR 5: "Outside the teardown guarantee: - detached services started by shell initialization before the
  agent launches (R-CWRRM); - under scope-only cleanup, programs that deliberately moved to a separate group or merely
  carry a session marker (R-YQ043); - jobs a user-run tmux moves outside those groups, while its server inside the scope
  ends (R-WYGMZ); - under unscoped cleanup, detached descendants whose environment cannot be read or has been
  overwritten (R-EWWP0); - under unscoped cleanup, the Farhelm supervisor running the cleanup, even when a program of
  the session started it, and what is reachable only through it (R-XXXXX); and any other supervisor the desktop app
  started from inside the session once that app has exited, since it carries no session marker (R-XRXV5)."
- **R-NHE74**, PR 6: "The Mac app menu has an Open-Source Notices item opening one plain scrolling read-only window of
  the bundled code and font notices and those of the OpenCode, OMP and Muse marks; choosing it again brings that window
  forward."
- **R-NHE74**, PR 6: "The window holds the notices of the open-source code and fonts the app includes, and the MIT
  notices of the OpenCode, OMP and Muse marks: the same notices the command line shows, with the license of the fonts
  the app embeds."
- **R-6EZDQ**, PR 5: "Both hold within the containment limits R-YQ043, R-WYGMZ, R-VWAAM, R-EWWP0, R-3MGAF and R-CWRRM,
  and pass over the supervisor running the cleanup (R-TC54G)."

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim a421c2).
>
> ### One of the eight fixes needs a check on a Mac, and the project's test Mac is offline
>
> **What is stuck.** When you open the Farhelm app from the Dock on a Mac, or use a remote Mac, a session may start
> without any language setting. Tools such as `ls`, `less` or `git` can then show codes or question marks for file names
> with accents or Japanese in them, unless your shell's startup files set a language. The same commands look right in
> Apple's Terminal. You decided on 2026-12-24 to fix this by giving a Mac session a UTF-8 language when none is set, in
> such a way that your startup files still win, and to check first on a Mac that the setting really is missing.
>
> That check could not run. The test Mac this project uses has been offline for 16 days, and agents are not cleared to
> use any other Mac. The finding rests on reading the code: Farhelm sets no language on either route. That macOS sets
> none either is widely known, but nobody has confirmed it for this finding.
>
> **What is done.** The other seven fixes of this plan do not depend on it. They are built as six draft PRs and have
> passed their reviews. They make the app open in cases where it now refuses, say what happened when it cannot, keep
> Farhelm's background process running on a Mac when you stop the session the Farhelm app was opened from, and show
> missing license notices.
>
> ### The question
>
> May this fix be built without the check on a Mac?
>
> - **Build it now, unchecked (recommended).** On a Mac, a session gets `LANG=en_US.UTF-8` only when none of the
>   variables that choose a language (`LANG`, `LC_ALL`, `LC_CTYPE`) is set. That is US English whatever language the Mac
>   itself is set to; startup files can choose another, except those that set a language only when none is set, which
>   would now keep US English. If macOS does set a language after all, the new code does nothing, so a wrong guess costs
>   a few unused lines and changes nothing you would see. The written rule would say only what Farhelm does, and not
>   claim what macOS leaves out. The report would list the check as open. An agent can still run it once the test Mac is
>   back, also after the fix has shipped, because it does not go through Farhelm.
> - **Check it yourself now.** Restart your Mac, which also ends the programs running in your sessions, open Farhelm
>   from the Dock, and run `locale` in a terminal tab. An empty `LANG` together with `LC_CTYPE="C"` confirms the
>   problem, and the fix is built. If a language shows and your shell's startup files do not set one, the app is not
>   affected. If they do set one, the check settles nothing. Without the restart, Farhelm may still carry the language
>   of a terminal it was once started from. This covers only the app; a remote Mac needs the same `locale` in one of its
>   tabs.
> - **Wait for the test Mac.** Turn it on, or tell an agent directly which other Mac it may use (its name stays out of
>   this file), and the check and the fix follow. The other seven fixes wait with it, because a plan lands as a whole.
> - **Leave this fix out of this plan.** The other seven are delivered and land without it. Your decision to fix this
>   one stays recorded, and it needs a new plan once a Mac is available.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**Build the language fix. The check on a Mac has run after all, so nothing about it stays open.** The monitor also ran
the wording review that this plan needs before it delivers, so a signed-out Antigravity won't stop it next.

- **What the check showed.** It confirms the problem. The landing monitor ran the plan's check on two of GitHub's hosted
  Macs, macOS 15.8.3 and macOS 26.7.3, with no Farhelm on them. A one-shot launchd job and a throwaway app opened with
  `/usr/bin/open` both started with none of `LANG`, `LC_ALL` and `LC_CTYPE`. `locale -a` lists `en_US.UTF-8`. Without a
  language, `ls` in a terminal showed question marks for a file name with an accent and Japanese in it. With
  `LANG=en_US.UTF-8` it showed the name. The job ran in the logged-in user's launchd domain only, since the other one
  could not be reached there. So both ways a session starts on a Mac are confirmed as far as macOS goes, and the rule
  may give its reason as planned. It must not say that no shell ever gets a language, because of the next point. In the
  report, say that the check ran without Farhelm.
- One thing the check found that the plan doesn't know. On the macOS 26 machine, the system's own `/etc/zprofile` sets
  `LANG=C.UTF-8` when `LANG` is empty. So zsh login shells there already had UTF-8, and bash login shells had not. On
  macOS 15 neither had. Keep the plan's `en_US.UTF-8` all the same, since the maintainer's decision covers it and one
  value for every Mac is simpler. It means that zsh sessions on such a Mac change from `C.UTF-8` to `en_US.UTF-8`, which
  can change how names are sorted and dates are written. Say so in the report, and in the changelog entry in one
  sentence. I can't tell whether Apple ships that file like this or GitHub changed it, so don't claim either.

### The wording review

The monitor ran it as `.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the six
pull requests that exist (`b1f28031..95706bc2af1b`, #6419, #6421, #6423, #6425, #6427, #6428). Its findings follow in
full. Treat them like the findings of a review you ran yourself: take what is right, keep the meaning, and say in the
report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- The wording review covers the six pull requests that exist. The language fix needs none, as long as it adds no text to
  the app.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages, finish the plan's last pull request and deliver.

### Findings

1. **Location**: `crates/farhelm-desktop/src/lib.rs:1753-1758` — Desktop startup refusal alert
   (`farhelm-desktop cannot start`) and stderr when an unrecorded local supervisor speaks another protocol
   - **Before**:
     ``"{mismatch}. Farhelm may have started it itself, or it may be one you started for {dir} (for example a \``farhelm
     supervisor run\` still running in a terminal). If you started it, stop it. Otherwise restart this computer, which
     also ends the programs running in your sessions. Then start Farhelm again."`
   - **After**:
     ``"{mismatch}. Farhelm may have started it itself, or it may be one you started for {dir} (for example a \``farhelm
     supervisor run\` still running in a terminal). If you started it, stop it. Otherwise reboot this computer, which
     also ends the programs running in your sessions. Then open Farhelm again."`
   - **Why**: Settled vocabulary (`website/EDITORIAL_RULES.md`, "Vocabulary" — `reboot` for machines, never `restart`,
     which is kept for software), plus sibling consistency with desktop refusals (`open Farhelm again` rather than
     `start Farhelm again`) (spec: `R-93MYF`).

2. **Location**: `crates/farhelm-desktop/src/lib.rs:1909-1919` — Desktop fatal runtime alert
   (`Farhelm stopped unexpectedly`) and stderr when the embedded helm ends unexpectedly
   - **Before**:
     `"farhelm-desktop: Farhelm stopped unexpectedly. Your sessions keep running. Open Farhelm again to continue. Details: {detail}"`
     with `{detail}` as `"embedded helm stopped: {error:#}"` / `"embedded helm stopped unexpectedly"` /
     `"embedded helm panicked after readiness"`
   - **After**:
     `"farhelm-desktop: Farhelm stopped unexpectedly. Your sessions keep running. Open Farhelm again to continue. {detail}"`
     with `{detail}` as `"The helm stopped: {error:#}"` / `"The helm stopped without reporting an error."` /
     `"The helm crashed."`
   - **Why**: Removes internal/Rust jargon (`embedded helm`, `panicked after readiness`), eliminates the double colon
     (`Details: embedded helm stopped: {error:#}`), and avoids repeating `stopped unexpectedly` three times across
     title, body, and detail (spec: `R-CK10S`, `R-K4T2F`).

3. **Location**: `crates/farhelm-desktop/src/lib.rs:1515-1559` — Desktop startup refusal alert
   (`farhelm-desktop cannot start`) and stderr when the supervisor just started by the app exits during startup
   - **Before**: `"the managed supervisor child exited during desktop startup with {status}. Its log is {}.{error}"`
     with `{error}` as `" Its last error: {error}"` where `last_error()` joins `Error: ` and `Caused by:` lines with
     `" "` (producing e.g.
     `...with exit status: 1. Its log is /.../supervisor.log. Its last error: resolving the supervisor state directory Caused by: Permission denied (os error 13)`,
     or a dangling `Its last error:` when `Error: ` is blank)
   - **After**: With a non-empty last error (in `last_error()`, skipping bare `"Caused by:"` lines and leading `N: `
     cause indices, joining message and causes with `": "`, and returning `None` if empty; in `ensure_running()`,
     omitting `.` before `Log:` when `{error}` already ends in `.` or `…`):
     `"the managed local supervisor exited during startup ({status}) — {error}. Log: {log}"`; with no error:
     `"the managed local supervisor exited during startup ({status}). Log: {log}"`
   - **Why**: Composed-string hygiene and jargon removal — replaces OS-process jargon (`managed supervisor child`,
     matching sibling `managed local supervisor`), removes stacked colons (`with exit status: 1` ... `Its last error:`
     ... `Caused by:`), fixes the unpunctuated `... Caused by:` run-on and empty `Error: ` edge case, drops robotic
     back-to-back `Its ... Its ...` sentences, surfaces the failure reason before the long log path without gluing a
     period onto the filename, and prevents doubled periods (`..` / `….`) (spec: `R-WEQAE`).
