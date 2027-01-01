# Pin down how Restart works today

## Goal

Restart has two implementations: one for an agent running in a terminal and one for an agent shown as a chat. The effort
in `efforts/replace-agent-in-place.md` merges them, then builds Replace on the result. Before any code moves, this plan
finds out exactly how the two differ and adds the tests that would catch a move that changes something. It is milestone
1 of that brief. Read the whole brief first. It explains the objective, and why this comes before everything else.

Nothing users see changes. Product code changes only by test hooks, as "Tests" allows.

Accepted when:

- The brief has a section, "Findings: how the two Restarts compare", that goes through Restart step by step and says for
  each step what each kind of agent does, what the two already share, which test covers it, and for each difference
  whether it is required, an accepted gap, apparently accidental or unresolved, and why.
- Every point where a Restart can fail or be refused after it has begun to affect anything is in that comparison, with
  what is left behind, as "What to compare" asks.
- Each gap in the steps that milestones 2 and 3 will move has a new test, or a sentence saying why not (not practical,
  looks like a bug, or nobody could notice) and what is at risk without one.
- The report answers the brief's question for this milestone: do the differences still support merging, and should any
  be fixed first?

## Decisions already made

Settled with the maintainer:

- One milestone is planned at a time, and the effort is reassessed after each. Don't start on milestone 2, and don't
  prepare code for it.
- Each PR is reviewed by a fresh Opus agent at high effort and, in addition, by a fresh GPT 6.3 Astra agent at high
  effort.
- This plan waited for `agent-replace` and `agent-session-launch-settings`, which landed on 2027-01-01. They changed
  Create, Delete and Replace, and neither of the supervisor's two Restarts. The helm's reply to an agent's own
  `farhelm agent restart` now carries saved launch settings, which is outside this comparison. Trace main as it is when
  this plan runs.
- No release note for this plan. The effort gets one release note when it is finished.

Planner's choices:

- The comparison goes in the effort brief because the next milestones are planned from the brief, and a plan file is
  deleted once its report is approved.
- A bug found on the way is recorded, not fixed. Fixing it here would hide a behavior change inside a plan that promises
  none, and the maintainer decides which to fix before merging.

## Implementation outline

### What to compare

`restart_session_named` in `crates/farhelm-supervisor/src/service/core.rs` runs the opening checks for both kinds of
agent and hands a chat over partway through. Terminal Restart continues there, in `relaunch` and `publish_relaunched`,
with its host handling in `service/core/host_restart.rs`, `host_launch.rs` and `host_handover.rs`. Chat Restart is
`restart_direct_session` in `service/core/direct_agents.rs`, which also holds a chat's host handling and its recovery at
supervisor startup. Both use `service/sweep.rs`, `service/launch_artifacts.rs` and `service/session_hosts.rs`.

The two run their steps separately but call some of the same code: the request handler that owns the whole Restart,
`detach_for_restart`, `relaunched_entry_with`, `restart_reply`, and `begin_relaunch_named` and `abort_relaunch` in
`crates/farhelm-supervisor/src/store.rs`. Say at each step what is shared already and what each caller adds, so that
milestone 2 doesn't wrap something that exists once.

Trace these steps in both, in the order each really runs them. A difference in order is a finding too.

