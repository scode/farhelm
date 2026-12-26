# Protect live chat on a refused Restart

## Request and settled scope

- **Test that a refused Restart leaves a running chat agent connected.** Remove or repoint its working folder, request
  Restart and verify refusal and continued contact with the original agent. The terminal test cannot catch a change that
  moves chat's own folder checks after teardown (R-2S528, R-RASGT). Use the existing direct-agent tests in
  `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`. From plan `tests-supervisor-sessions`.

The maintainer adopted Q1 in `product-council/decisions/2026-12-26-tests-supervisor-sessions-review.md`. Limit this plan
to the entry above.

## Proposed implementation and acceptance

Add a regression test in the named file. The terminal test covers another call site. Protect the order in
`restart_direct_session` without changing production behavior, adding hooks or covering unrelated timeout cases.

1. Reuse the live direct session setup in `a_restart_refused_by_an_earlier_host_keeps_its_runtime_and_stops_nothing`.
   Allow the fixture to supply the stored working path and its real canonical launch path before insert and reload. Keep
   other callers' defaults. Use a private temporary alias to an existing directory. Establish a restartable captured
   conversation, connected idle runtime, observable scope and attached viewer. Omit the earlier-host conflict.
2. In separate cases remove the alias or repoint it to another searchable directory. Request ordinary Restart with
   permission to stop the running agent. Verify the specific missing-path or changed-target error names the folder. An
   earlier consent or unrelated refusal must fail the test.
3. Before cleanup compare the published handle with the original, still open and connected. Use the existing viewer
   input probe without reattachment. Send a normal prompt through that same viewer and observe a fresh `SH_AGENT` echo.
   A local refusal of a nonexistent permission request alone can't show the agent is still connected. Assert no scope
   signal and no generation change. Keep the test deterministic using existing readiness helpers. Prove it detects
   teardown before admission and run the focused direct-agent refusal tests. Add the test to R-2S528 enforcement for the
   missing-folder case, retaining existing coverage. Don't claim a permission-denied test.
4. Correct the R-JYCGP summary below in the test PR. Keep the existing stored capture fixture and verify its
   conversation matches the live agent's report.

## Running the goal

First verify the nearest Git worktree or jj workspace containing the session (a .git file counts) has a remote for
`scode/farhelm` on GitHub. On mismatch stop before resume, write nothing, and report that the goal needs a Farhelm
checkout. Never try an enclosing checkout. Paths are relative to the checkout the executing session runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claim resolve record
`plan/chat-restart-missing-folder-test` with `cargo xtask records path plan/chat-restart-missing-folder-test` per
`plans/.agents/outside-files.md`, "Files outside the repository". Invoke `agent-resumeable` on the resolved absolute
path of its `log.md`. An absent prior log means a fresh start. Otherwise read it all and resume, reconciling the current
goal and Decisions, working copy and actual open PRs per steps 5–7. GitHub settles what was pushed. Keep handoff
material in the record's notes and follow "When records are pushed".

No-workhorse mode is required. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Send no implementation work to weaker models or lower effort. Consider bounded same-model,
same-effort parallel work when it saves time without costing quality, in separate checkouts or jj workspaces. Integrate
it yourself. Use native agents where available and `scode-harness-shellout` otherwise. The independent reviews below and
all checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt and retain their prescribed routing,
including resume verification, cold reads of blocks and reports, spec review and applicable wording review.

### Resource watchdog

Immediately after resume setup and before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with `realpath`. Use `farhelm-plan-chat-restart-missing-folder-test-watchdog.json` in the parent directory of the
executing checkout, outside the record. Reconcile prior monitors from the log and heartbeat. Stop an earlier live
sampler for this plan by its handles or verified status PID before starting your own. Log handles, paths, delivery and
state at every handoff. Ignore other runs' callbacks. Without Deno pause launches until it is available.

