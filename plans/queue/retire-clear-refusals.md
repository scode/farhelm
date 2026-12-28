# Clear an obsolete /clear refusal when its cause ends

## Settled request

- **Clear an obsolete /clear refusal when its cause ends.** Track which obstacle refused the command. Retire that
  refusal on idle, an answered permission or question, or completion of a setting change or clear. Preserve other
  warnings. From plan `stop-first-then-clear`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, distinguish a local built-in clear obstacle from other
`clear_refusal` messages. Keep the existing `ClearObstacle` and its reason, following the `retire_settled_refusal`
pattern. Retire only the obstacle refusal when that cause ends or changes, without requiring another edit, retry or
redraw by the user. Check committed live transitions, local outbox changes and complete catch-up. An intermediate empty
snapshot proves nothing. Do not replace it with a refusal for a command the user never repeated.

Test work going idle, a permission or form answered, a setting or clear finishing, a different blocker taking over, the
same cause persisting and reconnect reconciliation. Include setup and waiting variants. Preserve draft and chips,
withdrawn picks, unrelated refusals, host errors, returned-message and cut-off action warnings. Verify no automatic
execution, change of eligibility, focus movement or change to an agent's own slash command.

## Running this goal

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Check only the nearest Git worktree or jj workspace, including a Git file.
On mismatch stop before writing anything, including a log, and report the wrong checkout. Paths are relative to that
root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/retire-clear-refusals` record with `cargo xtask records path plan/retire-clear-refusals`. Invoke
`agent-resumeable` with the resolved absolute path of its `log.md`. Start fresh if absent. Otherwise read it all,
reconcile the checkout, open PRs and latest decisions under steps 5–7 and resume. Keep handoff material in the record's
`notes/` per `plans/.agents/outside-files.md`, “Files outside the repository”.

Immediately after the resume protocol, before delegating, run the mandatory `scode-build-goal` resource watchdog.
Resolve the skill's `scripts/watchdog` with realpath. Keep `farhelm-plan-retire-clear-refusals-watchdog.json` in the
parent directory of the executing checkout, outside the record. Follow the skill's “Resource watchdog” instructions in
full, including verification, callbacks, fallback and shutdown. Reconcile prior handles, start your own observer before
the sampler and log handles and paths. Sample memory and disk every 60 seconds at default thresholds, covering checkout,
home, system temporary directory, status directory, private work area and any additional build or worktree filesystem.
Check before each launch and at boundaries. Pause launches on shortage or monitoring failure, reclaim only owned
resources or restore monitoring and require a passing check before resuming. Log unresolved blockers. Stop owned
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
step 6. Stay on that base through delivery. Use `plan/retire-clear-refusals/<nn>-<short-name>` bookmarks. Restructure
the owning PR, including resumed work, for corrections. Check the claim and push records before each bookmark push per
step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`, website docs pages and screenshot
specs alone.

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

- R-51AQN, R-ATSYP, R-RBT5F and R-YC4WY preserve command identity, readiness, queue and question priority.
- R-A70GF, R-1S9PD, R-0GZCQ and R-R6TZG preserve recovery, attachment warnings, reconnect handling and accessibility.

- R-P8XKC — keep Enter dispatch and returned messages distinct.
- R-N40W8 — retain permission priority and answer guards.
- R-48NJ4 — wait for complete catch-up.
- R-6A50T — respect snapshot and prompt-record boundaries.
- R-MG4R6 — distinguish host ClearRefused and form resolution from local state.
- R-119V8 — send no new conversation request on retirement.
- R-BWGME — keep the host's clear checks and setup behavior.
- R-F20D9 — preserve host notices and independent activity and closure states.
- R-0HQSX — retain the draft after exit.
- R-6A4K7 — redraw from updates.

- R-KJ5VF — Apply one refusal lifetime across entry points.
- R-0STE1 — Preserve startup and readiness cues.

### Must change

In the code PR extend R-QHC43 in `CONTRACT/direct-agents.md` directly from the request. Keep “Otherwise it changes
nothing, keeps the draft where the app can tell, and says what is in the way.” Keep the detail “Nothing is lost, and a
line says what is in the way.” Add to both “When the app refuses `/clear` because of work, a message, a permission
request, a question, a setting change or another clear, remove that explanation once its reason changes or ends, even if
something else still blocks the command. Leave other warnings alone and never retry the command.”

### Concern checks

This changes desktop interaction only. No taught CLI or agent terminal output changes.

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
