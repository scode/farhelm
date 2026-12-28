# Show why queued messages are still waiting

## Settled request

- **Show why queued messages are still waiting.** Keep the reason visible across reconnects while a stopped turn winds
  down. Show progress on slow take-backs without treating the request as confirmed. From plan `stop-first-then-clear`.

## Implementation and acceptance

Use `local_rows` and `waiting_prompt` in `crates/gui/farhelm-gui/src/direct_agent/view.rs`. For a queued message waiting
behind a turn winding down after Stop, explain that the message is waiting for the turn to end. Keep it legible and
accessible next to the queued state. Derive the wait from the queue and open turn, including a refreshed snapshot after
reconnect. Account for startup, questions, clears and mid-turn delivery. Do not infer that cancellation succeeded or
retain an old attachment's stop clock. End the explanation when the wait ends.

Use `crates/gui/farhelm-gui/src/direct_agent/outbox.rs`'s existing per-message take-back request and the view clock to
show pending progress after a short delay (use the existing one-second cadence). Progress alone never changes the row’s
status, text, attachments or count. Follow the same ID from sending to queued, updating the count from each host listing
even while the take-back is pending. Neither elapsed time nor reconnect confirms removal. Keep confirmed returns, lost
races to delivery, local returns during clear and interrupted requests distinct.

Test with controlled time before and after the delay, multiple pending IDs, repeated fresh Escape, reattach while the
turn still runs, a later turn, a different blocking reason, confirmation, delivery and disconnection before
confirmation. Assert no duplicate rows, restored draft before confirmation, retries or changed send order.

## Running this goal

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Check only the nearest Git worktree or jj workspace, including a Git file.
On mismatch stop before writing anything, including a log, and report the wrong checkout. Paths are relative to that
root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/explain-queued-turn-waits` record with `cargo xtask records path plan/explain-queued-turn-waits`. Invoke
`agent-resumeable` with the resolved absolute path of its `log.md`. Start fresh if absent. Otherwise read it all,
reconcile the checkout, open PRs and latest decisions under steps 5–7 and resume. Keep handoff material in the record's
`notes/` per `plans/.agents/outside-files.md`, “Files outside the repository”.

Immediately after the resume protocol, before delegating, run the mandatory `scode-build-goal` resource watchdog.
Resolve the skill's `scripts/watchdog` with realpath. Keep `farhelm-plan-explain-queued-turn-waits-watchdog.json` in the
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
step 6. Stay on that base through delivery. Use `plan/explain-queued-turn-waits/<nn>-<short-name>` bookmarks.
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

- R-DBDAA, R-HCKBW, R-A70GF and R-48NJ4 keep request identity, confirmation and catch-up semantics.
- R-MQKCY, R-P2FZ3, R-S4ME6, R-7SXR6 and R-R6TZG preserve message presentation, activity priority and mid-turn behavior.
- R-S3PJN, R-2HHWP and R-8MRC4 keep redraws on the existing clock.

- R-CZFGC preserves parking for unsettled requests and no clock when parked.
- R-F8PMQ protects the draft and history across view replacement.
- R-MG4R6 keeps existing event meanings.
- R-6A50T uses full queue replacements and the complete record.
- R-QEZRK identifies each prompt by ID.
- R-ACCKR keeps order and host ownership.
- R-48XTJ uses capabilities without harness tests.
- R-0STE1 preserves startup, idle and disconnected status.
- R-Q52B9 and R-XJGTX preserve shared text size.
- R-TVR0D, R-07RYQ and R-67S0N preserve escaping for rows and accessible names.
- R-7KPFS and R-N9C6S keep host values typed and joined through HostSentence.
- R-AMCX3 avoids repeated announcements on redraw.
- R-Q76YA preserves following and reader position.
- R-9AFFA keeps ticks out of transcript generation and selection.
- R-6JJR1 restores the age clock when only ages remain.
- R-43P5B and R-2HHWP preserve timing with reduced motion or inactive windows.
- R-SAMRN keys elements by prompt identity.
- R-HSMRA uses deterministic test time and ordered fake transport.
- R-VE9DD uses real text for layout-sensitive checks.

- R-N40W8 — Keep permission priority and presentation guards.
- R-YC4WY — Respect waiting forms and their Escape behavior.
- R-QHC43 — Preserve clear eligibility and the pending conversation boundary.
- R-TVR0D, R-67S0N, R-7KPFS, R-BHA03, R-V21EK, R-N9C6S — Keep host text escaped and isolated in visible and accessible
  names.
- R-ZE9PQ — Use the fresh attachment's state.
- R-2HHWP, R-6JJR1, R-43P5B, R-S3PJN, R-7SK9F — One view clock, correct cadence regardless of activity or motion.
- R-48XTJ, R-Y06B7, R-D81RN, R-0GZCQ, R-BN9KY — Preserve shared dispatch, supervisor authority, visible failures and
  trust boundaries.

- R-P2FZ3, R-0STE1, R-3WY57 — Preserve activity priorities, idle state and existing clocks.

### Must change

In the implementation PR append these sentences to summaries and details, directly from the request.

- R-ATSYP in `CONTRACT/direct-agents.md` currently says “A prompt on its way to the host shows as `sending…` and one the
  host holds as queued.” Keep it and add “Explain when queued messages await the end of a turn asked to stop, including
  after reconnect. Show a slow take-back as pending until settled.”
- R-F20D9 in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` currently says “The prompt strip counts the queued
  ones.” Keep it and add “Show the turn wait with queued prompts, including on reattach while the wait continues. Mark
  slow take-backs in progress without implying a return or displacing the activity line.” Preserve the existing stop and
  reconnect rules.

In R-F20D9’s clock detail replace “while a pending change or a stop waits to show or to change its line” with “while a
pending change or a stop waits to show or to change its line or a live take-back waits to show progress”. A queue
request during startup may be the only reason to redraw before the next age update.

In the same rule replace “Everything after the first item needs a running turn.” with “Everything after the first two
items needs a running turn.” The existing summary already includes a waiting form between turns.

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