1. The locks and opening checks: the shared ones, then each kind's own checks and preparation between the handoff and
   the stop (folder, what to resume, credentials, command and version, scope, Claude's preparation, a Codex goal). List
   them in order, and say which run before step 2, which after it, and what is held across the stop. Match existing
   tests to all of them, and cite a test of a shared check once for both kinds.
2. Dealing with hosts and processes left over from earlier launches.
3. Checking what the user agreed to stop, and closing the old agent to further input.
4. Stopping the old agent, sweeping its processes and collecting its history.
5. Checks repeated after the stop, and choices first made there, such as Claude's fresh start and a conversation that
   was reported late.
6. Recording the new launch in the database, with what that keeps, clears or saves beside it: launch settings,
   conversation, chosen model and effort, and the notification about a dropped conversation.
7. What others see meanwhile: whether the session stays listed and with what status, when its viewer is detached and
   told why, and what happens to open tabs and to requests that arrive.
8. Starting the new agent and confirming that it started.
9. Publishing the result.
10. Ending the old host and removing its files.
11. The reply, and what it describes.

Compare plain Restart, Restart with and a named conversation wherever they behave differently. Restart with and plain
Restart can carry identical settings and still differ: a model chosen during a chat survives only the plain one.

For failures, cover at least:

- refused before the stop;
- stopped, but the old processes can't be confirmed gone;
- stopped, but refused or failed before the new launch was recorded;
- the start definitely failed, and putting the old record back worked, failed, no longer applied, or on purpose left the
  session launching because a later launch's host was kept (R-H47Y8);
- the start can't be confirmed either way;
- the new agent runs, but that couldn't be saved;
- published, and then ending the old host or building the reply failed;
- the session deleted meanwhile, an orderly supervisor stop, and the client disconnecting;
- the supervisor dying after the stop but before the launch is recorded, between recording and publishing, and after
  publishing but before the old host is ended.

For each, say what is known about the old and the new processes, what the database says, what the session list shows,
what history survives, and what the next Restart or supervisor start does. Say whether a user can cause it or only an
injected fault can, and where one can't happen for a kind of agent.

**Look for a rule before calling a difference accidental.** Many are required or are accepted gaps, and the rule says
so. Cite its ID. "Accidental" means that no rule states the difference. Examples to start from:

- history that can't be read: a chat refuses while its host still holds the conversation but goes ahead without it once
  that host is gone, and a terminal starts empty (R-8Y3CF, R-KZ016, R-KTME5);
- a session deleted during the Restart (R-9A5TQ), and the next Restart after an ambiguous failure (R-NKQG2);
- a failed start that can't be undone (R-DCCV6), and a chat's undo in general (R-BQ832);
- a conversation that changes during the stop (R-BPTZ2);
- what the next supervisor start makes of it (R-HQJ57).

`efforts/failed-restart-cleanup.md` describes one more: when it isn't confirmed that the failed start's new host has
ended, a terminal's cleanup can stop before the process sweep, while a chat can finish the sweep and still has to keep
the new agent marked as launching. A rule and code that disagree are a finding. Don't settle it.

### Tests

Many tests of failed and refused Restarts exist already. Start from two indexes: the "restarting host agents" entry in
`.agents/validation.md`, and the `enforced_by` lists of the rules under "Spec compliance". The tests are in the
supervisor crate (`service/core.rs`, `service/core/` and its `tests/`, `service/handlers.rs`, `service/teardown.rs`,
`direct_agent/runtime/tests.rs`, `store.rs`) and in `crates/farhelm/tests/e2e/`, mainly `host_relaunches.rs`,
`restart_with_resume.rs`, `restart_under_concurrency.rs`, `host_terminals.rs`, `terminal_tabs.rs` and
`direct_agents.rs`. Those end-to-end tests use fake agents and count as coverage. Search for others before recording a
gap.

Read a test before counting it: its name isn't evidence. A test of a helper's decision doesn't cover what Restart does
with that decision. The earlier effort says that its own tests stop there. Record a gap only when no existing test would
fail if the step were broken.

Put new tests beside the existing ones and use their fixtures and assertion helpers. Where the same case applies to both
kinds of agent, write the two tests so that a reader can see they check the same thing. Don't build a shared harness
that runs one test body against both: that is the abstraction milestone 2 has to earn. Extending an existing test is
fine. The tests from `efforts/failed-restart-cleanup.md` stay as they are.

Put the effort where code will move: each kind's own checks in step 1, step 2 onward, and the failures. Assert what the
user or the next Restart would notice (which agent runs, the stored launch and conversation, the history, whether
Restart is offered, the launch record), and not which functions ran, since those will change. In the shared opening
checks, add a test only where a check treats the two kinds differently. Don't add a test for something already covered,
for a case no user or later milestone could notice, or only to make the two kinds look symmetrical.

Each new test states its premise and asserts something that tells the competing outcomes apart. Where that isn't
obvious, break the product code it protects, see it fail for the expected reason and log what was broken. Do that in a
checkout where nothing else is running. jj records the change whenever it runs, also when a remote test run ships the
checkout. That is fine as long as the change is undone before you commit or push. Before each push, check that the diff
has no product code other than an allowed hook.

If a case can't be reached otherwise, look first for an existing hook in `FaultHooks` (`service/core.rs`), or a database
trigger like those existing tests use to refuse a write. If neither works, add a hook to `FaultHooks` and the call that
runs it. It must do nothing when not installed. To stand for a crash, it may make Restart return at that point without
cleanup, as `HostRestartFault` does for a terminal. That needs no scope reassessment. If a case needs more than that,
record the gap.

Don't write a test that asserts a behavior you believe is a bug. Record it in the findings instead, with what a user
would see and how likely it is. Several Restart bugs are already recorded in `review_feedback_queue/`. Look there first,
and name the item instead of reporting it as new.

When a new test directly pins a rule, add it to that rule's `enforced_by`. If the "restarting host agents" selection
wouldn't pick up a new terminal test, extend it.

Not wanted: refactoring, renaming or moving product code, a new fixture framework, tests of Replace, or tests with real
agents.

### The findings section

Write it for somebody planning milestone 2 or 3 who hasn't read the code. Name functions and tests, not line numbers.
Keep the comparison to one table, or a few small ones, and give a difference its own paragraph only when a table cell
can't carry it. End with the differences that look accidental, the gaps left untested, and open questions. Name this
plan, `pin-down-restart`, in the section, so that a follow-up can find it.

Edit nothing else in the brief. Leave `Status:`, the direction, the decisions, any `## Review of pin-down-restart`
section and new TODOs to plan review. Run `python3 -B scripts/todo-picker.py check` afterwards.

### PRs

One PR: the tests, the findings section, and the removal of the TODO entry "Pin down how Restart works today, before
merging its two implementations". If the tests are too much to review together, split by step and not by kind of agent,
so that matching tests stay together: first the steps from recording the launch onward, which milestone 2 moves, then
the earlier ones, which milestone 3 moves. The last PR carries the findings and removes the entry. If more than about
twelve new cases look necessary, run the scope reassessment before writing them. Use `test:` as the type. It needs no
changelog fragment.

## Requirement sources

- **The maintainer's request**, for the effort: "can we have a single implementation that just does this, that we try to
  get right, that is reused by all three of restart, replace, and replace with?" and "I want to schedule one plan at a
  time and re-visit after each". For this plan, the TODO entry above.
- **The repository:** `.agents/test-authoring.md` for tests, `efforts/AGENTS.md` for what a research plan writes in a
  brief, and the rules under "Spec compliance".
- **The planner's choices** are marked as such above. Challenge them if they get in the way.

## Running this plan

### The checkout

The plan runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). Never try an
enclosing one after the nearest fails. First confirm that one of its remotes points at that repository. If none does,
stop before the resume protocol, write nothing, and say that the plan must be started from a checkout of the project.
Every project path in this file is relative to the checkout's root.