Use `sample --status <file>` every 60 seconds with one `--path` each for checkout, home, system temporary directory,
status directory and session scratch. Restart with any worktree or build on another filesystem added. Use default alerts
(disk below 5 GiB or a quarter on volumes under 20 GiB, or below both 10% and 20 GiB, memory including cgroups below
both 10% and 4 GiB). Expect the initial shortage, each further quarter lost and recovery.

In each session verify delivery first on disposable scratch statuses with `--interval 5`. Require ALERT from
`--synthetic-alert`, exit on killing a test sampler by its status PID, and STALE within two intervals of a missed sample
with `--stall-after 2` and observer armed first. Stop test runs. In Claude Code run `observe --status <file>` then
sample under separate maximum-duration Monitors. Act on every line. On expiry rearm both observer first and check. Exit
is failure. In interactive Codex use skillette's `skillette-codex-wake-on-exit` for two runs, observer first with
`--exit-on-event`, then sampler. Acknowledge exit 10 at turn end and rearm the observer. On STALE stop the hung sampler
by handle, attend to its stdout log alerts and restart it. Check after arming. In exec, with no mechanism or failed
verification, log why and sample in the background with mandatory checks. Never poll.

Run `check --status <file>` after startup or recovery, before every workload and at returns, PR boundaries and handoffs.
ALERT, WORSE, stale heartbeat, exit, ERROR or failed check pauses launches until healthy. Free owned gated worktrees and
caches or wait for or stop the responsible delegate. Stop a hung sampler before replacing it. Log an unresolved shortage
or repeated startup or source failure as a blocker and retry no sooner than the next natural boundary. Check on
RECOVERED or FRESH. Stop owned monitors at step 12 using TaskStop, wake-on-exit stop or the owned fallback PID.

### Scope and review

Use `jjstack` for a linear stack of small draft PRs. Expect one coherent PR with tests. Use
`plan/chat-restart-missing-folder-test/<nn>-<short-name>` from step 6's `main@origin` or this plan's own resumed stack
only. Stay on that base through delivery. Restructure corrections into their owning PRs including earlier runs. Verify
the claim and push records before each bookmark per step 9. Never mark ready or merge. Only queue commands move state.
Never edit `plans/`, `website/src/content/docs/` or `scripts/docs-shots/`. Remove the named TODO in the last code PR.
Remove or narrow any covered `review_feedback_queue/` item in the fixing PR.

Apply `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Code rules" and "Tests and validation", including the
documentation pass and test evidence requirements. Follow step 8 for worker settings and release notes. Route actual
paths with `scripts/spec-for` before editing. Keep rule summaries conservative, check history, update enforcement
references, and check manifests and mapped pages without editing docs prose.

Before finishing each PR launch one independent fresh-context **opus high** reviewer. Supply this goal, runtime checkout
root, exact range or bookmark, named private findings file, and `.agents/test-authoring.md` verbatim for test changes.
Review correctness against acceptance criteria, bugs, missed cases and invariants, design fit and simpler alternatives,
and language idioms. Report most severe first with file, quoted code, fault and smallest fix. Edit nothing else and
touch no VCS state. Resolve findings before proceeding.

Before substantial departures or another round of repeated repairs, get a fresh review at your model and effort. Reuse a
suitable independent checkpoint. Supply the original request, decisions, outline, diff, proposed departure, why needed,
simpler option ruled out and private findings file.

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

Keep delegates within the outline. Have them report unsupported dependencies, checks and unfinished work at handoff.
Drop needless machinery. Log consequential choices and alternatives as DECISION as they arise. Never ask or offer
anything in conversation. Decide routine forks and log them. Put things to know and possible follow-ups in the report.
Without a settled fallback for expanded scope, weakened guarantees, omitted requirements or missing authorization,
continue independent work and block dependent work per step 10. A review or log cannot grant approval. Remove excluded
work and gates if scope is reduced.

Done when all acceptance criteria and the latest `## Decisions` are satisfied and all draft PRs exist and have passed
review. Decisions override this body. Report delivery and close follow separately.

