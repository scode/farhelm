# Require a visible permission question before Escape refuses it

## Settled request

- **Require a visible permission question before Escape refuses it.** An ask first drawn behind an approval card must
  appear uncovered before Escape can refuse it. Preserve Escape stopping a running turn and the existing answer guard
  under R-WSGMQ and R-N40W8. From plan `stop-first-then-clear`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, constrain only Escape's standalone `StopTarget::Request` path. Use
existing presentation evidence for the same ask content and connection. A draw under any waiting approval card does not
establish visibility. Retain the live card check. Consume a blocked press without falling through to another target or
help. Preserve ordinary priority, including stopping an open turn while a card waits. An uncovered presentation permits
immediate Escape refusal. Do not impose the 400 ms option-answer delay on Stop or bypass it for answers.

In `crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs` start with a card already waiting, then present a fresh
ask with no turn. Remove the last card and press Escape before presenting the uncovered frame. Assert no request, answer
or other action. Release, present and press again immediately. Only that request is refused. Test a changed request,
reconnect, multiple cards, held repeat, an open turn, focused-answer return and ordinary guarded answers separately. No
Enter behavior changes.

## Running this goal

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Check only the nearest Git worktree or jj workspace, including a Git file.
On mismatch stop before writing anything, including a log, and report the wrong checkout. Paths are relative to that
root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/require-visible-escape-target` record with `cargo xtask records path plan/require-visible-escape-target`. Invoke
`agent-resumeable` with the resolved absolute path of its `log.md`. Start fresh if absent. Otherwise read it all,
reconcile the checkout, open PRs and latest decisions under steps 5–7 and resume. Keep handoff material in the record's
`notes/` per `plans/.agents/outside-files.md`, “Files outside the repository”.

Immediately after the resume protocol, before delegating, run the mandatory `scode-build-goal` resource watchdog.
Resolve the skill's `scripts/watchdog` with realpath. Keep `farhelm-plan-require-visible-escape-target-watchdog.json` in
the parent directory of the executing checkout, outside the record. Follow the skill's “Resource watchdog” instructions
in full, including verification, callbacks, fallback and shutdown. Reconcile prior handles, start your own observer
before the sampler and log handles and paths. Sample memory and disk every 60 seconds at default thresholds, covering
checkout, home, system temporary directory, status directory, private work area and any additional build or worktree
filesystem. Check before each launch and at boundaries. Pause launches on shortage or monitoring failure, reclaim only
owned resources or restore monitoring and require a passing check before resuming. Log unresolved blockers. Stop owned
monitors on close.

Use explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to weaker models or lower effort. Consider same-model, same-effort help for
bounded independent work in separate workspaces when useful. You own integration and PRs. Required reviews are exempt,
including the resume check, Blocked question and report cold reads, spec-compliance and user-facing text reviews in
`plans/AGENTS.md`, “Sub-agents this file requires”. Use `scode-harness-shellout` for unavailable native reviewer models.

Before a substantial departure or repeated repairs, get a fresh scope review at your model and effort. Supply the
request, decisions, outline, diff, proposed departure, why it is needed and the simpler alternative ruled out. Have the
reviewer identify excess scope and duplication, trace each substantial mechanism to a requirement, compare reuse, narrow
generalization and separate implementations including costs and contract differences, and propose the smallest coherent
design. Challenge planner assumptions, flag close calls and simplifications that would break requirements. Report
concrete alternatives or no issues to a private file without editing code or VCS state. Delegates leave unapproved
extensions undone and report checks and gaps. Drop needless machinery.

Never ask questions or offer more work in conversation. Decide routine forks and log consequential choices and
alternatives as DECISION. Continue independent work. For an uncovered scope change, weakened guarantee, omission or
required decision, follow step 10 to block. A review or log cannot grant approval. Put things to know and possible
follow-ups in the report.

## Delivery

Aim for one small draft PR. Use `jjstack` for a linear stack on `main@origin` or resume only this plan's open PRs per
step 6. Stay on that base through delivery. Use `plan/require-visible-escape-target/<nn>-<short-name>` bookmarks.
Restructure the owning PR, including resumed work, for corrections. Check the claim and push records before each
bookmark push per step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`, website docs
pages and screenshot specs alone.

Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Route actual paths before
edits and check the resulting specs. Remove the covered `TODO.md` entry in the last code PR. In the fixing PR remove any
open `review_feedback_queue/` item explicitly fixed, narrowing partial items to outstanding cases under its AGENTS.md.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Give the checkout
root, range or bookmark, goal, private findings path and, for tests, the full test-authoring checklist verbatim. Check
correctness against acceptance criteria, missed cases and invariants, design fit, simpler options and idiomatic code.
Report most severe first with file, quoted code, problem and smallest fix. Change nothing else, including VCS state.
Resolve findings before moving on.

Done when all PRs exist as open drafts, pass their gates and together satisfy the goal and latest `## Decisions`, if
any. Decisions override conflicting plan text. Report delivery is the executor's closing step.

## Spec compliance

### Must honor

- R-WSGMQ in `CONTRACT/agent-cli-approvals.md` and R-N40W8 in `CONTRACT/direct-agents.md` require an uncovered displayed
  request and retain the answer guard.
- R-K1HWE, R-DBDAA, R-ATSYP and R-TS3VJ distinguish request refusal, turn stop and frame identity.
- R-X7RG1, R-G9KB0, R-YT23K, R-REG31, R-6V6DF and R-B6QNX preserve key routing and presentation guards.

- R-MJM9P — A consumed press leaves help up.
- R-Y35VV — Waiting cards do not capture the editor's keys.
- R-MG4R6 — Match ask content including ordered choices, excluding observation time.
- R-HCKBW — Name only the target shown and retain turn cancellation semantics.

- R-569FE — prevent an accidental refusal on a covered request.
- R-KJ5VF — keep equivalent operations consistent.
- R-P1QYF — preserve focus return from a card without answering it.
- R-7H6BW — preserve the held flag check in the binding.
- R-P8XKC — preserve Enter and its answer conditions.
- R-A70GF — keep blocked presses out of sent-action tracking and never replay stops.
- R-2G0T3 — preserve request identity across reconnect without reusing old presentation.

- R-CZFGC — Parked chat accepts no input and needs fresh presentation on return.
- R-TA0MY — Keep observing the current store across UI resets.

### Must change

None. The existing rules already require the request shown. Enforce that condition for the first covered draw without
changing any permission or approval rule.

### Concern checks

This changes desktop interaction only. No taught CLI or agent terminal output changes. The permission boundary is
involved under R-WSGMQ and R-N40W8. The existing visibility condition is enforced with no new trust decision.

R-3BX7G and R-6D400 are no because wire formats, host negotiation, replay and fixtures stay unchanged. R-ZM4W8 and
R-QMPWJ are no because nothing persisted, read across restarts or required by older sessions changes. R-RDJKN and
R-C5698 are no because release sites, feedback, bundle and install or update layouts stay unchanged. No new connection,
credential flow, trust choice, destructive action or per-harness or provider branch.

Run the whole-stack spec review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted change needing
maintainer approval unless a decision covers it. Verified local text and spec corrections do not restart ordinary code
review, scope reassessment or unaffected runtime checks. Follow step 11 for the final wording review where applicable.

## Release note

No release note now; ask during the release.