### Resume protocol

The working log is the record `plan/pin-down-restart`. After claiming the plan, run
`cargo xtask records path plan/pin-down-restart` from the checkout root and use `log.md` in the directory it prints
(`plans/.agents/outside-files.md`, "Files outside the repository"). Right after the checkout check, invoke the
`agent-resumeable` skill with that file's absolute path. If the log exists, read it and resume where the previous holder
stopped, checking its claims against the repository and the plan's open PRs, which win. If it doesn't exist, this is a
fresh start. `plans/.agents/executing.md`, "Executing one plan", governs claiming, pushing, blocking, delivering and
closing.

### Execution mode

No-workhorse. Never send a unit of your own decomposition to a weaker model or a lower effort than your own. Never
invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this file is
the maintainer's instruction to stop it. Sub-agents at your own model and effort are fine where they finish the work
sooner at the same quality: tracing the terminal and the chat Restart separately suits two of them. Agents that could
conflict may use separate worktrees or jj workspaces whose results you merge back. You own every PR.

Exempt from the rule against delegating: the sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists
(the resume check, the cold reads, the whole-stack spec-compliance review and the user-facing text review), the per-PR
review gate and the scope reassessment review. A model with no native sub-agent type is launched through
`scode-harness-shellout`.

### PR discipline

Use the `jjstack` skill, on `main@origin` or on this plan's own open PRs when it resumes, never on another plan's.
Bookmarks are `plan/pin-down-restart/<nn>-<short-name>`. Correct a PR by restructuring it, not by stacking a correction
on top, including PRs that an earlier run built. PRs stay drafts. Never mark one ready and never merge. Follow
`AGENTS.md` for commit messages and validation. Never edit `plans/`, the docs pages under `website/src/content/docs/` or
`scripts/docs-shots/`.

### Review gate

Before a PR is finished, have it reviewed by two fresh-context agents that don't see each other's findings: one Opus at
high effort and one `gpt-6.3-astra` at high effort. These models and efforts are demands, and every PR needs both. Retry
one that can't be reached. Never substitute another model or deliver without both. If one stays unreachable, treat it as
an operational failure or a block, as `plans/.agents/executing.md` says. Give each the checkout root, the commit range,
this file's path, a findings file of its own, the full text of `.agents/test-authoring.md` pasted into the prompt, and
this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Apply the whole of `.agents/test-authoring.md`,
> supplied here verbatim, to the tests. Check the findings section against the code: open the functions and tests it
> names, look for a step, failure or difference it misses, and challenge every "needed" and "accidental". Report
> findings to the named file, most severe first, with the file, the quoted code or text, what is wrong, and the smallest
> fix. Edit nothing and touch no version-control state.