## Spec compliance

Follow `plans/.agents/executing.md`, "Executing one plan", step 11 for one whole-stack spec review and applicable final
text review. Apply `.agents/spec-compliance-review.md`, "Repeating a review". Verified local wording and spec
corrections do not restart code review, scope reassessment or unaffected runtime checks. Block at step 10 on an unlisted
rule change needing maintainer approval unless Decisions cover it.

### Must honor

- R-2S528 and R-0GZCQ require a concrete directory error while retaining the session.
- R-RASGT and R-7DQPY keep directory admission before start and the point-in-time permission limit.
- R-75ND8 and R-2S4A6 preserve directory and conversation on Restart. Exercise the stored canonical target, without
  claiming inode pinning.
- R-BQ832 keeps earlier-host settlement separate. R-MSEN9 and R-SBZ3E keep consent checks intact. Give consent to
  isolate folder refusal.

- R-CEY1Z, R-6EZDQ and R-9BG71 preserve manager admission, liveness and cleanup order.
- R-GKP1N and R-VFWW4 keep canonical alias checks and prohibit fallback to another folder.
- R-JB9SF, R-3VMY2, R-F9K19, R-8J5JV, R-3XDE5 and R-S249S require an eligible Resume offer for this conversation.
- R-H4XZZ, R-A6JEC, R-CWSC0 and R-CGZ9J use the harness's own capture and continuation path.
- R-4ANQM, R-ZHVGQ and R-2AHS7 preserve working-agent confirmation.
- R-N0Z5E, R-1PMHJ and R-K32D7 establish an adopted, connected idle run.
- R-GB343, R-ZE9PQ, R-HCKBW, R-05KGH, R-6A50T and R-J75PP keep direct viewer input bound to the original run.

- R-K6QFQ — Observe the existing host through its owning connection.
- R-JZ3D1 — Keep test resources private to the run.
- R-48XTJ — Preserve exhaustive harness and provider dispatch.
- R-650Q4 — Preserve ordinary prompt delivery and runtime-close exclusion.
- R-QEZRK — Use a fresh valid prompt ID.
- R-ATSYP — Use ordinary connected-session prompt delivery.
- R-ACCKR — Use an ordinary deliverable prompt to establish contact.
- R-RZ3CE — Keep earlier-host settlement separate from folder refusal.
- R-BB0YW — Preserve the final consent check before stop.
- R-SCDAF — Observe the agent's launch scope.

### Must change

R-JYCGP in `crates/farhelm-supervisor/src/service/core/INTERNALS.md`. Current “Restart-mechanics tests bind a
conversation through `record_conversation_for_test`, which exists only under `cfg(test)` and the `test-seams` feature.”
Replace with “Restart-mechanics tests that previously restarted a plain command fresh bind a conversation through
`record_conversation_for_test`, available only under `cfg(test)` or the `test-seams` feature.” This restores the scope
in the core history's “Restart only resumes” and the existing compilation guard. Routine wording correction, no new
decision. Leave production behavior unchanged. R-2S528 in `CONTRACT/process-cleanup.md` changes only its enforcement
references.

### Concerns

R-ZM4W8 and R-QMPWJ are no. A test uses current stored launch fields and a live viewer. It changes no reader, default,
persisted format, fixture snapshot, restart survival or running session requirement. The supervisor core and
direct-agent contracts govern this existing path. No public API or downstream behavior changes.

R-3BX7G and R-6D400 are no. Supervisor and long-lived host wire formats and handovers stay unchanged. R-RDJKN and
R-C5698 are no. No site, installer, updater, or Mac bundle changes. No new agent CLI or terminal behavior, connections,
credentials, trust decisions, destructive actions or shared harness or provider branches. No new file claims or docs
mappings expected. Verify against the actual diff.

## Release note

No release note needed.