Address what they find before moving on.

### Scope reassessment

Before a substantial departure from the outline (a product code change other than an allowed test hook, a new fixture
layer, many more tests than the gaps call for), run a fresh-context review at your own model and effort. Give it the
request, the decisions, the outline, the current diff, and the proposed departure: what changed, why it's necessary, and
which simpler alternative was ruled out. Do the same when the same piece keeps failing review, before another round of
repairs. Its charter:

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

A reviewer can't authorize a change to product behavior.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's `scripts/watchdog`
and keep it running until the plan closes. Follow that skill's "Resource watchdog" section in full for your harness:
observer first and then the sampler, the proof on throwaway status files, `check` before every launch of a build or
agent, what to do on an alert or a stale monitor, the fallback, and stopping it at the end. Resolve these yourself,
since this file holds no absolute paths:

- the status file is `farhelm-plan-pin-down-restart-watchdog.json` in the parent directory of the executing checkout;
- the watched paths are the checkout root, the home directory, the system's temporary directory, the status file's
  directory, your scratch directory, and any worktree or build directory on another filesystem;
- the interval is 60 seconds, with the script's default alert levels.

On a shortage, launch nothing new, remove build leftovers and worktrees this run owns, and wait for `check` to pass.

### Decisions and questions while running

Log every decision that could reasonably have gone another way in the working log, labeled DECISION, with the
alternatives.

Nobody is watching. Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
routine forks within this scope and log them. Something only the maintainer can decide is a block
(`plans/.agents/executing.md`, "Executing one plan", step 10). A need to change what the product does is one. Finding a
bug isn't: record it and go on. Things worth knowing and possible follow-ups go in the report.

### Validation

Choose checks per `AGENTS.md`, "Tests and validation", and `.agents/validation.md`. At least: run the new tests and the
existing Restart tests around them through `python3 scripts/record-test-run.py`, inspect the output for `SKIPPED`,
repeat new tests that depend on timing, and run `python -B scripts/check-test-sleeps.py`,
`python3 -B scripts/todo-picker.py check`, `dprint check` on the changed files, and `python3 -B scripts/spec-for check`
when a PR edits a spec file, adds a file or changes a rule-ID citation.

### Done

The plan is done when every PR exists as an open draft and has passed its review gate, the findings section is in one of
them, the TODO entry is gone, and the latest `## Decisions` entry, if any, is satisfied. Then close per
`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12. In the report, reassess the effort: answer the
question for milestone 1, name any difference to fix before merging, say how the findings change the size or risk of
milestones 2 and 3, and recommend how much to plan next, or stopping.

## Effort

`efforts/replace-agent-in-place.md`

## Spec compliance

Reviewed at planning in two shards on the drafted plan. Nothing needed the maintainer. The review found one wrong claim
about a required difference, missing test files and rules the comparison has to check first. It was reviewed again in
two shards on 2027-01-01, against main after the two plans named under "Decisions already made" had landed. That found
only corrections to the list below. All are made.

The execution-time review runs once on the whole stack (`plans/.agents/executing.md`, "Executing one plan", step 11),
and `.agents/spec-compliance-review.md`, "Repeating a review", decides whether any of it is repeated. A rule change that
isn't listed here and needs the maintainer is a block.

### Must honor

The comparison is checked against these, and no test may contradict them. The words beside an ID only say what it is
about. Read the rule, since most have exceptions.

- What Restart opens, and when it is refused: R-2S4A6 (what a Restart may change), R-75ND8, R-3XDE5, R-KFY26 (its own
  conversation or a refusal, except when Claude's file is missing and no finished turn was recorded), R-8J5JV, R-F9K19,
  R-RG0ME (refused before anything stops when there is none, and what naming a conversation bypasses), R-KA324 (a Codex
  goal is checked before and after the stop), R-RQBTB, R-MJ1HM (Grok), R-GF2WF (a sealed sandbox), R-19H3A, R-QK3AE (a
  bad or changed launch), R-C34JG, R-1DHJ0, R-0GZCQ (the reason given), R-A6JEC, R-S249S (a chat that can't continue, or
  has no confirmed conversation), R-RASGT, R-3J0VK, R-D2NYC, R-VE4WN (folder, seal, program and replacement launch
  checked first), R-ZVWEX, R-SQYV8, R-FXQYA (managed credentials).
- Consent: R-ZHVGQ, R-2AHS7, R-9BG71, R-BB0YW, R-CVRP0, R-CYAAA (no work is stopped without it; checked again after
  leftovers are settled, except for a recovered chat with no live connection), R-MSEN9, R-D5TWK (it never covers a Codex
  goal, which has its own question), R-SBZ3E (a refusal leaves the current agent and the tabs alone, but leftovers may
  be settled by then), R-B9YFG, R-CRBR1 (a Restart an agent asked for).
- Leftovers and the stop: R-RZ3CE, R-R68CG, R-9QPBX (a terminal settles only launches newer than the host it holds, or
  all of them when it holds none, a chat every one but the host it holds, and tabs are left alone), R-KSHJ6 (left by an
  agent that ended by itself), R-6EZDQ, R-A2RY0, R-TMNM3, R-KQHJK (the old processes are confirmed gone first), R-6EKEX
  (a host that can't be used is never treated as gone), R-X6EM7 (an unreadable host is left running), R-66XZH (the
  terminal host's protocol only grows).
- Decided after the stop: R-31KTP, R-0ZB62, R-XV9Y4, R-NEB0H, R-3NW63, R-K0Y45, R-D91AD (Claude's saved-or-not choice),
  R-8G7M0, R-BPTZ2 (a conversation that changed).
- History: R-E956A, R-817Q5, R-KTME5, R-8Y3CF, R-TK73X, R-0HQSX, R-ATSYP, R-ACCKR (undelivered messages are kept, never
  resent).
- Recording and undoing: R-5P8S9, R-2VF7V, R-D2PVJ, R-CMP9H, R-ZRWZT, R-N0C8H, R-C0AHZ, R-KZ016, R-RZQAY, R-H47Y8,
  R-ZWW0Y (only a definite failure restores the previous launch), R-K9YVJ, R-7ST9B, R-BHV21 (a named conversation: the
  old one is kept until the new run reports, or cleared when it can't report), R-MMHAC, R-Y1EFX, R-MK6MW, R-7BV4B,
  R-Q9024, R-P3SAJ (when the saved conversation and its evidence are kept, cleared or put back), R-BQ832, R-DCCV6,
  R-K32D7 (a chat's undo).
- Starting, publishing and replying: R-VYRDE, R-PDDWJ, R-8570K (always a new host), R-MQEMM (launch credentials are read
  again), R-J75PP, R-46B1R, R-RS0C3, R-Z1G1R, R-CBH9A (viewers and tabs), R-5S878, R-B1H60 (when the old host ends),
  R-YDY4Q, R-4TAK1 (no new agent stays connected past an orderly stop), R-54KKX, R-PHAQ3, R-MQYER, R-NMG3V (the reply,
  and what listings show), R-S6GA7, R-CWTPV (the supervisor finishes an accepted Restart), R-1QVQG, R-N7GHQ (the session
  list never waits).
- What is shown afterwards: R-A2A3P, R-2FVZK, R-Y0HXW, R-NDD3T, R-ZKTPS, R-20VZQ, R-RSKP3, R-5SAXR.
- After a supervisor restart: R-HQJ57, R-H2XE3, R-SC37A, R-PJ6RK, R-6BT3F, R-TTSY5, R-W2DBV, R-SQ6T4, R-7T76F, R-3QJK3
  (the retry for a deleted session's failed Restart).
- Kept or not repeated: R-FGZ0Q, R-TNJT3, R-9MZ90, R-P62NG.
- Accepted outcomes, reported as decided and not as bugs: R-9A5TQ, R-NKQG2, R-SBF9G, R-XJFA6 (a supervisor crash at one
  exact moment, or two rare faults together, within the limit R-5CAC5 sets), R-GC9N8 (an OS crash forgets the newest
  conversation), R-K9YVJ (a plain Restart before a named one's first report), R-7YANS (an undo doesn't restore Muse's
  pin), R-V496Y (a runtime stopped while encoding), and the slow reply in R-B1H60.
- How the work is done: R-A91E5, R-TPVZ8, R-JYCGP (tests use real hosts and bind conversations through the test seam),
  R-20YJ5, R-WKWRY (fixtures don't ship, clippy stays clean), R-48XTJ, R-7NVTN (no harness branches in shared code, no
  new startup sweep), R-STXSN, R-F64VS (code and rules that disagree are raised, not settled).

### Must change

None.

### Concerns

- Older or newer components (R-3BX7G), running hosts and their formats (R-6D400), the release site (R-RDJKN), what
  survives a restart (R-ZM4W8), sessions from an older Farhelm (R-QMPWJ) and installing or updating (R-C5698): no. Tests
  exercise these and change none. Milestone 2 will have to answer yes to R-QMPWJ.
- Commands or output that agents see, outbound connections, credentials, trust, destructive actions, and branches on a
  particular agent or provider: no.
- Short UI operations: not applicable, since there is no UI.

## Release note

No release note needed.
